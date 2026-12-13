use std::path::Path;

use async_trait::async_trait;

use crate::error::Result;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommandOutput {
    pub status: Option<i32>,
    pub stdout: String,
    pub stderr: String,
}

impl CommandOutput {
    #[must_use]
    pub fn success(&self) -> bool {
        self.status == Some(0)
    }
}

/// An isolated execution environment. Docker and Firecracker backends will
/// implement this later; the scaffold only defines the contract.
#[async_trait]
pub trait Sandbox: Send + Sync {
    async fn exec(&self, command: &str) -> Result<CommandOutput>;
    async fn read_file(&self, path: &Path) -> Result<Vec<u8>>;
    async fn write_file(&self, path: &Path, contents: &[u8]) -> Result<()>;
    async fn teardown(&mut self) -> Result<()>;
}
