//! Integration tests for `GET /me/profile/stats` and the `/me` summary totals.

use axum::{
    body::Body,
    http::{Method, Request, StatusCode, header},
};
use http_body_util::BodyExt;
use server::{
    AppState, app,
    auth::{Auth, ProviderUrls, SESSION_COOKIE},
    config::Config,
    db::{Db, match_records::NewMatchRecord},
    match_stats::SeatCounters,
    secrets::Secrets,
};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tower::ServiceExt;

const KEY: [u8; 32] = [5; 32];

struct Row {
    ended_at: i64,
    hanchan: bool,
    human_only: bool,
    place: u8,
    left_early: bool,
    counters: SeatCounters,
}

fn row(ended_at: i64, counters: SeatCounters) -> Row {
    Row {
        ended_at,
        hanchan: false,
        human_only: false,
        place: 2,
        left_early: false,
        counters,
    }
}

fn make_state(rows: &[Row]) -> (AppState, String) {
    let db = Db::open_in_memory(KEY).unwrap();
    let uid = db
        .find_or_create_user("google", "sub-1", "테스터", 0)
        .unwrap();
    for r in rows {
        db.insert_match_record(&NewMatchRecord {
            user_id: uid,
            ended_at: r.ended_at,
            hanchan: r.hanchan,
            human_only: r.human_only,
            apostle: Some("클로에"),
            place: r.place,
            final_score: 25_000,
            left_early: r.left_early,
            counters: &r.counters,
        })
        .unwrap();
    }
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs() as i64;
    let token = db
        .create_session(uid, Duration::from_secs(3600), now)
        .unwrap();
    let secrets = Secrets {
        public_url: Some("https://play.example.test".into()),
        ..Default::default()
    };
    let auth = Auth::new(db, secrets, ProviderUrls::default());
    let state = AppState::new(Config::default()).with_auth(auth);
    (state, format!("{SESSION_COOKIE}={token}"))
}

async fn get(
    state: &AppState,
    path: &str,
    cookie: Option<&str>,
) -> (StatusCode, serde_json::Value) {
    let mut req = Request::builder().method(Method::GET).uri(path);
    if let Some(c) = cookie {
        req = req.header(header::COOKIE, c);
    }
    let res = app(state.clone())
        .oneshot(req.body(Body::empty()).unwrap())
        .await
        .unwrap();
    let status = res.status();
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    (
        status,
        serde_json::from_slice(&bytes).unwrap_or(serde_json::Value::Null),
    )
}

#[tokio::test]
async fn profile_stats_requires_login() {
    let (state, _) = make_state(&[]);
    let (st, _) = get(&state, "/me/profile/stats", None).await;
    assert_eq!(st, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn profile_stats_empty_user() {
    let (state, cookie) = make_state(&[]);
    let (st, j) = get(&state, "/me/profile/stats", Some(&cookie)).await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(j["games"], 0);
    assert_eq!(j["nickname"], "테스터");
    assert_eq!(j["rank"]["rank_name"], "사도");
    assert_eq!(j["recent_places"], serde_json::json!([]));
    assert!(j["top_apostle"].is_null());
    assert!(j["avg_place"].is_null());
    assert!(j["max_deal_in"].is_null());
    assert!(j["max_renchan"].is_null());
    let rates = j["rates"].as_object().unwrap();
    assert_eq!(rates.len(), 19);
    assert!(rates.values().all(serde_json::Value::is_null));
}

#[tokio::test]
async fn profile_stats_aggregates_ratios() {
    let a = SeatCounters {
        rounds: 4,
        wins: 1,
        ..Default::default()
    };
    let b = SeatCounters {
        rounds: 6,
        wins: 2,
        ..Default::default()
    };
    let (state, cookie) = make_state(&[row(1, a), row(2, b)]);
    let (_, j) = get(&state, "/me/profile/stats", Some(&cookie)).await;
    assert_eq!(j["games"], 2);
    assert_eq!(j["rounds"], 10);
    assert_eq!(j["rates"]["win"], 0.3);
    assert_eq!(j["top_apostle"], "클로에");
}

#[tokio::test]
async fn profile_stats_human_filter_excludes_bot_games() {
    let (state, cookie) = make_state(&[row(1, SeatCounters::default())]);
    let (st, j) = get(&state, "/me/profile/stats?opponents=human", Some(&cookie)).await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(j["games"], 0);
    let (_, j) = get(&state, "/me/profile/stats?opponents=all", Some(&cookie)).await;
    assert_eq!(j["games"], 1);
    let (st, _) = get(&state, "/me/profile/stats?opponents=foo", Some(&cookie)).await;
    assert_eq!(st, StatusCode::BAD_REQUEST);
    let (st, _) = get(&state, "/me/profile/stats?length=bar", Some(&cookie)).await;
    assert_eq!(st, StatusCode::BAD_REQUEST);
    let (_, j) = get(&state, "/me/profile/stats?length=hanchan", Some(&cookie)).await;
    assert_eq!(j["games"], 0);
}

#[tokio::test]
async fn left_early_rows_skip_round_metrics() {
    let mut r = row(
        1,
        SeatCounters {
            rounds: 8,
            wins: 3,
            ..Default::default()
        },
    );
    r.place = 4;
    r.left_early = true;
    let (state, cookie) = make_state(&[r]);
    let (_, j) = get(&state, "/me/profile/stats", Some(&cookie)).await;
    assert_eq!(j["games"], 1);
    assert_eq!(j["places"], serde_json::json!([0, 0, 0, 1]));
    assert_eq!(j["rounds"], 0);
    assert!(j["rates"]["win"].is_null());
    assert!(j["max_deal_in"].is_null());
    assert!(j["max_renchan"].is_null());
    assert_eq!(j["recent_places"], serde_json::json!([4]));
}

#[tokio::test]
async fn recent_clamped() {
    let rows: Vec<Row> = (0..60)
        .map(|i| {
            let mut r = row(i, SeatCounters::default());
            r.place = if i == 59 { 1 } else { 2 };
            r
        })
        .collect();
    let (state, cookie) = make_state(&rows);
    let (_, j) = get(&state, "/me/profile/stats?recent=500", Some(&cookie)).await;
    let recent = j["recent_places"].as_array().unwrap();
    assert_eq!(recent.len(), 50);
    assert_eq!(recent[49], 1, "newest last");
    let (_, j) = get(&state, "/me/profile/stats?recent=1", Some(&cookie)).await;
    assert_eq!(j["recent_places"].as_array().unwrap().len(), 5);
    let (_, j) = get(&state, "/me/profile/stats", Some(&cookie)).await;
    assert_eq!(j["recent_places"].as_array().unwrap().len(), 10);
    let (st, _) = get(&state, "/me/profile/stats?recent=abc", Some(&cookie)).await;
    assert_eq!(st, StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn me_stats_come_from_match_records() {
    let mut first = row(1, SeatCounters::default());
    first.place = 1;
    let mut left = row(2, SeatCounters::default());
    left.place = 4;
    left.left_early = true;
    let (state, cookie) = make_state(&[first, left]);
    let (st, j) = get(&state, "/me", Some(&cookie)).await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(j["stats"]["games"], 2);
    assert_eq!(j["stats"]["firsts"], 1);
    assert_eq!(j["stats"]["rank_sum"], 5);
}
