//! Integration tests for automatic 4-player matchmaking HTTP API and room materialization.

use axum::{
    body::Body,
    http::{Method, Request, StatusCode, header},
};
use http_body_util::BodyExt;
use protocol::{ClientMsg, ServerMsg};
use server::{AppState, app, config::Config, rooms::Session};
use tower::ServiceExt;

async fn call(
    state: &AppState,
    method: Method,
    path: &str,
    body: Option<&str>,
) -> (StatusCode, serde_json::Value) {
    let mut req = Request::builder().method(method).uri(path);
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
async fn four_player_auto_match_and_room_join() {
    let state = AppState::new(Config::default());

    let (st, p1) = call(
        &state,
        Method::POST,
        "/matchmaking/join",
        Some(r#"{"length":"hanchan","nickname":"유저1"}"#),
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(p1["status"], "waiting");
    assert_eq!(p1["queued"], 1);
    assert_eq!(p1["needed"], 4);
    assert!(p1["code"].is_null());
    let t1 = p1["ticket_id"].as_str().unwrap().to_string();

    // Deduplicate join with the same ticket_id
    let (st, p1_dup) = call(
        &state,
        Method::POST,
        "/matchmaking/join",
        Some(&format!(
            r#"{{"length":"hanchan","nickname":"유저1","ticket_id":"{t1}"}}"#
        )),
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(p1_dup["queued"], 1);

    let (_, p2) = call(
        &state,
        Method::POST,
        "/matchmaking/join",
        Some(r#"{"length":"hanchan","nickname":"유저2"}"#),
    )
    .await;
    assert_eq!(p2["status"], "waiting");
    assert_eq!(p2["queued"], 2);
    let t2 = p2["ticket_id"].as_str().unwrap().to_string();

    let (_, p3) = call(
        &state,
        Method::POST,
        "/matchmaking/join",
        Some(r#"{"length":"hanchan","nickname":"유저3"}"#),
    )
    .await;
    assert_eq!(p3["status"], "waiting");
    assert_eq!(p3["queued"], 3);
    let t3 = p3["ticket_id"].as_str().unwrap().to_string();

    // 4th player triggers match
    let (st, p4) = call(
        &state,
        Method::POST,
        "/matchmaking/join",
        Some(r#"{"length":"hanchan","nickname":"유저4"}"#),
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(p4["status"], "matched");
    assert_eq!(p4["queued"], 4);
    let code = p4["code"].as_str().unwrap().to_string();
    assert_eq!(code.len(), 6);

    // Waiting players polling /matchmaking/status receive the same room code
    for tid in [&t1, &t2, &t3] {
        let (st, s) = call(
            &state,
            Method::GET,
            &format!("/matchmaking/status?ticket_id={tid}"),
            None,
        )
        .await;
        assert_eq!(st, StatusCode::OK);
        assert_eq!(s["status"], "matched");
        assert_eq!(s["code"], code);
    }

    // All 4 players can join the matchmade room via WebSocket sessions (Seats 0..3)
    let mut seats = Vec::new();
    for i in 1..=4 {
        let (mut session, mut rx) = Session::new(state.rooms.clone());
        session
            .send(ClientMsg::JoinRoom {
                code: code.clone(),
                nickname: format!("유저{i}"),
            })
            .await;
        let msg = rx.recv().await.unwrap();
        match msg {
            ServerMsg::Joined {
                code: joined_code,
                seat,
                ..
            } => {
                assert_eq!(joined_code, code);
                seats.push(seat.0);
            }
            other => panic!("expected Joined, got {other:?}"),
        }
    }
    assert_eq!(seats, vec![0, 1, 2, 3]);
}

#[tokio::test]
async fn separate_hanchan_and_tonpuu_queues() {
    let state = AppState::new(Config::default());

    let mut hanchan_tickets = Vec::new();
    let mut tonpuu_tickets = Vec::new();
    for i in 1..=2 {
        let (_, h) = call(
            &state,
            Method::POST,
            "/matchmaking/join",
            Some(&format!(r#"{{"length":"hanchan","nickname":"H{i}"}}"#)),
        )
        .await;
        assert_eq!(h["status"], "waiting");
        assert_eq!(h["queued"], i);
        hanchan_tickets.push(h["ticket_id"].as_str().unwrap().to_string());

        let (_, t) = call(
            &state,
            Method::POST,
            "/matchmaking/join",
            Some(&format!(r#"{{"length":"tonpuu","nickname":"T{i}"}}"#)),
        )
        .await;
        assert_eq!(t["status"], "waiting");
        assert_eq!(t["queued"], i);
        tonpuu_tickets.push(t["ticket_id"].as_str().unwrap().to_string());
    }

    // Add 2 more to hanchan -> hanchan matches, tonpuu stays waiting
    call(
        &state,
        Method::POST,
        "/matchmaking/join",
        Some(r#"{"length":"hanchan","nickname":"H3"}"#),
    )
    .await;
    let (_, h4) = call(
        &state,
        Method::POST,
        "/matchmaking/join",
        Some(r#"{"length":"hanchan","nickname":"H4"}"#),
    )
    .await;
    assert_eq!(h4["status"], "matched");

    for tid in &tonpuu_tickets {
        let (st, s) = call(
            &state,
            Method::GET,
            &format!("/matchmaking/status?ticket_id={tid}"),
            None,
        )
        .await;
        assert_eq!(st, StatusCode::OK);
        assert_eq!(s["status"], "waiting");
        assert_eq!(s["queued"], 2);
    }
}

#[tokio::test]
async fn cancel_removes_ticket_from_queue() {
    let state = AppState::new(Config::default());

    let (_, p1) = call(
        &state,
        Method::POST,
        "/matchmaking/join",
        Some(r#"{"length":"hanchan","nickname":"취소자"}"#),
    )
    .await;
    let t1 = p1["ticket_id"].as_str().unwrap().to_string();

    let (st, _) = call(
        &state,
        Method::POST,
        "/matchmaking/cancel",
        Some(&format!(r#"{{"ticket_id":"{t1}"}}"#)),
    )
    .await;
    assert_eq!(st, StatusCode::NO_CONTENT);

    let (st, _) = call(
        &state,
        Method::GET,
        &format!("/matchmaking/status?ticket_id={t1}"),
        None,
    )
    .await;
    assert_eq!(st, StatusCode::NOT_FOUND);

    // Queue count resets back to 1 for the next joiner
    let (_, p2) = call(
        &state,
        Method::POST,
        "/matchmaking/join",
        Some(r#"{"length":"hanchan","nickname":"다음자"}"#),
    )
    .await;
    assert_eq!(p2["queued"], 1);
}

#[tokio::test]
async fn start_now_matches_partial_queue_and_validates_inputs() {
    let state = AppState::new(Config::default());

    // Invalid nickname -> 400
    let (st, _) = call(
        &state,
        Method::POST,
        "/matchmaking/join",
        Some(r#"{"length":"tonpuu","nickname":""}"#),
    )
    .await;
    assert_eq!(st, StatusCode::BAD_REQUEST);

    // Unknown ticket start-now -> 404
    let (st, _) = call(
        &state,
        Method::POST,
        "/matchmaking/start-now",
        Some(r#"{"ticket_id":"missing"}"#),
    )
    .await;
    assert_eq!(st, StatusCode::NOT_FOUND);

    let (_, p1) = call(
        &state,
        Method::POST,
        "/matchmaking/join",
        Some(r#"{"length":"tonpuu","nickname":"선발1"}"#),
    )
    .await;
    let t1 = p1["ticket_id"].as_str().unwrap().to_string();

    let (_, p2) = call(
        &state,
        Method::POST,
        "/matchmaking/join",
        Some(r#"{"length":"tonpuu","nickname":"선발2"}"#),
    )
    .await;
    let t2 = p2["ticket_id"].as_str().unwrap().to_string();

    let (st, started) = call(
        &state,
        Method::POST,
        "/matchmaking/start-now",
        Some(&format!(r#"{{"ticket_id":"{t1}"}}"#)),
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(started["status"], "matched");
    assert_eq!(started["queued"], 2);
    let code = started["code"].as_str().unwrap().to_string();

    let (st, s2) = call(
        &state,
        Method::GET,
        &format!("/matchmaking/status?ticket_id={t2}"),
        None,
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(s2["status"], "matched");
    assert_eq!(s2["code"], code);
}
