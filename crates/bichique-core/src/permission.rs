use std::cmp::Reverse;

use bichique_proto::{PermissionDecision, PolicyRule};
use serde_json::Value;

#[derive(Debug, Clone, Copy)]
pub struct PermissionRequest<'a> {
    pub tool: &'a str,
    pub arguments: &'a Value,
}

/// Decides whether a tool call may proceed, must ask a human, or is denied.
pub trait PermissionEngine: Send + Sync {
    fn evaluate(&self, request: &PermissionRequest<'_>) -> PermissionDecision;
}

#[derive(Debug, Clone, Copy, Default)]
pub struct AllowAll;

impl PermissionEngine for AllowAll {
    fn evaluate(&self, _request: &PermissionRequest<'_>) -> PermissionDecision {
        PermissionDecision::Allow
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct DenyAll;

impl PermissionEngine for DenyAll {
    fn evaluate(&self, _request: &PermissionRequest<'_>) -> PermissionDecision {
        PermissionDecision::Deny
    }
}

#[derive(Debug, Clone)]
pub struct AskForTool {
    tool: String,
}

impl AskForTool {
    #[must_use]
    pub fn new(tool: impl Into<String>) -> Self {
        Self { tool: tool.into() }
    }
}

impl PermissionEngine for AskForTool {
    fn evaluate(&self, request: &PermissionRequest<'_>) -> PermissionDecision {
        if request.tool == self.tool {
            PermissionDecision::Ask
        } else {
            PermissionDecision::Allow
        }
    }
}

/// Highest-priority matching rule wins. If no rule matches, `default` applies.
#[derive(Debug, Clone)]
pub struct PolicyEngine {
    rules: Vec<PolicyRule>,
    default: PermissionDecision,
}

impl PolicyEngine {
    #[must_use]
    pub fn new(mut rules: Vec<PolicyRule>, default: PermissionDecision) -> Self {
        rules.sort_by_key(|rule| Reverse(rule.priority));
        Self { rules, default }
    }
}

impl PermissionEngine for PolicyEngine {
    fn evaluate(&self, request: &PermissionRequest<'_>) -> PermissionDecision {
        let rendered = match request.arguments {
            Value::String(value) => value.clone(),
            other => other.to_string(),
        };
        self.rules
            .iter()
            .find(|rule| rule.matches(request.tool, &rendered))
            .map_or(self.default, |rule| rule.decision)
    }
}
