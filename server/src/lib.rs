#![forbid(unsafe_code)]

mod apostle;
pub mod auth;
mod board;
pub mod code;
pub mod config;
pub mod db;
#[cfg(any(test, feature = "dev-deal"))]
mod dev_deal;
pub mod download;
pub mod economy;
pub mod match_stats;
pub mod matchmaking;
mod play;
pub mod profile;
pub mod progression;
mod room;
pub mod rooms;
pub mod secrets;
mod timer;
mod view_delta;

use axum::{
    extract::{
        Query, State,
        ws::{Message, WebSocket, WebSocketUpgrade},
    },
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    routing::get,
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
    /// None when the database could not be opened: guest play only.
    pub auth: Option<auth::Auth>,
    pub economy: Arc<economy::Economy>,
    pub matchmaking: matchmaking::Matchmaking,
    pub(crate) download_semaphore: Arc<tokio::sync::Semaphore>,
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
            economy: Arc::new(economy::shared().clone()),
            matchmaking: matchmaking::Matchmaking::default(),
            download_semaphore: Arc::new(tokio::sync::Semaphore::new(
                download::MAX_CONCURRENT_DOWNLOADS,
            )),
            connections: Arc::default(),
            started: Instant::now(),
        }
    }
}

impl AppState {
    /// Enables accounts: login routes, and recording finished games.
    pub fn with_auth(mut self, auth: auth::Auth) -> Self {
        self.rooms = self.rooms.with_db(Some(auth.db().clone()));
        self.auth = Some(auth);
        self
    }
}

pub fn app(state: AppState) -> axum::Router {
    axum::Router::new()
        .route("/health", get(|| async { "ok" }))
        .route("/ws", get(upgrade))
        .route("/admin/stats", get(stats))
        .route("/admin/high-han-wins", get(high_han_wins))
        .merge(auth::routes())
        .merge(progression::routes())
        .merge(profile::routes())
        .merge(matchmaking::routes())
        .merge(download::routes())
        .with_state(state)
}

/// Live numbers for the admin daemon. The server binds to 127.0.0.1 and the Vite
/// tunnel proxy never forwards `/admin/*`, so this is not reachable from outside.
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

/// Latest 13+ han wins without yakuman, for balance review. Same localhost-only exposure as `/admin/stats`.
async fn high_han_wins(State(state): State<AppState>) -> Response {
    let Some(auth) = &state.auth else {
        return StatusCode::SERVICE_UNAVAILABLE.into_response();
    };
    let rows = auth
        .db()
        .lock()
        .ok()
        .and_then(|db| db.recent_high_han_wins(50).ok());
    match rows {
        Some(rows) => axum::Json(rows).into_response(),
        None => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    }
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
    Query(options): Query<SocketOptions>,
    headers: HeaderMap,
    ws: WebSocketUpgrade,
) -> Response {
    let count = state.connections.fetch_add(1, Ordering::Relaxed) + 1;
    let slot = Slot(state.connections.clone());
    if state.config.max_connections.is_some_and(|max| count > max) {
        return (StatusCode::SERVICE_UNAVAILABLE, "server full").into_response();
    }
    let user = state
        .auth
        .as_ref()
        .and_then(|auth| auth::session_user(auth, &headers))
        .map(|(_, user)| rooms::AuthUser {
            id: user.id,
            nickname: user.nickname,
        });
    ws.max_message_size(16 * 1024)
        .max_frame_size(16 * 1024)
        .on_upgrade(move |ws| async move {
            let _slot = slot;
            socket(ws, state.rooms, user, options.view_delta == Some(1)).await
        })
}

#[derive(serde::Deserialize)]
struct SocketOptions {
    view_delta: Option<u8>,
}

async fn socket(
    mut ws: WebSocket,
    rooms: rooms::Rooms,
    user: Option<rooms::AuthUser>,
    view_delta: bool,
) {
    let (mut session, mut outgoing) = rooms::Session::with_user(rooms, user);
    let mut updates = view_delta.then(view_delta::UpdateStream::default);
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
                let text = match &mut updates {
                    Some(stream) => stream.encode(msg),
                    None => serde_json::to_string(&msg),
                }.expect("serializable server message");
                if ws.send(Message::Text(text.into())).await.is_err() { break; }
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
    async fn admin_high_han_wins_lists_latest() {
        use engine::{hand::Meld, tile::TileId};
        let db = db::Db::open_in_memory([1; 32]).unwrap();
        let uid = db.find_or_create_user("google", "s", "닉네임", 0).unwrap();
        let win = |han| match_stats::HighHanWin {
            seat: 0,
            han,
            fu: 30,
            points: 1000,
            yaku: vec![("x".into(), han)],
            hand: vec![TileId(0)],
            melds: Vec::<Meld>::new(),
        };
        db.insert_high_han_win(uid, 10, Some("클로에"), &win(13)).unwrap();
        db.insert_high_han_win(uid, 20, None, &win(14)).unwrap();
        let auth = auth::Auth::new(
            db,
            secrets::Secrets::default(),
            auth::ProviderUrls::default(),
        );
        let state = AppState::new(config::Config::default()).with_auth(auth);
        let res = app(state)
            .oneshot(
                axum::http::Request::get("/admin/high-han-wins")
                    .body(axum::body::Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        let body = res.into_body().collect().await.unwrap().to_bytes();
        let json: serde_json::Value = serde_json::from_slice(&body).unwrap();
        let rows = json.as_array().unwrap();
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0]["won_at"], 20);
        assert_eq!(rows[1]["won_at"], 10);
        assert_eq!(rows[0]["user_id"], uid);
        assert!(rows[0].get("nickname").is_none());
    }

    #[tokio::test]
    async fn admin_high_han_wins_needs_db() {
        let res = app(AppState::new(config::Config::default()))
            .oneshot(
                axum::http::Request::get("/admin/high-han-wins")
                    .body(axum::body::Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::SERVICE_UNAVAILABLE);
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
