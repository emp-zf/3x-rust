//! Web layer — Axum HTTP server, routes, middleware, WebSocket.

pub mod middleware;
pub mod routes;
pub mod ws;

use std::sync::Arc;

use axum::Router;
use tower_http::cors::CorsLayer;
use tower_http::trace::TraceLayer;

use crate::config::Settings;
use crate::db::Pool;
use crate::proxy::SingBoxSupervisor;

/// Shared application state accessible from all route handlers.
#[derive(Clone)]
pub struct AppState {
    pub db: Pool,
    pub settings: Arc<Settings>,
    pub singbox: Arc<SingBoxSupervisor>,
}

/// Build the Axum router with all routes, middleware, and state.
pub fn build_router(state: AppState) -> Router {
    let cors = CorsLayer::permissive();

    Router::new()
        .nest("/api", routes::api::router())
        .layer(TraceLayer::new_for_http())
        .layer(cors)
        .with_state(state)
}
