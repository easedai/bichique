use std::str::FromStr;
use std::time::Duration;

use bichique_proto::OrgId;
use toasty::Db;
use toasty::db::Transaction;
use uuid::Uuid;

use crate::error::ControlError;

pub const DEFAULT_DATABASE_URL: &str = "postgres://bichique:bichique@localhost:5432/bichique";
pub const DEMO_ORG_ID: &str = "00000000-0000-7000-8000-000000000001";

/// Connection handle for the control plane. Cloning is cheap: the underlying
/// Toasty pool is shared.
#[derive(Debug, Clone)]
pub struct ControlPlane {
    pub(crate) db: Db,
}

impl ControlPlane {
    pub async fn connect(database_url: &str) -> Result<Self, ControlError> {
        let db = Db::builder()
            .models(toasty::models!(
                crate::models::Org,
                crate::models::User,
                crate::models::Team,
                crate::models::Membership,
                crate::models::Project,
                crate::models::Task,
                crate::models::Session,
                crate::models::EventRecord,
                crate::models::MemoryEntry,
                crate::models::Policy,
                crate::models::AuditLog,
            ))
            .max_pool_size(8)
            .pool_create_timeout(Some(Duration::from_secs(3)))
            .connect(database_url)
            .await?;
        Ok(Self { db })
    }

    pub async fn connect_and_migrate(database_url: &str) -> Result<Self, ControlError> {
        let control = Self::connect(database_url).await?;
        control.migrate().await?;
        Ok(control)
    }

    pub async fn migrate(&self) -> Result<(), ControlError> {
        static MIGRATIONS: toasty::migration::MigrationSet = toasty::embed_migrations!();
        MIGRATIONS.apply(&self.db).await?;
        Ok(())
    }

    /// Scope the current transaction to one organization for row-level
    /// security. The setting is local to the transaction.
    pub(crate) async fn scope_to_org(
        tx: &mut Transaction<'_>,
        org_id: OrgId,
    ) -> Result<(), ControlError> {
        toasty::sql::query("SELECT set_config('app.org_id', $1, true)")
            .bind(org_id.to_string())
            .exec(&mut *tx)
            .await?;
        Ok(())
    }
}

#[must_use]
pub fn demo_org_id() -> OrgId {
    OrgId::from(Uuid::parse_str(DEMO_ORG_ID).expect("DEMO_ORG_ID is a valid UUID"))
}

#[must_use]
pub fn database_url_from_env() -> String {
    std::env::var("BICHIQUE_DATABASE_URL").unwrap_or_else(|_| DEFAULT_DATABASE_URL.to_string())
}

#[must_use]
pub fn default_org_from_env() -> OrgId {
    std::env::var("BICHIQUE_DEFAULT_ORG_ID")
        .ok()
        .and_then(|value| OrgId::from_str(&value).ok())
        .unwrap_or_else(demo_org_id)
}
