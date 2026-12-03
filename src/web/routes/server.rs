//! Server status and system information routes.

use axum::{Json, Router, routing::get};
use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct SystemStatus {
    pub version: String,
    pub uptime_secs: u64,
    pub cpu_usage: f64,
    pub memory_usage_mb: f64,
    pub memory_total_mb: f64,
    pub disk_usage_mb: f64,
    pub disk_total_mb: f64,
    pub xray_running: bool,
    pub xray_version: Option<String>,
}

async fn get_status() -> Json<SystemStatus> {
    // TODO: Collect real system metrics
    Json(SystemStatus {
        version: env!("CARGO_PKG_VERSION").to_string(),
        uptime_secs: 0,
        cpu_usage: 0.0,
        memory_usage_mb: 0.0,
        memory_total_mb: 0.0,
        disk_usage_mb: 0.0,
        disk_total_mb: 0.0,
        xray_running: false,
        xray_version: None,
    })
}

async fn get_xray_version() -> Json<serde_json::Value> {
    // TODO: Query sing-box version
    Json(serde_json::json!({"version": null}))
}

async fn restart_xray() -> Json<serde_json::Value> {
    // TODO: Restart sing-box process
    Json(serde_json::json!({"success": false, "message": "Not implemented"}))
}

pub fn router() -> Router<crate::web::AppState> {
    Router::new()
        .route("/status", get(get_status))
        .route("/xray-version", get(get_xray_version))
        .route("/xray-restart", axum::routing::post(restart_xray))
}
