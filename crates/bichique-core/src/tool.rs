use async_trait::async_trait;
use serde_json::Value;

use crate::error::Result;

/// A capability the agent may invoke inside a session.
#[async_trait]
pub trait Tool: Send + Sync {
    /// Stable name used in tool calls and policies.
    fn name(&self) -> &'static str;

    /// Human-readable description shown to the model later.
    fn description(&self) -> &'static str {
        ""
    }

    /// Execute the tool with JSON arguments and return a JSON result.
    async fn execute(&self, arguments: &Value) -> Result<Value>;
}
