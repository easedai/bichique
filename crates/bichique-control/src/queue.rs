//! Task queue contract. A Postgres-backed implementation will lease rows from
//! `tasks` with `FOR UPDATE SKIP LOCKED`.
use async_trait::async_trait;
use bichique_proto::{RunnerId, TaskId};

use crate::error::Result;

#[async_trait]
pub trait TaskQueue: Send + Sync {
    async fn enqueue(&self, task_id: TaskId) -> Result<()>;
    async fn lease(&self, runner_id: RunnerId) -> Result<Option<TaskId>>;
}
