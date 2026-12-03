//! Xray/sing-box configuration management routes.

use axum::{Json, Router, routing::get};
use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct XrayConfig {
    pub config_json: serde_json::Value,
}

async fn get_config() -> Json<XrayConfig> {
    // TODO: Generate sing-box config from DB state
    Json(XrayConfig {
        config_json: serde_json::json!({}),
    })
}

async fn get_config_json() -> Json<serde_json::Value> {
    // TODO: Return raw config JSON
    Json(serde_json::json!({}))
}

pub fn router() -> Router<crate::web::AppState> {
    Router::new()
        .route("/config", get(get_config))
        .route("/config-json", get(get_config_json))
}
