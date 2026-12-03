//! Inbound management routes — CRUD, list, traffic stats.

use axum::{
    extract::{Path, State},
    Json, Router,
    routing::{delete, get, post, put},
};
use serde::{Deserialize, Serialize};

use crate::web::AppState;

#[derive(Debug, Serialize)]
pub struct InboundResponse {
    pub id: i64,
    pub protocol: String,
    pub tag: String,
    pub port: i32,
    pub remark: String,
    pub enable: bool,
    pub up: i64,
    pub down: i64,
    pub total: i64,
}

async fn list_inbounds(
    State(_state): State<AppState>,
) -> Json<Vec<InboundResponse>> {
    // TODO: Fetch from DB
    Json(Vec::new())
}

async fn get_inbound(
    State(_state): State<AppState>,
    Path(_id): Path<i64>,
) -> Json<Option<InboundResponse>> {
    // TODO: Fetch from DB
    Json(None)
}

#[derive(Debug, Deserialize)]
pub struct CreateInboundRequest {
    pub protocol: String,
    pub tag: Option<String>,
    pub port: i32,
    pub listen: Option<String>,
    pub settings: Option<serde_json::Value>,
    pub stream_settings: Option<serde_json::Value>,
    pub remark: Option<String>,
}

async fn create_inbound(
    State(_state): State<AppState>,
    Json(_req): Json<CreateInboundRequest>,
) -> Json<InboundResponse> {
    // TODO: Insert into DB, regenerate sing-box config, restart
    panic!("Not implemented")
}

#[derive(Debug, Deserialize)]
pub struct UpdateInboundRequest {
    pub protocol: Option<String>,
    pub tag: Option<String>,
    pub port: Option<i32>,
    pub enable: Option<bool>,
}

async fn update_inbound(
    State(_state): State<AppState>,
    Path(_id): Path<i64>,
    Json(_req): Json<UpdateInboundRequest>,
) -> Json<InboundResponse> {
    // TODO: Update in DB, regenerate sing-box config
    panic!("Not implemented")
}

async fn delete_inbound(
    State(_state): State<AppState>,
    Path(_id): Path<i64>,
) -> Json<serde_json::Value> {
    // TODO: Delete from DB, regenerate sing-box config
    Json(serde_json::json!({"success": false, "message": "Not implemented"}))
}

pub fn router() -> Router<crate::web::AppState> {
    Router::new()
        .route("/", get(list_inbounds))
        .route("/:id", get(get_inbound).put(update_inbound).delete(delete_inbound))
        .route("/create", post(create_inbound))
}
