use axum::{
    extract::Path,
    Json, Router,
    routing::{delete, get, post},
};
use serde::{Deserialize, Serialize};
use sqlx::Row;

use crate::web;

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow)]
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
    pub settings: String,
    pub stream_settings: Option<String>,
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

async fn list_inbounds() -> Json<serde_json::Value> {
    let pool = web::state().db.inner();
    match sqlx::query_as::<_, InboundResponse>(
        "SELECT id, protocol, tag, port, remark, enable, up, down, total, settings, stream_settings FROM inbounds ORDER BY id"
    )
    .fetch_all(pool)
    .await
    {
        Ok(rows) => Json(serde_json::json!(rows)),
        Err(e) => Json(serde_json::json!({"error": e.to_string()})),
    }
}

async fn get_inbound(Path(id): Path<i64>) -> Json<Option<InboundResponse>> {
    let pool = web::state().db.inner();
    let row = sqlx::query_as::<_, InboundResponse>(
        "SELECT id, protocol, tag, port, remark, enable, up, down, total, settings, stream_settings FROM inbounds WHERE id = ?"
    )
    .bind(id)
    .fetch_optional(pool)
    .await
    .unwrap_or(None);
    Json(row)
}

async fn create_inbound(Json(req): Json<CreateInboundRequest>) -> Json<serde_json::Value> {
    let pool = web::state().db.inner();
    let tag = req.tag.unwrap_or_else(|| format!("inbound-{}", req.port));
    let remark = req.remark.unwrap_or_default();
    let settings = req.settings.map(|s| s.to_string()).unwrap_or_else(|| r#"{"clients":[]}"#.into());
    let stream_settings = req.stream_settings.map(|s| s.to_string());

    let result = sqlx::query(
        "INSERT INTO inbounds (user_id, protocol, tag, port, listen, settings, stream_settings, remark, enable, up, down, total, expiry_time) VALUES (1, ?, ?, ?, ?, ?, ?, ?, 1, 0, 0, 0, 0)"
    )
    .bind(&req.protocol)
    .bind(&tag)
    .bind(req.port)
    .bind(&req.listen)
    .bind(&settings)
    .bind(&stream_settings)
    .bind(&remark)
    .execute(pool)
    .await;

    match result {
        Ok(r) => Json(serde_json::json!({"success": true, "id": r.last_insert_rowid()})),
        Err(e) => Json(serde_json::json!({"success": false, "error": e.to_string()})),
    }
}

async fn delete_inbound(Path(id): Path<i64>) -> Json<serde_json::Value> {
    let pool = web::state().db.inner();
    let result = sqlx::query("DELETE FROM inbounds WHERE id = ?")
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
        .route("/", get(list_inbounds))
        .route("/create", post(create_inbound))
        .route("/:id", get(get_inbound).delete(delete_inbound))
}
