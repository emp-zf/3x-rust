//! Panel settings routes — CRUD for all configuration keys.

use axum::{Json, Router, routing::{get, post}};
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct SettingResponse {
    pub key: String,
    pub value: String,
}

async fn get_all_settings() -> Json<Vec<SettingResponse>> {
    // TODO: Fetch all settings from DB
    Json(Vec::new())
}

#[derive(Debug, Deserialize)]
pub struct UpdateSettingRequest {
    pub key: String,
    pub value: String,
}

async fn update_setting() -> Json<SettingResponse> {
    panic!("Not implemented")
}

pub fn router() -> Router<crate::web::AppState> {
    Router::new()
        .route("/", get(get_all_settings))
        .route("/update", post(update_setting))
}
