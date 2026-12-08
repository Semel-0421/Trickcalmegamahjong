//! Aggregated profile statistics (`GET /me/profile/stats`) folded from `match_records`.

use crate::{
    AppState,
    auth::session_user,
    db::{match_records::RecordFilter, match_records::StoredRecord, progress::kst_day_string},
};
use axum::{
    Json, Router,
    extract::{Query, State},
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    routing::get,
};
use serde::Serialize;
use std::{
    collections::{BTreeMap, HashMap},
    time::{SystemTime, UNIX_EPOCH},
};

const RECENT_DEFAULT: usize = 10;
const RECENT_MIN: usize = 5;
const RECENT_MAX: usize = 50;

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Rates {
    pub win: Option<f64>,
    pub deal_in: Option<f64>,
    pub riichi: Option<f64>,
    pub call: Option<f64>,
    pub tsumo: Option<f64>,
    pub ron: Option<f64>,
    pub win_riichi: Option<f64>,
    pub win_dama: Option<f64>,
    pub win_open: Option<f64>,
    pub ron_riichi: Option<f64>,
    pub ron_dama: Option<f64>,
    pub ron_open: Option<f64>,
    pub tsumo_riichi: Option<f64>,
    pub tsumo_dama: Option<f64>,
    pub tsumo_open: Option<f64>,
    pub riichi_success: Option<f64>,
    pub ippatsu: Option<f64>,
    pub draw: Option<f64>,
    pub dama: Option<f64>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct ProfileStats {
    pub games: i64,
    pub places: [i64; 4],
    pub avg_place: Option<f64>,
    pub top2_rate: Option<f64>,
    pub tobi_rate: Option<f64>,
    pub rounds: i64,
    pub rates: Rates,
    pub avg_win_points: Option<f64>,
    pub avg_deal_in_points: Option<f64>,
    pub max_deal_in: Option<i64>,
    pub max_renchan: Option<i64>,
    pub avg_win_turn: Option<f64>,
    pub han_buckets: BTreeMap<String, i64>,
    pub yaku: BTreeMap<String, i64>,
    pub recent_places: Vec<u8>,
    pub top_apostle: Option<String>,
}

fn ratio(num: i64, den: i64) -> Option<f64> {
    (den > 0).then(|| num as f64 / den as f64)
}

/// Folds `records` (oldest first) into profile statistics.
///
/// Game-level items count every record; round-level sums skip `left_early`
/// rows so rounds auto-played after a disconnect do not leak in.
pub fn aggregate(records: &[StoredRecord], recent: usize) -> ProfileStats {
    let mut out = ProfileStats {
        games: records.len() as i64,
        ..Default::default()
    };
    let mut place_sum = 0i64;
    let mut tobi = 0i64;
    // apostle -> (uses, index of latest use)
    let mut apostles: HashMap<&str, (i64, usize)> = HashMap::new();

    let (mut rounds, mut riichi, mut call_rounds) = (0i64, 0i64, 0i64);
    let (mut wins, mut wins_ron, mut wins_tsumo) = (0i64, 0i64, 0i64);
    let (mut wins_riichi, mut wins_dama, mut wins_open) = (0i64, 0i64, 0i64);
    let (mut ron_riichi, mut ron_dama, mut ron_open) = (0i64, 0i64, 0i64);
    let (mut tsumo_riichi, mut tsumo_dama, mut tsumo_open) = (0i64, 0i64, 0i64);
    let (mut riichi_won, mut ippatsu_wins, mut draw_rounds) = (0i64, 0i64, 0i64);
    let (mut win_points, mut deal_ins, mut deal_in_points) = (0i64, 0i64, 0i64);
    let mut win_draw_turns = 0i64;

    for (i, r) in records.iter().enumerate() {
        if let Some(slot) = usize::from(r.place)
            .checked_sub(1)
            .and_then(|p| out.places.get_mut(p))
        {
            *slot += 1;
        }
        place_sum = place_sum.saturating_add(i64::from(r.place));
        if r.final_score < 0 {
            tobi += 1;
        }
        if let Some(a) = r.apostle.as_deref() {
            let e = apostles.entry(a).or_insert((0, i));
            e.0 += 1;
            e.1 = i;
        }
        if r.left_early {
            continue;
        }
        let c = &r.counters;
        rounds = rounds.saturating_add(c.rounds);
        riichi = riichi.saturating_add(c.riichi);
        call_rounds = call_rounds.saturating_add(c.call_rounds);
        wins = wins.saturating_add(c.wins);
        wins_ron = wins_ron.saturating_add(c.wins_ron);
        wins_tsumo = wins_tsumo.saturating_add(c.wins_tsumo);
        wins_riichi = wins_riichi.saturating_add(c.wins_riichi);
        wins_dama = wins_dama.saturating_add(c.wins_dama);
        wins_open = wins_open.saturating_add(c.wins_open);
        ron_riichi = ron_riichi.saturating_add(c.ron_riichi);
        ron_dama = ron_dama.saturating_add(c.ron_dama);
        ron_open = ron_open.saturating_add(c.ron_open);
        tsumo_riichi = tsumo_riichi.saturating_add(c.tsumo_riichi);
        tsumo_dama = tsumo_dama.saturating_add(c.tsumo_dama);
        tsumo_open = tsumo_open.saturating_add(c.tsumo_open);
        riichi_won = riichi_won.saturating_add(c.riichi_won);
        ippatsu_wins = ippatsu_wins.saturating_add(c.ippatsu_wins);
        draw_rounds = draw_rounds.saturating_add(c.draw_rounds);
        win_points = win_points.saturating_add(c.win_points);
        deal_ins = deal_ins.saturating_add(c.deal_ins);
        deal_in_points = deal_in_points.saturating_add(c.deal_in_points);
        win_draw_turns = win_draw_turns.saturating_add(c.win_draw_turns);
        out.max_deal_in = out.max_deal_in.max(Some(c.max_deal_in));
        out.max_renchan = out.max_renchan.max(Some(c.max_renchan));
        for (k, v) in &c.han_buckets {
            let e = out.han_buckets.entry(k.clone()).or_insert(0);
            *e = e.saturating_add(*v);
        }
        for (k, v) in &c.yaku {
            let e = out.yaku.entry(k.clone()).or_insert(0);
            *e = e.saturating_add(*v);
        }
    }

    out.rounds = rounds;
    out.avg_place = ratio(place_sum, out.games);
    out.top2_rate = ratio(out.places[0] + out.places[1], out.games);
    out.tobi_rate = ratio(tobi, out.games);
    out.rates = Rates {
        win: ratio(wins, rounds),
        deal_in: ratio(deal_ins, rounds),
        riichi: ratio(riichi, rounds),
        call: ratio(call_rounds, rounds),
        tsumo: ratio(wins_tsumo, rounds),
        ron: ratio(wins_ron, rounds),
        win_riichi: ratio(wins_riichi, rounds),
        win_dama: ratio(wins_dama, rounds),
        win_open: ratio(wins_open, rounds),
        ron_riichi: ratio(ron_riichi, rounds),
        ron_dama: ratio(ron_dama, rounds),
        ron_open: ratio(ron_open, rounds),
        tsumo_riichi: ratio(tsumo_riichi, rounds),
        tsumo_dama: ratio(tsumo_dama, rounds),
        tsumo_open: ratio(tsumo_open, rounds),
        riichi_success: ratio(riichi_won, riichi),
        ippatsu: ratio(ippatsu_wins, wins_riichi),
        draw: ratio(draw_rounds, rounds),
        dama: ratio(wins_dama, wins),
    };
    out.avg_win_points = ratio(win_points, wins);
    out.avg_deal_in_points = ratio(deal_in_points, deal_ins);
    out.avg_win_turn = ratio(win_draw_turns, wins);

    let skip = records.len().saturating_sub(recent);
    out.recent_places = records[skip..].iter().map(|r| r.place).collect();
    out.top_apostle = apostles
        .into_iter()
        .max_by_key(|&(_, (count, last))| (count, last))
        .map(|(name, _)| name.to_string());
    out
}

pub fn routes() -> Router<AppState> {
    Router::new().route("/me/profile/stats", get(get_profile_stats))
}

fn parse_query(q: &HashMap<String, String>) -> Option<(RecordFilter, usize)> {
    let human_only = match q.get("opponents").map(String::as_str) {
        None | Some("all") => false,
        Some("human") => true,
        Some(_) => return None,
    };
    let length = match q.get("length").map(String::as_str) {
        None | Some("all") => None,
        Some("tonpuu") => Some(false),
        Some("hanchan") => Some(true),
        Some(_) => return None,
    };
    let recent = match q.get("recent") {
        None => RECENT_DEFAULT,
        Some(v) => v.parse::<usize>().ok()?.clamp(RECENT_MIN, RECENT_MAX),
    };
    Some((RecordFilter { human_only, length }, recent))
}

async fn get_profile_stats(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let Some(auth) = state.auth.clone() else {
        return StatusCode::SERVICE_UNAVAILABLE.into_response();
    };
    let Some((_, user)) = session_user(&auth, &headers) else {
        return StatusCode::UNAUTHORIZED.into_response();
    };
    let Some((filter, recent)) = parse_query(&q) else {
        return StatusCode::BAD_REQUEST.into_response();
    };
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs() as i64);
    let day = kst_day_string(now);
    let data = auth.db().lock().ok().and_then(|db| {
        let records = db.match_records(user.id, &filter).ok()?;
        let progress = db.full_progress(user.id, &day, &state.economy).ok()??;
        Some((records, progress))
    });
    let Some((records, progress)) = data else {
        return StatusCode::INTERNAL_SERVER_ERROR.into_response();
    };
    let title = progress.equipped.title.as_deref().and_then(|id| {
        state
            .economy
            .config
            .shop
            .iter()
            .find(|item| item.id == id)
            .map(|item| item.value.clone())
    });
    let stats = aggregate(&records, recent);
    let mut body = serde_json::to_value(&stats).unwrap_or_default();
    if let Some(obj) = body.as_object_mut() {
        obj.insert("nickname".into(), user.nickname.clone().into());
        obj.insert("title".into(), title.into());
        obj.insert(
            "rank".into(),
            serde_json::json!({
                "rank_stage": progress.rank_stage,
                "rank_name": progress.rank_name,
                "rank_points": progress.rank_points,
                "next_promo_points": progress.next_promo_points,
            }),
        );
    }
    Json(body).into_response()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::match_stats::SeatCounters;

    fn rec(place: u8, apostle: Option<&str>, c: SeatCounters) -> StoredRecord {
        StoredRecord {
            ended_at: 0,
            hanchan: false,
            human_only: false,
            apostle: apostle.map(String::from),
            place,
            final_score: 25_000,
            left_early: false,
            counters: c,
        }
    }

    #[test]
    fn empty_is_all_null() {
        let s = aggregate(&[], 10);
        assert_eq!(s.games, 0);
        assert_eq!(s.rates, Rates::default());
        assert_eq!(s.avg_place, None);
        assert_eq!(s.max_deal_in, None);
        assert_eq!(s.max_renchan, None);
        assert!(s.recent_places.is_empty());
        assert_eq!(s.top_apostle, None);
    }

    #[test]
    fn ratios_use_summed_counts() {
        let a = SeatCounters {
            rounds: 4,
            wins: 1,
            wins_dama: 1,
            ..Default::default()
        };
        let b = SeatCounters {
            rounds: 6,
            wins: 2,
            wins_dama: 1,
            ..Default::default()
        };
        let s = aggregate(&[rec(1, None, a), rec(2, None, b)], 10);
        assert_eq!(s.rounds, 10);
        assert_eq!(s.rates.win, Some(0.3));
        assert_eq!(s.rates.dama, Some(2.0 / 3.0));
        assert_eq!(s.rates.riichi_success, None);
    }

    #[test]
    fn top_apostle_tie_prefers_latest() {
        let c = SeatCounters::default();
        let rows = [
            rec(1, Some("a"), c.clone()),
            rec(2, Some("b"), c.clone()),
            rec(3, Some("a"), c.clone()),
            rec(3, Some("b"), c),
        ];
        assert_eq!(aggregate(&rows, 10).top_apostle.as_deref(), Some("b"));
    }

    #[test]
    fn counters_saturate() {
        let c = SeatCounters {
            rounds: i64::MAX,
            ..Default::default()
        };
        let s = aggregate(&[rec(1, None, c.clone()), rec(1, None, c)], 10);
        assert_eq!(s.rounds, i64::MAX);
    }

    #[test]
    fn recent_takes_newest_in_order() {
        let rows: Vec<_> = (0..8)
            .map(|i| rec(1 + (i % 4) as u8, None, SeatCounters::default()))
            .collect();
        assert_eq!(aggregate(&rows, 5).recent_places, vec![4, 1, 2, 3, 4]);
    }

    #[test]
    fn query_validation() {
        let q = |pairs: &[(&str, &str)]| {
            pairs
                .iter()
                .map(|(k, v)| (k.to_string(), v.to_string()))
                .collect::<HashMap<_, _>>()
        };
        assert!(parse_query(&q(&[("opponents", "foo")])).is_none());
        assert!(parse_query(&q(&[("length", "x")])).is_none());
        assert!(parse_query(&q(&[("recent", "abc")])).is_none());
        assert_eq!(parse_query(&q(&[("recent", "500")])).unwrap().1, 50);
        assert_eq!(parse_query(&q(&[("recent", "1")])).unwrap().1, 5);
        assert_eq!(parse_query(&q(&[])).unwrap().1, 10);
    }
}
