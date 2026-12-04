pub mod middleware;
pub mod routes;
pub mod ws;

use std::sync::Arc;
use std::sync::OnceLock;

use axum::Router;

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

static GLOBAL_STATE: OnceLock<AppState> = OnceLock::new();

/// Initialize the global state (called once at startup).
pub fn init_state(state: AppState) {
    GLOBAL_STATE.set(state).ok();
}

/// Get a reference to the global state from any handler.
pub fn state() -> &'static AppState {
    GLOBAL_STATE.get().expect("AppState not initialized")
}

/// Build the Axum router with all routes, middleware, and state.
pub fn build_router(state: AppState) -> Router {
    init_state(state);
    Router::new()
        .route("/", axum::routing::get(|| async { 
            "3x-rust panel. See /health or /api/server/status"
        }))
        .route("/health", axum::routing::get(|| async { "OK" }))
        .nest("/api", routes::api::router())
}
