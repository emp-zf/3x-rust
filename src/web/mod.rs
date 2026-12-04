pub mod middleware;
pub mod routes;
pub mod ws;

use std::sync::Arc;
use std::sync::OnceLock;

use axum::{
    response::{Html, IntoResponse},
    routing::get,
    Router,
};
use rust_embed::Embed;

use crate::config::Settings;
use crate::db::Pool;
use crate::proxy::SingBoxSupervisor;

/// Embedded web UI assets.
#[derive(Embed)]
#[folder = "web/"]
struct Assets;

/// Shared application state.
#[derive(Clone)]
pub struct AppState {
    pub db: Pool,
    pub settings: Arc<Settings>,
    pub singbox: Arc<SingBoxSupervisor>,
}

static GLOBAL_STATE: OnceLock<AppState> = OnceLock::new();

pub fn init_state(state: AppState) {
    GLOBAL_STATE.set(state).ok();
}

pub fn state() -> &'static AppState {
    GLOBAL_STATE.get().expect("AppState not initialized")
}

async fn serve_spa() -> impl IntoResponse {
    let asset = Assets::get("index.html").expect("index.html not embedded");
    Html(asset.data.to_vec())
}

pub fn build_router(state: AppState) -> Router {
    init_state(state);
    Router::new()
        .route("/", get(serve_spa))
        .route("/health", get(|| async { "OK" }))
        .nest("/api", routes::api::router())
}
