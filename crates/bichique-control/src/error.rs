use thiserror::Error;

#[derive(Debug, Error)]
pub enum ControlError {
    #[error("database error: {0}")]
    Database(#[from] toasty::Error),
    #[error("invalid data: {0}")]
    InvalidData(String),
    #[error("not implemented: {0}")]
    NotImplemented(&'static str),
    #[error("not found: {0}")]
    NotFound(String),
}

pub type Result<T> = std::result::Result<T, ControlError>;
