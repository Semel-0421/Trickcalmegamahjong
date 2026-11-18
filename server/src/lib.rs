#![forbid(unsafe_code)]

pub mod config;

use axum::{
    extract::ws::{Message, WebSocket, WebSocketUpgrade},
    response::Response,
    routing::get,
};
use protocol::{ClientMsg, ErrorCode, ServerMsg};

#[derive(Clone, Default)]
pub struct AppState {
    pub config: config::Config,
}

pub fn app(state: AppState) -> axum::Router {
    axum::Router::new()
        .route("/health", get(|| async { "ok" }))
        .route("/ws", get(upgrade))
        .with_state(state)
}

async fn upgrade(ws: WebSocketUpgrade) -> Response {
    ws.max_message_size(16 * 1024)
        .max_frame_size(16 * 1024)
        .on_upgrade(socket)
}

async fn socket(mut ws: WebSocket) {
    while let Some(Ok(frame)) = ws.recv().await {
        let reply = match frame {
            Message::Text(text) => match serde_json::from_str::<ClientMsg>(&text) {
                Ok(ClientMsg::Ping) => ServerMsg::Pong,
                _ => ServerMsg::Error {
                    code: ErrorCode::BadMessage,
                    message: "Unsupported message".into(),
                },
            },
            Message::Binary(_) => ServerMsg::Error {
                code: ErrorCode::BadMessage,
                message: "Expected JSON text".into(),
            },
            Message::Close(_) => break,
            Message::Ping(_) | Message::Pong(_) => continue,
        };
        if ws
            .send(Message::Text(
                serde_json::to_string(&reply)
                    .expect("serializable server message")
                    .into(),
            ))
            .await
            .is_err()
        {
            break;
        }
    }
}
