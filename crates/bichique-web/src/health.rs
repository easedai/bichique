use serde::Serialize;
use topcoat::context::{Cx, context};
use topcoat::router::content::Json;
use topcoat::router::route;

use crate::state::AppState;

#[derive(Debug, Serialize)]
pub struct Health {
    pub status: &'static str,
    pub protocol_version: u32,
    pub database: bool,
}

/// GET /health
#[route(GET)]
pub async fn health(cx: &Cx) -> topcoat::Result<Json<Health>> {
    let state = context::<AppState>(cx);
    Ok(Json(Health {
        status: "ok",
        protocol_version: bichique_proto::PROTOCOL_VERSION,
        database: state.control.is_some(),
    }))
}
