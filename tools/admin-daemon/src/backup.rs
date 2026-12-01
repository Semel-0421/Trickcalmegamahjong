//! Encrypted off-site backups of the game server's SQLite database to Cloudflare R2.
//!
//! Flow: `VACUUM INTO` a temp copy, encrypt it with age, `PUT` it to the S3-compatible
//! bucket, then prune old objects. It runs every 10 minutes and once just before the
//! daemon stops the game server normally. If R2 is not configured it silently does nothing.
//!
//! Files under the daemon data dir (`%LOCALAPPDATA%\trickcal-admin`):
//! - `secrets.env`: dotenv `KEY=VALUE` lines, `#` comments. Uses `R2_ENDPOINT`,
//!   `R2_ACCESS_KEY`, `R2_SECRET_KEY` (same parsing rules as `server/src/secrets.rs`).
//! - `keys/backup.key`: 32 raw bytes, created by the game server.
//! - `data/trickcal.db`: the live database (WAL).
//!
//! # Encryption (restore must match)
//! age passphrase (scrypt) mode. The passphrase is the lower-case hex of the 32 bytes of
//! `backup.key` (64 characters). A backup can therefore also be opened by hand with the
//! stock `age -d` CLI by typing that hex string at the passphrase prompt.
//!
//! Object names are `trickcal-<YYYYMMDD-HHMMSS>Z.db.age` (UTC) in bucket `trickcal-backup`,
//! addressed path-style (`<endpoint>/trickcal-backup/<name>`), SigV4 region `auto`.
use age::secrecy::SecretString;
use hmac::{Hmac, KeyInit, Mac};
use sha2::{Digest, Sha256};
use std::{
    collections::{HashMap, HashSet},
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
    time::{Duration, SystemTime, UNIX_EPOCH},
};

pub const BUCKET: &str = "trickcal-backup";
const REGION: &str = "auto";
const KEY_PREFIX: &str = "trickcal-";
const KEY_SUFFIX: &str = "Z.db.age";
/// How often the periodic backup runs.
pub const INTERVAL: Duration = Duration::from_secs(600);
const KEEP_NEWEST: usize = 48;
const KEEP_DAYS: i64 = 30;
/// The passphrase has 256 bits of entropy, so a modest scrypt cost is enough (2^14).
const SCRYPT_WORK_FACTOR: u8 = 14;

// ---------------------------------------------------------------- time

fn now_secs() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

/// Days since 1970-01-01 to (year, month, day), proleptic Gregorian.
fn civil_from_days(z: i64) -> (i64, u32, u32) {
    let z = z + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (yoe + era * 400 + i64::from(m <= 2), m, d)
}

fn days_from_civil(y: i64, m: u32, d: u32) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = i64::from((m + 9) % 12);
    let doy = (153 * mp + 2) / 5 + i64::from(d) - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

fn ymd_hms(ts: i64) -> (i64, u32, u32, i64, i64, i64) {
    let days = ts.div_euclid(86_400);
    let rem = ts.rem_euclid(86_400);
    let (y, m, d) = civil_from_days(days);
    (y, m, d, rem / 3600, rem % 3600 / 60, rem % 60)
}

/// `20261201-094500` (UTC).
fn stamp(ts: i64) -> String {
    let (y, m, d, hh, mm, ss) = ymd_hms(ts);
    format!("{y:04}{m:02}{d:02}-{hh:02}{mm:02}{ss:02}")
}

/// `2026-12-01T09:45:00Z`.
pub fn rfc3339(ts: i64) -> String {
    let (y, m, d, hh, mm, ss) = ymd_hms(ts);
    format!("{y:04}-{m:02}-{d:02}T{hh:02}:{mm:02}:{ss:02}Z")
}

pub fn object_key(ts: i64) -> String {
    format!("{KEY_PREFIX}{}{KEY_SUFFIX}", stamp(ts))
}

/// Unix time encoded in a backup object name; None for any other name.
pub fn parse_key_ts(key: &str) -> Option<i64> {
    let s = key.strip_prefix(KEY_PREFIX)?.strip_suffix(KEY_SUFFIX)?;
    let b = s.as_bytes();
    if b.len() != 15
        || b[8] != b'-'
        || !b
            .iter()
            .enumerate()
            .all(|(i, c)| i == 8 || c.is_ascii_digit())
    {
        return None;
    }
    let n = |r: std::ops::Range<usize>| s[r].parse::<i64>().ok();
    let (y, mo, d) = (n(0..4)?, n(4..6)?, n(6..8)?);
    let (hh, mm, ss) = (n(9..11)?, n(11..13)?, n(13..15)?);
    if !(1..=12).contains(&mo) || !(1..=31).contains(&d) || hh > 23 || mm > 59 || ss > 59 {
        return None;
    }
    let ts = days_from_civil(y, mo as u32, d as u32) * 86_400 + hh * 3600 + mm * 60 + ss;
    // Reject impossible dates such as Feb 31 (they would not round-trip).
    (stamp(ts) == s).then_some(ts)
}

// ---------------------------------------------------------------- retention

/// Objects to delete so that these remain: the newest 48 backups, plus the newest backup of
/// each UTC day for the last 30 days (today and the 29 days before). Names that are not
/// backup names are never deleted.
pub fn retention_deletions(keys: &[String], now: i64) -> Vec<String> {
    let mut items: Vec<(i64, &String)> = keys
        .iter()
        .filter_map(|k| parse_key_ts(k).map(|t| (t, k)))
        .collect();
    items.sort_by(|a, b| b.cmp(a));
    let today = now.div_euclid(86_400);
    let mut keep: HashSet<&String> = items.iter().take(KEEP_NEWEST).map(|(_, k)| *k).collect();
    let mut days = HashSet::new();
    for (t, k) in &items {
        let day = t.div_euclid(86_400);
        if today - day < KEEP_DAYS && days.insert(day) {
            keep.insert(k);
        }
    }
    items
        .into_iter()
        .filter(|(_, k)| !keep.contains(k))
        .map(|(_, k)| k.clone())
        .collect()
}

// ---------------------------------------------------------------- crypto

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn passphrase(key: &[u8; 32]) -> SecretString {
    SecretString::from(hex(key))
}

pub fn encrypt(key: &[u8; 32], plain: &[u8]) -> Result<Vec<u8>, String> {
    let mut r = age::scrypt::Recipient::new(passphrase(key));
    r.set_work_factor(SCRYPT_WORK_FACTOR);
    age::encrypt(&r, plain).map_err(|_| "encryption failed".to_owned())
}

pub fn decrypt(key: &[u8; 32], cipher: &[u8]) -> Result<Vec<u8>, String> {
    let id = age::scrypt::Identity::new(passphrase(key));
    age::decrypt(&id, cipher).map_err(|_| "decryption failed (wrong backup.key?)".to_owned())
}

// ---------------------------------------------------------------- config

#[derive(Clone)]
struct R2Config {
    endpoint: String,
    access: String,
    secret: String,
}

fn parse_env(text: &str) -> HashMap<String, String> {
    let mut m = HashMap::new();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let Some((k, v)) = line.split_once('=') else {
            continue;
        };
        let (k, v) = (k.trim(), v.trim());
        if !k.is_empty() && !v.is_empty() {
            m.insert(k.to_owned(), v.to_owned());
        }
    }
    m
}

fn load_r2(dir: &Path) -> Option<R2Config> {
    let text = std::fs::read_to_string(dir.join("secrets.env")).ok()?;
    let m = parse_env(text.trim_start_matches('\u{feff}'));
    Some(R2Config {
        endpoint: m.get("R2_ENDPOINT")?.trim_end_matches('/').to_owned(),
        access: m.get("R2_ACCESS_KEY")?.clone(),
        secret: m.get("R2_SECRET_KEY")?.clone(),
    })
}

fn load_key(dir: &Path) -> Result<[u8; 32], String> {
    let bytes = std::fs::read(dir.join("keys").join("backup.key"))
        .map_err(|_| "backup.key missing".to_owned())?;
    bytes
        .try_into()
        .map_err(|_| "backup.key must be 32 bytes".to_owned())
}

// ---------------------------------------------------------------- SigV4 + S3

fn hmac256(key: &[u8], data: &[u8]) -> Vec<u8> {
    let mut m =
        <Hmac<Sha256> as KeyInit>::new_from_slice(key).expect("hmac accepts any key length");
    m.update(data);
    m.finalize().into_bytes().to_vec()
}

fn sha256_hex(data: &[u8]) -> String {
    hex(Sha256::digest(data).as_slice())
}

/// RFC 3986 percent-encoding as SigV4 requires (`/` kept only when `keep_slash`).
fn uri_encode(s: &str, keep_slash: bool) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char)
            }
            b'/' if keep_slash => out.push('/'),
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

fn canonical_query(query: &[(&str, &str)]) -> String {
    let mut q: Vec<(String, String)> = query
        .iter()
        .map(|(k, v)| (uri_encode(k, false), uri_encode(v, false)))
        .collect();
    q.sort();
    q.iter()
        .map(|(k, v)| format!("{k}={v}"))
        .collect::<Vec<_>>()
        .join("&")
}

/// The `Authorization` header value. `headers` are lower-case names (host, x-amz-* and
/// any others that are sent), sorted by name; `path` is already URI-encoded.
fn authorization(
    method: &str,
    path: &str,
    query: &str,
    headers: &[(String, String)],
    payload_hash: &str,
    amz_date: &str,
    (access, secret, region): (&str, &str, &str),
) -> String {
    let canon_headers: String = headers.iter().map(|(k, v)| format!("{k}:{v}\n")).collect();
    let signed = headers
        .iter()
        .map(|(k, _)| k.as_str())
        .collect::<Vec<_>>()
        .join(";");
    let canonical = format!("{method}\n{path}\n{query}\n{canon_headers}\n{signed}\n{payload_hash}");
    let date = &amz_date[..8];
    let scope = format!("{date}/{region}/s3/aws4_request");
    let to_sign = format!(
        "AWS4-HMAC-SHA256\n{amz_date}\n{scope}\n{}",
        sha256_hex(canonical.as_bytes())
    );
    let k = hmac256(format!("AWS4{secret}").as_bytes(), date.as_bytes());
    let k = hmac256(&k, region.as_bytes());
    let k = hmac256(&k, b"s3");
    let k = hmac256(&k, b"aws4_request");
    let sig = hex(&hmac256(&k, to_sign.as_bytes()));
    format!("AWS4-HMAC-SHA256 Credential={access}/{scope}, SignedHeaders={signed}, Signature={sig}")
}

struct S3 {
    cfg: R2Config,
    http: reqwest::Client,
}

impl S3 {
    fn new(cfg: R2Config) -> Result<Self, String> {
        let http = reqwest::Client::builder()
            .timeout(Duration::from_secs(120))
            .build()
            .map_err(|_| "http client init failed".to_owned())?;
        Ok(Self { cfg, http })
    }

    async fn call(
        &self,
        method: reqwest::Method,
        key: Option<&str>,
        query: &[(&str, &str)],
        body: Vec<u8>,
    ) -> Result<Vec<u8>, String> {
        let url =
            reqwest::Url::parse(&self.cfg.endpoint).map_err(|_| "bad R2_ENDPOINT".to_owned())?;
        let host = match (url.host_str(), url.port()) {
            (Some(h), Some(p)) => format!("{h}:{p}"),
            (Some(h), None) => h.to_owned(),
            _ => return Err("bad R2_ENDPOINT".to_owned()),
        };
        let path = match key {
            Some(k) => format!("/{BUCKET}/{}", uri_encode(k, true)),
            None => format!("/{BUCKET}"),
        };
        let q = canonical_query(query);
        let amz_date = {
            let s = stamp(now_secs()).replace('-', "");
            format!("{}T{}Z", &s[..8], &s[8..])
        };
        let payload_hash = sha256_hex(&body);
        let headers = vec![
            ("host".to_owned(), host),
            ("x-amz-content-sha256".to_owned(), payload_hash.clone()),
            ("x-amz-date".to_owned(), amz_date.clone()),
        ];
        let auth = authorization(
            method.as_str(),
            &path,
            &q,
            &headers,
            &payload_hash,
            &amz_date,
            (&self.cfg.access, &self.cfg.secret, REGION),
        );
        let full = format!(
            "{}{path}{}",
            self.cfg.endpoint,
            if q.is_empty() {
                String::new()
            } else {
                format!("?{q}")
            }
        );
        let what = method.to_string();
        let resp = self
            .http
            .request(method, full)
            .header("x-amz-content-sha256", payload_hash)
            .header("x-amz-date", amz_date)
            .header("authorization", auth)
            .body(body)
            .send()
            .await
            .map_err(|e| format!("{what} failed: {}", e.without_url()))?;
        let status = resp.status();
        let bytes = resp
            .bytes()
            .await
            .map_err(|e| format!("{what} body: {}", e.without_url()))?;
        if status.is_success() {
            Ok(bytes.to_vec())
        } else {
            Err(format!("{what} -> HTTP {}", status.as_u16()))
        }
    }

    async fn put(&self, key: &str, body: Vec<u8>) -> Result<(), String> {
        self.call(reqwest::Method::PUT, Some(key), &[], body)
            .await
            .map(drop)
    }

    async fn get(&self, key: &str) -> Result<Vec<u8>, String> {
        self.call(reqwest::Method::GET, Some(key), &[], Vec::new())
            .await
    }

    async fn delete(&self, key: &str) -> Result<(), String> {
        self.call(reqwest::Method::DELETE, Some(key), &[], Vec::new())
            .await
            .map(drop)
    }

    /// All backup object names (follows ListObjectsV2 pagination).
    async fn list(&self) -> Result<Vec<String>, String> {
        let mut keys = Vec::new();
        let mut token: Option<String> = None;
        loop {
            let mut q = vec![("list-type", "2"), ("prefix", KEY_PREFIX)];
            if let Some(t) = token.as_deref() {
                q.push(("continuation-token", t));
            }
            let xml = self
                .call(reqwest::Method::GET, None, &q, Vec::new())
                .await?;
            let xml = String::from_utf8_lossy(&xml);
            keys.extend(xml_tags(&xml, "Key"));
            let truncated = xml_tags(&xml, "IsTruncated")
                .first()
                .is_some_and(|v| v == "true");
            token = xml_tags(&xml, "NextContinuationToken").into_iter().next();
            if !truncated || token.is_none() {
                return Ok(keys);
            }
        }
    }
}

/// Text of every `<tag>..</tag>` (no nesting or escapes needed for object names).
fn xml_tags(xml: &str, tag: &str) -> Vec<String> {
    let (open, close) = (format!("<{tag}>"), format!("</{tag}>"));
    let mut out = Vec::new();
    let mut rest = xml;
    while let Some(i) = rest.find(&open) {
        rest = &rest[i + open.len()..];
        let Some(j) = rest.find(&close) else { break };
        out.push(rest[..j].to_owned());
        rest = &rest[j + close.len()..];
    }
    out
}

// ---------------------------------------------------------------- backup run

fn db_path(dir: &Path) -> PathBuf {
    dir.join("data").join("trickcal.db")
}

/// Consistent copy of the live DB (safe while the server writes) as bytes.
fn snapshot(dir: &Path) -> Result<Vec<u8>, String> {
    use rusqlite::{Connection, OpenFlags};
    let tmp_dir = dir.join("backup-tmp");
    std::fs::create_dir_all(&tmp_dir).map_err(|_| "temp dir failed".to_owned())?;
    let tmp = tmp_dir.join(format!("snap-{}.db", std::process::id()));
    let _ = std::fs::remove_file(&tmp);
    let result = (|| {
        let conn = Connection::open_with_flags(
            db_path(dir),
            OpenFlags::SQLITE_OPEN_READ_WRITE | OpenFlags::SQLITE_OPEN_NO_MUTEX,
        )
        .map_err(|e| format!("open db: {e}"))?;
        conn.busy_timeout(Duration::from_secs(10))
            .map_err(|e| e.to_string())?;
        conn.execute("VACUUM INTO ?1", [tmp.to_string_lossy().as_ref()])
            .map_err(|e| format!("vacuum: {e}"))?;
        drop(conn);
        std::fs::read(&tmp).map_err(|_| "read snapshot failed".to_owned())
    })();
    let _ = std::fs::remove_file(&tmp);
    result
}

#[derive(Default)]
struct Status {
    last_at: Option<i64>,
    last_error: Option<String>,
}

pub struct Backup {
    dir: PathBuf,
    status: Mutex<Status>,
    run_lock: tokio::sync::Mutex<()>,
}

impl Backup {
    pub fn new(dir: PathBuf) -> Arc<Self> {
        Arc::new(Self {
            dir,
            status: Mutex::new(Status::default()),
            run_lock: tokio::sync::Mutex::new(()),
        })
    }

    pub fn configured(&self) -> bool {
        load_r2(&self.dir).is_some()
    }

    /// `last_backup_at`, `last_backup_error`, `backup_configured` for /status.
    pub fn status_json(&self) -> serde_json::Value {
        let s = self.status.lock().expect("backup status");
        serde_json::json!({
            "last_backup_at": s.last_at.map(rfc3339),
            "last_backup_error": s.last_error,
            "backup_configured": self.configured(),
        })
    }

    /// First run shortly after boot, then every [`INTERVAL`].
    pub async fn run_loop(self: Arc<Self>) {
        tokio::time::sleep(Duration::from_secs(30)).await;
        loop {
            self.run_once().await;
            tokio::time::sleep(INTERVAL).await;
        }
    }

    /// One backup. Never panics or returns an error; the outcome goes to the status.
    pub async fn run_once(&self) {
        let _guard = self.run_lock.lock().await;
        let Some(cfg) = load_r2(&self.dir) else {
            return;
        };
        if !db_path(&self.dir).is_file() {
            return;
        }
        let outcome = self.upload(cfg).await;
        let mut s = self.status.lock().expect("backup status");
        match outcome {
            Ok((at, prune_err)) => {
                s.last_at = Some(at);
                s.last_error = prune_err;
            }
            Err(e) => s.last_error = Some(e),
        }
    }

    /// Returns the upload time and, if pruning failed afterwards, that error.
    async fn upload(&self, cfg: R2Config) -> Result<(i64, Option<String>), String> {
        let key = load_key(&self.dir)?;
        let dir = self.dir.clone();
        let cipher = tokio::task::spawn_blocking(move || encrypt(&key, &snapshot(&dir)?))
            .await
            .map_err(|_| "backup task panicked".to_owned())??;
        let s3 = S3::new(cfg)?;
        let now = now_secs();
        s3.put(&object_key(now), cipher).await?;
        let prune = async {
            let keys = s3.list().await?;
            for k in retention_deletions(&keys, now) {
                s3.delete(&k).await?;
            }
            Ok::<(), String>(())
        };
        Ok((now, prune.await.err().map(|e| format!("prune: {e}"))))
    }
}

// ---------------------------------------------------------------- restore

/// Download and decrypt a backup (newest unless `key` is given) into `out`.
/// Returns the object name used. The result is checked with SQLite `integrity_check`.
pub async fn restore(dir: &Path, key: Option<&str>, out: &Path) -> Result<String, String> {
    let cfg = load_r2(dir).ok_or_else(|| "R2 is not configured in secrets.env".to_owned())?;
    let bk = load_key(dir)?;
    let s3 = S3::new(cfg)?;
    let name = match key {
        Some(k) => k.to_owned(),
        None => s3
            .list()
            .await?
            .into_iter()
            .filter_map(|k| parse_key_ts(&k).map(|t| (t, k)))
            .max()
            .map(|(_, k)| k)
            .ok_or_else(|| "no backups found".to_owned())?,
    };
    let cipher = s3.get(&name).await?;
    let plain = tokio::task::spawn_blocking(move || decrypt(&bk, &cipher))
        .await
        .map_err(|_| "decrypt task panicked".to_owned())??;
    std::fs::write(out, &plain).map_err(|e| format!("write {}: {e}", out.display()))?;
    let check =
        rusqlite::Connection::open_with_flags(out, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)
            .and_then(|c| c.query_row("PRAGMA integrity_check", [], |r| r.get::<_, String>(0)));
    match check {
        Ok(r) if r == "ok" => Ok(name),
        _ => {
            let _ = std::fs::remove_file(out);
            Err("restored file failed integrity_check".to_owned())
        }
    }
}

/// `admin-daemon restore [--key NAME] --out PATH`; returns the process exit code.
pub async fn restore_cli(dir: &Path, args: &[String]) -> i32 {
    let (mut key, mut out) = (None, None);
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--key" => key = it.next().cloned(),
            "--out" => out = it.next().map(PathBuf::from),
            _ => {}
        }
    }
    let Some(out) = out else {
        eprintln!("usage: admin-daemon restore [--key NAME] --out PATH");
        return 2;
    };
    match restore(dir, key.as_deref(), &out).await {
        Ok(name) => {
            println!("restored {name}");
            0
        }
        Err(e) => {
            eprintln!("restore failed: {e}");
            1
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{
        Router,
        body::Bytes,
        extract::{Path as AxPath, Query, State},
        http::StatusCode,
        routing::get,
    };
    use std::collections::BTreeMap;

    type Store = Arc<Mutex<BTreeMap<String, Vec<u8>>>>;

    /// Minimal S3: PUT/GET/DELETE object and ListObjectsV2 (2 keys per page). No auth check.
    async fn fake_s3() -> (String, Store) {
        let store: Store = Arc::default();
        let app = Router::new()
            .route("/{bucket}", get(list))
            .route("/{bucket}/{key}", get(get_obj).put(put_obj).delete(del_obj))
            .with_state(store.clone());
        let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url = format!("http://{}", l.local_addr().unwrap());
        tokio::spawn(async move { axum::serve(l, app).await.unwrap() });
        (url, store)
    }
    async fn put_obj(
        State(s): State<Store>,
        AxPath((_, k)): AxPath<(String, String)>,
        b: Bytes,
    ) -> StatusCode {
        s.lock().unwrap().insert(k, b.to_vec());
        StatusCode::OK
    }
    async fn get_obj(
        State(s): State<Store>,
        AxPath((_, k)): AxPath<(String, String)>,
    ) -> Result<Vec<u8>, StatusCode> {
        s.lock()
            .unwrap()
            .get(&k)
            .cloned()
            .ok_or(StatusCode::NOT_FOUND)
    }
    async fn del_obj(
        State(s): State<Store>,
        AxPath((_, k)): AxPath<(String, String)>,
    ) -> StatusCode {
        s.lock().unwrap().remove(&k);
        StatusCode::NO_CONTENT
    }
    async fn list(State(s): State<Store>, Query(q): Query<HashMap<String, String>>) -> String {
        let prefix = q.get("prefix").cloned().unwrap_or_default();
        let after = q.get("continuation-token").cloned().unwrap_or_default();
        let keys: Vec<String> = s
            .lock()
            .unwrap()
            .keys()
            .filter(|k| k.starts_with(&prefix) && k.as_str() > after.as_str())
            .cloned()
            .collect();
        let page: Vec<&String> = keys.iter().take(2).collect();
        let more = keys.len() > 2;
        let mut xml = format!("<ListBucketResult><IsTruncated>{more}</IsTruncated>");
        for k in &page {
            xml += &format!("<Contents><Key>{k}</Key></Contents>");
        }
        if more {
            xml += &format!("<NextContinuationToken>{}</NextContinuationToken>", page[1]);
        }
        xml + "</ListBucketResult>"
    }

    fn temp_dir(tag: &str) -> PathBuf {
        let d =
            std::env::temp_dir().join(format!("trickcal-backup-test-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join("data")).unwrap();
        std::fs::create_dir_all(d.join("keys")).unwrap();
        d
    }

    fn make_db(dir: &Path) {
        let conn = rusqlite::Connection::open(db_path(dir)).unwrap();
        conn.execute_batch("CREATE TABLE t(v TEXT); INSERT INTO t VALUES ('hello');")
            .unwrap();
    }

    /// A data dir with a real SQLite DB, a backup key and R2 settings pointing at `endpoint`.
    fn setup(tag: &str, endpoint: &str) -> PathBuf {
        let d = temp_dir(tag);
        make_db(&d);
        std::fs::write(d.join("keys").join("backup.key"), [7u8; 32]).unwrap();
        std::fs::write(
            d.join("secrets.env"),
            format!("# r2\nR2_ENDPOINT={endpoint}\nR2_ACCESS_KEY=ak\nR2_SECRET_KEY=sk\n"),
        )
        .unwrap();
        d
    }

    #[test]
    fn encrypt_decrypt_round_trip() {
        let key = [9u8; 32];
        let c = encrypt(&key, b"secret db bytes").unwrap();
        assert!(!c.windows(6).any(|w| w == b"secret"));
        assert_eq!(decrypt(&key, &c).unwrap(), b"secret db bytes");
        assert!(decrypt(&[1u8; 32], &c).is_err());
    }

    #[test]
    fn key_names_round_trip() {
        let ts = 1_796_117_100; // 2026-12-01T09:25:00Z
        assert_eq!(rfc3339(ts), "2026-12-01T09:25:00Z");
        let k = object_key(ts);
        assert_eq!(k, "trickcal-20261201-092500Z.db.age");
        assert_eq!(parse_key_ts(&k), Some(ts));
        assert_eq!(parse_key_ts("trickcal-20260231-000000Z.db.age"), None);
        assert_eq!(parse_key_ts("other.txt"), None);
    }

    fn keys_at(times: &[i64]) -> Vec<String> {
        times.iter().map(|t| object_key(*t)).collect()
    }
    const DAY: i64 = 86_400;
    const NOW: i64 = 1_796_117_100 / DAY * DAY + 12 * 3600;

    #[test]
    fn retention_keeps_everything_under_48() {
        let keys = keys_at(&(0..10).map(|i| NOW - i * 600).collect::<Vec<_>>());
        assert!(retention_deletions(&keys, NOW).is_empty());
    }

    #[test]
    fn retention_keeps_newest_48_and_one_per_day() {
        // 72 hourly backups ending now: the 48 newest stay; of the older 24, only the
        // newest of the one remaining older day survives.
        let times: Vec<i64> = (0..72).map(|i| NOW - i * 3600).collect();
        let keys = keys_at(&times);
        let del = retention_deletions(&keys, NOW);
        let kept: Vec<i64> = keys
            .iter()
            .filter(|k| !del.contains(k))
            .map(|k| parse_key_ts(k).unwrap())
            .collect();
        assert!(times[..48].iter().all(|t| kept.contains(t)));
        // NOW is noon, so the 48 newest cover today and yesterday; times[48..60] fall on the
        // day before yesterday (noon back to midnight is 13 slots), times[60..72] on the one before.
        assert!(kept.iter().all(|t| *t >= times[71]));
        assert!(kept.len() >= 48 && kept.len() <= 50);
    }

    #[test]
    fn retention_day_boundaries_and_age_limit() {
        let day = |n: i64, h: i64| (NOW / DAY - n) * DAY + h * 3600;
        // 60 backups a minute apart (today), plus two on day -29 and two on day -30.
        let mut times: Vec<i64> = (0..60).map(|i| NOW - i * 60).collect();
        times.extend([day(29, 1), day(29, 23), day(30, 1), day(30, 23)]);
        let keys = keys_at(&times);
        let del = retention_deletions(&keys, NOW);
        assert!(
            !del.contains(&object_key(day(29, 23))),
            "newest of day 29 kept"
        );
        assert!(
            del.contains(&object_key(day(29, 1))),
            "older of day 29 dropped"
        );
        assert!(del.contains(&object_key(day(30, 1))));
        assert!(
            del.contains(&object_key(day(30, 23))),
            "older than 30 days dropped"
        );
        // Of today's 60, the 12 oldest are outside the newest-48 window and not the day's newest.
        assert_eq!(del.len(), 12 + 3);
    }

    #[test]
    fn retention_ignores_foreign_names() {
        let mut keys = keys_at(&[NOW]);
        keys.push("notes.txt".into());
        assert!(retention_deletions(&keys, NOW).is_empty());
    }

    #[test]
    fn sigv4_matches_aws_documented_example() {
        let empty = "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855";
        let headers = vec![
            (
                "host".to_owned(),
                "examplebucket.s3.amazonaws.com".to_owned(),
            ),
            ("range".to_owned(), "bytes=0-9".to_owned()),
            ("x-amz-content-sha256".to_owned(), empty.to_owned()),
            ("x-amz-date".to_owned(), "20130524T000000Z".to_owned()),
        ];
        let a = authorization(
            "GET",
            "/test.txt",
            "",
            &headers,
            empty,
            "20130524T000000Z",
            (
                "AKIAIOSFODNN7EXAMPLE",
                "wJalrXUtnFEMI/K7MDENG/bPxRfiCYEXAMPLEKEY",
                "us-east-1",
            ),
        );
        assert!(
            a.ends_with(
                "Signature=f0e8bdb87c964420e857bd35b5d6ed310bd44f0170aba48dd91039c6036bdb41"
            ),
            "{a}"
        );
    }

    #[tokio::test]
    async fn upload_prunes_and_status_reports() {
        let (url, store) = fake_s3().await;
        let dir = setup("upload", &url);
        // 50 hourly backups already exist (listing spans 25 pages), ending an hour ago.
        let now = now_secs();
        for i in 1..=50 {
            store
                .lock()
                .unwrap()
                .insert(object_key(now - i * 3600), b"x".to_vec());
        }
        let b = Backup::new(dir.clone());
        assert!(b.configured());
        b.run_once().await;
        let s = b.status_json();
        assert!(s["last_backup_at"].is_string(), "{s}");
        assert!(s["last_backup_error"].is_null(), "{s}");
        let names: Vec<String> = store.lock().unwrap().keys().cloned().collect();
        let mut all = keys_at(&(1..=50).map(|i| now - i * 3600).collect::<Vec<_>>());
        all.push(object_key(now));
        let dropped = retention_deletions(&all, now);
        assert!(!dropped.is_empty(), "scenario must exercise deletion");
        assert!(dropped.iter().all(|k| !names.contains(k)));
        assert_eq!(names.len(), all.len() - dropped.len());
        // The newest object decrypts to a valid database.
        let newest = names.iter().max().unwrap();
        let plain = decrypt(&[7u8; 32], &store.lock().unwrap()[newest]).unwrap();
        assert!(plain.starts_with(b"SQLite format 3"));
        let tmp = dir.join("backup-tmp");
        assert_eq!(std::fs::read_dir(tmp).unwrap().count(), 0);
    }

    #[tokio::test]
    async fn status_when_unconfigured_or_failing() {
        let dir = temp_dir("unconf");
        let b = Backup::new(dir.clone());
        b.run_once().await;
        let s = b.status_json();
        assert_eq!(s["backup_configured"], false);
        assert!(s["last_backup_at"].is_null() && s["last_backup_error"].is_null());
        // Configured but the endpoint is unreachable: error reported, no secrets in it.
        std::fs::write(
            dir.join("secrets.env"),
            "R2_ENDPOINT=http://127.0.0.1:1\nR2_ACCESS_KEY=ak-secret\nR2_SECRET_KEY=sk-secret\n",
        )
        .unwrap();
        std::fs::write(dir.join("keys").join("backup.key"), [1u8; 32]).unwrap();
        make_db(&dir);
        b.run_once().await;
        let s = b.status_json();
        let err = s["last_backup_error"].as_str().expect("error set");
        assert!(
            !err.contains("secret") && !err.contains("127.0.0.1"),
            "{err}"
        );
        assert!(s["last_backup_at"].is_null());
    }

    #[tokio::test]
    async fn restore_downloads_decrypts_newest() {
        let (url, _store) = fake_s3().await;
        let dir = setup("restore", &url);
        let b = Backup::new(dir.clone());
        b.run_once().await;
        let out = dir.join("restored.db");
        let name = restore(&dir, None, &out).await.unwrap();
        assert!(parse_key_ts(&name).is_some());
        let c = rusqlite::Connection::open(&out).unwrap();
        let v: String = c.query_row("SELECT v FROM t", [], |r| r.get(0)).unwrap();
        assert_eq!(v, "hello");
        drop(c);
        // Explicit key works; unknown key errors; wrong key file errors.
        assert!(
            restore(&dir, Some(&name), &dir.join("again.db"))
                .await
                .is_ok()
        );
        assert!(
            restore(
                &dir,
                Some("trickcal-20000101-000000Z.db.age"),
                &dir.join("x.db")
            )
            .await
            .is_err()
        );
        std::fs::write(dir.join("keys").join("backup.key"), [2u8; 32]).unwrap();
        assert!(restore(&dir, None, &dir.join("y.db")).await.is_err());
    }
}
