use std::collections::HashMap;
use std::sync::Arc;

use bichique_proto::{ApprovalId, PermissionDecision};
use tokio::sync::{Mutex, oneshot};

/// Connects an [`AgentSession`](crate::AgentSession) waiting on an approval to
/// whichever client resolves it (TUI, web, or a test).
#[derive(Clone, Default)]
pub struct ApprovalBroker {
    pending: Arc<Mutex<HashMap<ApprovalId, oneshot::Sender<PermissionDecision>>>>,
}

impl ApprovalBroker {
    pub async fn register(&self, id: ApprovalId) -> oneshot::Receiver<PermissionDecision> {
        let (sender, receiver) = oneshot::channel();
        self.pending.lock().await.insert(id, sender);
        receiver
    }

    /// Returns true when a waiting session received the decision.
    pub async fn resolve(&self, id: ApprovalId, decision: PermissionDecision) -> bool {
        self.pending
            .lock()
            .await
            .remove(&id)
            .is_some_and(|sender| sender.send(decision).is_ok())
    }

    /// Drop a pending approval. The waiting session treats this as a denial.
    pub async fn cancel(&self, id: ApprovalId) -> bool {
        self.pending.lock().await.remove(&id).is_some()
    }
}
