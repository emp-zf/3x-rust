//! WebSocket handler for real-time traffic and status push.

use axum::{
    extract::ws::{Message, WebSocket, WebSocketUpgrade},
    response::IntoResponse,
    routing::get,
    Router,
};
use futures::{SinkExt, StreamExt};
use tokio::sync::broadcast;
use tracing::warn;

/// Broadcast channel for real-time updates.
pub fn broadcast_channel() -> (broadcast::Sender<String>, broadcast::Receiver<String>) {
    broadcast::channel(256)
}

async fn ws_handler(
    ws: WebSocketUpgrade,
) -> impl IntoResponse {
    ws.on_upgrade(handle_socket)
}

async fn handle_socket(mut socket: WebSocket) {
    let (mut sender, mut receiver) = socket.split();

    // Send a welcome message
    if let Err(e) = sender
        .send(Message::Text(r#"{"type":"connected","version":"0.1.0"}"#.into()))
        .await
    {
        warn!("WebSocket send error: {e}");
        return;
    }

    // Echo loop — placeholder for real traffic broadcast
    while let Some(msg) = receiver.next().await {
        match msg {
            Ok(Message::Text(text)) => {
                if let Err(e) = sender.send(Message::Text(text)).await {
                    warn!("WebSocket send error: {e}");
                    break;
                }
            }
            Ok(Message::Close(_)) => break,
            Err(e) => {
                warn!("WebSocket error: {e}");
                break;
            }
            _ => {}
        }
    }
}

pub fn router() -> Router<crate::web::AppState> {
    Router::new().route("/ws", get(ws_handler))
}
