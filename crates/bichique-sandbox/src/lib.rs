//! Sandbox isolation for bichique.
//!
//! Mount a task worktree in a [`DockerSandbox`] to execute commands through [`Sandbox`].

pub mod docker;
pub mod error;
pub mod sandbox;
pub mod worktree;

pub use docker::{DockerConfig, DockerNetwork, DockerSandbox};
pub use error::{Result, SandboxError};
pub use sandbox::{CommandOutput, Sandbox};
pub use worktree::{Worktree, WorktreeManager};
