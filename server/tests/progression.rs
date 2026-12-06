//! Integration tests for Plan 25 outside-match progression & shop HTTP API.

use axum::{
    body::Body,
    http::{Method, Request, StatusCode, header},
};
use http_body_util::BodyExt;
use server::{
    AppState, app,
    auth::{Auth, ProviderUrls, SESSION_COOKIE},
    config::Config,
    db::Db,
    secrets::Secrets,
};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tower::ServiceExt;

const PUBLIC: &str = "https://play.example.test";
const KEY: [u8; 32] = [3; 32];

fn make_state() -> (AppState, String, i64) {
    let db = Db::open_in_memory(KEY).unwrap();
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs() as i64;
    let uid = db
        .find_or_create_user("google", "sub-1", "테스터", now)
        .unwrap();
    let token = db
        .create_session(uid, Duration::from_secs(3600), now)
        .unwrap();
    let mut secrets = Secrets::default();
    secrets.public_url = Some(PUBLIC.into());
    let auth = Auth::new(db, secrets, ProviderUrls::default());
    let state = AppState::new(Config::default()).with_auth(auth);
    (state, format!("{SESSION_COOKIE}={token}"), uid)
}

async fn call(
    state: &AppState,
    method: Method,
    path: &str,
    cookie: Option<&str>,
    origin: Option<&str>,
    body: Option<&str>,
) -> (StatusCode, serde_json::Value) {
    let mut req = Request::builder().method(method).uri(path);
    if let Some(c) = cookie {
        req = req.header(header::COOKIE, c);
    }
    if let Some(o) = origin {
        req = req.header(header::ORIGIN, o);
    }
    if body.is_some() {
        req = req.header(header::CONTENT_TYPE, "application/json");
    }
    let res = app(state.clone())
        .oneshot(
            req.body(Body::from(body.unwrap_or("").to_string()))
                .unwrap(),
        )
        .await
        .unwrap();
    let status = res.status();
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    let json = serde_json::from_slice(&bytes).unwrap_or(serde_json::Value::Null);
    (status, json)
}

#[tokio::test]
async fn progress_shop_missions_and_unlock_flow() {
    let (state, cookie, uid) = make_state();

    // Unauthenticated /me/progress -> 401
    let (st, _) = call(&state, Method::GET, "/me/progress", None, None, None).await;
    assert_eq!(st, StatusCode::UNAUTHORIZED);

    // Authenticated /me/progress -> stage 0 사도, 3 daily missions, 117 quests
    let (st, p) = call(
        &state,
        Method::GET,
        "/me/progress",
        Some(&cookie),
        None,
        None,
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(p["rank_name"], "사도");
    assert_eq!(p["daily_missions"].as_array().unwrap().len(), 3);
    assert_eq!(p["quests"].as_array().unwrap().len(), 118);

    // Bad origin on POST /shop/buy -> 403
    let (st, _) = call(
        &state,
        Method::POST,
        "/shop/buy",
        Some(&cookie),
        Some("https://evil.example"),
        Some(r#"{"item_id":"back_gold_coin"}"#),
    )
    .await;
    assert_eq!(st, StatusCode::FORBIDDEN);

    // Insufficient funds -> 402
    let (st, _) = call(
        &state,
        Method::POST,
        "/shop/buy",
        Some(&cookie),
        Some(PUBLIC),
        Some(r#"{"item_id":"back_gold_coin"}"#),
    )
    .await;
    assert_eq!(st, StatusCode::PAYMENT_REQUIRED);

    // Simulate match completion so all 3 daily missions are done + grant gold & stickers via DB
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs() as i64;
    {
        let db = state.auth.as_ref().unwrap().db().lock().unwrap();
        db.settle_match_progress(
            uid,
            &state.economy,
            1,
            false,
            true,
            &[("play_game", 1), ("win_hand", 1), ("ability_or_riichi", 1)],
            &[],
            now,
        )
        .unwrap();
    }

    // Claim daily missions -> +190 gold, +1 sticker (total 290 gold, 1 sticker)
    let (st, claim) = call(
        &state,
        Method::POST,
        "/me/missions/claim",
        Some(&cookie),
        Some(PUBLIC),
        None,
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(claim["missions_claimed"], 3);
    assert_eq!(claim["bonus_claimed"], true);
    assert_eq!(claim["stickers_gained"], 1);

    // Buy a 200-gold title & equip it
    let (st, _) = call(
        &state,
        Method::POST,
        "/shop/buy",
        Some(&cookie),
        Some(PUBLIC),
        Some(r#"{"item_id":"title_cheek_pinch"}"#),
    )
    .await;
    assert_eq!(st, StatusCode::NO_CONTENT);

    // Duplicate buy -> 409
    let (st, _) = call(
        &state,
        Method::POST,
        "/shop/buy",
        Some(&cookie),
        Some(PUBLIC),
        Some(r#"{"item_id":"title_cheek_pinch"}"#),
    )
    .await;
    assert_eq!(st, StatusCode::CONFLICT);

    let (st, eq) = call(
        &state,
        Method::POST,
        "/me/equip",
        Some(&cookie),
        Some(PUBLIC),
        Some(r#"{"slot":"title","item_id":"title_cheek_pinch"}"#),
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(eq["title"], "title_cheek_pinch");

    // GET /shop reflects owned & equipped flags
    let (st, shop) = call(&state, Method::GET, "/shop", Some(&cookie), None, None).await;
    assert_eq!(st, StatusCode::OK);
    let title_item = shop["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|i| i["id"] == "title_cheek_pinch")
        .unwrap();
    assert_eq!(title_item["owned"], true);
    assert_eq!(title_item["equipped"], true);

    // Unlocking 네르 (3-star = 3 stickers) with only 1 sticker -> 402
    let (st, _) = call(
        &state,
        Method::POST,
        "/me/apostles/unlock",
        Some(&cookie),
        Some(PUBLIC),
        Some(r#"{"apostle":"네르"}"#),
    )
    .await;
    assert_eq!(st, StatusCode::PAYMENT_REQUIRED);

    // Rank clarity: last match summary, first-win sticker flag and the rules table are exposed.
    let (st, prog) = call(
        &state,
        Method::GET,
        "/me/progress",
        Some(&cookie),
        None,
        None,
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(prog["first_win_sticker_claimed"], true);
    let last = &prog["last_match_reward"];
    assert_eq!(last["placement"], 1);
    assert_eq!(last["is_hanchan"], false);
    assert_eq!(last["stickers_gained"], 1);
    assert_eq!(last["new_points"], 50);
    assert_eq!(
        prog["rank_rules"]["deltas_hanchan"],
        serde_json::json!([45, 15, -15, -45])
    );
    assert_eq!(prog["rank_rules"]["stages"][1]["start_points"], 100);
}

#[tokio::test]
async fn achievements_progress_streak_yaku_and_claim_flow() {
    let (state, cookie, uid) = make_state();

    // 1. Initial /me/progress exposes all 30 achievements (Q1..Q30), locked & unclaimed
    let (st, prog) = call(
        &state,
        Method::GET,
        "/me/progress",
        Some(&cookie),
        None,
        None,
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    let achs = prog["achievements"].as_array().unwrap();
    assert_eq!(achs.len(), 50);
    assert_eq!(achs[0]["id"], "Q1");
    assert_eq!(achs[49]["id"], "Q50");
    assert_eq!(achs[0]["unlocked"], false);
    assert_eq!(achs[0]["claimed"], false);

    // 2. Claim before any unlock returns 0 claimed
    let (st, empty_claim) = call(
        &state,
        Method::POST,
        "/me/achievements/claim",
        Some(&cookie),
        Some(PUBLIC),
        None,
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(empty_claim["claimed_count"], 0);
    assert_eq!(empty_claim["gold_gained"], 0);
    assert_eq!(empty_claim["stickers_gained"], 0);

    // 3. Settle matches across 7 consecutive KST days, plus direct, 1st-only, and 10 distinct yaku deltas
    let day0 = 1_796_128_000i64; // 2026-12-01 KST
    {
        let db = state.auth.as_ref().unwrap().db().lock().unwrap();
        // Day 0..5: 6 days with 2nd place so ach_if_1st:Q8 must NOT trigger
        for d in 0..6 {
            db.settle_match_progress(
                uid,
                &state.economy,
                2,
                false,
                true,
                &[("ach_if_1st:Q8", 1)],
                &[],
                day0 + d * 86_400,
            )
            .unwrap();
        }
        // Day 6 (7th consecutive day): 1st place unlocks Q28 (streak 7), Q8, Q2, and Q11 (10 distinct yaku)
        db.settle_match_progress(
            uid,
            &state.economy,
            1,
            false,
            true,
            &[
                ("ach:Q2", 1),
                ("ach_if_1st:Q8", 1),
                ("ach_yaku:Riichi", 1),
                ("ach_yaku:Tanyao", 1),
                ("ach_yaku:Pinfu", 1),
                ("ach_yaku:Iipeikou", 1),
                ("ach_yaku:MenzenTsumo", 1),
                ("ach_yaku:Haku", 1),
                ("ach_yaku:Hatsu", 1),
                ("ach_yaku:Chun", 1),
                ("ach_yaku:Ryuuiisou", 1),
                ("ach_yaku:JunseiRyuuiisou", 1),
            ],
            &[],
            day0 + 6 * 86_400,
        )
        .unwrap();
    }

    let (st, prog) = call(
        &state,
        Method::GET,
        "/me/progress",
        Some(&cookie),
        None,
        None,
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    let find_ach = |id: &str| {
        prog["achievements"]
            .as_array()
            .unwrap()
            .iter()
            .find(|a| a["id"] == id)
            .unwrap()
            .clone()
    };
    assert_eq!(find_ach("Q2")["unlocked"], true);
    assert_eq!(find_ach("Q8")["count"], 1);
    assert_eq!(find_ach("Q8")["unlocked"], true);
    assert_eq!(find_ach("Q11")["count"], 10);
    assert_eq!(find_ach("Q11")["unlocked"], true);
    assert_eq!(find_ach("Q28")["count"], 7);
    assert_eq!(find_ach("Q28")["unlocked"], true);

    let gold_before = prog["gold"].as_i64().unwrap();
    let stickers_before = prog["stickers"].as_i64().unwrap();

    // 4. Bad origin -> 403
    let (st, _) = call(
        &state,
        Method::POST,
        "/me/achievements/claim",
        Some(&cookie),
        Some("https://evil.example"),
        None,
    )
    .await;
    assert_eq!(st, StatusCode::FORBIDDEN);

    // 5. Claim all 4 unlocked achievements (Q2, Q8, Q11, Q28 => 150*4 = 600 gold, 1*4 = 4 stickers)
    let (st, claim) = call(
        &state,
        Method::POST,
        "/me/achievements/claim",
        Some(&cookie),
        Some(PUBLIC),
        None,
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(claim["claimed_count"], 4);
    assert_eq!(claim["gold_gained"], 600);
    assert_eq!(claim["stickers_gained"], 4);

    // 6. Second claim is idempotent (0 claimed) and currencies updated
    let (st, claim2) = call(
        &state,
        Method::POST,
        "/me/achievements/claim",
        Some(&cookie),
        Some(PUBLIC),
        None,
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(claim2["claimed_count"], 0);

    let (st, prog_after) = call(
        &state,
        Method::GET,
        "/me/progress",
        Some(&cookie),
        None,
        None,
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(prog_after["gold"].as_i64().unwrap(), gold_before + 600);
    assert_eq!(
        prog_after["stickers"].as_i64().unwrap(),
        stickers_before + 4
    );
    let q28 = prog_after["achievements"]
        .as_array()
        .unwrap()
        .iter()
        .find(|a| a["id"] == "Q28")
        .unwrap();
    assert_eq!(q28["claimed"], true);
}
