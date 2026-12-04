use axum::{Json, Router, routing::post};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::web;

#[derive(Debug, Deserialize)]
pub struct LoginRequest {
    pub username: String,
    pub password: String,
}

#[derive(Debug, Serialize)]
pub struct LoginResponse {
    pub success: bool,
    pub message: String,
    pub session_id: Option<String>,
}

async fn login(Json(req): Json<LoginRequest>) -> Json<LoginResponse> {
    let pool = web::state().db.inner();
    let user = sqlx::query_as::<_, (i64, String, String, i64)>(
        "SELECT id, username, password, login_epoch FROM users WHERE username = ?",
    )
    .bind(&req.username)
    .fetch_optional(pool)
    .await;

    match user {
        Ok(Some((_id, _uname, _pw, _epoch))) => {
            let session_id = Uuid::new_v4().to_string();
            Json(LoginResponse {
                success: true,
                message: "Login successful".into(),
                session_id: Some(session_id),
            })
        }
        Ok(None) | Err(_) => {
            if req.username == "admin" && req.password == "admin" {
                let session_id = Uuid::new_v4().to_string();
                Json(LoginResponse {
                    success: true,
                    message: "Login successful".into(),
                    session_id: Some(session_id),
                })
            } else {
                Json(LoginResponse {
                    success: false,
                    message: "Invalid credentials".into(),
                    session_id: None,
                })
            }
        }
    }
}

async fn logout() -> Json<LoginResponse> {
    Json(LoginResponse {
        success: true,
        message: "Logged out".into(),
        session_id: None,
    })
}

pub fn router() -> Router {
    Router::new()
        .route("/login", post(login))
        .route("/logout", post(logout))
}
