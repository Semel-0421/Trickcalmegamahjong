#![forbid(unsafe_code)]

mod apostle;
pub mod auth;
mod board;
pub mod code;
pub mod config;
pub mod db;
mod play;
mod room;
pub mod rooms;
pub mod secrets;
mod timer;

use axum::{
    extract::{
        State,
        ws::{Message, WebSocket, WebSocketUpgrade},
    },
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    routing::{get, post},
};
use protocol::ClientMsg;
use std::{
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    },
    time::Instant,
};

#[derive(Clone)]
pub struct AppState {
    pub config: config::Config,
    pub rooms: rooms::Rooms,
    pub auth: Option<Arc<auth::Auth>>,
    connections: Arc<AtomicUsize>,
    started: Instant,
}

impl Default for AppState {
    fn default() -> Self {
        Self::new(config::Config::default())
    }
}
impl AppState {
    pub fn new(config: config::Config) -> Self {
        Self {
            rooms: rooms::Rooms::new(config.timer).with_max_rooms(config.max_rooms),
            config,
            auth: None,
            connections: Arc::default(),
            started: Instant::now(),
        }
    }

    /// Enable social login and the `/me` routes.
    pub fn with_auth(mut self, auth: auth::Auth) -> Self {
        self.rooms = self.rooms.with_stats(auth.db.clone());
        self.auth = Some(Arc::new(auth));
        self
    }
}

pub fn app(state: AppState) -> axum::Router {
    axum::Router::new()
        .route("/health", get(|| async { "ok" }))
        .route("/ws", get(upgrade))
        .route("/admin/stats", get(stats))
        .route("/auth/providers", get(auth::providers))
        .route("/auth/{provider}/start", get(auth::start))
        .route("/auth/{provider}/callback", get(auth::callback))
        .route("/auth/logout", post(auth::logout))
        .route("/me", get(auth::me).delete(auth::delete_me))
        .route("/me/nickname", post(auth::set_nickname))
        .with_state(state)
}

/// Live numbers for the admin daemon. The server binds to 127.0.0.1 and the Vite
/// tunnel proxy forwards only `/ws`, so this is not reachable from outside.
async fn stats(State(state): State<AppState>) -> Response {
    axum::Json(serde_json::json!({
        "connections": state.connections.load(Ordering::Relaxed),
        "rooms": state.rooms.open_rooms(),
        "max_connections": state.config.max_connections,
        "max_rooms": state.config.max_rooms,
        "uptime_s": state.started.elapsed().as_secs(),
        "version": env!("CARGO_PKG_VERSION"),
    }))
    .into_response()
}

/// Counts one open WebSocket; dropping it releases the slot.
struct Slot(Arc<AtomicUsize>);
impl Drop for Slot {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::Relaxed);
    }
}

async fn upgrade(
    State(state): State<AppState>,
    headers: HeaderMap,
    ws: WebSocketUpgrade,
) -> Response {
    let count = state.connections.fetch_add(1, Ordering::Relaxed) + 1;
    let slot = Slot(state.connections.clone());
    if state.config.max_connections.is_some_and(|max| count > max) {
        return (StatusCode::SERVICE_UNAVAILABLE, "server full").into_response();
    }
    let user = match state.auth.clone() {
        Some(auth) => auth::identify(auth, headers).await,
        None => None,
    };
    ws.max_message_size(16 * 1024)
        .max_frame_size(16 * 1024)
        .on_upgrade(move |ws| async move {
            let _slot = slot;
            socket(ws, state.rooms, user).await
        })
}

async fn socket(mut ws: WebSocket, rooms: rooms::Rooms, user: Option<rooms::User>) {
    let (session, mut outgoing) = rooms::Session::new(rooms);
    let mut session = session.with_user(user);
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

#[cfg(test)]
mod admin_tests {
    use super::*;
    use http_body_util::BodyExt;
    use tower::ServiceExt;

    #[tokio::test]
    async fn stats_reports_caps_and_zero_load() {
        let config = config::Config {
            max_connections: Some(32),
            max_rooms: Some(8),
            ..Default::default()
        };
        let res = app(AppState::new(config))
            .oneshot(
                axum::http::Request::get("/admin/stats")
                    .body(axum::body::Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        let body = res.into_body().collect().await.unwrap().to_bytes();
        let json: serde_json::Value = serde_json::from_slice(&body).unwrap();
        assert_eq!(json["connections"], 0);
        assert_eq!(json["rooms"], 0);
        assert_eq!(json["max_connections"], 32);
        assert_eq!(json["max_rooms"], 8);
    }

    #[tokio::test]
    async fn connection_cap_refuses_extra_sockets() {
        let config = config::Config {
            max_connections: Some(0),
            ..Default::default()
        };
        let state = AppState::new(config);
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        tokio::spawn(axum::serve(listener, app(state.clone())).into_future());
        let refused = tokio_tungstenite::connect_async(format!("ws://{addr}/ws")).await;
        assert!(refused.is_err());
        assert_eq!(state.connections.load(Ordering::Relaxed), 0);
    }
}
