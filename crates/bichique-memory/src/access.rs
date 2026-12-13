use std::collections::BTreeSet;

use bichique_proto::{MemoryAcl, MemoryEntry, MemoryScope, OrgId, TeamId, UserId};

/// The authenticated identity used for memory access checks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MemoryPrincipal {
    pub user_id: UserId,
    pub org_id: OrgId,
    pub team_ids: BTreeSet<TeamId>,
}

impl MemoryPrincipal {
    #[must_use]
    pub fn new(user_id: UserId, org_id: OrgId) -> Self {
        Self {
            user_id,
            org_id,
            team_ids: BTreeSet::new(),
        }
    }

    #[must_use]
    pub fn with_teams(mut self, team_ids: impl IntoIterator<Item = TeamId>) -> Self {
        self.team_ids = team_ids.into_iter().collect();
        self
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WriteMemoryRequest {
    pub org_id: OrgId,
    pub scope: MemoryScope,
    pub acl: MemoryAcl,
    pub content: String,
    pub tags: Vec<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MemoryFilter {
    pub team_id: Option<TeamId>,
    pub text: Option<String>,
    pub limit: Option<usize>,
}

pub(crate) fn can_read(entry: &MemoryEntry, principal: &MemoryPrincipal) -> bool {
    if entry.org_id != principal.org_id {
        return false;
    }
    if entry.author == principal.user_id {
        return true;
    }
    if matches!(entry.acl.visibility, bichique_proto::AclVisibility::Org) {
        return true;
    }
    if entry.acl.allow_users.contains(&principal.user_id) {
        return true;
    }
    if entry
        .acl
        .allow_teams
        .iter()
        .any(|team_id| principal.team_ids.contains(team_id))
    {
        return true;
    }
    match &entry.scope {
        MemoryScope::Personal { owner } => *owner == principal.user_id,
        MemoryScope::Team { team_id } => principal.team_ids.contains(team_id),
    }
}

pub(crate) fn can_write(
    principal: &MemoryPrincipal,
    request: &WriteMemoryRequest,
) -> Result<(), String> {
    if request.org_id != principal.org_id {
        return Err("cross-organization writes are not allowed".to_string());
    }
    match &request.scope {
        MemoryScope::Personal { owner } if *owner == principal.user_id => Ok(()),
        MemoryScope::Personal { .. } => {
            Err("personal memory can only be written by its owner".to_string())
        }
        MemoryScope::Team { team_id } if principal.team_ids.contains(team_id) => Ok(()),
        MemoryScope::Team { .. } => Err("team memory requires team membership".to_string()),
    }
}

pub(crate) fn matches_filter(entry: &MemoryEntry, filter: &MemoryFilter) -> bool {
    if let Some(team_id) = filter.team_id {
        match &entry.scope {
            MemoryScope::Team {
                team_id: entry_team,
            } if *entry_team == team_id => {}
            _ => return false,
        }
    }
    if let Some(text) = &filter.text {
        let needle = text.to_lowercase();
        if !entry.content.to_lowercase().contains(&needle)
            && !entry
                .tags
                .iter()
                .any(|tag| tag.to_lowercase().contains(&needle))
        {
            return false;
        }
    }
    true
}
