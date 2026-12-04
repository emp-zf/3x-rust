use axum::{Json, Router, routing::get};
use serde::Serialize;

use crate::web;

#[derive(Debug, Serialize)]
pub struct SystemStatus {
    pub version: String,
    pub uptime_secs: u64,
    pub cpu_usage: f64,
    pub memory_usage_mb: f64,
    pub memory_total_mb: f64,
    pub xray_running: bool,
    pub xray_version: Option<String>,
}

async fn get_status() -> Json<SystemStatus> {
    let running = web::state().singbox.is_running().await;

    let mut mem_usage = 0.0f64;
    let mut mem_total = 0.0f64;

    // Read memory info from /proc/meminfo
    if let Ok(content) = tokio::fs::read_to_string("/proc/meminfo").await {
        for line in content.lines() {
            if let Some(val) = line.strip_prefix("MemTotal:") {
                mem_total = val.trim().trim_end_matches(" kB").parse().unwrap_or(0.0) / 1024.0;
            }
            if let Some(val) = line.strip_prefix("MemAvailable:") {
                let available = val.trim().trim_end_matches(" kB").parse().unwrap_or(0.0) / 1024.0;
                mem_usage = mem_total - available;
            }
        }
    }

    Json(SystemStatus {
        version: env!("CARGO_PKG_VERSION").to_string(),
        uptime_secs: 0,
        cpu_usage: 0.0,
        memory_usage_mb: mem_usage,
        memory_total_mb: mem_total,
        xray_running: running,
        xray_version: None,
    })
}

async fn restart_xray() -> Json<serde_json::Value> {
    let _ = web::state().singbox.stop().await;
    let _ = web::state().singbox.start().await;
    Json(serde_json::json!({"success": true}))
}

pub fn router() -> Router {
    Router::new()
        .route("/status", get(get_status))
        .route("/xray-restart", axum::routing::post(restart_xray))
}
