use std::collections::VecDeque;
use std::sync::Arc;

use async_trait::async_trait;
use bichique_proto::MessageRole;
use serde_json::{Value, json};
use tokio::sync::Mutex;

use crate::error::{CoreError, Result};
use crate::model::{ModelProvider, ModelRequest, ModelResponse};
use crate::tool::Tool;

/// A deterministic tool used by the scaffold's demo sessions and tests.
#[derive(Debug, Default)]
pub struct EchoTool;

#[async_trait]
impl Tool for EchoTool {
    fn name(&self) -> &'static str {
        "echo"
    }

    fn description(&self) -> &'static str {
        "Echo the `text` argument back to the caller"
    }

    async fn execute(&self, arguments: &Value) -> Result<Value> {
        let text = arguments
            .get("text")
            .and_then(Value::as_str)
            .ok_or_else(|| CoreError::Tool {
                tool: self.name().to_string(),
                message: "missing string field `text`".to_string(),
            })?;
        Ok(json!({ "echoed": text }))
    }
}

/// A provider that returns pre-scripted responses. When the script is empty it
/// returns a final text response so sessions always terminate.
pub struct FakeProvider {
    responses: Mutex<VecDeque<ModelResponse>>,
}

impl FakeProvider {
    #[must_use]
    pub fn new(responses: Vec<ModelResponse>) -> Self {
        Self {
            responses: Mutex::new(responses.into()),
        }
    }

    #[must_use]
    pub fn scripted() -> Self {
        Self::new(vec![
            ModelResponse::with_content_and_tool_call(
                "Working on the task...",
                "demo-call-1",
                "echo",
                json!({ "text": "hello from bichique" }),
            ),
            ModelResponse::text("Echo tool completed. Demo session finished."),
        ])
    }

    #[must_use]
    pub fn echo_script() -> Self {
        Self::new(vec![
            ModelResponse::tool_call("demo-call-1", "echo", json!({ "text": "hello" })),
            ModelResponse::text("done"),
        ])
    }
}

#[async_trait]
impl ModelProvider for FakeProvider {
    async fn complete(&self, _request: ModelRequest) -> Result<ModelResponse> {
        Ok(self
            .responses
            .lock()
            .await
            .pop_front()
            .unwrap_or_else(|| ModelResponse::text("Demo complete.")))
    }
}

#[must_use]
pub fn demo_tools() -> Vec<Arc<dyn Tool>> {
    vec![Arc::new(EchoTool)]
}

#[must_use]
pub fn user_message(content: impl Into<String>) -> crate::model::ModelMessage {
    crate::model::ModelMessage {
        role: MessageRole::User,
        content: content.into(),
    }
}
