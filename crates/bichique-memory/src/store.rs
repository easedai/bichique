use async_trait::async_trait;
use bichique_proto::{MemoryEntry, MemoryId};

use crate::access::{MemoryFilter, MemoryPrincipal, WriteMemoryRequest};
use crate::error::Result;

/// Scoped storage for personal and team memory.
#[async_trait]
pub trait MemoryStore: Send + Sync {
    async fn write(
        &self,
        principal: &MemoryPrincipal,
        request: WriteMemoryRequest,
    ) -> Result<MemoryEntry>;

    /// Returns `None` when the entry does not exist or is not visible to the
    /// principal. Callers must not infer whether a hidden entry exists.
    async fn read(&self, principal: &MemoryPrincipal, id: MemoryId) -> Result<Option<MemoryEntry>>;

    async fn query(
        &self,
        principal: &MemoryPrincipal,
        filter: MemoryFilter,
    ) -> Result<Vec<MemoryEntry>>;
}
