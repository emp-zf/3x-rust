//! Main API router — aggregates all sub-routers under /api.

use axum::{Router, middleware};

use super::*;
use crate::web::middleware::auth as auth_mw;

/// Build the top-level /api router with all route groups.
pub fn router() -> Router<crate::web::AppState> {
    Router::new()
        .nest("/inbound", inbound::router())
        .nest("/client", client::router())
        .nest("/server", server::router())
        .nest("/setting", setting::router())
        .nest("/host", host::router())
        .nest("/subscription", subscription::router())
        .nest("/xray", xray_setting::router())
        .nest("/auth", auth::router())
        .route_layer(middleware::from_fn(auth_mw::require_auth))
}
