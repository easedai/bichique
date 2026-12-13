use std::cmp::Reverse;
use std::collections::HashMap;
use std::sync::Arc;

use async_trait::async_trait;
use bichique_proto::{MemoryEntry, MemoryId};
use jiff::Timestamp;
use tokio::sync::RwLock;

use crate::access::{MemoryFilter, MemoryPrincipal, WriteMemoryRequest, can_write, matches_filter};
use crate::error::{MemoryError, Result};
use crate::store::MemoryStore;

/// In-process memory store used by tests and the scaffold.
#[derive(Debug, Clone, Default)]
pub struct InMemoryStore {
    entries: Arc<RwLock<HashMap<MemoryId, MemoryEntry>>>,
}

impl InMemoryStore {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    #[must_use]
    pub async fn len(&self) -> usize {
        self.entries.read().await.len()
    }

    #[must_use]
    pub async fn is_empty(&self) -> bool {
        self.entries.read().await.is_empty()
    }
}

#[async_trait]
impl MemoryStore for InMemoryStore {
    async fn write(
        &self,
        principal: &MemoryPrincipal,
        request: WriteMemoryRequest,
    ) -> Result<MemoryEntry> {
        can_write(principal, &request).map_err(MemoryError::Forbidden)?;
        let entry = MemoryEntry {
            id: MemoryId::new(),
            org_id: request.org_id,
            scope: request.scope,
            author: principal.user_id,
            created_at: Timestamp::now(),
            updated_at: None,
            acl: request.acl,
            content: request.content,
            tags: request.tags,
        };
        self.entries.write().await.insert(entry.id, entry.clone());
        Ok(entry)
    }

    async fn read(&self, principal: &MemoryPrincipal, id: MemoryId) -> Result<Option<MemoryEntry>> {
        Ok(self
            .entries
            .read()
            .await
            .get(&id)
            .filter(|entry| crate::access::can_read(entry, principal))
            .cloned())
    }

    async fn query(
        &self,
        principal: &MemoryPrincipal,
        filter: MemoryFilter,
    ) -> Result<Vec<MemoryEntry>> {
        let mut entries: Vec<MemoryEntry> = self
            .entries
            .read()
            .await
            .values()
            .filter(|entry| crate::access::can_read(entry, principal))
            .filter(|entry| matches_filter(entry, &filter))
            .cloned()
            .collect();
        entries.sort_by_key(|entry| Reverse(entry.created_at));
        if let Some(limit) = filter.limit {
            entries.truncate(limit);
        }
        Ok(entries)
    }
}
