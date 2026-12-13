//! Core agent abstractions for bichique.
//!
//! The scaffold deliberately contains no real model provider integration or
//! production agent loop. It provides the traits that the runner will grow
//! into, plus a deterministic demo session for tests and the TUI.

pub mod approval;
pub mod demo;
pub mod error;
pub mod model;
pub mod permission;
pub mod session;
pub mod tool;

pub use approval::ApprovalBroker;
pub use error::{CoreError, Result};
pub use model::{
    ModelMessage, ModelProvider, ModelRequest, ModelResponse, ModelToolCall, ToolSpec,
};
pub use permission::{
    AllowAll, AskForTool, DenyAll, PermissionEngine, PermissionRequest, PolicyEngine,
};
pub use session::AgentSession;
pub use tool::Tool;
