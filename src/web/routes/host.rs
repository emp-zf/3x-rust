//! SNI/fallback host management routes.

use axum::{Router, routing::get};

pub fn router() -> Router<crate::web::AppState> {
    Router::new()
        .route("/", get(|| async { "Host routes - not implemented" }))
}
