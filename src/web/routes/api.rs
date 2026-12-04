use axum::Router;

use super::*;

pub fn router() -> Router {
    Router::new()
        .nest("/inbound", inbound::router())
        .nest("/client", client::router())
        .nest("/server", server::router())
        .nest("/xray", xray_setting::router())
        .nest("/auth", auth::router())
}
