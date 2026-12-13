use bichique_control::{ControlPlane, database_url_from_env, default_org_from_env};
use bichique_proto::OrgId;

/// Shared application state. The database is optional so the scaffold can be
/// browsed without Postgres running.
#[derive(Clone, Debug)]
pub struct AppState {
    pub control: Option<ControlPlane>,
    pub org_id: OrgId,
}

impl AppState {
    pub async fn from_env() -> Self {
        let org_id = default_org_from_env();
        let database_url = database_url_from_env();
        let control = match ControlPlane::connect(&database_url).await {
            Ok(control) => match control.migrate().await {
                Ok(()) => Some(control),
                Err(error) => {
                    tracing::warn!(%error, "database migrations failed; starting without a database");
                    None
                }
            },
            Err(error) => {
                tracing::warn!(
                    %error,
                    "could not connect to Postgres; starting without a database"
                );
                None
            }
        };

        Self { control, org_id }
    }
}
