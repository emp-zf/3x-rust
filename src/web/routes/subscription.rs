//! Subscription link generation routes.

use axum::{Router, routing::get};

pub fn router() -> Router {
    Router::new()
        .route("/", get(|| async { "Subscription routes - not implemented" }))
}
