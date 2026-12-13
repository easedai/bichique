use std::collections::HashMap;
use std::sync::Arc;
use std::time::Instant;

use bichique_proto::{
    ApprovalId, Event, EventMeta, MessageRole, PermissionDecision, SessionEndReason, SessionId,
};
use serde_json::json;
use tokio::sync::mpsc;

use crate::approval::ApprovalBroker;
use crate::error::{CoreError, Result};
use crate::model::{ModelMessage, ModelProvider, ModelRequest, ToolSpec};
use crate::permission::{PermissionEngine, PermissionRequest};
use crate::tool::Tool;

/// A single agent session. It emits an append-only stream of [`Event`]s over a
/// channel and stops at the first unrecoverable error.
pub struct AgentSession {
    session_id: SessionId,
    seq: u64,
    provider: Arc<dyn ModelProvider>,
    tools: HashMap<String, Arc<dyn Tool>>,
    permissions: Arc<dyn PermissionEngine>,
    approvals: ApprovalBroker,
    events: mpsc::Sender<Event>,
    max_steps: usize,
}

impl AgentSession {
    #[must_use]
    pub fn new(
        session_id: SessionId,
        provider: Arc<dyn ModelProvider>,
        tools: Vec<Arc<dyn Tool>>,
        permissions: Arc<dyn PermissionEngine>,
        approvals: ApprovalBroker,
        events: mpsc::Sender<Event>,
    ) -> Self {
        let tools = tools
            .into_iter()
            .map(|tool| (tool.name().to_string(), tool))
            .collect();
        Self {
            session_id,
            seq: 0,
            provider,
            tools,
            permissions,
            approvals,
            events,
            max_steps: 8,
        }
    }

    #[must_use]
    pub fn with_max_steps(mut self, max_steps: usize) -> Self {
        self.max_steps = max_steps;
        self
    }

    #[must_use]
    pub const fn session_id(&self) -> SessionId {
        self.session_id
    }

    pub async fn run(mut self, task: impl Into<String>) -> Result<()> {
        let result = self.run_inner(task.into()).await;
        if let Err(error) = &result {
            let meta = self.next_meta();
            let _ = self
                .send(Event::Error {
                    meta,
                    code: "session_error".to_string(),
                    message: error.to_string(),
                    retryable: false,
                })
                .await;
            let meta = self.next_meta();
            let _ = self
                .send(Event::SessionEnded {
                    meta,
                    reason: SessionEndReason::Failed,
                    summary: Some(error.to_string()),
                })
                .await;
        }
        result
    }

    async fn run_inner(&mut self, task: String) -> Result<()> {
        let meta = self.next_meta();
        self.send(Event::SessionStarted {
            meta,
            task_id: None,
            runner_id: None,
        })
        .await?;

        let meta = self.next_meta();
        self.send(Event::Message {
            meta,
            role: MessageRole::User,
            content: task.clone(),
        })
        .await?;

        let mut messages = vec![ModelMessage {
            role: MessageRole::User,
            content: task,
        }];

        for _ in 0..self.max_steps {
            let response = self
                .provider
                .complete(ModelRequest {
                    messages: messages.clone(),
                    tools: self.tool_specs(),
                })
                .await?;

            if let Some(content) = response.content {
                let meta = self.next_meta();
                self.send(Event::Message {
                    meta,
                    role: MessageRole::Assistant,
                    content: content.clone(),
                })
                .await?;
                messages.push(ModelMessage {
                    role: MessageRole::Assistant,
                    content,
                });
            }

            if response.tool_calls.is_empty() {
                let meta = self.next_meta();
                self.send(Event::SessionEnded {
                    meta,
                    reason: SessionEndReason::Completed,
                    summary: None,
                })
                .await?;
                return Ok(());
            }

            for call in response.tool_calls {
                let meta = self.next_meta();
                self.send(Event::ToolCall {
                    meta,
                    call_id: call.call_id.clone(),
                    tool: call.tool.clone(),
                    arguments: call.arguments.clone(),
                })
                .await?;

                let mut decision = self.permissions.evaluate(&PermissionRequest {
                    tool: &call.tool,
                    arguments: &call.arguments,
                });

                if decision == PermissionDecision::Ask {
                    decision = self
                        .ask_for_approval(&call.call_id, &call.tool, &call.arguments)
                        .await?;
                }

                if decision == PermissionDecision::Allow {
                    self.execute_tool(&call.call_id, &call.tool, &call.arguments, &mut messages)
                        .await?;
                } else {
                    let output = json!({"error": "denied", "tool": call.tool});
                    let meta = self.next_meta();
                    self.send(Event::ToolResult {
                        meta,
                        call_id: call.call_id.clone(),
                        ok: false,
                        output: output.clone(),
                        duration_ms: None,
                    })
                    .await?;
                    messages.push(ModelMessage {
                        role: MessageRole::Tool,
                        content: output.to_string(),
                    });
                }
            }
        }

        Err(CoreError::StepLimit(self.max_steps))
    }

    async fn ask_for_approval(
        &mut self,
        call_id: &str,
        tool: &str,
        arguments: &serde_json::Value,
    ) -> Result<PermissionDecision> {
        let approval_id = ApprovalId::new();
        let receiver = self.approvals.register(approval_id).await;
        let meta = self.next_meta();
        self.send(Event::ApprovalRequested {
            meta,
            approval_id,
            call_id: call_id.to_string(),
            tool: tool.to_string(),
            arguments: arguments.clone(),
            reason: Some("permission policy requires confirmation".to_string()),
        })
        .await?;

        let decision = receiver.await.unwrap_or(PermissionDecision::Deny);
        let meta = self.next_meta();
        self.send(Event::ApprovalResolved {
            meta,
            approval_id,
            decision,
            resolved_by: None,
        })
        .await?;
        Ok(decision)
    }

    async fn execute_tool(
        &mut self,
        call_id: &str,
        tool_name: &str,
        arguments: &serde_json::Value,
        messages: &mut Vec<ModelMessage>,
    ) -> Result<()> {
        let Some(tool) = self.tools.get(tool_name).cloned() else {
            let output = json!({"error": "unknown tool", "tool": tool_name});
            let meta = self.next_meta();
            self.send(Event::ToolResult {
                meta,
                call_id: call_id.to_string(),
                ok: false,
                output: output.clone(),
                duration_ms: None,
            })
            .await?;
            messages.push(ModelMessage {
                role: MessageRole::Tool,
                content: output.to_string(),
            });
            return Ok(());
        };

        let started = Instant::now();
        match tool.execute(arguments).await {
            Ok(output) => {
                let duration_ms = u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX);
                let meta = self.next_meta();
                self.send(Event::ToolResult {
                    meta,
                    call_id: call_id.to_string(),
                    ok: true,
                    output: output.clone(),
                    duration_ms: Some(duration_ms),
                })
                .await?;
                messages.push(ModelMessage {
                    role: MessageRole::Tool,
                    content: output.to_string(),
                });
            }
            Err(error) => {
                let output = json!({"error": error.to_string()});
                let meta = self.next_meta();
                self.send(Event::ToolResult {
                    meta,
                    call_id: call_id.to_string(),
                    ok: false,
                    output: output.clone(),
                    duration_ms: Some(
                        u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX),
                    ),
                })
                .await?;
                messages.push(ModelMessage {
                    role: MessageRole::Tool,
                    content: output.to_string(),
                });
            }
        }
        Ok(())
    }

    fn tool_specs(&self) -> Vec<ToolSpec> {
        let mut specs: Vec<ToolSpec> = self
            .tools
            .values()
            .map(|tool| ToolSpec {
                name: tool.name().to_string(),
                description: tool.description().to_string(),
            })
            .collect();
        specs.sort_by(|left, right| left.name.cmp(&right.name));
        specs
    }

    fn next_meta(&mut self) -> EventMeta {
        self.seq += 1;
        EventMeta::new(self.session_id, self.seq)
    }

    async fn send(&self, event: Event) -> Result<()> {
        self.events
            .send(event)
            .await
            .map_err(|_| CoreError::EventChannelClosed)
    }
}
