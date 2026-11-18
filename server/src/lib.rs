#![forbid(unsafe_code)]

mod apostle;
mod board;
pub mod code;
pub mod config;
mod play;
mod room;
pub mod rooms;
mod timer;

use axum::{
    extract::{
        State,
        ws::{Message, WebSocket, WebSocketUpgrade},
    },
    response::Response,
    routing::get,
};
use protocol::ClientMsg;

#[derive(Clone)]
pub struct AppState {
    pub config: config::Config,
    pub rooms: rooms::Rooms,
}

impl Default for AppState {
    fn default() -> Self {
        Self::new(config::Config::default())
    }
}
impl AppState {
    pub fn new(config: config::Config) -> Self {
        Self {
            rooms: rooms::Rooms::new(config.timer),
            config,
        }
    }
}

pub fn app(state: AppState) -> axum::Router {
    axum::Router::new()
        .route("/health", get(|| async { "ok" }))
        .route("/ws", get(upgrade))
        .with_state(state)
}

async fn upgrade(State(state): State<AppState>, ws: WebSocketUpgrade) -> Response {
    ws.max_message_size(16 * 1024)
        .max_frame_size(16 * 1024)
        .on_upgrade(move |ws| socket(ws, state.rooms))
}

async fn socket(mut ws: WebSocket, rooms: rooms::Rooms) {
    let (mut session, mut outgoing) = rooms::Session::new(rooms);
    let _ = rooms::run_until_closed(session.shutdown.clone(), async {
    loop {
        tokio::select! {
            frame = ws.recv() => match frame {
                Some(Ok(Message::Text(text))) => match serde_json::from_str::<ClientMsg>(&text) {
                    Ok(msg) => session.send(msg).await,
                    Err(_) => session.bad_message(),
                },
                Some(Ok(Message::Binary(_))) => session.bad_message(),
                Some(Ok(Message::Ping(_) | Message::Pong(_))) => {},
                _ => break,
            },
            msg = outgoing.recv() => {
                let Some(msg) = msg else { break };
                if ws.send(Message::Text(serde_json::to_string(&msg).expect("serializable server message").into())).await.is_err() { break; }
            },
        }
    }
    }).await;
}

#[cfg(test)]
mod testkit;
