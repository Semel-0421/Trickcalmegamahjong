use axum::{
    Json, Router,
    extract::State,
    http::{HeaderMap, Method, Request, StatusCode, header},
    routing::{get, post},
};
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use bot::{BotProfile, choose_with};
use http_body_util::BodyExt;
use protocol::{ClientMsg, ServerMsg};
use server::{
    AppState, app,
    auth::{Auth, ProviderUrls},
    config::TimerConfig,
    db::Db,
    rooms::{AuthUser, Rooms, Session},
    secrets::Secrets,
};
use std::{
    sync::{Arc, Mutex},
    time::Duration,
};
use tower::ServiceExt;

const PUBLIC: &str = "https://game.example.com";

#[derive(Clone, Default)]
struct Seen(Arc<Mutex<Vec<String>>>);

async fn fake_provider() -> (String, Seen) {
    let seen = Seen::default();
    async fn google_token(State(seen): State<Seen>, body: String) -> Json<serde_json::Value> {
        seen.0.lock().unwrap().push(body);
        let payload = URL_SAFE_NO_PAD.encode(r#"{"sub":"google-user-1"}"#);
        Json(serde_json::json!({ "id_token": format!("h.{payload}.s"), "access_token": "x" }))
    }
    async fn kakao_token(State(seen): State<Seen>, body: String) -> Json<serde_json::Value> {
        seen.0.lock().unwrap().push(body);
        Json(serde_json::json!({ "access_token": "kakao-access" }))
    }
    async fn kakao_me(State(seen): State<Seen>, headers: HeaderMap) -> Json<serde_json::Value> {
        let auth = headers[header::AUTHORIZATION].to_str().unwrap().to_string();
        seen.0.lock().unwrap().push(auth);
        Json(serde_json::json!({ "id": 123456789 }))
    }
    let router = Router::new()
        .route("/google/token", post(google_token))
        .route("/kakao/token", post(kakao_token))
        .route("/kakao/me", get(kakao_me))
        .with_state(seen.clone());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(axum::serve(listener, router).into_future());
    (format!("http://{addr}"), seen)
}

fn secrets(public: Option<&str>, google: bool, kakao: bool) -> Secrets {
    let mut text = String::new();
    if google {
        text += "GOOGLE_CLIENT_ID=gid\nGOOGLE_CLIENT_SECRET=gsecret\n";
    }
    if kakao {
        text += "KAKAO_REST_KEY=krest\nKAKAO_CLIENT_SECRET=ksecret\n";
    }
    if let Some(public) = public {
        text += &format!("TRICKCAL_PUBLIC_URL={public}/\n");
    }
    Secrets::parse(&text)
}

fn urls(base: &str) -> ProviderUrls {
    ProviderUrls {
        google_auth: "https://accounts.example/auth".into(),
        google_token: format!("{base}/google/token"),
        kakao_auth: "https://kauth.example/authorize".into(),
        kakao_token: format!("{base}/kakao/token"),
        kakao_me: format!("{base}/kakao/me"),
    }
}

fn state_with(secrets: Secrets, urls: ProviderUrls) -> AppState {
    let auth = Auth::new(Db::open_in_memory([7; 32]).unwrap(), secrets, urls);
    AppState::default().with_auth(auth)
}

struct Reply {
    status: StatusCode,
    headers: HeaderMap,
    body: Vec<u8>,
}

impl Reply {
    fn cookies(&self) -> Vec<String> {
        self.headers
            .get_all(header::SET_COOKIE)
            .iter()
            .map(|v| v.to_str().unwrap().to_string())
            .collect()
    }
    fn cookie(&self, name: &str) -> Option<String> {
        self.cookies()
            .into_iter()
            .find(|c| c.starts_with(&format!("{name}=")))
    }
    fn json(&self) -> serde_json::Value {
        serde_json::from_slice(&self.body).unwrap()
    }
}

async fn call(
    state: &AppState,
    method: Method,
    uri: &str,
    cookie: Option<&str>,
    origin: Option<&str>,
    body: Option<&str>,
) -> Reply {
    let mut req = Request::builder()
        .method(method)
        .uri(uri)
        .header(header::HOST, "game.example.com");
    if let Some(cookie) = cookie {
        req = req.header(header::COOKIE, cookie);
    }
    if let Some(origin) = origin {
        req = req.header(header::ORIGIN, origin);
    }
    if body.is_some() {
        req = req.header(header::CONTENT_TYPE, "application/json");
    }
    let res = app(state.clone())
        .oneshot(
            req.body(axum::body::Body::from(body.unwrap_or("").to_string()))
                .unwrap(),
        )
        .await
        .unwrap();
    Reply {
        status: res.status(),
        headers: res.headers().clone(),
        body: res.into_body().collect().await.unwrap().to_bytes().to_vec(),
    }
}

/// `name=value` of a Set-Cookie header.
fn pair(set_cookie: &str) -> String {
    set_cookie.split(';').next().unwrap().to_string()
}

/// Runs start, then callback with the returned state; returns the callback reply.
async fn login(state: &AppState, provider: &str) -> (Reply, Reply) {
    let start = call(
        state,
        Method::GET,
        &format!("/auth/{provider}/start"),
        None,
        None,
        None,
    )
    .await;
    assert_eq!(start.status, StatusCode::FOUND);
    let location = start.headers[header::LOCATION]
        .to_str()
        .unwrap()
        .to_string();
    let url = reqwest::Url::parse(&location).unwrap();
    let query: std::collections::HashMap<_, _> = url.query_pairs().into_owned().collect();
    let cookie = pair(&start.cookie(&format!("tc_oauth_{provider}")).unwrap());
    let callback = call(
        state,
        Method::GET,
        &format!(
            "/auth/{provider}/callback?code=thecode&state={}",
            query["state"]
        ),
        Some(&cookie),
        None,
        None,
    )
    .await;
    (start, callback)
}

fn session_cookie(reply: &Reply) -> String {
    pair(&reply.cookie("tc_session").expect("session cookie"))
}

#[tokio::test]
async fn providers_reflect_config() {
    let (base, _) = fake_provider().await;
    let both = state_with(secrets(Some(PUBLIC), true, true), urls(&base));
    let r = call(&both, Method::GET, "/auth/providers", None, None, None).await;
    assert_eq!(r.status, StatusCode::OK);
    assert_eq!(r.json(), serde_json::json!({"google": true, "kakao": true}));

    let only_kakao = state_with(secrets(Some(PUBLIC), false, true), urls(&base));
    let r = call(
        &only_kakao,
        Method::GET,
        "/auth/providers",
        None,
        None,
        None,
    )
    .await;
    assert_eq!(
        r.json(),
        serde_json::json!({"google": false, "kakao": true})
    );
    let r = call(
        &only_kakao,
        Method::GET,
        "/auth/google/start",
        None,
        None,
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);

    let guest_only = AppState::default();
    let r = call(
        &guest_only,
        Method::GET,
        "/auth/providers",
        None,
        None,
        None,
    )
    .await;
    assert_eq!(
        r.json(),
        serde_json::json!({"google": false, "kakao": false})
    );
    let r = call(&guest_only, Method::GET, "/me", None, None, None).await;
    assert_eq!(r.status, StatusCode::SERVICE_UNAVAILABLE);
}

#[tokio::test]
async fn google_flow_creates_session() {
    let (base, seen) = fake_provider().await;
    let state = state_with(secrets(Some(PUBLIC), true, true), urls(&base));
    let (start, callback) = login(&state, "google").await;

    let location = reqwest::Url::parse(start.headers[header::LOCATION].to_str().unwrap()).unwrap();
    let q: std::collections::HashMap<_, _> = location.query_pairs().into_owned().collect();
    assert_eq!(q["client_id"], "gid");
    assert_eq!(q["scope"], "openid");
    assert_eq!(q["code_challenge_method"], "S256");
    assert_eq!(q["redirect_uri"], format!("{PUBLIC}/auth/google/callback"));
    let oauth = start.cookie("tc_oauth_google").unwrap();
    assert!(oauth.contains("HttpOnly") && oauth.contains("Max-Age=600"));

    assert_eq!(callback.status, StatusCode::FOUND);
    assert_eq!(callback.headers[header::LOCATION], "/");
    let cookie = callback.cookie("tc_session").unwrap();
    for part in [
        "HttpOnly",
        "Secure",
        "SameSite=Lax",
        "Path=/",
        "Max-Age=2592000",
    ] {
        assert!(cookie.contains(part), "{cookie}");
    }
    let form = seen.0.lock().unwrap().join("&");
    assert!(form.contains("code_verifier="), "{form}");
    assert!(form.contains("client_secret=gsecret"), "{form}");
    assert!(form.contains("code=thecode"), "{form}");

    let me = call(
        &state,
        Method::GET,
        "/me",
        Some(&session_cookie(&callback)),
        None,
        None,
    )
    .await;
    assert_eq!(me.status, StatusCode::OK);
    let json = me.json();
    let nickname = json["nickname"].as_str().unwrap();
    assert!(nickname.starts_with("손님") && nickname.chars().count() == 6);
    assert_eq!(
        json["stats"],
        serde_json::json!({"games": 0, "firsts": 0, "rank_sum": 0})
    );
}

#[tokio::test]
async fn kakao_flow_and_same_account_twice() {
    let (base, seen) = fake_provider().await;
    let state = state_with(secrets(Some(PUBLIC), true, true), urls(&base));
    let (start, first) = login(&state, "kakao").await;
    let location = reqwest::Url::parse(start.headers[header::LOCATION].to_str().unwrap()).unwrap();
    assert!(!location.query().unwrap().contains("code_challenge"));
    assert_eq!(first.status, StatusCode::FOUND);
    {
        let seen = seen.0.lock().unwrap();
        assert!(seen[0].contains("client_id=krest"));
        assert!(seen[0].contains("client_secret=ksecret"));
        assert_eq!(seen[1], "Bearer kakao-access");
    }
    let (_, second) = login(&state, "kakao").await;
    let nick = |r: &Reply| {
        let state = state.clone();
        let cookie = session_cookie(r);
        async move {
            call(&state, Method::GET, "/me", Some(&cookie), None, None)
                .await
                .json()["nickname"]
                .clone()
        }
    };
    // Same provider id: same account, so the same nickname.
    assert_eq!(nick(&first).await, nick(&second).await);
}

#[tokio::test]
async fn state_mismatch_or_missing_is_rejected() {
    let (base, _) = fake_provider().await;
    let state = state_with(secrets(Some(PUBLIC), true, true), urls(&base));
    let start = call(&state, Method::GET, "/auth/google/start", None, None, None).await;
    let cookie = pair(&start.cookie("tc_oauth_google").unwrap());
    let bad = call(
        &state,
        Method::GET,
        "/auth/google/callback?code=c&state=wrong",
        Some(&cookie),
        None,
        None,
    )
    .await;
    assert_eq!(bad.status, StatusCode::BAD_REQUEST);
    assert!(bad.cookie("tc_session").is_none());
    let no_cookie = call(
        &state,
        Method::GET,
        "/auth/google/callback?code=c&state=wrong",
        None,
        None,
        None,
    )
    .await;
    assert_eq!(no_cookie.status, StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn expired_or_unknown_session_is_401() {
    let (base, _) = fake_provider().await;
    let state = state_with(secrets(Some(PUBLIC), true, true), urls(&base));
    let r = call(
        &state,
        Method::GET,
        "/me",
        Some("tc_session=nope"),
        None,
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::UNAUTHORIZED);
    let token = {
        let auth = state.auth.as_ref().unwrap();
        let db = auth.db().lock().unwrap();
        let id = db.find_or_create_user("google", "x", "n", 0).unwrap();
        db.create_session(id, Duration::ZERO, 0).unwrap()
    };
    let r = call(
        &state,
        Method::GET,
        "/me",
        Some(&format!("tc_session={token}")),
        None,
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::UNAUTHORIZED);
    let r = call(&state, Method::GET, "/me", None, None, None).await;
    assert_eq!(r.status, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn logout_nickname_and_delete() {
    let (base, _) = fake_provider().await;
    let state = state_with(secrets(Some(PUBLIC), true, true), urls(&base));
    let (_, callback) = login(&state, "google").await;
    let cookie = session_cookie(&callback);

    // Nickname rule matches the guest rule (1..=12 chars, no control characters).
    let bad = call(
        &state,
        Method::POST,
        "/me/nickname",
        Some(&cookie),
        Some(PUBLIC),
        Some(r#"{"nickname":"   "}"#),
    )
    .await;
    assert_eq!(bad.status, StatusCode::BAD_REQUEST);
    let too_long = call(
        &state,
        Method::POST,
        "/me/nickname",
        Some(&cookie),
        Some(PUBLIC),
        Some(r#"{"nickname":"1234567890123"}"#),
    )
    .await;
    assert_eq!(too_long.status, StatusCode::BAD_REQUEST);
    let ok = call(
        &state,
        Method::POST,
        "/me/nickname",
        Some(&cookie),
        Some(PUBLIC),
        Some(r#"{"nickname":" 트릭컬 "}"#),
    )
    .await;
    assert_eq!(ok.status, StatusCode::NO_CONTENT);
    let me = call(&state, Method::GET, "/me", Some(&cookie), None, None).await;
    assert_eq!(me.json()["nickname"], "트릭컬");

    // Logout kills only the session.
    let out = call(
        &state,
        Method::POST,
        "/auth/logout",
        Some(&cookie),
        Some(PUBLIC),
        None,
    )
    .await;
    assert_eq!(out.status, StatusCode::NO_CONTENT);
    assert!(out.cookie("tc_session").unwrap().contains("Max-Age=0"));
    let me = call(&state, Method::GET, "/me", Some(&cookie), None, None).await;
    assert_eq!(me.status, StatusCode::UNAUTHORIZED);

    // Delete removes the account with its stats and sessions.
    let (_, again) = login(&state, "google").await;
    let cookie = session_cookie(&again);
    let user_id = {
        let db = state.auth.as_ref().unwrap().db().lock().unwrap();
        let token = cookie.trim_start_matches("tc_session=");
        let id = db.user_for_session(token, 0).unwrap().unwrap().id;
        assert!(db.stats(id).unwrap().is_some());
        id
    };
    let del = call(
        &state,
        Method::DELETE,
        "/me",
        Some(&cookie),
        Some(PUBLIC),
        None,
    )
    .await;
    assert_eq!(del.status, StatusCode::NO_CONTENT);
    assert!(del.cookie("tc_session").unwrap().contains("Max-Age=0"));
    {
        let db = state.auth.as_ref().unwrap().db().lock().unwrap();
        assert!(db.stats(user_id).unwrap().is_none());
    }
    let me = call(&state, Method::GET, "/me", Some(&cookie), None, None).await;
    assert_eq!(me.status, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn bad_origin_is_403() {
    let (base, _) = fake_provider().await;
    let state = state_with(secrets(Some(PUBLIC), true, true), urls(&base));
    let (_, callback) = login(&state, "google").await;
    let cookie = session_cookie(&callback);
    for origin in [
        None,
        Some("https://evil.example.com"),
        Some("http://game.example.com"),
    ] {
        let r = call(&state, Method::DELETE, "/me", Some(&cookie), origin, None).await;
        assert_eq!(r.status, StatusCode::FORBIDDEN, "{origin:?}");
        let r = call(
            &state,
            Method::POST,
            "/auth/logout",
            Some(&cookie),
            origin,
            None,
        )
        .await;
        assert_eq!(r.status, StatusCode::FORBIDDEN, "{origin:?}");
    }
    // Still logged in after the refused requests.
    let me = call(&state, Method::GET, "/me", Some(&cookie), None, None).await;
    assert_eq!(me.status, StatusCode::OK);

    // Without a public URL, Origin must match the Host header.
    let no_public = state_with(secrets(None, false, true), urls(&base));
    let r = call(
        &no_public,
        Method::POST,
        "/auth/logout",
        None,
        Some("https://evil.example.com"),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::FORBIDDEN);
    let r = call(
        &no_public,
        Method::POST,
        "/auth/logout",
        None,
        Some("https://game.example.com"),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::NO_CONTENT);
}

fn user(id: i64, nickname: &str) -> AuthUser {
    AuthUser {
        id,
        nickname: nickname.into(),
    }
}

struct Peer {
    session: Session,
    rx: tokio::sync::mpsc::Receiver<ServerMsg>,
}

impl Peer {
    async fn next(&mut self) -> ServerMsg {
        tokio::time::timeout(Duration::from_secs(3), self.rx.recv())
            .await
            .expect("room should reply")
            .expect("room should remain alive")
    }
    async fn update(&mut self) -> engine::view::PlayerView {
        loop {
            if let ServerMsg::Update { view, .. } = self.next().await {
                return view;
            }
        }
    }
}

#[tokio::test]
async fn game_records_only_logged_in_seats() {
    let db = Db::open_in_memory([9; 32]).unwrap();
    let a = db.find_or_create_user("google", "a", "A", 0).unwrap();
    let b = db.find_or_create_user("kakao", "b", "B", 0).unwrap();
    let c = db.find_or_create_user("google", "c", "C", 0).unwrap();
    let db = Arc::new(Mutex::new(db));
    let rooms = Rooms::new(TimerConfig::default()).with_db(Some(db.clone()));

    // Seats 0 and 2 are logged in, seats 1 and 3 are guests.
    let users = [Some(user(a, "A")), None, Some(user(b, "B")), None];
    let mut peers = Vec::new();
    let mut code = String::new();
    for (i, user) in users.into_iter().enumerate() {
        let (session, rx) = Session::with_user(rooms.clone(), user);
        let mut peer = Peer { session, rx };
        if i == 0 {
            peer.session
                .send(ClientMsg::CreateRoom {
                    settings: None,
                    nickname: "ignored".into(),
                    length: engine::rules::GameLength::Tonpuu,
                    public: false,
                    apostle: Some(protocol::ApostleChoice {
                        apostle: "클로에".into(),
                        personality: None,
                    }),
                })
                .await;
            let ServerMsg::Joined { code: c, .. } = peer.next().await else {
                panic!("joined")
            };
            code = c;
        } else {
            peer.session
                .send(ClientMsg::JoinRoom {
                    code: code.clone(),
                    nickname: "guest".into(),
                })
                .await;
            assert!(matches!(peer.next().await, ServerMsg::Joined { .. }));
            peer.session
                .send(ClientMsg::ChooseApostle {
                    apostle: "클로에".into(),
                    personality: None,
                })
                .await;
        }
        peers.push(peer);
    }
    peers[0].session.send(ClientMsg::StartGame).await;

    let over = 'game: loop {
        let mut views = Vec::new();
        for p in &mut peers {
            views.push(p.update().await);
        }
        match views.iter().position(|v| !v.legal_actions.is_empty()) {
            Some(i) => {
                let action = choose_with(&views[i], &BotProfile::standard(), Some("클로에"));
                peers[i].session.send(ClientMsg::Act { action }).await;
            }
            None => {
                for p in &mut peers {
                    p.session.send(ClientMsg::NextRound).await;
                }
                loop {
                    match peers[0].next().await {
                        ServerMsg::GameOver { result, .. } => break 'game result,
                        ServerMsg::WallCommit { .. } => break,
                        _ => {}
                    }
                }
            }
        }
    };
    // The game-over message of the final action can also arrive mid-loop; either
    // way the ranks recorded must match the broadcast result.
    let db = db.lock().unwrap();
    let rank = |seat: usize| over.ranks[seat];
    let stats = |id| db.stats(id).unwrap().unwrap();
    for (id, seat) in [(a, 0), (b, 2)] {
        let s = stats(id);
        assert_eq!(s.games, 1);
        assert_eq!(s.rank_sum, i64::from(rank(seat)));
        assert_eq!(s.firsts, i64::from(rank(seat) == 1));
    }
    assert_eq!(
        stats(c).games,
        0,
        "an account outside the game is untouched"
    );
}

#[tokio::test]
async fn finished_game_writes_match_record() {
    use server::db::match_records::RecordFilter;
    let db = Db::open_in_memory([9; 32]).unwrap();
    let a = db.find_or_create_user("google", "a", "A", 0).unwrap();
    let db = Arc::new(Mutex::new(db));
    let rooms = Rooms::new(TimerConfig::default()).with_db(Some(db.clone()));
    let (session, rx) = Session::with_user(rooms.clone(), Some(user(a, "A")));
    let mut peer = Peer { session, rx };
    peer.session
        .send(ClientMsg::CreateRoom {
            settings: None,
            nickname: "ignored".into(),
            length: engine::rules::GameLength::Tonpuu,
            public: false,
            apostle: Some(protocol::ApostleChoice {
                apostle: "클로에".into(),
                personality: None,
            }),
        })
        .await;
    assert!(matches!(peer.next().await, ServerMsg::Joined { .. }));
    peer.session.send(ClientMsg::StartGame).await;
    let over = 'game: loop {
        match peer.next().await {
            ServerMsg::Update { view, .. } if !view.legal_actions.is_empty() => {
                let action = choose_with(&view, &BotProfile::standard(), Some("클로에"));
                peer.session.send(ClientMsg::Act { action }).await;
            }
            ServerMsg::Update { .. } => peer.session.send(ClientMsg::NextRound).await,
            ServerMsg::GameOver { result, .. } => break 'game result,
            _ => {}
        }
    };
    let db = db.lock().unwrap();
    let rows = db
        .match_records(
            a,
            &RecordFilter {
                human_only: false,
                length: None,
            },
        )
        .unwrap();
    assert_eq!(rows.len(), 1);
    let row = &rows[0];
    assert!(!row.human_only);
    assert!(!row.hanchan);
    assert_eq!(row.place, over.ranks[0]);
    assert_eq!(row.apostle.as_deref(), Some("클로에"));
    assert!(row.counters.rounds >= 1);
    let human_only = db
        .match_records(
            a,
            &RecordFilter {
                human_only: true,
                length: None,
            },
        )
        .unwrap();
    assert!(human_only.is_empty());
    assert_eq!(db.match_record_total().unwrap(), 1, "bots write no records");
}

const NONCE: &str = "app-nonce-for-tests";

fn nonce_hash(nonce: &str) -> String {
    use sha2::{Digest, Sha256};
    URL_SAFE_NO_PAD.encode(Sha256::digest(nonce.as_bytes()))
}

/// App flow up to the callback; returns the callback reply.
async fn app_login(state: &AppState, provider: &str, nonce: &str) -> Reply {
    let start = call(
        state,
        Method::GET,
        &format!("/auth/{provider}/start?app={}", nonce_hash(nonce)),
        None,
        None,
        None,
    )
    .await;
    assert_eq!(start.status, StatusCode::FOUND);
    let location = reqwest::Url::parse(start.headers[header::LOCATION].to_str().unwrap()).unwrap();
    let q: std::collections::HashMap<_, _> = location.query_pairs().into_owned().collect();
    assert!(!q.contains_key("app"), "app hash must not go to the provider");
    let cookie = pair(&start.cookie(&format!("tc_oauth_{provider}")).unwrap());
    call(
        state,
        Method::GET,
        &format!("/auth/{provider}/callback?code=thecode&state={}", q["state"]),
        Some(&cookie),
        None,
        None,
    )
    .await
}

fn handoff_code(callback: &Reply) -> String {
    assert_eq!(callback.status, StatusCode::FOUND);
    assert!(callback.cookie("tc_session").is_none());
    let loc = callback.headers[header::LOCATION].to_str().unwrap();
    loc.strip_prefix("trickcal://auth?code=").expect(loc).to_string()
}

async fn complete(state: &AppState, code: &str, nonce: &str) -> Reply {
    call(
        state,
        Method::GET,
        &format!("/auth/app/complete?code={code}&nonce={nonce}"),
        None,
        None,
        None,
    )
    .await
}

#[tokio::test]
async fn app_flow_hands_off_session_once() {
    let (base, _) = fake_provider().await;
    let state = state_with(secrets(Some(PUBLIC), true, true), urls(&base));
    for provider in ["google", "kakao"] {
        let callback = app_login(&state, provider, NONCE).await;
        let code = handoff_code(&callback);
        let ok = complete(&state, &code, NONCE).await;
        assert_eq!(ok.status, StatusCode::FOUND);
        assert_eq!(ok.headers[header::LOCATION], "/");
        let me = call(
            &state,
            Method::GET,
            "/me",
            Some(&session_cookie(&ok)),
            None,
            None,
        )
        .await;
        assert_eq!(me.status, StatusCode::OK);

        let again = complete(&state, &code, NONCE).await;
        assert_eq!(again.headers[header::LOCATION], "/?login=failed");
        assert!(again.cookie("tc_session").is_none());
    }
}

#[tokio::test]
async fn app_flow_rejects_wrong_nonce_and_burns_code() {
    let (base, _) = fake_provider().await;
    let state = state_with(secrets(Some(PUBLIC), true, false), urls(&base));
    let code = handoff_code(&app_login(&state, "google", NONCE).await);
    let bad = complete(&state, &code, "other-nonce").await;
    assert_eq!(bad.headers[header::LOCATION], "/?login=failed");
    assert!(bad.cookie("tc_session").is_none());
    let good = complete(&state, &code, NONCE).await;
    assert_eq!(good.headers[header::LOCATION], "/?login=failed");

    let missing = call(&state, Method::GET, "/auth/app/complete", None, None, None).await;
    assert_eq!(missing.headers[header::LOCATION], "/?login=failed");
}

#[tokio::test]
async fn app_flow_rejects_expired_code() {
    let (base, _) = fake_provider().await;
    let auth = Auth::new(
        Db::open_in_memory([7; 32]).unwrap(),
        secrets(Some(PUBLIC), true, false),
        urls(&base),
    )
    .with_handoff_ttl(Duration::ZERO);
    let state = AppState::default().with_auth(auth);
    let code = handoff_code(&app_login(&state, "google", NONCE).await);
    let r = complete(&state, &code, NONCE).await;
    assert_eq!(r.headers[header::LOCATION], "/?login=failed");
    assert!(r.cookie("tc_session").is_none());
}

#[tokio::test]
async fn app_flow_provider_cancel_returns_error_deeplink() {
    let (base, _) = fake_provider().await;
    let state = state_with(secrets(Some(PUBLIC), true, true), urls(&base));
    for provider in ["google", "kakao"] {
        let start = call(
            &state,
            Method::GET,
            &format!("/auth/{provider}/start?app={}", nonce_hash(NONCE)),
            None,
            None,
            None,
        )
        .await;
        let cookie = pair(&start.cookie(&format!("tc_oauth_{provider}")).unwrap());
        let r = call(
            &state,
            Method::GET,
            &format!("/auth/{provider}/callback?error=access_denied&state=x"),
            Some(&cookie),
            None,
            None,
        )
        .await;
        assert_eq!(r.status, StatusCode::FOUND);
        assert_eq!(r.headers[header::LOCATION], "trickcal://auth?error=1");
        assert!(r.cookie("tc_session").is_none());
    }
}

#[tokio::test]
async fn app_start_rejects_malformed_hash_and_browser_flow_is_unchanged() {
    let (base, _) = fake_provider().await;
    let state = state_with(secrets(Some(PUBLIC), true, true), urls(&base));
    let bad = call(
        &state,
        Method::GET,
        "/auth/google/start?app=short",
        None,
        None,
        None,
    )
    .await;
    assert_eq!(bad.status, StatusCode::BAD_REQUEST);

    // Browser flow: oauth cookie has no app segment; session cookie is set directly.
    let (start, callback) = login(&state, "google").await;
    let oauth = pair(&start.cookie("tc_oauth_google").unwrap());
    assert_eq!(oauth.matches('.').count(), 1);
    let (start, _) = login(&state, "kakao").await;
    assert_eq!(pair(&start.cookie("tc_oauth_kakao").unwrap()).matches('.').count(), 0);
    assert_eq!(callback.status, StatusCode::FOUND);
    assert_eq!(callback.headers[header::LOCATION], "/");
    assert!(callback.cookie("tc_session").is_some());

    // Browser flow without a code stays a plain 400.
    let start = call(&state, Method::GET, "/auth/google/start", None, None, None).await;
    let cookie = pair(&start.cookie("tc_oauth_google").unwrap());
    let r = call(
        &state,
        Method::GET,
        "/auth/google/callback?error=access_denied&state=x",
        Some(&cookie),
        None,
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::BAD_REQUEST);
}
