use serde::{Deserialize, Serialize};

use crate::ids::PolicyId;

/// What the permission engine should do when a tool is invoked.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PermissionDecision {
    Allow,
    Ask,
    Deny,
}

impl PermissionDecision {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Allow => "allow",
            Self::Ask => "ask",
            Self::Deny => "deny",
        }
    }

    #[must_use]
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "allow" => Some(Self::Allow),
            "ask" => Some(Self::Ask),
            "deny" => Some(Self::Deny),
            _ => None,
        }
    }
}

/// A policy rule such as `Bash(git *)` or `Read`.
///
/// `tool_pattern` matches the tool name and, when parentheses are present, the
/// text representation of the tool arguments. `*` matches any sequence of
/// characters and `?` matches one character.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PolicyRule {
    pub id: PolicyId,
    pub tool_pattern: String,
    pub decision: PermissionDecision,
    pub priority: i32,
    pub description: Option<String>,
}

impl PolicyRule {
    #[must_use]
    pub fn matches(&self, tool: &str, arguments: &str) -> bool {
        let Some(open) = self.tool_pattern.find('(') else {
            return self.tool_pattern == tool;
        };
        let Some(pattern) = self.tool_pattern.strip_suffix(')') else {
            return false;
        };
        let tool_name = &pattern[..open];
        if tool_name != tool {
            return false;
        }
        wildcard_match(&pattern[open + 1..], arguments)
    }
}

fn wildcard_match(pattern: &str, text: &str) -> bool {
    let pattern: Vec<char> = pattern.chars().collect();
    let text: Vec<char> = text.chars().collect();
    let mut pattern_index = 0;
    let mut text_index = 0;
    let mut star_index = None;
    let mut star_text_index = 0;

    while text_index < text.len() {
        if pattern_index < pattern.len()
            && (pattern[pattern_index] == '?' || pattern[pattern_index] == text[text_index])
        {
            pattern_index += 1;
            text_index += 1;
        } else if pattern_index < pattern.len() && pattern[pattern_index] == '*' {
            star_index = Some(pattern_index);
            star_text_index = text_index;
            pattern_index += 1;
        } else if let Some(star) = star_index {
            pattern_index = star + 1;
            star_text_index += 1;
            text_index = star_text_index;
        } else {
            return false;
        }
    }

    while pattern_index < pattern.len() && pattern[pattern_index] == '*' {
        pattern_index += 1;
    }

    pattern_index == pattern.len()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rule(pattern: &str) -> PolicyRule {
        PolicyRule {
            id: PolicyId::new(),
            tool_pattern: pattern.to_string(),
            decision: PermissionDecision::Allow,
            priority: 0,
            description: None,
        }
    }

    #[test]
    fn matches_tool_and_argument_patterns() {
        let rule = rule("Bash(git *)");
        assert!(rule.matches("Bash", "git status"));
        assert!(rule.matches("Bash", "git commit -m wip"));
        assert!(!rule.matches("Bash", "cargo test"));
        assert!(!rule.matches("Read", "git status"));
    }

    #[test]
    fn matches_tool_without_arguments() {
        let rule = rule("Read");
        assert!(rule.matches("Read", "anything"));
        assert!(!rule.matches("Bash", "anything"));
    }
}
