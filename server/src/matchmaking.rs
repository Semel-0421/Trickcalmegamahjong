//! Automatic 4-player matchmaking queues (Hanchan and Tonpuu) and HTTP API.

use crate::{
    AppState,
    room::{hex, random_bytes},
    rooms::nickname_checked,
};
use axum::{
    Json, Router,
    extract::{Query, State},
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::{get, post},
};
use engine::rules::GameLength;
use serde::{Deserialize, Serialize};
use std::{
    collections::{HashMap, VecDeque},
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};

const NEEDED_PLAYERS: usize = 4;
const STALE_TIMEOUT: Duration = Duration::from_secs(15);
const MATCHED_TTL: Duration = Duration::from_secs(5 * 60);

#[derive(Clone)]
struct WaitingTicket {
    ticket_id: String,
    nickname: String,
    joined_at: Instant,
    last_seen: Instant,
}

#[derive(Clone)]
struct MatchedTicket {
    code: String,
    queued: usize,
    joined_at: Instant,
    matched_at: Instant,
    last_seen: Instant,
}

#[derive(Default)]
struct MatchmakingInner {
    hanchan: VecDeque<WaitingTicket>,
    tonpuu: VecDeque<WaitingTicket>,
    matched: HashMap<String, MatchedTicket>,
}

impl MatchmakingInner {
    fn queue_mut(&mut self, length: GameLength) -> &mut VecDeque<WaitingTicket> {
        match length {
            GameLength::Hanchan => &mut self.hanchan,
            GameLength::Tonpuu => &mut self.tonpuu,
        }
    }

    fn queue(&self, length: GameLength) -> &VecDeque<WaitingTicket> {
        match length {
            GameLength::Hanchan => &self.hanchan,
            GameLength::Tonpuu => &self.tonpuu,
        }
    }

    fn purge_stale(&mut self, now: Instant) {
        self.hanchan
            .retain(|t| now.duration_since(t.last_seen) < STALE_TIMEOUT);
        self.tonpuu
            .retain(|t| now.duration_since(t.last_seen) < STALE_TIMEOUT);
        self.matched
            .retain(|_, m| now.duration_since(m.last_seen) < MATCHED_TTL);
    }

    fn remove_waiting(&mut self, ticket_id: &str) -> Option<WaitingTicket> {
        for q in [&mut self.hanchan, &mut self.tonpuu] {
            if let Some(pos) = q.iter().position(|t| t.ticket_id == ticket_id) {
                return q.remove(pos);
            }
        }
        None
    }

    fn find_waiting_mut(&mut self, ticket_id: &str) -> Option<(GameLength, usize)> {
        if let Some(pos) = self.hanchan.iter().position(|t| t.ticket_id == ticket_id) {
            return Some((GameLength::Hanchan, pos));
        }
        if let Some(pos) = self.tonpuu.iter().position(|t| t.ticket_id == ticket_id) {
            return Some((GameLength::Tonpuu, pos));
        }
        None
    }
}

#[derive(Clone, Default)]
pub struct Matchmaking {
    inner: Arc<Mutex<MatchmakingInner>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MatchmakingStatus {
    pub ticket_id: String,
    pub status: &'static str,
    pub queued: usize,
    pub needed: usize,
    pub wait_secs: u64,
    pub code: Option<String>,
}

#[derive(Deserialize)]
struct JoinBody {
    length: String,
    nickname: String,
    #[serde(default)]
    ticket_id: Option<String>,
}

#[derive(Deserialize)]
struct TicketBody {
    ticket_id: String,
}

#[derive(Deserialize)]
struct StatusQuery {
    ticket_id: String,
}

fn parse_length(raw: &str) -> Option<GameLength> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "hanchan" => Some(GameLength::Hanchan),
        "tonpuu" => Some(GameLength::Tonpuu),
        _ => None,
    }
}

fn waiting_status(ticket: &WaitingTicket, queued: usize, now: Instant) -> MatchmakingStatus {
    MatchmakingStatus {
        ticket_id: ticket.ticket_id.clone(),
        status: "waiting",
        queued,
        needed: NEEDED_PLAYERS,
        wait_secs: now.duration_since(ticket.joined_at).as_secs(),
        code: None,
    }
}

fn matched_status(ticket_id: String, matched: &MatchedTicket) -> MatchmakingStatus {
    MatchmakingStatus {
        ticket_id,
        status: "matched",
        queued: matched.queued,
        needed: NEEDED_PLAYERS,
        wait_secs: matched
            .matched_at
            .duration_since(matched.joined_at)
            .as_secs(),
        code: Some(matched.code.clone()),
    }
}

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/matchmaking/join", post(join))
        .route("/matchmaking/status", get(status))
        .route("/matchmaking/cancel", post(cancel))
        .route("/matchmaking/start-now", post(start_now))
}

async fn join(State(state): State<AppState>, Json(body): Json<JoinBody>) -> Response {
    let Some(length) = parse_length(&body.length) else {
        return (StatusCode::BAD_REQUEST, "invalid length").into_response();
    };
    let Ok(nickname) = nickname_checked(body.nickname) else {
        return (StatusCode::BAD_REQUEST, "invalid nickname").into_response();
    };
    let ticket_id = match body.ticket_id.filter(|id| !id.trim().is_empty()) {
        Some(id) => id,
        None => match random_bytes::<16>() {
            Ok(bytes) => hex(&bytes),
            Err(_) => return StatusCode::INTERNAL_SERVER_ERROR.into_response(),
        },
    };

    let now = Instant::now();
    let mut inner = state.matchmaking.inner.lock().expect("matchmaking lock");
    inner.purge_stale(now);

    if let Some(m) = inner.matched.get_mut(&ticket_id) {
        m.last_seen = now;
        return Json(matched_status(ticket_id, m)).into_response();
    }

    if let Some((existing_len, pos)) = inner.find_waiting_mut(&ticket_id) {
        if existing_len == length {
            let q = inner.queue_mut(length);
            q[pos].last_seen = now;
            q[pos].nickname = nickname;
            let ticket = q[pos].clone();
            let queued = q.len();
            return Json(waiting_status(&ticket, queued, now)).into_response();
        }
        inner.remove_waiting(&ticket_id);
    }

    let ticket = WaitingTicket {
        ticket_id: ticket_id.clone(),
        nickname,
        joined_at: now,
        last_seen: now,
    };
    inner.queue_mut(length).push_back(ticket.clone());

    if inner.queue(length).len() >= NEEDED_PLAYERS {
        let Ok(code) = state.rooms.create_matchmade_room(length) else {
            inner.remove_waiting(&ticket_id);
            return StatusCode::SERVICE_UNAVAILABLE.into_response();
        };
        let batch: Vec<WaitingTicket> = inner.queue_mut(length).drain(..NEEDED_PLAYERS).collect();
        let count = batch.len();
        for t in batch {
            inner.matched.insert(
                t.ticket_id,
                MatchedTicket {
                    code: code.clone(),
                    queued: count,
                    joined_at: t.joined_at,
                    matched_at: now,
                    last_seen: now,
                },
            );
        }
        let m = &inner.matched[&ticket_id];
        return Json(matched_status(ticket_id, m)).into_response();
    }

    let queued = inner.queue(length).len();
    Json(waiting_status(&ticket, queued, now)).into_response()
}

async fn status(State(state): State<AppState>, Query(query): Query<StatusQuery>) -> Response {
    let now = Instant::now();
    let mut inner = state.matchmaking.inner.lock().expect("matchmaking lock");
    inner.purge_stale(now);

    if let Some(m) = inner.matched.get_mut(&query.ticket_id) {
        m.last_seen = now;
        return Json(matched_status(query.ticket_id, m)).into_response();
    }

    if let Some((length, pos)) = inner.find_waiting_mut(&query.ticket_id) {
        let q = inner.queue_mut(length);
        q[pos].last_seen = now;
        let ticket = q[pos].clone();
        let queued = q.len();
        return Json(waiting_status(&ticket, queued, now)).into_response();
    }

    StatusCode::NOT_FOUND.into_response()
}

async fn cancel(State(state): State<AppState>, Json(body): Json<TicketBody>) -> Response {
    let now = Instant::now();
    let mut inner = state.matchmaking.inner.lock().expect("matchmaking lock");
    inner.purge_stale(now);
    inner.remove_waiting(&body.ticket_id);
    inner.matched.remove(&body.ticket_id);
    StatusCode::NO_CONTENT.into_response()
}

async fn start_now(State(state): State<AppState>, Json(body): Json<TicketBody>) -> Response {
    let now = Instant::now();
    let mut inner = state.matchmaking.inner.lock().expect("matchmaking lock");
    inner.purge_stale(now);

    if let Some(m) = inner.matched.get_mut(&body.ticket_id) {
        m.last_seen = now;
        return Json(matched_status(body.ticket_id, m)).into_response();
    }

    let Some((length, _)) = inner.find_waiting_mut(&body.ticket_id) else {
        return StatusCode::NOT_FOUND.into_response();
    };

    let Ok(code) = state.rooms.create_matchmade_room(length) else {
        return StatusCode::SERVICE_UNAVAILABLE.into_response();
    };

    let take_n = inner.queue(length).len().min(NEEDED_PLAYERS);
    let batch: Vec<WaitingTicket> = inner.queue_mut(length).drain(..take_n).collect();
    let count = batch.len();
    for t in batch {
        inner.matched.insert(
            t.ticket_id,
            MatchedTicket {
                code: code.clone(),
                queued: count,
                joined_at: t.joined_at,
                matched_at: now,
                last_seen: now,
            },
        );
    }

    let m = &inner.matched[&body.ticket_id];
    Json(matched_status(body.ticket_id, m)).into_response()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stale_waiting_tickets_expire_after_15_seconds() {
        let mm = Matchmaking::default();
        let t0 = Instant::now();
        {
            let mut inner = mm.inner.lock().unwrap();
            inner.hanchan.push_back(WaitingTicket {
                ticket_id: "stale".into(),
                nickname: "A".into(),
                joined_at: t0,
                last_seen: t0,
            });
            inner.hanchan.push_back(WaitingTicket {
                ticket_id: "fresh".into(),
                nickname: "B".into(),
                joined_at: t0,
                last_seen: t0 + Duration::from_secs(5),
            });
            inner.purge_stale(t0 + Duration::from_secs(15));
            assert_eq!(inner.hanchan.len(), 1);
            assert_eq!(inner.hanchan[0].ticket_id, "fresh");
        }
    }
}
