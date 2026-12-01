//! Optional social login (Google, Kakao), sessions and the `/me` account routes.
//! Provider tokens are used once inside the callback and never stored or logged.

use crate::{AppState, db::Db, secrets::Secrets};
use axum::{
    Json,
    extract::{Path, Query, State},
    http::{HeaderMap, HeaderValue, StatusCode, header},
    response::{IntoResponse, Response},
};
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD as B64};
use rand::RngExt;
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::{
    sync::{Arc, Mutex, MutexGuard},
    time::{Duration, SystemTime, UNIX_EPOCH},
};

const SESSION_COOKIE: &str = "tc_session";
const SESSION_SECS: i64 = 30 * 24 * 3600;
const STATE_SECS: i64 = 10 * 60;

#[derive(Debug, Clone)]
pub struct ProviderEndpoints {
    pub auth: String,
    pub token: String,
    pub userinfo: String,
}

#[derive(Debug, Clone)]
pub struct Endpoints {
    pub google: ProviderEndpoints,
    pub kakao: ProviderEndpoints,
}

impl Default for Endpoints {
    fn default() -> Self {
        Self {
            google: ProviderEndpoints {
                auth: "https://accounts.google.com/o/oauth2/v2/auth".into(),
                token: "https://oauth2.googleapis.com/token".into(),
                userinfo: String::new(),
            },
            kakao: ProviderEndpoints {
                auth: "https://kauth.kakao.com/oauth/authorize".into(),
                token: "https://kauth.kakao.com/oauth/token".into(),
                userinfo: "https://kapi.kakao.com/v2/user/me".into(),
            },
        }
    }
}

pub struct Auth {
    pub secrets: Secrets,
    pub db: Arc<Mutex<Db>>,
    pub endpoints: Endpoints,
    hmac_key: [u8; 32],
    http: reqwest::Client,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Provider {
    Google,
    Kakao,
}

impl Provider {
    fn parse(s: &str) -> Option<Self> {
        match s {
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
}

fn now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

pub fn hash_token(token: &str) -> [u8; 32] {
    Sha256::digest(token.as_bytes()).into()
}

fn random_b64(bytes: usize) -> String {
    let mut buf = vec![0u8; bytes];
    rand::rng().fill(&mut buf[..]);
    B64.encode(buf)
}

/// Trimmed, 1-12 Unicode scalars, no control characters, none of `<>&"'`.
pub fn validate_nickname(raw: &str) -> Option<String> {
    let s = raw.trim();
    let n = s.chars().count();
    let ok = (1..=12).contains(&n)
        && !s
            .chars()
            .any(|c| c.is_control() || matches!(c, '<' | '>' | '&' | '"' | '\''));
    ok.then(|| s.to_string())
}

/// `https://host[:port]` -> `host` (lowercase), no port.
fn host_of_url(url: &str) -> String {
    let rest = url.strip_prefix("https://").unwrap_or(url);
    strip_port(rest)
}

fn strip_port(hostport: &str) -> String {
    let h = if let Some(rest) = hostport.strip_prefix('[') {
        rest.split(']').next().unwrap_or("")
    } else {
        hostport.split(':').next().unwrap_or("")
    };
    h.to_ascii_lowercase()
}

fn bad(status: StatusCode) -> Response {
    status.into_response()
}

fn cookie_value(headers: &HeaderMap, name: &str) -> Option<String> {
    for h in headers.get_all(header::COOKIE) {
        let Ok(h) = h.to_str() else { continue };
        for part in h.split(';') {
            if let Some((k, v)) = part.trim().split_once('=')
                && k == name
            {
                return Some(v.to_string());
            }
        }
    }
    None
}

fn set_cookie(res: &mut Response, name: &str, value: &str, max_age: i64) {
    let c = format!("{name}={value}; HttpOnly; Secure; SameSite=Lax; Path=/; Max-Age={max_age}");
    res.headers_mut().append(
        header::SET_COOKIE,
        HeaderValue::from_str(&c).expect("cookie is ascii"),
    );
}

fn redirect(to: &str) -> Response {
    let mut res = StatusCode::FOUND.into_response();
    res.headers_mut().insert(
        header::LOCATION,
        HeaderValue::from_str(to).expect("redirect target is ascii"),
    );
    res
}

#[derive(Deserialize)]
struct TokenReply {
    id_token: Option<String>,
    access_token: Option<String>,
}

impl Auth {
    pub fn new(secrets: Secrets, hmac_key: [u8; 32], db: Arc<Mutex<Db>>) -> Self {
        Self {
            secrets,
            db,
            endpoints: Endpoints::default(),
            hmac_key,
            http: reqwest::Client::builder()
                .redirect(reqwest::redirect::Policy::none())
                .timeout(Duration::from_secs(10))
                .build()
                .expect("reqwest client"),
        }
    }

    fn db(&self) -> MutexGuard<'_, Db> {
        self.db.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn enabled(&self, p: Provider) -> bool {
        self.secrets.default_public_url().is_some()
            && match p {
                Provider::Google => self.secrets.google_enabled(),
                Provider::Kakao => self.secrets.kakao_enabled(),
            }
    }

    /// Base URL for redirect_uri: the listed URL whose host matches the request
    /// Host, else the default. Never derived from an unlisted Host.
    fn base_for(&self, headers: &HeaderMap) -> Option<String> {
        let default = self.secrets.default_public_url()?;
        let host = headers
            .get(header::HOST)
            .and_then(|h| h.to_str().ok())
            .map(strip_port);
        let matched = host.and_then(|h| {
            self.secrets
                .public_urls
                .iter()
                .find(|u| host_of_url(u) == h)
        });
        Some(matched.map_or(default, |u| u.as_str()).to_string())
    }

    fn origin_ok(&self, headers: &HeaderMap) -> bool {
        headers
            .get(header::ORIGIN)
            .and_then(|o| o.to_str().ok())
            .map(|o| o.trim_end_matches('/'))
            .is_some_and(|o| {
                self.secrets
                    .public_urls
                    .iter()
                    .any(|u| u.eq_ignore_ascii_case(o))
            })
    }

    fn credentials(&self, p: Provider) -> (&str, &str, &ProviderEndpoints) {
        let s = &self.secrets;
        match p {
            Provider::Google => (
                s.google_client_id.as_deref().unwrap_or(""),
                s.google_client_secret.as_deref().unwrap_or(""),
                &self.endpoints.google,
            ),
            Provider::Kakao => (
                s.kakao_rest_key.as_deref().unwrap_or(""),
                s.kakao_client_secret.as_deref().unwrap_or(""),
                &self.endpoints.kakao,
            ),
        }
    }

    /// Exchange the code and return the provider's user id. Tokens are dropped
    /// when this returns.
    async fn provider_user_id(
        &self,
        p: Provider,
        code: &str,
        verifier: &str,
        redirect_uri: &str,
    ) -> Option<String> {
        let (id, secret, ep) = self.credentials(p);
        let reply: TokenReply = self
            .http
            .post(&ep.token)
            .form(&[
                ("grant_type", "authorization_code"),
                ("client_id", id),
                ("client_secret", secret),
                ("code", code),
                ("code_verifier", verifier),
                ("redirect_uri", redirect_uri),
            ])
            .send()
            .await
            .ok()?
            .error_for_status()
            .ok()?
            .json()
            .await
            .ok()?;
        match p {
            Provider::Google => {
                // The id_token came straight from Google's token endpoint over TLS,
                // so its signature need not be verified; only the payload is read.
                let payload = reply.id_token?.split('.').nth(1)?.to_string();
                let json: serde_json::Value =
                    serde_json::from_slice(&B64.decode(payload).ok()?).ok()?;
                json.get("sub")?.as_str().map(str::to_string)
            }
            Provider::Kakao => {
                let json: serde_json::Value = self
                    .http
                    .get(&ep.userinfo)
                    .bearer_auth(reply.access_token?)
                    .send()
                    .await
                    .ok()?
                    .error_for_status()
                    .ok()?
                    .json()
                    .await
                    .ok()?;
                json.get("id")?.as_i64().map(|i| i.to_string())
            }
        }
    }

    /// The logged-in user id, deleting the session if it has expired.
    fn current_user(&self, headers: &HeaderMap) -> Option<i64> {
        let token = cookie_value(headers, SESSION_COOKIE)?;
        let hash = hash_token(&token);
        let db = self.db();
        let (user, expires) = db.session(&hash).ok()??;
        if expires <= now() {
            let _ = db.delete_session(&hash);
            return None;
        }
        Some(user)
    }
}

/// The logged-in user (id and account nickname) behind a request's session cookie.
pub(crate) async fn identify(auth: Arc<Auth>, headers: HeaderMap) -> Option<crate::rooms::User> {
    tokio::task::spawn_blocking(move || {
        let id = auth.current_user(&headers)?;
        let nickname = auth.db().profile(id).ok()??.nickname;
        Some(crate::rooms::User { id, nickname })
    })
    .await
    .ok()
    .flatten()
}

pub async fn providers(State(state): State<AppState>) -> Response {
    let Some(auth) = &state.auth else {
        return bad(StatusCode::NOT_FOUND);
    };
    Json(serde_json::json!({
        "google": auth.enabled(Provider::Google),
        "kakao": auth.enabled(Provider::Kakao),
    }))
    .into_response()
}

pub async fn start(
    State(state): State<AppState>,
    Path(provider): Path<String>,
    headers: HeaderMap,
) -> Response {
    let Some(auth) = &state.auth else {
        return bad(StatusCode::NOT_FOUND);
    };
    let Some(p) = Provider::parse(&provider).filter(|p| auth.enabled(*p)) else {
        return bad(StatusCode::NOT_FOUND);
    };
    let Some(base) = auth.base_for(&headers) else {
        return bad(StatusCode::NOT_FOUND);
    };
    let (client_id, _, ep) = auth.credentials(p);
    let oauth_state = random_b64(24);
    let verifier = random_b64(32);
    let challenge = B64.encode(Sha256::digest(verifier.as_bytes()));
    let redirect_uri = format!("{base}/auth/{}/callback", p.name());
    let mut q = form_urlencoded::Serializer::new(String::new());
    q.append_pair("client_id", client_id)
        .append_pair("redirect_uri", &redirect_uri)
        .append_pair("response_type", "code")
        .append_pair("state", &oauth_state)
        .append_pair("code_challenge", &challenge)
        .append_pair("code_challenge_method", "S256");
    if p == Provider::Google {
        q.append_pair("scope", "openid");
    }
    let sep = if ep.auth.contains('?') { '&' } else { '?' };
    let mut res = redirect(&format!("{}{sep}{}", ep.auth, q.finish()));
    let cookie = format!("{oauth_state}.{verifier}.{}", B64.encode(&base));
    set_cookie(
        &mut res,
        &format!("tc_oauth_{}", p.name()),
        &cookie,
        STATE_SECS,
    );
    res
}

#[derive(Deserialize)]
pub struct CallbackQuery {
    code: Option<String>,
    state: Option<String>,
    error: Option<String>,
}

pub async fn callback(
    State(state): State<AppState>,
    Path(provider): Path<String>,
    Query(q): Query<CallbackQuery>,
    headers: HeaderMap,
) -> Response {
    let Some(auth) = &state.auth else {
        return bad(StatusCode::NOT_FOUND);
    };
    let Some(p) = Provider::parse(&provider).filter(|p| auth.enabled(*p)) else {
        return bad(StatusCode::NOT_FOUND);
    };
    let cookie_name = format!("tc_oauth_{}", p.name());
    let fail = |status: StatusCode| {
        let mut res = bad(status);
        set_cookie(&mut res, &cookie_name, "", 0);
        res
    };
    let Some(cookie) = cookie_value(&headers, &cookie_name) else {
        return fail(StatusCode::BAD_REQUEST);
    };
    let mut parts = cookie.splitn(3, '.');
    let (Some(c_state), Some(verifier), Some(c_base)) = (parts.next(), parts.next(), parts.next())
    else {
        return fail(StatusCode::BAD_REQUEST);
    };
    let c_base = B64
        .decode(c_base)
        .ok()
        .and_then(|b| String::from_utf8(b).ok());
    if q.state.as_deref() != Some(c_state) || q.error.is_some() {
        return fail(StatusCode::BAD_REQUEST);
    }
    let base = auth.base_for(&headers);
    if base.is_none() || base != c_base {
        return fail(StatusCode::BAD_REQUEST);
    }
    let (Some(code), Some(base)) = (q.code.as_deref(), base) else {
        return fail(StatusCode::BAD_REQUEST);
    };
    let redirect_uri = format!("{base}/auth/{}/callback", p.name());
    let Some(pid) = auth
        .provider_user_id(p, code, verifier, &redirect_uri)
        .await
    else {
        return fail(StatusCode::BAD_GATEWAY);
    };
    let token = random_b64(32);
    let created = {
        let mut db = auth.db();
        db.find_or_create_user(p.name(), &pid, &auth.hmac_key)
            .and_then(|uid| db.create_session(&hash_token(&token), uid, now() + SESSION_SECS))
    };
    if created.is_err() {
        return fail(StatusCode::INTERNAL_SERVER_ERROR);
    }
    let mut res = redirect("/");
    set_cookie(&mut res, &cookie_name, "", 0);
    set_cookie(&mut res, SESSION_COOKIE, &token, SESSION_SECS);
    res
}

pub async fn logout(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let Some(auth) = &state.auth else {
        return bad(StatusCode::NOT_FOUND);
    };
    if !auth.origin_ok(&headers) {
        return bad(StatusCode::FORBIDDEN);
    }
    if let Some(token) = cookie_value(&headers, SESSION_COOKIE) {
        let _ = auth.db().delete_session(&hash_token(&token));
    }
    let mut res = StatusCode::NO_CONTENT.into_response();
    set_cookie(&mut res, SESSION_COOKIE, "", 0);
    res
}

pub async fn me(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let Some(auth) = &state.auth else {
        return bad(StatusCode::NOT_FOUND);
    };
    let Some(uid) = auth.current_user(&headers) else {
        return bad(StatusCode::UNAUTHORIZED);
    };
    match auth.db().profile(uid) {
        Ok(Some(p)) => Json(serde_json::json!({
            "id": p.id,
            "nickname": p.nickname,
            "stats": { "games": p.games, "firsts": p.firsts, "rank_sum": p.rank_sum },
        }))
        .into_response(),
        Ok(None) => bad(StatusCode::UNAUTHORIZED),
        Err(_) => bad(StatusCode::INTERNAL_SERVER_ERROR),
    }
}

#[derive(Deserialize)]
pub struct NicknameBody {
    nickname: String,
}

pub async fn set_nickname(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<NicknameBody>,
) -> Response {
    let Some(auth) = &state.auth else {
        return bad(StatusCode::NOT_FOUND);
    };
    if !auth.origin_ok(&headers) {
        return bad(StatusCode::FORBIDDEN);
    }
    let Some(uid) = auth.current_user(&headers) else {
        return bad(StatusCode::UNAUTHORIZED);
    };
    let Some(nick) = validate_nickname(&body.nickname) else {
        return bad(StatusCode::BAD_REQUEST);
    };
    match auth.db().set_nickname(uid, &nick) {
        Ok(_) => Json(serde_json::json!({ "nickname": nick })).into_response(),
        Err(_) => bad(StatusCode::INTERNAL_SERVER_ERROR),
    }
}

pub async fn delete_me(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let Some(auth) = &state.auth else {
        return bad(StatusCode::NOT_FOUND);
    };
    if !auth.origin_ok(&headers) {
        return bad(StatusCode::FORBIDDEN);
    }
    let Some(uid) = auth.current_user(&headers) else {
        return bad(StatusCode::UNAUTHORIZED);
    };
    if auth.db().delete_user(uid).is_err() {
        return bad(StatusCode::INTERNAL_SERVER_ERROR);
    }
    let mut res = StatusCode::NO_CONTENT.into_response();
    set_cookie(&mut res, SESSION_COOKIE, "", 0);
    res
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nickname_rules() {
        assert_eq!(validate_nickname("  철수  ").as_deref(), Some("철수"));
        assert!(validate_nickname("").is_none());
        assert!(validate_nickname("   ").is_none());
        assert!(validate_nickname("abcdefghijkl").is_some());
        assert!(validate_nickname("abcdefghijklm").is_none());
        assert!(validate_nickname("a<b").is_none());
        assert!(validate_nickname("a&b").is_none());
        assert!(validate_nickname("a\"b").is_none());
        assert!(validate_nickname("a'b").is_none());
        assert!(validate_nickname("a\u{7}b").is_none());
    }
}
