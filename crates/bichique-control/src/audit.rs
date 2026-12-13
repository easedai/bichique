//! Audit logging façade. The first implementation will write to `audit_log`.
use async_trait::async_trait;
use bichique_proto::{OrgId, UserId};
use jiff::Timestamp;
use serde_json::Value;

use crate::error::Result;

#[derive(Debug, Clone, PartialEq)]
pub struct AuditEvent {
    pub org_id: OrgId,
    pub actor_id: Option<UserId>,
    pub action: String,
    pub target_type: String,
    pub target_id: Option<String>,
    pub metadata: Value,
    pub created_at: Timestamp,
}

#[async_trait]
pub trait AuditSink: Send + Sync {
    async fn record(&self, event: AuditEvent) -> Result<()>;
}
