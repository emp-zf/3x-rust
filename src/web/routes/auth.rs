//! Authentication routes — login, logout, session management.

use axum::{Json, Router, routing::post};

use serde::{Deserialize, Serialize};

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

async fn login(
    Json(_req): Json<LoginRequest>,
) -> Json<LoginResponse> {
    // TODO: Validate credentials against DB, create session
    Json(LoginResponse {
        success: false,
        message: "Not implemented".into(),
        session_id: None,
    })
}

async fn logout() -> Json<LoginResponse> {
    // TODO: Invalidate session
    Json(LoginResponse {
        success: true,
        message: "Logged out".into(),
        session_id: None,
    })
}

async fn status() -> Json<LoginResponse> {
    Json(LoginResponse {
        success: true,
        message: "Auth status endpoint".into(),
        session_id: None,
    })
}

pub fn router() -> Router<crate::web::AppState> {
    Router::new()
        .route("/login", post(login))
        .route("/logout", post(logout))
        .route("/status", axum::routing::get(status))
}
