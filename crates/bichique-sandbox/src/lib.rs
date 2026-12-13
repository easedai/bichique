//! Sandbox isolation for bichique.
//!
//! The first real backend is git worktrees: one task gets one worktree and one
//! branch. Docker and Firecracker implementations will follow the same
//! [`Sandbox`](sandbox::Sandbox) contract.

pub mod error;
pub mod sandbox;
pub mod worktree;

pub use error::{Result, SandboxError};
pub use sandbox::{CommandOutput, Sandbox};
pub use worktree::{Worktree, WorktreeManager};
