//! Social login (Google, Kakao), account endpoints and session cookies.
//!
//! Provider tokens are used only inside the callback and dropped; the database
//! keeps only the HMAC account key, the nickname and stats.

use crate::{
    AppState,
    db::{Db, match_records::RecordFilter},
    rooms,
    secrets::Secrets,
};
use axum::{
    Router,
    body::Bytes,
    extract::{Path, Query, State},
    http::{HeaderMap, HeaderValue, Method, StatusCode, header},
    response::{IntoResponse, Response},
    routing::{get, post},
};
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use rand::{TryRng, rngs::SysRng};
use sha2::{Digest, Sha256};
use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

pub type SharedDb = Arc<Mutex<Db>>;

pub const SESSION_COOKIE: &str = "tc_session";
const SESSION_TTL: Duration = Duration::from_secs(30 * 24 * 60 * 60);
const OAUTH_TTL_S: u32 = 600;
const HANDOFF_TTL: Duration = Duration::from_secs(60);
const HANDOFF_MAX: usize = 1024;

/// A finished app login waiting for the app to claim it with its nonce.
struct Handoff {
    token: String,
    app_hash: String,
    deadline: Instant,
}

/// Provider endpoints; injectable so tests can point them at a local fake.
#[derive(Clone, Debug)]
pub struct ProviderUrls {
    pub google_auth: String,
    pub google_token: String,
    pub kakao_auth: String,
    pub kakao_token: String,
    pub kakao_me: String,
}

impl Default for ProviderUrls {
    fn default() -> Self {
        Self {
            google_auth: "https://accounts.google.com/o/oauth2/v2/auth".into(),
            google_token: "https://oauth2.googleapis.com/token".into(),
            kakao_auth: "https://kauth.kakao.com/oauth/authorize".into(),
            kakao_token: "https://kauth.kakao.com/oauth/token".into(),
            kakao_me: "https://kapi.kakao.com/v2/user/me".into(),
        }
    }
}

#[derive(Clone)]
pub struct Auth {
    db: SharedDb,
    secrets: Arc<Secrets>,
    urls: Arc<ProviderUrls>,
    http: reqwest::Client,
    /// One-time app handoffs keyed by the SHA-256 of the code; memory only.
    handoffs: Arc<Mutex<HashMap<String, Handoff>>>,
    handoff_ttl: Duration,
}

impl Auth {
    pub fn new(db: Db, secrets: Secrets, urls: ProviderUrls) -> Self {
        Self {
            db: Arc::new(Mutex::new(db)),
            secrets: Arc::new(secrets),
            urls: Arc::new(urls),
            http: reqwest::Client::builder()
                .timeout(Duration::from_secs(10))
                .build()
                .expect("http client"),
            handoffs: Arc::new(Mutex::new(HashMap::new())),
            handoff_ttl: HANDOFF_TTL,
        }
    }

    /// Overrides the app handoff lifetime (tests).
    pub fn with_handoff_ttl(mut self, ttl: Duration) -> Self {
        self.handoff_ttl = ttl;
        self
    }

    fn store_handoff(&self, code: &str, token: String, app_hash: String) -> bool {
        let Ok(mut map) = self.handoffs.lock() else {
            return false;
        };
        let now = Instant::now();
        map.retain(|_, h| h.deadline > now);
        if map.len() >= HANDOFF_MAX {
            return false;
        }
        map.insert(
            code_key(code),
            Handoff {
                token,
                app_hash,
                deadline: now + self.handoff_ttl,
            },
        );
        true
    }

    /// Consumes a handoff (always, so a wrong nonce burns the code) and returns
    /// the session token only for an unexpired code with the matching nonce.
    fn take_handoff(&self, code: &str, nonce: &str) -> Option<String> {
        let h = self.handoffs.lock().ok()?.remove(&code_key(code))?;
        let expected = URL_SAFE_NO_PAD.encode(Sha256::digest(nonce.as_bytes()));
        (h.deadline > Instant::now() && ct_eq(expected.as_bytes(), h.app_hash.as_bytes()))
            .then_some(h.token)
    }

    pub fn db(&self) -> &SharedDb {
        &self.db
    }

    fn public_url(&self) -> Option<&str> {
        self.secrets
            .public_url
            .as_deref()
            .map(|u| u.trim_end_matches('/'))
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Provider {
    Google,
    Kakao,
}

impl Provider {
    fn parse(name: &str) -> Option<Self> {
        match name {
            "google" => Some(Self::Google),
            "kakao" => Some(Self::Kakao),
            _ => None,
        }
    }
    fn name(self) -> &'static str {
        match self {
            Self::Google => "google",
            Self::Kakao => "kakao",
        }
    }
    fn enabled(self, s: &Secrets) -> bool {
        match self {
            Self::Google => s.google_enabled(),
            Self::Kakao => s.kakao_enabled(),
        }
    }
    fn oauth_cookie(self) -> String {
        format!("tc_oauth_{}", self.name())
    }
}

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/auth/providers", get(providers))
        .route("/auth/{provider}/start", get(start))
        .route("/auth/{provider}/callback", get(callback))
        .route("/auth/app/complete", get(app_complete))
        .route("/auth/logout", post(logout))
        .route("/me", get(me).delete(delete_me))
        .route("/me/nickname", post(set_nickname))
}

fn code_key(code: &str) -> String {
    URL_SAFE_NO_PAD.encode(Sha256::digest(code.as_bytes()))
}

fn ct_eq(a: &[u8], b: &[u8]) -> bool {
    a.len() == b.len() && a.iter().zip(b).fold(0u8, |acc, (x, y)| acc | (x ^ y)) == 0
}

/// `app` is the base64url SHA-256 of the app's nonce: exactly 43 URL-safe chars.
fn valid_app_hash(s: &str) -> bool {
    s.len() == 43 && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

fn found(location: &str) -> Response {
    let mut res = status(StatusCode::FOUND);
    if let Ok(v) = HeaderValue::from_str(location) {
        res.headers_mut().insert(header::LOCATION, v);
    }
    res
}

fn now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs() as i64)
}

fn status(code: StatusCode) -> Response {
    code.into_response()
}

fn random_b64(len: usize) -> Option<String> {
    let mut bytes = vec![0u8; len];
    SysRng.try_fill_bytes(&mut bytes).ok()?;
    Some(URL_SAFE_NO_PAD.encode(bytes))
}

pub(crate) fn cookie_value(headers: &HeaderMap, name: &str) -> Option<String> {
    headers
        .get_all(header::COOKIE)
        .iter()
        .filter_map(|v| v.to_str().ok())
        .flat_map(|v| v.split(';'))
        .filter_map(|pair| pair.trim().split_once('='))
        .find(|(k, _)| *k == name)
        .map(|(_, v)| v.to_string())
}

fn set_cookie(res: &mut Response, value: String) {
    if let Ok(v) = HeaderValue::from_str(&value) {
        res.headers_mut().append(header::SET_COOKIE, v);
    }
}

fn session_cookie(token: &str, max_age: u64) -> String {
    format!("{SESSION_COOKIE}={token}; HttpOnly; Secure; SameSite=Lax; Path=/; Max-Age={max_age}")
}

fn clear_session_cookie() -> String {
    session_cookie("", 0)
}

fn oauth_cookie(provider: Provider, value: &str, max_age: u32) -> String {
    format!(
        "{}={value}; HttpOnly; Secure; SameSite=Lax; Path=/auth; Max-Age={max_age}",
        provider.oauth_cookie()
    )
}

/// The live account for a session cookie, with the raw token.
pub(crate) fn session_user(auth: &Auth, headers: &HeaderMap) -> Option<(String, crate::db::User)> {
    let token = cookie_value(headers, SESSION_COOKIE).filter(|t| !t.is_empty())?;
    let user = auth
        .db
        .lock()
        .ok()?
        .user_for_session(&token, now())
        .ok()??;
    Some((token, user))
}

/// CSRF guard for POST/DELETE. With `TRICKCAL_PUBLIC_URL` configured the
/// `Origin` header must equal that URL's origin; without it, `Origin` must
/// match the request `Host`. A missing `Origin` is refused.
fn origin_ok(auth: &Auth, headers: &HeaderMap) -> bool {
    let Some(origin) = headers.get(header::ORIGIN).and_then(|v| v.to_str().ok()) else {
        return false;
    };
    let origin = origin.trim_end_matches('/');
    if let Some(public) = auth.public_url() {
        return reqwest::Url::parse(public)
            .is_ok_and(|u| u.origin().ascii_serialization() == origin);
    }
    let host = headers.get(header::HOST).and_then(|v| v.to_str().ok());
    match (origin.split_once("://"), host) {
        (Some((_, authority)), Some(host)) => authority == host,
        _ => false,
    }
}

pub(crate) fn guard(
    state: &AppState,
    headers: &HeaderMap,
    method: &Method,
) -> Result<Auth, StatusCode> {
    let auth = state.auth.clone().ok_or(StatusCode::SERVICE_UNAVAILABLE)?;
    if method != Method::GET && !origin_ok(&auth, headers) {
        return Err(StatusCode::FORBIDDEN);
    }
    Ok(auth)
}

async fn providers(State(state): State<AppState>) -> Response {
    let secrets = state.auth.as_ref().map(|a| &*a.secrets);
    let on = |p: Provider| secrets.is_some_and(|s| p.enabled(s));
    axum::Json(serde_json::json!({
        "google": on(Provider::Google),
        "kakao": on(Provider::Kakao),
    }))
    .into_response()
}

fn redirect_uri(auth: &Auth, provider: Provider) -> Option<String> {
    Some(format!(
        "{}/auth/{}/callback",
        auth.public_url()?,
        provider.name()
    ))
}

async fn start(
    State(state): State<AppState>,
    Path(name): Path<String>,
    Query(query): Query<HashMap<String, String>>,
) -> Response {
    let Some(auth) = state.auth.clone() else {
        return status(StatusCode::SERVICE_UNAVAILABLE);
    };
    let Some(provider) = Provider::parse(&name).filter(|p| p.enabled(&auth.secrets)) else {
        return status(StatusCode::NOT_FOUND);
    };
    let Some(redirect) = redirect_uri(&auth, provider) else {
        return status(StatusCode::SERVICE_UNAVAILABLE);
    };
    let (Some(oauth_state), Some(verifier)) = (random_b64(16), random_b64(32)) else {
        return status(StatusCode::INTERNAL_SERVER_ERROR);
    };
    let app_hash = match query.get("app") {
        Some(h) if valid_app_hash(h) => Some(h.as_str()),
        Some(_) => return status(StatusCode::BAD_REQUEST),
        None => None,
    };
    let (base, client_id, mut cookie) = match provider {
        Provider::Google => (
            &auth.urls.google_auth,
            auth.secrets.google_client_id.clone().unwrap_or_default(),
            format!("{oauth_state}.{verifier}"),
        ),
        Provider::Kakao => (
            &auth.urls.kakao_auth,
            auth.secrets.kakao_rest_key.clone().unwrap_or_default(),
            oauth_state.clone(),
        ),
    };
    if let Some(h) = app_hash {
        // state.verifier.apphash (Kakao ignores the verifier).
        cookie = match provider {
            Provider::Google => format!("{cookie}.{h}"),
            Provider::Kakao => format!("{cookie}.{verifier}.{h}"),
        };
    }
    let Ok(mut url) = reqwest::Url::parse(base) else {
        return status(StatusCode::INTERNAL_SERVER_ERROR);
    };
    {
        let mut q = url.query_pairs_mut();
        q.append_pair("response_type", "code")
            .append_pair("client_id", &client_id)
            .append_pair("redirect_uri", &redirect)
            .append_pair("state", &oauth_state);
        if provider == Provider::Google {
            let challenge = URL_SAFE_NO_PAD.encode(Sha256::digest(verifier.as_bytes()));
            q.append_pair("scope", "openid")
                .append_pair("code_challenge", &challenge)
                .append_pair("code_challenge_method", "S256");
        }
    }
    let mut res = status(StatusCode::FOUND);
    if let Ok(v) = HeaderValue::from_str(url.as_str()) {
        res.headers_mut().insert(header::LOCATION, v);
    }
    set_cookie(&mut res, oauth_cookie(provider, &cookie, OAUTH_TTL_S));
    res
}

async fn callback(
    State(state): State<AppState>,
    Path(name): Path<String>,
    Query(query): Query<HashMap<String, String>>,
    headers: HeaderMap,
) -> Response {
    let Some(auth) = state.auth.clone() else {
        return status(StatusCode::SERVICE_UNAVAILABLE);
    };
    let Some(provider) = Provider::parse(&name).filter(|p| p.enabled(&auth.secrets)) else {
        return status(StatusCode::NOT_FOUND);
    };
    let Some(redirect) = redirect_uri(&auth, provider) else {
        return status(StatusCode::SERVICE_UNAVAILABLE);
    };
    let Some(cookie) = cookie_value(&headers, &provider.oauth_cookie()) else {
        return status(StatusCode::BAD_REQUEST);
    };
    let mut parts = cookie.splitn(3, '.');
    let expected_state = parts.next().unwrap_or_default();
    let verifier = parts.next();
    let app_hash = parts.next().filter(|h| valid_app_hash(h));
    let fail = |code: StatusCode| match app_hash {
        Some(_) => {
            let mut res = found("trickcal://auth?error=1");
            set_cookie(&mut res, oauth_cookie(provider, "", 0));
            res
        }
        None => status(code),
    };
    let (Some(state_param), Some(code)) = (query.get("state"), query.get("code")) else {
        return fail(StatusCode::BAD_REQUEST);
    };
    if expected_state.is_empty() || expected_state != state_param {
        return status(StatusCode::BAD_REQUEST);
    }
    let Ok(provider_user) = exchange(&auth, provider, code, &redirect, verifier).await else {
        return fail(StatusCode::BAD_GATEWAY);
    };
    let nickname = format!("손님{:04}", rand::random_range(0..10_000u32));
    let token = {
        let Ok(db) = auth.db.lock() else {
            return status(StatusCode::INTERNAL_SERVER_ERROR);
        };
        let now = now();
        db.find_or_create_user(provider.name(), &provider_user, &nickname, now)
            .and_then(|id| db.create_session(id, SESSION_TTL, now))
    };
    let Ok(token) = token else {
        return status(StatusCode::INTERNAL_SERVER_ERROR);
    };
    if let Some(app_hash) = app_hash {
        let Some(handoff) = random_b64(32) else {
            return fail(StatusCode::INTERNAL_SERVER_ERROR);
        };
        if !auth.store_handoff(&handoff, token, app_hash.to_string()) {
            return fail(StatusCode::INTERNAL_SERVER_ERROR);
        }
        let mut res = found(&format!("trickcal://auth?code={handoff}"));
        set_cookie(&mut res, oauth_cookie(provider, "", 0));
        return res;
    }
    let mut res = status(StatusCode::FOUND);
    res.headers_mut()
        .insert(header::LOCATION, HeaderValue::from_static("/"));
    set_cookie(&mut res, session_cookie(&token, SESSION_TTL.as_secs()));
    set_cookie(&mut res, oauth_cookie(provider, "", 0));
    res
}

/// Claims an app handoff: needs both the one-time code and the app's nonce.
async fn app_complete(
    State(state): State<AppState>,
    Query(query): Query<HashMap<String, String>>,
) -> Response {
    let Some(auth) = state.auth.clone() else {
        return status(StatusCode::SERVICE_UNAVAILABLE);
    };
    let token = match (query.get("code"), query.get("nonce")) {
        (Some(code), Some(nonce)) => auth.take_handoff(code, nonce),
        _ => None,
    };
    let Some(token) = token else {
        return found("/?login=failed");
    };
    let mut res = found("/");
    set_cookie(&mut res, session_cookie(&token, SESSION_TTL.as_secs()));
    res
}

/// Trades the code for the provider's user id. Tokens never leave this function.
async fn exchange(
    auth: &Auth,
    provider: Provider,
    code: &str,
    redirect: &str,
    verifier: Option<&str>,
) -> Result<String, ()> {
    let s = &auth.secrets;
    match provider {
        Provider::Google => {
            let form = [
                ("grant_type", "authorization_code"),
                ("code", code),
                ("redirect_uri", redirect),
                (
                    "client_id",
                    s.google_client_id.as_deref().unwrap_or_default(),
                ),
                (
                    "client_secret",
                    s.google_client_secret.as_deref().unwrap_or_default(),
                ),
                ("code_verifier", verifier.ok_or(())?),
            ];
            let body = post_form(auth, &auth.urls.google_token, &form).await?;
            // Received directly from Google's token endpoint over TLS, so the
            // signature is not checked; only the subject is read.
            let payload = body["id_token"]
                .as_str()
                .and_then(|t| t.split('.').nth(1))
                .and_then(|p| URL_SAFE_NO_PAD.decode(p).ok())
                .and_then(|b| serde_json::from_slice::<serde_json::Value>(&b).ok())
                .ok_or(())?;
            payload["sub"].as_str().map(String::from).ok_or(())
        }
        Provider::Kakao => {
            let rest_key = s.kakao_rest_key.as_deref().unwrap_or_default();
            let mut form = vec![
                ("grant_type", "authorization_code"),
                ("client_id", rest_key),
                ("redirect_uri", redirect),
                ("code", code),
            ];
            if let Some(secret) = s.kakao_client_secret.as_deref() {
                form.push(("client_secret", secret));
            }
            let body = post_form(auth, &auth.urls.kakao_token, &form).await?;
            let access = body["access_token"].as_str().ok_or(())?;
            let me: serde_json::Value = auth
                .http
                .get(&auth.urls.kakao_me)
                .bearer_auth(access)
                .send()
                .await
                .map_err(|_| ())?
                .error_for_status()
                .map_err(|_| ())?
                .json()
                .await
                .map_err(|_| ())?;
            match &me["id"] {
                serde_json::Value::Number(n) => Ok(n.to_string()),
                serde_json::Value::String(s) => Ok(s.clone()),
                _ => Err(()),
            }
        }
    }
}

async fn post_form(auth: &Auth, url: &str, form: &[(&str, &str)]) -> Result<serde_json::Value, ()> {
    auth.http
        .post(url)
        .form(form)
        .send()
        .await
        .map_err(|_| ())?
        .error_for_status()
        .map_err(|_| ())?
        .json()
        .await
        .map_err(|_| ())
}

async fn logout(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let auth = match guard(&state, &headers, &Method::POST) {
        Ok(a) => a,
        Err(code) => return status(code),
    };
    if let Some(token) = cookie_value(&headers, SESSION_COOKIE)
        && let Ok(db) = auth.db.lock()
    {
        let _ = db.delete_session(&token);
    }
    let mut res = status(StatusCode::NO_CONTENT);
    set_cookie(&mut res, clear_session_cookie());
    res
}

async fn me(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let Some(auth) = state.auth.clone() else {
        return status(StatusCode::SERVICE_UNAVAILABLE);
    };
    let Some((_, user)) = session_user(&auth, &headers) else {
        return status(StatusCode::UNAUTHORIZED);
    };
    let filter = RecordFilter {
        human_only: false,
        length: None,
    };
    let records = auth
        .db
        .lock()
        .ok()
        .and_then(|db| db.match_records(user.id, &filter).ok())
        .unwrap_or_default();
    let games = records.len() as i64;
    let firsts = records.iter().filter(|r| r.place == 1).count() as i64;
    let rank_sum: i64 = records.iter().map(|r| i64::from(r.place)).sum();
    axum::Json(serde_json::json!({
        "nickname": user.nickname,
        "stats": { "games": games, "firsts": firsts, "rank_sum": rank_sum },
    }))
    .into_response()
}

async fn set_nickname(State(state): State<AppState>, headers: HeaderMap, body: Bytes) -> Response {
    let auth = match guard(&state, &headers, &Method::POST) {
        Ok(a) => a,
        Err(code) => return status(code),
    };
    let Some((_, user)) = session_user(&auth, &headers) else {
        return status(StatusCode::UNAUTHORIZED);
    };
    let nickname = serde_json::from_slice::<serde_json::Value>(&body)
        .ok()
        .and_then(|v| v["nickname"].as_str().map(String::from))
        .and_then(|n| rooms::nickname_checked(n).ok());
    let Some(nickname) = nickname else {
        return status(StatusCode::BAD_REQUEST);
    };
    match auth.db.lock().map(|db| db.set_nickname(user.id, &nickname)) {
        Ok(Ok(())) => status(StatusCode::NO_CONTENT),
        _ => status(StatusCode::INTERNAL_SERVER_ERROR),
    }
}

async fn delete_me(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let auth = match guard(&state, &headers, &Method::DELETE) {
        Ok(a) => a,
        Err(code) => return status(code),
    };
    let Some((_, user)) = session_user(&auth, &headers) else {
        return status(StatusCode::UNAUTHORIZED);
    };
    match auth.db.lock().map(|db| db.delete_user(user.id)) {
        Ok(Ok(())) => {
            let mut res = status(StatusCode::NO_CONTENT);
            set_cookie(&mut res, clear_session_cookie());
            res
        }
        _ => status(StatusCode::INTERNAL_SERVER_ERROR),
    }
}
