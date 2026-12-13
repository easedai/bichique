//! Policy storage is a thin layer over the shared `PolicyRule` type.
use async_trait::async_trait;
use bichique_proto::{OrgId, PolicyRule};

use crate::error::Result;

pub use bichique_proto::{PermissionDecision, PolicyRule as Rule};

#[async_trait]
pub trait PolicyStore: Send + Sync {
    async fn rules(&self, org_id: OrgId) -> Result<Vec<PolicyRule>>;
}
