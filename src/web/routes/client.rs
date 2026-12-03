//! Client management routes — CRUD, bulk operations, traffic reset.

use axum::{Json, Router, routing::{get, post, delete}};
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize)]
pub struct ClientResponse {
    pub id: i64,
    pub inbound_id: i64,
    pub email: String,
    pub uuid: String,
    pub enable: bool,
    pub up: i64,
    pub down: i64,
    pub total: i64,
    pub expiry_time: i64,
}

async fn list_clients() -> Json<Vec<ClientResponse>> {
    Json(Vec::new())
}

#[derive(Debug, Deserialize)]
pub struct CreateClientRequest {
    pub inbound_id: i64,
    pub email: String,
    pub uuid: Option<String>,
    pub flow: Option<String>,
    pub settings: Option<serde_json::Value>,
    pub total: Option<i64>,
    pub expiry_time: Option<i64>,
}

async fn create_client() -> Json<ClientResponse> {
    panic!("Not implemented")
}

async fn delete_client() -> Json<serde_json::Value> {
    Json(serde_json::json!({"success": false, "message": "Not implemented"}))
}

pub fn router() -> Router<crate::web::AppState> {
    Router::new()
        .route("/", get(list_clients))
        .route("/create", post(create_client))
        .route("/:id", delete(delete_client))
}
