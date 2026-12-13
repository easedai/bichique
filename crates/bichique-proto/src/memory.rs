use jiff::Timestamp;
use serde::{Deserialize, Serialize};

use crate::ids::{MemoryId, OrgId, TeamId, UserId};

/// The ownership scope of a memory entry.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum MemoryScope {
    Personal { owner: UserId },
    Team { team_id: TeamId },
}

impl MemoryScope {
    #[must_use]
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Personal { .. } => "personal",
            Self::Team { .. } => "team",
        }
    }

    #[must_use]
    pub const fn is_personal(&self) -> bool {
        matches!(self, Self::Personal { .. })
    }
}

/// Broad visibility of a memory entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum AclVisibility {
    #[default]
    Private,
    Team,
    Org,
}

/// Access control data attached to a memory entry.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct MemoryAcl {
    #[serde(default)]
    pub visibility: AclVisibility,
    #[serde(default)]
    pub allow_users: Vec<UserId>,
    #[serde(default)]
    pub allow_teams: Vec<TeamId>,
}

impl MemoryAcl {
    #[must_use]
    pub fn private() -> Self {
        Self::default()
    }

    #[must_use]
    pub fn org_visible() -> Self {
        Self {
            visibility: AclVisibility::Org,
            ..Self::default()
        }
    }
}

/// A scoped memory entry authored by a user.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MemoryEntry {
    pub id: MemoryId,
    pub org_id: OrgId,
    pub scope: MemoryScope,
    pub author: UserId,
    pub created_at: Timestamp,
    pub updated_at: Option<Timestamp>,
    pub acl: MemoryAcl,
    pub content: String,
    #[serde(default)]
    pub tags: Vec<String>,
}
