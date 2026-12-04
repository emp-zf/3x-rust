use axum::{
    extract::{Path, Query},
    Json, Router,
    routing::{delete, get, post},
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::web;

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow)]
pub struct ClientResponse {
    pub id: i64,
    pub inbound_id: i64,
    pub email: String,
    pub uuid: String,
    pub flow: Option<String>,
    pub enable: bool,
    pub up: i64,
    pub down: i64,
    pub total: i64,
    pub expiry_time: i64,
}

#[derive(Debug, Deserialize)]
pub struct ListClientsQuery {
    pub inbound_id: i64,
}

#[derive(Debug, Deserialize)]
pub struct CreateClientRequest {
    pub inbound_id: i64,
    pub email: String,
    pub uuid: Option<String>,
    pub flow: Option<String>,
    pub total: Option<i64>,
    pub expiry_time: Option<i64>,
}

async fn list_clients(Query(q): Query<ListClientsQuery>) -> Json<Vec<ClientResponse>> {
    let pool = web::state().db.inner();
    let rows = sqlx::query_as::<_, ClientResponse>(
        "SELECT id, inbound_id, email, uuid, flow, enable, up, down, total, expiry_time FROM clients WHERE inbound_id = ? ORDER BY id"
    )
    .bind(q.inbound_id)
    .fetch_all(pool)
    .await
    .unwrap_or_default();
    Json(rows)
}

async fn create_client(Json(req): Json<CreateClientRequest>) -> Json<serde_json::Value> {
    let pool = web::state().db.inner();
    let uuid = req.uuid.unwrap_or_else(|| Uuid::new_v4().to_string());
    let total = req.total.unwrap_or(0);
    let expiry = req.expiry_time.unwrap_or(0);

    let result = sqlx::query(
        "INSERT INTO clients (inbound_id, email, uuid, flow, settings, up, down, total, enable, expiry_time) VALUES (?, ?, ?, ?, '{}', 0, 0, ?, 1, ?)"
    )
    .bind(req.inbound_id)
    .bind(&req.email)
    .bind(&uuid)
    .bind(&req.flow)
    .bind(total)
    .bind(expiry)
    .execute(pool)
    .await;

    match result {
        Ok(r) => Json(serde_json::json!({"success": true, "id": r.last_insert_rowid(), "uuid": uuid})),
        Err(e) => Json(serde_json::json!({"success": false, "error": e.to_string()})),
    }
}

async fn delete_client(Path(id): Path<i64>) -> Json<serde_json::Value> {
    let pool = web::state().db.inner();
    let result = sqlx::query("DELETE FROM clients WHERE id = ?")
        .bind(id)
        .execute(pool)
        .await;
    match result {
        Ok(_) => Json(serde_json::json!({"success": true})),
        Err(e) => Json(serde_json::json!({"success": false, "error": e.to_string()})),
    }
}

pub fn router() -> Router {
    Router::new()
        .route("/", get(list_clients))
        .route("/create", post(create_client))
        .route("/:id", delete(delete_client))
}
