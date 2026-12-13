use thiserror::Error;

/// Errors raised by the agent core.
#[derive(Debug, Error)]
pub enum CoreError {
    #[error("model provider failed: {0}")]
    Model(String),
    #[error("tool '{0}' is not registered")]
    UnknownTool(String),
    #[error("tool '{tool}' failed: {message}")]
    Tool { tool: String, message: String },
    #[error("event channel closed")]
    EventChannelClosed,
    #[error("session exceeded its {0}-step limit")]
    StepLimit(usize),
}

pub type Result<T> = std::result::Result<T, CoreError>;
