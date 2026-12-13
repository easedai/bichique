use thiserror::Error;

#[derive(Debug, Error)]
pub enum MemoryError {
    #[error("memory access denied: {0}")]
    Forbidden(String),
    #[error("memory scope is invalid for this principal: {0}")]
    InvalidScope(String),
    #[error("memory entry not found: {0}")]
    NotFound(String),
}

pub type Result<T> = std::result::Result<T, MemoryError>;
