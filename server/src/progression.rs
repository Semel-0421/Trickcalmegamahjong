//! Outside-match progression: match event tracking, quest evaluation, and HTTP API.

use crate::{
    AppState,
    auth::{guard, session_user},
    db::progress::{ActionError, kst_day_string},
    economy::{CosmeticSlot, Economy},
};
use axum::{
    Json, Router,
    body::Bytes,
    extract::State,
    http::{HeaderMap, Method, StatusCode},
    response::{IntoResponse, Response},
    routing::{get, post},
};
use engine::{event::Event, hand::Meld, yaku::Yaku};
use std::{
    collections::HashMap,
    time::{SystemTime, UNIX_EPOCH},
};

fn now_secs() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs() as i64)
}

/// Tracks per-seat match events for daily missions and apostle unlock quests.
#[derive(Debug, Default, Clone)]
pub struct MatchTracker {
    hands_won: [i64; 4],
    riichi_or_ability: [i64; 4],
    dealt_in: [bool; 4],
    conditions: [HashMap<&'static str, i64>; 4],
}

impl MatchTracker {
    pub fn reset(&mut self) {
        *self = Self::default();
    }

    pub fn observe_events(&mut self, events: &[Event]) {
        for ev in events {
            match ev {
                Event::RiichiAccepted { seat, .. } => {
                    let s = usize::from(seat.0);
                    if s < 4 {
                        self.riichi_or_ability[s] += 1;
                    }
                }
                Event::AbilityUsed { seat, .. } => {
                    let s = usize::from(seat.0);
                    if s < 4 {
                        self.riichi_or_ability[s] += 1;
                        *self.conditions[s].entry("ability_used").or_insert(0) += 1;
                    }
                }
                Event::Win {
                    winner,
                    from,
                    melds,
                    result,
                    deltas,
                    scores_after,
                    ..
                } => {
                    let w = usize::from(winner.0);
                    if w >= 4 {
                        continue;
                    }
                    self.hands_won[w] += 1;
                    let c = &mut self.conditions[w];
                    *c.entry("win").or_insert(0) += 1;

                    let scores_before: [i64; 4] =
                        std::array::from_fn(|i| scores_after[i] - deltas[i]);
                    let max_score = *scores_before.iter().max().unwrap_or(&0);
                    let min_score = *scores_before.iter().min().unwrap_or(&0);

                    if let Some(loser) = from {
                        let l = usize::from(loser.0);
                        if l < 4 && l != w {
                            self.dealt_in[l] = true;
                            *c.entry("win_ron").or_insert(0) += 1;
                            if scores_before[l] == max_score && scores_before[w] < max_score {
                                *c.entry("ron_off_leader").or_insert(0) += 1;
                            }
                        }
                    } else {
                        *c.entry("win_tsumo").or_insert(0) += 1;
                    }

                    let is_open = melds.iter().any(|m| !matches!(m, Meld::Ankan { .. }));
                    if is_open {
                        *c.entry("win_open").or_insert(0) += 1;
                    } else {
                        *c.entry("win_menzen").or_insert(0) += 1;
                    }

                    let has_riichi = result
                        .yaku
                        .iter()
                        .any(|(y, _)| matches!(y, Yaku::Riichi | Yaku::DoubleRiichi));
                    if has_riichi {
                        *c.entry("win_riichi").or_insert(0) += 1;
                    }

                    if result.han >= 5 {
                        *c.entry("win_han_ge_5").or_insert(0) += 1;
                    }

                    if scores_before[w] == min_score {
                        *c.entry("win_while_last").or_insert(0) += 1;
                    }

                    let has_dragon = result
                        .yaku
                        .iter()
                        .any(|(y, _)| matches!(y, Yaku::Haku | Yaku::Hatsu | Yaku::Chun));
                    if has_dragon {
                        *c.entry("yaku:Haku|yaku:Hatsu|yaku:Chun").or_insert(0) += 1;
                    }
                }
                _ => {}
            }
        }
    }

    pub fn mission_deltas(&self, seat: usize) -> Vec<(&'static str, i64)> {
        let mut out = vec![("play_game", 1)];
        if seat < 4 {
            if self.hands_won[seat] > 0 {
                out.push(("win_hand", self.hands_won[seat]));
            }
            if self.riichi_or_ability[seat] > 0 {
                out.push(("ability_or_riichi", self.riichi_or_ability[seat]));
            }
        }
        out
    }

    pub fn quest_deltas<'a>(&self, seat: usize, economy: &'a Economy) -> Vec<(&'a str, i64)> {
        if seat >= 4 {
            return vec![];
        }
        let mut out = Vec::new();
        for (apostle, def) in &economy.quests {
            let delta = if def.condition == "no_dealin_game" {
                i64::from(!self.dealt_in[seat])
            } else {
                *self.conditions[seat]
                    .get(def.condition.as_str())
                    .unwrap_or(&0)
            };
            if delta > 0 {
                out.push((apostle.as_str(), delta));
            }
        }
        out
    }
}

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/me/progress", get(get_progress))
        .route("/me/missions/claim", post(claim_missions))
        .route("/me/apostles/unlock", post(unlock_apostle))
        .route("/shop", get(get_shop))
        .route("/shop/buy", post(buy_item))
        .route("/me/equip", post(equip_item))
}

fn action_status(err: ActionError) -> StatusCode {
    match err {
        ActionError::NotFound => StatusCode::NOT_FOUND,
        ActionError::AlreadyOwned => StatusCode::CONFLICT,
        ActionError::InsufficientFunds => StatusCode::PAYMENT_REQUIRED,
        ActionError::NotOwned => StatusCode::FORBIDDEN,
    }
}

async fn get_progress(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let Some(auth) = state.auth.clone() else {
        return StatusCode::SERVICE_UNAVAILABLE.into_response();
    };
    let Some((_, user)) = session_user(&auth, &headers) else {
        return StatusCode::UNAUTHORIZED.into_response();
    };
    let day = kst_day_string(now_secs());
    let res = auth.db().lock().ok().and_then(|db| {
        db.full_progress(user.id, &day, &state.economy)
            .ok()
            .flatten()
    });
    match res {
        Some(p) => Json(p).into_response(),
        None => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    }
}

async fn claim_missions(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let auth = match guard(&state, &headers, &Method::POST) {
        Ok(a) => a,
        Err(code) => return code.into_response(),
    };
    let Some((_, user)) = session_user(&auth, &headers) else {
        return StatusCode::UNAUTHORIZED.into_response();
    };
    let day = kst_day_string(now_secs());
    match auth
        .db()
        .lock()
        .map(|db| db.claim_daily_missions(user.id, &day, &state.economy))
    {
        Ok(Ok(result)) => Json(result).into_response(),
        _ => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    }
}

async fn unlock_apostle(
    State(state): State<AppState>,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    let auth = match guard(&state, &headers, &Method::POST) {
        Ok(a) => a,
        Err(code) => return code.into_response(),
    };
    let Some((_, user)) = session_user(&auth, &headers) else {
        return StatusCode::UNAUTHORIZED.into_response();
    };
    let Some(apostle) = serde_json::from_slice::<serde_json::Value>(&body)
        .ok()
        .and_then(|v| v["apostle"].as_str().map(String::from))
    else {
        return StatusCode::BAD_REQUEST.into_response();
    };
    let now = now_secs();
    match auth
        .db()
        .lock()
        .map(|db| db.unlock_apostle_with_stickers(user.id, &state.economy, &apostle, now))
    {
        Ok(Ok(())) => StatusCode::NO_CONTENT.into_response(),
        Ok(Err((ae, _))) => action_status(ae).into_response(),
        Err(_) => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    }
}

async fn get_shop(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let (owned, equipped) = if let Some(auth) = state.auth.clone() {
        if let Some((_, user)) = session_user(&auth, &headers) {
            auth.db()
                .lock()
                .ok()
                .map(|db| {
                    (
                        db.inventory(user.id).unwrap_or_default(),
                        db.equipped(user.id).ok(),
                    )
                })
                .unwrap_or_default()
        } else {
            Default::default()
        }
    } else {
        Default::default()
    };
    let items: Vec<serde_json::Value> = state
        .economy
        .config
        .shop
        .iter()
        .map(|item| {
            let is_equipped = equipped.as_ref().is_some_and(|e| match item.slot {
                CosmeticSlot::TileBack => e.tile_back.as_deref() == Some(item.id.as_str()),
                CosmeticSlot::TableMat => e.table_mat.as_deref() == Some(item.id.as_str()),
                CosmeticSlot::Title => e.title.as_deref() == Some(item.id.as_str()),
            });
            serde_json::json!({
                "id": item.id,
                "slot": item.slot,
                "name": item.name,
                "currency": item.currency,
                "price": item.price,
                "value": item.value,
                "owned": owned.contains(&item.id),
                "equipped": is_equipped,
            })
        })
        .collect();
    Json(serde_json::json!({ "items": items })).into_response()
}

async fn buy_item(State(state): State<AppState>, headers: HeaderMap, body: Bytes) -> Response {
    let auth = match guard(&state, &headers, &Method::POST) {
        Ok(a) => a,
        Err(code) => return code.into_response(),
    };
    let Some((_, user)) = session_user(&auth, &headers) else {
        return StatusCode::UNAUTHORIZED.into_response();
    };
    let Some(item_id) = serde_json::from_slice::<serde_json::Value>(&body)
        .ok()
        .and_then(|v| v["item_id"].as_str().map(String::from))
    else {
        return StatusCode::BAD_REQUEST.into_response();
    };
    let now = now_secs();
    match auth
        .db()
        .lock()
        .map(|db| db.buy_shop_item(user.id, &state.economy, &item_id, now))
    {
        Ok(Ok(())) => StatusCode::NO_CONTENT.into_response(),
        Ok(Err((ae, _))) => action_status(ae).into_response(),
        Err(_) => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    }
}

async fn equip_item(State(state): State<AppState>, headers: HeaderMap, body: Bytes) -> Response {
    let auth = match guard(&state, &headers, &Method::POST) {
        Ok(a) => a,
        Err(code) => return code.into_response(),
    };
    let Some((_, user)) = session_user(&auth, &headers) else {
        return StatusCode::UNAUTHORIZED.into_response();
    };
    let Ok(val) = serde_json::from_slice::<serde_json::Value>(&body) else {
        return StatusCode::BAD_REQUEST.into_response();
    };
    let Ok(slot) = serde_json::from_value::<CosmeticSlot>(val["slot"].clone()) else {
        return StatusCode::BAD_REQUEST.into_response();
    };
    let item_id = val["item_id"].as_str();
    match auth
        .db()
        .lock()
        .map(|db| db.equip_item(user.id, &state.economy, slot, item_id))
    {
        Ok(Ok(eq)) => Json(eq).into_response(),
        Ok(Err((ae, _))) => action_status(ae).into_response(),
        Err(_) => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    }
}
