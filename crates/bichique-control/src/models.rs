use jiff::Timestamp;
use uuid::Uuid;

/// An organization (tenant). All tenant-owned rows carry `org_id` and are
/// protected by row-level security.
#[derive(Debug, toasty::Model)]
#[table = "orgs"]
pub struct Org {
    #[key]
    #[auto]
    pub id: Uuid,

    #[unique]
    pub slug: String,

    pub name: String,

    #[auto]
    pub created_at: Timestamp,
}

/// Global user identity. A user joins one or more orgs through memberships.
#[derive(Debug, toasty::Model)]
#[table = "users"]
pub struct User {
    #[key]
    #[auto]
    pub id: Uuid,

    #[unique]
    pub email: String,

    pub display_name: String,

    #[auto]
    pub created_at: Timestamp,
}

#[derive(Debug, toasty::Model)]
#[table = "teams"]
#[unique(org_id, slug)]
pub struct Team {
    #[key]
    #[auto]
    pub id: Uuid,

    #[index]
    pub org_id: Uuid,

    pub name: String,

    pub slug: String,

    #[auto]
    pub created_at: Timestamp,
}

#[derive(Debug, toasty::Model)]
#[table = "memberships"]
pub struct Membership {
    #[key]
    #[auto]
    pub id: Uuid,

    #[index]
    pub org_id: Uuid,

    #[index]
    pub team_id: Option<Uuid>,

    #[index]
    pub user_id: Uuid,

    pub role: String,

    #[auto]
    pub created_at: Timestamp,
}

#[derive(Debug, toasty::Model)]
#[table = "projects"]
#[unique(org_id, slug)]
pub struct Project {
    #[key]
    #[auto]
    pub id: Uuid,

    #[index]
    pub org_id: Uuid,

    #[index]
    pub team_id: Option<Uuid>,

    pub name: String,

    pub slug: String,

    pub repo_url: Option<String>,

    pub default_branch: Option<String>,

    #[auto]
    pub created_at: Timestamp,
}

#[derive(Debug, toasty::Model)]
#[table = "tasks"]
pub struct Task {
    #[key]
    #[auto]
    pub id: Uuid,

    #[index]
    pub org_id: Uuid,

    #[index]
    pub project_id: Uuid,

    pub title: String,

    pub description: Option<String>,

    pub status: String,

    pub created_by: Option<Uuid>,

    #[auto]
    pub created_at: Timestamp,

    #[auto]
    pub updated_at: Timestamp,
}

#[derive(Debug, toasty::Model)]
#[table = "sessions"]
pub struct Session {
    #[key]
    #[auto]
    pub id: Uuid,

    #[index]
    pub org_id: Uuid,

    #[index]
    pub project_id: Uuid,

    #[index]
    pub task_id: Option<Uuid>,

    pub runner_id: Option<Uuid>,

    pub status: String,

    #[auto]
    pub created_at: Timestamp,

    pub started_at: Option<Timestamp>,

    pub ended_at: Option<Timestamp>,
}

#[derive(Debug, toasty::Model)]
#[table = "events"]
#[unique(session_id, seq)]
pub struct EventRecord {
    #[key]
    #[auto]
    pub id: Uuid,

    #[index]
    pub org_id: Uuid,

    #[index]
    pub session_id: Uuid,

    pub seq: u64,

    pub kind: String,

    #[column(type = jsonb)]
    pub payload: serde_json::Value,

    #[auto]
    pub created_at: Timestamp,
}

#[derive(Debug, toasty::Model)]
#[table = "memory_entries"]
pub struct MemoryEntry {
    #[key]
    #[auto]
    pub id: Uuid,

    #[index]
    pub org_id: Uuid,

    pub scope: String,

    #[index]
    pub team_id: Option<Uuid>,

    pub owner_user_id: Option<Uuid>,

    #[index]
    pub author_id: Uuid,

    pub content: String,

    #[column(type = jsonb)]
    pub acl: serde_json::Value,

    pub tags: Vec<String>,

    #[auto]
    pub created_at: Timestamp,

    #[auto]
    pub updated_at: Timestamp,
}

#[derive(Debug, toasty::Model)]
#[table = "policies"]
pub struct Policy {
    #[key]
    #[auto]
    pub id: Uuid,

    #[index]
    pub org_id: Uuid,

    pub name: String,

    pub tool_pattern: String,

    pub decision: String,

    pub priority: i32,

    pub description: Option<String>,

    #[auto]
    pub created_at: Timestamp,
}

#[derive(Debug, toasty::Model)]
#[table = "audit_log"]
pub struct AuditLog {
    #[key]
    #[auto]
    pub id: Uuid,

    #[index]
    pub org_id: Uuid,

    pub actor_id: Option<Uuid>,

    pub action: String,

    pub target_type: String,

    pub target_id: Option<Uuid>,

    #[column(type = jsonb)]
    pub metadata: serde_json::Value,

    #[auto]
    pub created_at: Timestamp,
}
