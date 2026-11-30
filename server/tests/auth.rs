use axum::{
    Json, Router,
    extract::{Form, State},
    http::{HeaderMap, StatusCode},
    routing::{get, post},
};
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD as B64};
use reqwest::{Client, Method, Response, header};
use server::{
    AppState, app,
    auth::{Auth, Endpoints, hash_token},
    db::Db,
    secrets::Secrets,
};
use sha2::{Digest, Sha256};
use std::{
    collections::HashMap,
    sync::{
        Arc, Mutex,
        atomic::{AtomicUsize, Ordering},
    },
};

const DEFAULT_URL: &str = "https://game.example.com";
static COUNTER: AtomicUsize = AtomicUsize::new(0);

type Verifiers = Arc<Mutex<Vec<String>>>;

/// Fake provider. The authorization code is `code-<provider user id>`.
async fn fake_provider(verifiers: Verifiers) -> String {
    async fn google_token(
        State(v): State<Verifiers>,
        Form(f): Form<HashMap<String, String>>,
    ) -> Result<Json<serde_json::Value>, StatusCode> {
        if f.get("client_secret").map(String::as_str) != Some("gsecret")
            || f.get("client_id").map(String::as_str) != Some("gid")
        {
            return Err(StatusCode::UNAUTHORIZED);
        }
        v.lock().unwrap().push(f["code_verifier"].clone());
        let id = f["code"]
            .strip_prefix("code-")
            .ok_or(StatusCode::BAD_REQUEST)?;
        let payload = B64.encode(serde_json::json!({ "sub": id }).to_string());
        Ok(Json(
            serde_json::json!({ "id_token": format!("h.{payload}.s"), "access_token": "ignored" }),
        ))
    }
    async fn kakao_token(
        State(v): State<Verifiers>,
        Form(f): Form<HashMap<String, String>>,
    ) -> Result<Json<serde_json::Value>, StatusCode> {
        if f.get("client_secret").map(String::as_str) != Some("ksecret")
            || f.get("client_id").map(String::as_str) != Some("kid")
        {
            return Err(StatusCode::UNAUTHORIZED);
        }
        v.lock().unwrap().push(f["code_verifier"].clone());
        let id = f["code"]
            .strip_prefix("code-")
            .ok_or(StatusCode::BAD_REQUEST)?;
        Ok(Json(
            serde_json::json!({ "access_token": format!("tok-{id}") }),
        ))
    }
    async fn kakao_me(headers: HeaderMap) -> Result<Json<serde_json::Value>, StatusCode> {
        let auth = headers
            .get("authorization")
            .and_then(|h| h.to_str().ok())
            .ok_or(StatusCode::UNAUTHORIZED)?;
        let id: i64 = auth
            .strip_prefix("Bearer tok-")
            .and_then(|s| s.parse().ok())
            .ok_or(StatusCode::UNAUTHORIZED)?;
        Ok(Json(serde_json::json!({ "id": id })))
    }
    let router = Router::new()
        .route("/google/auth", get(|| async { "auth" }))
        .route("/google/token", post(google_token))
        .route("/kakao/token", post(kakao_token))
        .route("/kakao/me", get(kakao_me))
        .with_state(verifiers);
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(axum::serve(listener, router).into_future());
    format!("http://{addr}")
}

struct Harness {
    base: String,
    client: Client,
    db: Arc<Mutex<Db>>,
    verifiers: Verifiers,
}

fn secrets(google: bool, kakao: bool, urls: &[&str]) -> Secrets {
    Secrets {
        google_client_id: google.then(|| "gid".to_string()),
        google_client_secret: google.then(|| "gsecret".to_string()),
        kakao_rest_key: kakao.then(|| "kid".to_string()),
        kakao_client_secret: kakao.then(|| "ksecret".to_string()),
        public_urls: urls.iter().map(|s| s.to_string()).collect(),
        ..Default::default()
    }
}

fn temp_db() -> Arc<Mutex<Db>> {
    let dir = std::env::temp_dir().join(format!(
        "trickcal-auth-it-{}-{}",
        std::process::id(),
        COUNTER.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    Arc::new(Mutex::new(Db::open(&dir.join("t.db")).unwrap()))
}

async fn harness_with(secrets: Secrets) -> Harness {
    let db = temp_db();
    let verifiers: Verifiers = Arc::default();
    let provider = fake_provider(verifiers.clone()).await;
    let mut auth = Auth::new(secrets, [7u8; 32], db.clone());
    auth.endpoints = Endpoints::default();
    auth.endpoints.google.auth = format!("{provider}/google/auth");
    auth.endpoints.google.token = format!("{provider}/google/token");
    auth.endpoints.kakao.auth = format!("{provider}/kakao/auth");
    auth.endpoints.kakao.token = format!("{provider}/kakao/token");
    auth.endpoints.kakao.userinfo = format!("{provider}/kakao/me");
    serve(AppState::default().with_auth(auth), db, verifiers).await
}

async fn serve(state: AppState, db: Arc<Mutex<Db>>, verifiers: Verifiers) -> Harness {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(axum::serve(listener, app(state)).into_future());
    Harness {
        base: format!("http://{addr}"),
        client: Client::builder()
            .redirect(reqwest::redirect::Policy::none())
            .build()
            .unwrap(),
        db,
        verifiers,
    }
}

async fn harness() -> Harness {
    harness_with(secrets(true, true, &[DEFAULT_URL])).await
}

fn set_cookies(res: &Response) -> HashMap<String, String> {
    res.headers()
        .get_all(header::SET_COOKIE)
        .iter()
        .map(|c| {
            let first = c.to_str().unwrap().split(';').next().unwrap();
            let (k, v) = first.split_once('=').unwrap();
            (k.to_string(), v.to_string())
        })
        .collect()
}

fn location(res: &Response) -> reqwest::Url {
    reqwest::Url::parse(res.headers()[header::LOCATION].to_str().unwrap()).unwrap()
}

impl Harness {
    fn req(&self, m: Method, path: &str) -> reqwest::RequestBuilder {
        self.client.request(m, format!("{}{path}", self.base))
    }

    /// Runs /start and returns (oauth state, state cookie, redirect_uri, challenge).
    async fn start(&self, provider: &str, host: Option<&str>) -> (String, String, String, String) {
        let mut r = self.req(Method::GET, &format!("/auth/{provider}/start"));
        if let Some(h) = host {
            r = r.header(header::HOST, h);
        }
        let res = r.send().await.unwrap();
        assert_eq!(res.status(), StatusCode::FOUND);
        let cookie = set_cookies(&res)
            .remove(&format!("tc_oauth_{provider}"))
            .unwrap();
        let raw = res
            .headers()
            .get_all(header::SET_COOKIE)
            .iter()
            .next()
            .unwrap()
            .to_str()
            .unwrap()
            .to_string();
        for flag in ["HttpOnly", "Secure", "SameSite=Lax", "Max-Age=600"] {
            assert!(raw.contains(flag), "{raw}");
        }
        let q: HashMap<_, _> = location(&res).query_pairs().into_owned().collect();
        assert_eq!(q["code_challenge_method"], "S256");
        (
            q["state"].clone(),
            cookie,
            q["redirect_uri"].clone(),
            q["code_challenge"].clone(),
        )
    }

    async fn callback(
        &self,
        provider: &str,
        host: Option<&str>,
        state: &str,
        cookie: &str,
        code: &str,
    ) -> Response {
        let mut r = self
            .req(
                Method::GET,
                &format!("/auth/{provider}/callback?code={code}&state={state}"),
            )
            .header(header::COOKIE, format!("tc_oauth_{provider}={cookie}"));
        if let Some(h) = host {
            r = r.header(header::HOST, h);
        }
        r.send().await.unwrap()
    }

    /// Full login; returns (session token, challenge, verifier used by the token call).
    async fn login(&self, provider: &str, id: &str) -> (String, String) {
        let (state, cookie, _, challenge) = self.start(provider, None).await;
        let res = self
            .callback(provider, None, &state, &cookie, &format!("code-{id}"))
            .await;
        assert_eq!(res.status(), StatusCode::FOUND);
        assert_eq!(res.headers()[header::LOCATION], "/");
        let mut cookies = set_cookies(&res);
        assert_eq!(cookies[&format!("tc_oauth_{provider}")], "");
        let token = cookies.remove("tc_session").unwrap();
        let raw: Vec<_> = res
            .headers()
            .get_all(header::SET_COOKIE)
            .iter()
            .map(|c| c.to_str().unwrap().to_string())
            .filter(|c| c.starts_with("tc_session="))
            .collect();
        for flag in [
            "HttpOnly",
            "Secure",
            "SameSite=Lax",
            "Path=/",
            "Max-Age=2592000",
        ] {
            assert!(raw[0].contains(flag), "{}", raw[0]);
        }
        assert_eq!(B64.decode(&token).unwrap().len(), 32);
        let verifier = self.verifiers.lock().unwrap().last().unwrap().clone();
        assert_eq!(B64.encode(Sha256::digest(verifier.as_bytes())), challenge);
        (token, challenge)
    }

    async fn me(&self, token: &str) -> Response {
        self.req(Method::GET, "/me")
            .header(header::COOKIE, format!("tc_session={token}"))
            .send()
            .await
            .unwrap()
    }

    async fn me_id(&self, token: &str) -> i64 {
        let res = self.me(token).await;
        assert_eq!(res.status(), StatusCode::OK);
        let j: serde_json::Value = res.json().await.unwrap();
        assert_eq!(j["stats"]["games"], 0);
        assert_eq!(j["stats"]["firsts"], 0);
        assert_eq!(j["stats"]["rank_sum"], 0);
        j["id"].as_i64().unwrap()
    }

    fn users(&self) -> i64 {
        self.db.lock().unwrap().user_count().unwrap()
    }
}

#[tokio::test]
async fn google_full_flow() {
    let h = harness().await;
    let (state, _, redirect_uri, _) = h.start("google", None).await;
    assert!(!state.is_empty());
    assert_eq!(redirect_uri, format!("{DEFAULT_URL}/auth/google/callback"));
    let res = h
        .req(Method::GET, "/auth/google/start")
        .send()
        .await
        .unwrap();
    let q: HashMap<_, _> = location(&res).query_pairs().into_owned().collect();
    assert_eq!(q["scope"], "openid");
    assert_eq!(q["client_id"], "gid");
    let (token, _) = h.login("google", "g-100").await;
    h.me_id(&token).await;
}

#[tokio::test]
async fn kakao_full_flow() {
    let h = harness().await;
    let res = h
        .req(Method::GET, "/auth/kakao/start")
        .send()
        .await
        .unwrap();
    let q: HashMap<_, _> = location(&res).query_pairs().into_owned().collect();
    assert!(!q.contains_key("scope"));
    let (token, _) = h.login("kakao", "555").await;
    h.me_id(&token).await;
}

#[tokio::test]
async fn state_mismatch_is_rejected_and_creates_no_user() {
    let h = harness().await;
    let (_, cookie, _, _) = h.start("google", None).await;
    let res = h
        .callback("google", None, "wrong-state", &cookie, "code-1")
        .await;
    assert_eq!(res.status(), StatusCode::BAD_REQUEST);
    assert!(!set_cookies(&res).contains_key("tc_session"));
    assert_eq!(h.users(), 0);
    // No state cookie at all.
    let res = h
        .req(Method::GET, "/auth/google/callback?code=code-1&state=x")
        .send()
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::BAD_REQUEST);
    assert_eq!(h.users(), 0);
}

#[tokio::test]
async fn callback_on_different_base_url_is_rejected() {
    let h = harness_with(secrets(
        true,
        true,
        &["https://a.example.com", "https://b.example.com"],
    ))
    .await;
    let (state, cookie, redirect_uri, _) = h.start("google", Some("a.example.com")).await;
    assert_eq!(redirect_uri, "https://a.example.com/auth/google/callback");
    let res = h
        .callback("google", Some("b.example.com"), &state, &cookie, "code-9")
        .await;
    assert_eq!(res.status(), StatusCode::BAD_REQUEST);
    assert_eq!(h.users(), 0);
    let res = h
        .callback(
            "google",
            Some("a.example.com:443"),
            &state,
            &cookie,
            "code-9",
        )
        .await;
    assert_eq!(res.status(), StatusCode::FOUND);
    assert_eq!(h.users(), 1);
}

#[tokio::test]
async fn host_selects_listed_url_and_unlisted_uses_default() {
    let h = harness_with(secrets(
        true,
        false,
        &["https://a.example.com", "https://b.example.com"],
    ))
    .await;
    let (_, _, uri, _) = h.start("google", Some("b.example.com")).await;
    assert_eq!(uri, "https://b.example.com/auth/google/callback");
    let (_, _, uri, _) = h.start("google", Some("evil.example.net")).await;
    assert_eq!(uri, "https://a.example.com/auth/google/callback");
    let (_, _, uri, _) = h.start("google", None).await;
    assert_eq!(uri, "https://a.example.com/auth/google/callback");
}

#[tokio::test]
async fn same_provider_id_twice_is_same_user() {
    let h = harness().await;
    let (t1, _) = h.login("google", "777").await;
    let (t2, _) = h.login("google", "777").await;
    assert_ne!(t1, t2);
    assert_eq!(h.me_id(&t1).await, h.me_id(&t2).await);
    assert_eq!(h.users(), 1);
    let (t3, _) = h.login("kakao", "777").await;
    assert_ne!(h.me_id(&t1).await, h.me_id(&t3).await);
}

#[tokio::test]
async fn me_requires_session_and_expired_session_is_401_and_deleted() {
    let h = harness().await;
    assert_eq!(
        h.req(Method::GET, "/me").send().await.unwrap().status(),
        StatusCode::UNAUTHORIZED
    );
    assert_eq!(h.me("bogus").await.status(), StatusCode::UNAUTHORIZED);

    let uid =
        h.db.lock()
            .unwrap()
            .find_or_create_user("google", "exp", &[7u8; 32])
            .unwrap();
    let token = "expired-token";
    let hash = hash_token(token);
    h.db.lock().unwrap().create_session(&hash, uid, 1).unwrap();
    assert_eq!(h.me(token).await.status(), StatusCode::UNAUTHORIZED);
    assert!(h.db.lock().unwrap().session(&hash).unwrap().is_none());
}

#[tokio::test]
async fn origin_missing_or_foreign_is_403() {
    let h = harness().await;
    let (token, _) = h.login("google", "o").await;
    let cookie = format!("tc_session={token}");
    for (m, path) in [
        (Method::POST, "/auth/logout"),
        (Method::POST, "/me/nickname"),
        (Method::DELETE, "/me"),
    ] {
        let none = h
            .req(m.clone(), path)
            .header(header::COOKIE, &cookie)
            .json(&serde_json::json!({ "nickname": "x" }))
            .send()
            .await
            .unwrap();
        assert_eq!(none.status(), StatusCode::FORBIDDEN, "{path}");
        let foreign = h
            .req(m, path)
            .header(header::COOKIE, &cookie)
            .header(header::ORIGIN, "https://evil.example.net")
            .json(&serde_json::json!({ "nickname": "x" }))
            .send()
            .await
            .unwrap();
        assert_eq!(foreign.status(), StatusCode::FORBIDDEN, "{path}");
    }
    assert_eq!(h.me(&token).await.status(), StatusCode::OK);
}

#[tokio::test]
async fn nickname_logout_and_delete_account() {
    let h = harness().await;
    let (token, _) = h.login("google", "acct").await;
    let cookie = format!("tc_session={token}");
    let post = |nick: &str| {
        h.req(Method::POST, "/me/nickname")
            .header(header::COOKIE, &cookie)
            .header(header::ORIGIN, DEFAULT_URL)
            .json(&serde_json::json!({ "nickname": nick }))
            .send()
    };
    assert_eq!(post("<b>").await.unwrap().status(), StatusCode::BAD_REQUEST);
    assert_eq!(post("   ").await.unwrap().status(), StatusCode::BAD_REQUEST);
    assert_eq!(post(" 트릭 ").await.unwrap().status(), StatusCode::OK);
    let j: serde_json::Value = h.me(&token).await.json().await.unwrap();
    assert_eq!(j["nickname"], "트릭");

    // Logout drops only the session; the user stays.
    let res = h
        .req(Method::POST, "/auth/logout")
        .header(header::COOKIE, &cookie)
        .header(header::ORIGIN, format!("{DEFAULT_URL}/"))
        .send()
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::NO_CONTENT);
    assert_eq!(set_cookies(&res)["tc_session"], "");
    assert_eq!(h.me(&token).await.status(), StatusCode::UNAUTHORIZED);
    assert_eq!(h.users(), 1);

    // Delete removes the user.
    let (token, _) = h.login("google", "acct").await;
    let res = h
        .req(Method::DELETE, "/me")
        .header(header::COOKIE, format!("tc_session={token}"))
        .header(header::ORIGIN, DEFAULT_URL)
        .send()
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::NO_CONTENT);
    assert_eq!(set_cookies(&res)["tc_session"], "");
    assert_eq!(h.users(), 0);
    assert_eq!(h.me(&token).await.status(), StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn disabled_provider_is_404_and_providers_endpoint_reports_it() {
    let h = harness_with(secrets(true, false, &[DEFAULT_URL])).await;
    let res = h
        .req(Method::GET, "/auth/kakao/start")
        .send()
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::NOT_FOUND);
    let res = h
        .req(Method::GET, "/auth/kakao/callback?code=c&state=s")
        .send()
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::NOT_FOUND);
    assert_eq!(
        h.req(Method::GET, "/auth/google/start")
            .send()
            .await
            .unwrap()
            .status(),
        StatusCode::FOUND
    );
    let j: serde_json::Value = h
        .req(Method::GET, "/auth/providers")
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(j, serde_json::json!({ "google": true, "kakao": false }));
}

#[tokio::test]
async fn without_auth_routes_are_404_and_existing_routes_work() {
    let h = serve(AppState::default(), temp_db(), Arc::default()).await;
    for (m, p) in [
        (Method::GET, "/auth/providers"),
        (Method::GET, "/auth/google/start"),
        (Method::GET, "/me"),
        (Method::DELETE, "/me"),
        (Method::POST, "/auth/logout"),
    ] {
        let res = h.req(m, p).send().await.unwrap();
        assert_eq!(res.status(), StatusCode::NOT_FOUND, "{p}");
    }
    let res = h.req(Method::GET, "/health").send().await.unwrap();
    assert_eq!(res.text().await.unwrap(), "ok");
    let res = h.req(Method::GET, "/admin/stats").send().await.unwrap();
    assert_eq!(res.status(), StatusCode::OK);
}
