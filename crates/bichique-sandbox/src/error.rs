use std::path::PathBuf;

use thiserror::Error;

/// Errors from sandbox and worktree operations.
#[derive(Debug, Error)]
pub enum SandboxError {
    #[error("invalid Docker sandbox configuration: {0}")]
    InvalidConfig(&'static str),
    #[error("sandbox file paths must be relative to the workspace: {0}")]
    InvalidPath(PathBuf),
    #[error("Docker {operation} failed: {stderr}")]
    Docker {
        operation: &'static str,
        stderr: String,
    },
    #[error("sandbox operation exceeded its wall-clock limit")]
    Timeout,
    #[error("sandbox output exceeded the byte limit")]
    OutputLimit,
    #[error("sandbox has been torn down")]
    Closed,
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
    #[error("{0} is not a git repository")]
    NotAGitRepository(PathBuf),
    #[error("worktree already exists at {0}")]
    WorktreeExists(PathBuf),
    #[error("git command failed ({status}): {command}\n{stderr}")]
    Git {
        command: String,
        status: String,
        stderr: String,
    },
}

pub type Result<T> = std::result::Result<T, SandboxError>;
