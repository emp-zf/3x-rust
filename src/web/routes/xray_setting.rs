use axum::{Json, Router, routing::get};
use serde::Serialize;

use crate::db::models::Inbound;
use crate::web;

#[derive(Debug, Serialize)]
pub struct XrayConfig {
    pub config_json: serde_json::Value,
}

async fn get_config() -> Json<XrayConfig> {
    let pool = web::state().db.inner();
    let inbounds = sqlx::query_as::<_, Inbound>(
        "SELECT * FROM inbounds WHERE enable = 1 ORDER BY id"
    )
    .fetch_all(pool)
    .await
    .unwrap_or_default();

    let settings = Vec::<(String, String)>::new();
    let config = crate::proxy::config_gen::SingBoxConfigGenerator::generate(&inbounds, &settings)
        .unwrap_or(serde_json::json!({"error": "config generation failed"}));

    Json(XrayConfig { config_json: config })
}

async fn get_config_json() -> Json<serde_json::Value> {
    let pool = web::state().db.inner();
    let inbounds = sqlx::query_as::<_, Inbound>(
        "SELECT * FROM inbounds WHERE enable = 1 ORDER BY id"
    )
    .fetch_all(pool)
    .await
    .unwrap_or_default();

    let settings = Vec::<(String, String)>::new();
    let config = crate::proxy::config_gen::SingBoxConfigGenerator::generate(&inbounds, &settings)
        .unwrap_or(serde_json::json!({"error": "config generation failed"}));

    Json(config)
}

pub fn router() -> Router {
    Router::new()
        .route("/config", get(get_config))
        .route("/config-json", get(get_config_json))
}
