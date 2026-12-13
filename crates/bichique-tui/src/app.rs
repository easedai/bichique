use std::time::Duration;

use bichique_proto::{ApprovalId, Event, MessageRole, PermissionDecision, SessionId};
use bichique_runner::DemoHandle;
use crossterm::event::{Event as CrosstermEvent, EventStream, KeyCode, KeyEvent, KeyEventKind};
use futures::StreamExt;
use ratatui::DefaultTerminal;
use serde_json::Value;

use crate::ui;

#[derive(Debug, Clone)]
pub struct TranscriptLine {
    pub role: String,
    pub content: String,
}

#[derive(Debug, Clone)]
pub struct PendingApproval {
    pub id: ApprovalId,
    pub tool: String,
    pub arguments: Value,
}

#[derive(Debug, Clone)]
pub struct SessionRow {
    pub id: SessionId,
    pub title: String,
    pub status: String,
}

pub struct App {
    pub sessions: Vec<SessionRow>,
    pub selected: usize,
    pub transcript: Vec<TranscriptLine>,
    pub diff: Option<String>,
    pub pending: Option<PendingApproval>,
    pub status: String,
    pub should_quit: bool,
    events: tokio::sync::mpsc::Receiver<Event>,
    events_open: bool,
    approvals: bichique_core::ApprovalBroker,
}

enum Input {
    Terminal(Option<std::io::Result<CrosstermEvent>>),
    Session(Option<Event>),
    Tick,
}

impl App {
    #[must_use]
    pub fn new(handle: DemoHandle) -> Self {
        Self {
            sessions: vec![SessionRow {
                id: handle.session_id,
                title: "Demo session".to_string(),
                status: "starting".to_string(),
            }],
            selected: 0,
            transcript: Vec::new(),
            diff: None,
            pending: None,
            status: "starting".to_string(),
            should_quit: false,
            events: handle.events,
            events_open: true,
            approvals: handle.approvals,
        }
    }

    pub async fn run(&mut self, terminal: &mut DefaultTerminal) -> anyhow::Result<()> {
        let mut terminal_events = EventStream::new();
        let mut tick = tokio::time::interval(Duration::from_millis(200));

        loop {
            terminal.draw(|frame| ui::draw(frame, self))?;
            if self.should_quit {
                break;
            }

            let input = tokio::select! {
                maybe = terminal_events.next() => Input::Terminal(maybe),
                maybe = self.events.recv(), if self.events_open => Input::Session(maybe),
                _ = tick.tick() => Input::Tick,
            };

            match input {
                Input::Terminal(Some(Ok(CrosstermEvent::Key(key))))
                    if key.kind == KeyEventKind::Press =>
                {
                    self.handle_key(key).await?;
                }
                Input::Terminal(Some(Err(error))) => return Err(error.into()),
                Input::Terminal(None) => break,
                Input::Terminal(Some(Ok(_))) | Input::Tick => {}
                Input::Session(Some(event)) => self.apply_event(event),
                Input::Session(None) => {
                    self.events_open = false;
                    self.status = "session stream closed".to_string();
                }
            }
        }
        Ok(())
    }

    async fn handle_key(&mut self, key: KeyEvent) -> anyhow::Result<()> {
        match key.code {
            KeyCode::Char('q') | KeyCode::Esc => self.should_quit = true,
            KeyCode::Char('j') | KeyCode::Down => {
                if !self.sessions.is_empty() {
                    self.selected = (self.selected + 1).min(self.sessions.len() - 1);
                }
            }
            KeyCode::Char('k') | KeyCode::Up => {
                self.selected = self.selected.saturating_sub(1);
            }
            KeyCode::Char('a') => self.resolve(PermissionDecision::Allow).await?,
            KeyCode::Char('d') => self.resolve(PermissionDecision::Deny).await?,
            _ => {}
        }
        Ok(())
    }

    async fn resolve(&mut self, decision: PermissionDecision) -> anyhow::Result<()> {
        let Some(pending) = self.pending.clone() else {
            self.status = "no pending approval".to_string();
            return Ok(());
        };
        if self.approvals.resolve(pending.id, decision).await {
            self.status = format!("{} {}", decision.as_str(), pending.tool);
        } else {
            self.status = "approval was already resolved".to_string();
        }
        self.pending = None;
        Ok(())
    }

    fn apply_event(&mut self, event: Event) {
        match event {
            Event::SessionStarted { .. } => {
                self.status = "running".to_string();
                self.set_session_status("running");
            }
            Event::Message { role, content, .. } => {
                self.transcript.push(TranscriptLine {
                    role: role_label(role).to_string(),
                    content,
                });
            }
            Event::ToolCall {
                tool, arguments, ..
            } => {
                self.transcript.push(TranscriptLine {
                    role: "tool call".to_string(),
                    content: format!("{tool} {arguments}"),
                });
            }
            Event::ToolResult { ok, output, .. } => {
                self.transcript.push(TranscriptLine {
                    role: "tool result".to_string(),
                    content: format!("ok={ok} {output}"),
                });
            }
            Event::ApprovalRequested {
                approval_id,
                tool,
                arguments,
                ..
            } => {
                self.pending = Some(PendingApproval {
                    id: approval_id,
                    tool: tool.clone(),
                    arguments: arguments.clone(),
                });
                self.status = format!("awaiting approval for {tool}");
                self.set_session_status("awaiting approval");
            }
            Event::ApprovalResolved { decision, .. } => {
                self.pending = None;
                self.status = format!("approval {}", decision.as_str());
                self.set_session_status("running");
            }
            Event::DiffProduced { path, diff, .. } => {
                self.diff = Some(format!("--- {path}\n{diff}"));
            }
            Event::MemoryRead { memory_id, .. } => {
                self.transcript.push(TranscriptLine {
                    role: "memory".to_string(),
                    content: format!("read {memory_id}"),
                });
            }
            Event::MemoryWritten { memory_id, .. } => {
                self.transcript.push(TranscriptLine {
                    role: "memory".to_string(),
                    content: format!("wrote {memory_id}"),
                });
            }
            Event::Error { code, message, .. } => {
                self.status = format!("error: {code}");
                self.transcript.push(TranscriptLine {
                    role: "error".to_string(),
                    content: message,
                });
                self.set_session_status("error");
            }
            Event::SessionEnded { reason, .. } => {
                self.status = format!("ended: {}", reason.as_str());
                self.set_session_status(reason.as_str());
            }
        }
    }

    fn set_session_status(&mut self, status: &str) {
        if let Some(session) = self.sessions.get_mut(self.selected) {
            session.status = status.to_string();
        }
    }
}

fn role_label(role: MessageRole) -> &'static str {
    match role {
        MessageRole::System => "system",
        MessageRole::User => "you",
        MessageRole::Assistant => "assistant",
        MessageRole::Tool => "tool",
    }
}
