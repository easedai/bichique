use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::ids::{ApprovalId, MemoryId, RunnerId, SessionId, TaskId, UserId};
use crate::memory::MemoryScope;
use crate::policy::PermissionDecision;

/// Metadata carried by every event in a session stream.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EventMeta {
    pub session_id: SessionId,
    pub seq: u64,
    pub timestamp: Timestamp,
}

impl EventMeta {
    #[must_use]
    pub fn new(session_id: SessionId, seq: u64) -> Self {
        Self {
            session_id,
            seq,
            timestamp: Timestamp::now(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MessageRole {
    System,
    User,
    Assistant,
    Tool,
}

impl MessageRole {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::System => "system",
            Self::User => "user",
            Self::Assistant => "assistant",
            Self::Tool => "tool",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SessionEndReason {
    Completed,
    Cancelled,
    Failed,
    Timeout,
}

impl SessionEndReason {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Completed => "completed",
            Self::Cancelled => "cancelled",
            Self::Failed => "failed",
            Self::Timeout => "timeout",
        }
    }
}

/// A single event in a session's append-only stream.
///
/// The JSON representation is internally tagged with `"type"` and has the
/// `EventMeta` fields flattened into the top level, which keeps JSONL streams
/// convenient to consume.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Event {
    SessionStarted {
        #[serde(flatten)]
        meta: EventMeta,
        task_id: Option<TaskId>,
        runner_id: Option<RunnerId>,
    },
    Message {
        #[serde(flatten)]
        meta: EventMeta,
        role: MessageRole,
        content: String,
    },
    ToolCall {
        #[serde(flatten)]
        meta: EventMeta,
        call_id: String,
        tool: String,
        arguments: Value,
    },
    ToolResult {
        #[serde(flatten)]
        meta: EventMeta,
        call_id: String,
        ok: bool,
        output: Value,
        duration_ms: Option<u64>,
    },
    ApprovalRequested {
        #[serde(flatten)]
        meta: EventMeta,
        approval_id: ApprovalId,
        call_id: String,
        tool: String,
        arguments: Value,
        reason: Option<String>,
    },
    ApprovalResolved {
        #[serde(flatten)]
        meta: EventMeta,
        approval_id: ApprovalId,
        decision: PermissionDecision,
        resolved_by: Option<UserId>,
    },
    DiffProduced {
        #[serde(flatten)]
        meta: EventMeta,
        path: String,
        diff: String,
    },
    MemoryRead {
        #[serde(flatten)]
        meta: EventMeta,
        memory_id: MemoryId,
        scope: MemoryScope,
    },
    MemoryWritten {
        #[serde(flatten)]
        meta: EventMeta,
        memory_id: MemoryId,
        scope: MemoryScope,
        author: UserId,
    },
    Error {
        #[serde(flatten)]
        meta: EventMeta,
        code: String,
        message: String,
        retryable: bool,
    },
    SessionEnded {
        #[serde(flatten)]
        meta: EventMeta,
        reason: SessionEndReason,
        summary: Option<String>,
    },
}

impl Event {
    #[must_use]
    pub const fn meta(&self) -> &EventMeta {
        match self {
            Self::SessionStarted { meta, .. }
            | Self::Message { meta, .. }
            | Self::ToolCall { meta, .. }
            | Self::ToolResult { meta, .. }
            | Self::ApprovalRequested { meta, .. }
            | Self::ApprovalResolved { meta, .. }
            | Self::DiffProduced { meta, .. }
            | Self::MemoryRead { meta, .. }
            | Self::MemoryWritten { meta, .. }
            | Self::Error { meta, .. }
            | Self::SessionEnded { meta, .. } => meta,
        }
    }

    #[must_use]
    pub const fn session_id(&self) -> SessionId {
        self.meta().session_id
    }

    #[must_use]
    pub const fn seq(&self) -> u64 {
        self.meta().seq
    }

    #[must_use]
    pub const fn timestamp(&self) -> Timestamp {
        self.meta().timestamp
    }

    #[must_use]
    pub const fn kind(&self) -> &'static str {
        match self {
            Self::SessionStarted { .. } => "session_started",
            Self::Message { .. } => "message",
            Self::ToolCall { .. } => "tool_call",
            Self::ToolResult { .. } => "tool_result",
            Self::ApprovalRequested { .. } => "approval_requested",
            Self::ApprovalResolved { .. } => "approval_resolved",
            Self::DiffProduced { .. } => "diff_produced",
            Self::MemoryRead { .. } => "memory_read",
            Self::MemoryWritten { .. } => "memory_written",
            Self::Error { .. } => "error",
            Self::SessionEnded { .. } => "session_ended",
        }
    }
}
