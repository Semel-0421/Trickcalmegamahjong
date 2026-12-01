//! Encrypted off-site backups of the login database.
//!
//! Every 10 minutes (and when the stack is stopped normally) the daemon snapshots
//! `trickcal.db` with `VACUUM INTO`, encrypts the snapshot and uploads it to Cloudflare R2
//! (S3-compatible, path-style, region `auto`, SigV4 hand-written on `hmac` + `sha2`).
//!
//! Encryption choice: age's scrypt *passphrase* recipient, where the passphrase is the
//! lowercase hex of the 32 random bytes in `keys/backup.key`. The key is already 256-bit
//! random, so the scrypt work factor is kept low (`WORK_FACTOR_LOG_N`) to stay quick.
//! Files are plain age files: `age -d` with that hex string also decrypts them.
//!
//! Secrets never appear in `/status`, logs or error text: errors are short fixed phrases
//! plus an HTTP status code.

use age::secrecy::SecretString;
use hmac::{Hmac, KeyInit, Mac};
use sha2::{Digest, Sha256};
use std::{
    io::{Read, Write},
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
    time::Duration,
};

pub const BUCKET: &str = "trickcal-backup";
const REGION: &str = "auto";
const PREFIX: &str = "trickcal-";
const SUFFIX: &str = ".db.age";
const WORK_FACTOR_LOG_N: u8 = 12;
pub const INTERVAL: Duration = Duration::from_secs(600);
pub const KEEP_LATEST: usize = 48;
pub const KEEP_DAYS: i64 = 30;

type Result<T> = std::result::Result<T, String>;

// ---------------------------------------------------------------- time helpers

/// Days since 1970-01-01 to (year, month, day), proleptic Gregorian.
fn civil_from_days(z: i64) -> (i64, u32, u32) {
    let z = z + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (if m <= 2 { y + 1 } else { y }, m, d)
}

fn days_from_civil(y: i64, m: u32, d: u32) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y.rem_euclid(400);
    let mp = if m > 2 { m - 3 } else { m + 9 } as i64;
    let doy = (153 * mp + 2) / 5 + d as i64 - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// `yyyyMMdd-HHmmss` (UTC).
pub fn stamp(secs: i64) -> String {
    let (y, mo, d) = civil_from_days(secs.div_euclid(86_400));
    let t = secs.rem_euclid(86_400);
    format!(
        "{y:04}{mo:02}{d:02}-{:02}{:02}{:02}",
        t / 3600,
        t % 3600 / 60,
        t % 60
    )
}

/// `yyyy-MM-ddTHH:mm:ssZ` (RFC 3339 UTC) for `/status`.
pub fn rfc3339(secs: i64) -> String {
    let (y, mo, d) = civil_from_days(secs.div_euclid(86_400));
    let t = secs.rem_euclid(86_400);
    format!(
        "{y:04}-{mo:02}-{d:02}T{:02}:{:02}:{:02}Z",
        t / 3600,
        t % 3600 / 60,
        t % 60
    )
}

pub fn object_name(secs: i64) -> String {
    format!("{PREFIX}{}{SUFFIX}", stamp(secs))
}

/// Seconds since the epoch encoded in a backup object name, if it is one of ours.
pub fn parse_object_name(name: &str) -> Option<i64> {
    let s = name.strip_prefix(PREFIX)?.strip_suffix(SUFFIX)?;
    let (date, time) = s.split_once('-')?;
    if date.len() != 8 || time.len() != 6 || !s.bytes().all(|b| b.is_ascii_digit() || b == b'-') {
        return None;
    }
    let n = |src: &str, r: std::ops::Range<usize>| src[r].parse::<i64>().ok();
    let (y, mo, d) = (n(date, 0..4)?, n(date, 4..6)?, n(date, 6..8)?);
    let (h, mi, se) = (n(time, 0..2)?, n(time, 2..4)?, n(time, 4..6)?);
    if !(1..=12).contains(&mo) || !(1..=31).contains(&d) || h > 23 || mi > 59 || se > 59 {
        return None;
    }
    Some(days_from_civil(y, mo as u32, d as u32) * 86_400 + h * 3600 + mi * 60 + se)
}

pub fn now_secs() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

// ------------------------------------------------------------------- retention

/// Names to delete: keep the newest `KEEP_LATEST` backups, plus the newest backup of each
/// UTC day for the last `KEEP_DAYS` days (counted back from `now`). Foreign names are never
/// deleted.
pub fn to_delete(names: &[String], now: i64) -> Vec<String> {
    let mut items: Vec<(i64, &String)> = names
        .iter()
        .filter_map(|n| parse_object_name(n).map(|t| (t, n)))
        .collect();
    items.sort_by(|a, b| b.cmp(a)); // newest first
    let oldest_day = now.div_euclid(86_400) - (KEEP_DAYS - 1);
    let mut seen_days = std::collections::HashSet::new();
    let mut out = Vec::new();
    for (i, (t, name)) in items.iter().enumerate() {
        let day = t.div_euclid(86_400);
        let daily = day >= oldest_day && seen_days.insert(day);
        if i >= KEEP_LATEST && !daily {
            out.push((*name).clone());
        }
    }
    out
}

// ------------------------------------------------------------------ encryption

pub fn key_passphrase(key: &[u8]) -> SecretString {
    SecretString::from(hex(key))
}

pub fn encrypt(plain: &[u8], key: &[u8]) -> Result<Vec<u8>> {
    let mut rec = age::scrypt::Recipient::new(key_passphrase(key));
    rec.set_work_factor(WORK_FACTOR_LOG_N);
    let enc = age::Encryptor::with_recipients(std::iter::once(&rec as &dyn age::Recipient))
        .map_err(|_| "encrypt setup failed".to_string())?;
    let mut out = Vec::new();
    let mut w = enc
        .wrap_output(&mut out)
        .map_err(|_| "encrypt failed".to_string())?;
    w.write_all(plain)
        .and_then(|_| w.finish().map(|_| ()))
        .map_err(|_| "encrypt failed".to_string())?;
    Ok(out)
}

pub fn decrypt(data: &[u8], key: &[u8]) -> Result<Vec<u8>> {
    let dec = age::Decryptor::new(data).map_err(|_| "not an age file".to_string())?;
    let id = age::scrypt::Identity::new(key_passphrase(key));
    let mut r = dec
        .decrypt(std::iter::once(&id as &dyn age::Identity))
        .map_err(|_| "decrypt failed (wrong backup key?)".to_string())?;
    let mut out = Vec::new();
    r.read_to_end(&mut out)
        .map_err(|_| "decrypt failed".to_string())?;
    Ok(out)
}

// ---------------------------------------------------------------------- SigV4

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

fn sha_hex(b: &[u8]) -> String {
    hex(&Sha256::digest(b))
}

fn hmac256(key: &[u8], msg: &[u8]) -> Vec<u8> {
    let mut m = <Hmac<Sha256> as KeyInit>::new_from_slice(key).expect("hmac key");
    m.update(msg);
    m.finalize().into_bytes().to_vec()
}

fn signing_key(secret: &str, date: &str, region: &str, service: &str) -> Vec<u8> {
    let k = hmac256(format!("AWS4{secret}").as_bytes(), date.as_bytes());
    let k = hmac256(&k, region.as_bytes());
    let k = hmac256(&k, service.as_bytes());
    hmac256(&k, b"aws4_request")
}

fn uri_encode(s: &str) -> String {
    s.bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' | b'/' => {
                (b as char).to_string()
            }
            _ => format!("%{b:02X}"),
        })
        .collect()
}

#[derive(Clone)]
pub struct S3Config {
    pub endpoint: String,
    pub access_key: String,
    pub secret_key: String,
}

impl S3Config {
    /// Reads only the three R2 keys from a `KEY=VALUE` secrets file; `None` unless all are set.
    pub fn from_secrets_text(text: &str) -> Option<Self> {
        let (mut ep, mut ak, mut sk) = (None, None, None);
        for line in text.lines() {
            let line = line.trim();
            if line.starts_with('#') {
                continue;
            }
            if let Some((k, v)) = line.split_once('=') {
                let v = v.trim().trim_matches(['"', '\'']).to_string();
                if v.is_empty() {
                    continue;
                }
                match k.trim() {
                    "R2_ENDPOINT" => ep = Some(v),
                    "R2_ACCESS_KEY" => ak = Some(v),
                    "R2_SECRET_KEY" => sk = Some(v),
                    _ => {}
                }
            }
        }
        Some(Self {
            endpoint: ep?.trim_end_matches('/').to_string(),
            access_key: ak?,
            secret_key: sk?,
        })
    }
}

pub struct S3 {
    cfg: S3Config,
    http: reqwest::Client,
}

impl S3 {
    pub fn new(cfg: S3Config) -> Self {
        let http = reqwest::Client::builder()
            .timeout(Duration::from_secs(120))
            .build()
            .expect("http client");
        Self { cfg, http }
    }

    /// Builds the request URL and the signing headers for one request.
    fn sign(
        &self,
        method: &str,
        key: &str,
        query: &[(&str, &str)],
        body: &[u8],
        now: i64,
    ) -> Result<(String, Vec<(&'static str, String)>)> {
        let stamp = stamp(now);
        let amz_date = format!("{}T{}Z", &stamp[..8], &stamp[9..]);
        let date = &stamp[..8];
        let path = if key.is_empty() {
            format!("/{BUCKET}")
        } else {
            format!("/{BUCKET}/{key}")
        };
        let mut q: Vec<(String, String)> = query
            .iter()
            .map(|(k, v)| (uri_encode(k), uri_encode(v)))
            .collect();
        q.sort();
        let query_s = q
            .iter()
            .map(|(k, v)| format!("{k}={v}"))
            .collect::<Vec<_>>()
            .join("&");
        let url = reqwest::Url::parse(&format!("{}{}", self.cfg.endpoint, path))
            .map_err(|_| "bad R2_ENDPOINT".to_string())?;
        let host = match (url.host_str(), url.port()) {
            (Some(h), Some(p)) => format!("{h}:{p}"),
            (Some(h), None) => h.to_string(),
            _ => return Err("bad R2_ENDPOINT".into()),
        };
        let payload = sha_hex(body);
        let canonical = format!(
            "{method}\n{}\n{query_s}\nhost:{host}\nx-amz-content-sha256:{payload}\nx-amz-date:{amz_date}\n\nhost;x-amz-content-sha256;x-amz-date\n{payload}",
            uri_encode(url.path())
        );
        let scope = format!("{date}/{REGION}/s3/aws4_request");
        let to_sign = format!(
            "AWS4-HMAC-SHA256\n{amz_date}\n{scope}\n{}",
            sha_hex(canonical.as_bytes())
        );
        let sig = hex(&hmac256(
            &signing_key(&self.cfg.secret_key, date, REGION, "s3"),
            to_sign.as_bytes(),
        ));
        let auth = format!(
            "AWS4-HMAC-SHA256 Credential={}/{scope}, SignedHeaders=host;x-amz-content-sha256;x-amz-date, Signature={sig}",
            self.cfg.access_key
        );
        let full = if query_s.is_empty() {
            url.to_string()
        } else {
            format!("{url}?{query_s}")
        };
        Ok((
            full,
            vec![
                ("authorization", auth),
                ("x-amz-content-sha256", payload),
                ("x-amz-date", amz_date),
            ],
        ))
    }

    async fn send(
        &self,
        method: reqwest::Method,
        key: &str,
        query: &[(&str, &str)],
        body: Vec<u8>,
    ) -> Result<Vec<u8>> {
        let (url, headers) = self.sign(method.as_str(), key, query, &body, now_secs())?;
        let mut req = self.http.request(method, url);
        for (k, v) in headers {
            req = req.header(k, v);
        }
        let resp = req.body(body).send().await.map_err(|e| {
            format!(
                "R2 request failed ({})",
                if e.is_timeout() { "timeout" } else { "network" }
            )
        })?;
        let status = resp.status();
        let bytes = resp
            .bytes()
            .await
            .map_err(|_| "R2 response read failed".to_string())?;
        if status.is_success() {
            Ok(bytes.to_vec())
        } else {
            Err(format!("R2 returned HTTP {}", status.as_u16()))
        }
    }

    pub async fn put(&self, name: &str, data: Vec<u8>) -> Result<()> {
        self.send(reqwest::Method::PUT, name, &[], data)
            .await
            .map(|_| ())
    }

    pub async fn get(&self, name: &str) -> Result<Vec<u8>> {
        self.send(reqwest::Method::GET, name, &[], Vec::new()).await
    }

    pub async fn delete(&self, name: &str) -> Result<()> {
        self.send(reqwest::Method::DELETE, name, &[], Vec::new())
            .await
            .map(|_| ())
    }

    /// Object names starting with `trickcal-` (first 1000; retention keeps far fewer).
    pub async fn list(&self) -> Result<Vec<String>> {
        let body = self
            .send(
                reqwest::Method::GET,
                "",
                &[("list-type", "2"), ("prefix", PREFIX)],
                Vec::new(),
            )
            .await?;
        let text = String::from_utf8_lossy(&body);
        Ok(text
            .split("<Key>")
            .skip(1)
            .filter_map(|p| p.split_once("</Key>").map(|(k, _)| k.to_string()))
            .collect())
    }
}

// ------------------------------------------------------------------- snapshot

/// Consistent copy of a live (WAL) SQLite file via `VACUUM INTO`.
pub fn snapshot(db: &Path, dest: &Path) -> Result<()> {
    let conn = rusqlite::Connection::open(db).map_err(|_| "cannot open database".to_string())?;
    conn.busy_timeout(Duration::from_secs(10))
        .map_err(|_| "cannot open database".to_string())?;
    let _ = std::fs::remove_file(dest);
    let sql = format!(
        "VACUUM INTO '{}'",
        dest.to_string_lossy().replace('\'', "''")
    );
    conn.execute_batch(&sql)
        .map_err(|_| "snapshot failed".to_string())
}

// -------------------------------------------------------------- Backup service

#[derive(Default)]
struct State {
    last_at: Option<i64>,
    last_error: Option<String>,
}

pub struct Backup {
    db_path: PathBuf,
    key_path: PathBuf,
    tmp_dir: PathBuf,
    s3: Option<S3>,
    state: Mutex<State>,
    run_lock: tokio::sync::Mutex<()>,
}

fn secrets_path(admin: &Path) -> PathBuf {
    std::env::var_os("TRICKCAL_SECRETS")
        .map(PathBuf::from)
        .unwrap_or_else(|| admin.join("secrets.env"))
}

impl Backup {
    /// `admin` is `%LOCALAPPDATA%\trickcal-admin`; R2 keys come from `secrets.env` there
    /// (or `TRICKCAL_SECRETS`, like the server).
    pub fn from_admin_dir(admin: &Path) -> Arc<Self> {
        let cfg = std::fs::read_to_string(secrets_path(admin))
            .ok()
            .and_then(|t| S3Config::from_secrets_text(&t));
        Self::new(admin, cfg)
    }

    pub fn new(admin: &Path, cfg: Option<S3Config>) -> Arc<Self> {
        Arc::new(Self {
            db_path: admin.join("data").join("trickcal.db"),
            key_path: admin.join("keys").join("backup.key"),
            tmp_dir: admin.join("backup-tmp"),
            s3: cfg.map(S3::new),
            state: Mutex::new(State::default()),
            run_lock: tokio::sync::Mutex::new(()),
        })
    }

    pub fn enabled(&self) -> bool {
        self.s3.is_some()
    }

    /// Fields merged into `/status`.
    pub fn status_json(&self) -> serde_json::Value {
        let st = self.state.lock().expect("backup state");
        serde_json::json!({
            "backup_enabled": self.enabled(),
            "last_backup_at": st.last_at.map(rfc3339),
            "last_backup_error": st.last_error,
        })
    }

    /// One backup + retention pass. No-op (and no error) when R2 is not configured or the
    /// database does not exist yet.
    pub async fn run_once(&self) {
        let Some(s3) = &self.s3 else { return };
        if !self.db_path.exists() {
            return;
        }
        let _guard = self.run_lock.lock().await;
        let result = self.try_run(s3).await;
        let mut st = self.state.lock().expect("backup state");
        match result {
            Ok(()) => {
                st.last_at = Some(now_secs());
                st.last_error = None;
            }
            Err(e) => st.last_error = Some(e),
        }
    }

    async fn try_run(&self, s3: &S3) -> Result<()> {
        let key = std::fs::read(&self.key_path).map_err(|_| "backup key missing".to_string())?;
        let (db, tmp_dir) = (self.db_path.clone(), self.tmp_dir.clone());
        let encrypted = tokio::task::spawn_blocking(move || -> Result<Vec<u8>> {
            std::fs::create_dir_all(&tmp_dir).map_err(|_| "cannot create temp dir".to_string())?;
            let tmp = tmp_dir.join("snapshot.db");
            let res = snapshot(&db, &tmp)
                .and_then(|_| std::fs::read(&tmp).map_err(|_| "snapshot read failed".to_string()))
                .and_then(|plain| encrypt(&plain, &key));
            let _ = std::fs::remove_file(&tmp);
            res
        })
        .await
        .map_err(|_| "backup task failed".to_string())??;
        let now = now_secs();
        s3.put(&object_name(now), encrypted).await?;
        for name in to_delete(&s3.list().await?, now) {
            s3.delete(&name).await?;
        }
        Ok(())
    }

    /// Runs `run_once` every `INTERVAL` (first run after one interval, so the server has
    /// time to create the database). Returns at once when R2 is not configured.
    pub async fn run_forever(self: Arc<Self>) {
        if !self.enabled() {
            return;
        }
        let mut tick = tokio::time::interval(INTERVAL);
        tick.tick().await;
        loop {
            tick.tick().await;
            self.run_once().await;
        }
    }
}

// --------------------------------------------------------------------- restore

/// `admin-daemon restore-db [--file name] [--to path]`: download (default: newest), decrypt
/// and write the database file. Stopping the server and keeping the old file is the
/// caller's job (`tools/restore-db.ps1`).
pub async fn restore_cli(admin: &Path, args: &[String]) -> Result<String> {
    let (mut file, mut to) = (None, admin.join("data").join("trickcal.db"));
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--file" => file = Some(it.next().ok_or("--file needs a value")?.clone()),
            "--to" => to = PathBuf::from(it.next().ok_or("--to needs a value")?),
            other => return Err(format!("unknown argument {other}")),
        }
    }
    let cfg = std::fs::read_to_string(secrets_path(admin))
        .ok()
        .and_then(|t| S3Config::from_secrets_text(&t))
        .ok_or("R2 keys are not set in secrets.env")?;
    let key =
        std::fs::read(admin.join("keys").join("backup.key")).map_err(|_| "backup key missing")?;
    let s3 = S3::new(cfg);
    let name = match file {
        Some(f) => f,
        None => {
            let mut names: Vec<(i64, String)> = s3
                .list()
                .await?
                .into_iter()
                .filter_map(|n| parse_object_name(&n).map(|t| (t, n)))
                .collect();
            names.sort();
            names.pop().ok_or("no backups found")?.1
        }
    };
    let plain = decrypt(&s3.get(&name).await?, &key)?;
    if let Some(parent) = to.parent() {
        std::fs::create_dir_all(parent).map_err(|_| "cannot create target folder")?;
    }
    let part = to.with_extension("db.restoring");
    std::fs::write(&part, plain).map_err(|_| "cannot write target")?;
    std::fs::rename(&part, &to).map_err(|_| "cannot replace target")?;
    Ok(format!("restored {name} -> {}", to.display()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{
        Router,
        body::Bytes,
        extract::State,
        http::{HeaderMap, Method, StatusCode, Uri},
    };
    use std::collections::BTreeMap;

    const KEY: [u8; 32] = [7; 32];

    #[test]
    fn encrypt_decrypt_round_trip() {
        let plain = b"SQLite format 3\0 pretend database".to_vec();
        let enc = encrypt(&plain, &KEY).unwrap();
        assert!(enc.starts_with(b"age-encryption.org/v1"));
        assert!(!enc.windows(plain.len()).any(|w| w == plain.as_slice()));
        assert_eq!(decrypt(&enc, &KEY).unwrap(), plain);
        assert!(decrypt(&enc, &[8; 32]).is_err());
    }

    #[test]
    fn names_round_trip() {
        let t = 1_800_000_000;
        assert_eq!(
            object_name(1_700_000_000),
            "trickcal-20231114-221320.db.age"
        );
        assert_eq!(parse_object_name(&object_name(t)), Some(t));
        assert_eq!(parse_object_name("trickcal-2024.db.age"), None);
        assert_eq!(parse_object_name("other.db.age"), None);
        assert_eq!(parse_object_name("trickcal-20241301-000000.db.age"), None);
    }

    #[test]
    fn sigv4_signing_key_matches_aws_example() {
        let k = signing_key(
            "wJalrXUtnFEMI/K7MDENG+bPxRfiCYEXAMPLEKEY",
            "20150830",
            "us-east-1",
            "iam",
        );
        assert_eq!(
            hex(&k),
            "c4afb1cc5771d871763a393e44b703571b55cc28424d1a5e86da6ed3c154a4b9"
        );
    }

    #[test]
    fn retention_keeps_latest_48_and_one_per_day_for_30_days() {
        let now = 1_800_000_000 / 86_400 * 86_400 + 40_000;
        // Every 10 minutes for 5 days = 720 backups, then one per day for 60 more days.
        let mut names: Vec<String> = (0..720).map(|i| object_name(now - i * 600)).collect();
        for d in 5..65 {
            names.push(object_name(now - d * 86_400));
        }
        names.push("unrelated.txt".into());
        let del = to_delete(&names, now);
        assert!(!del.contains(&"unrelated.txt".to_string()));
        let kept: Vec<i64> = names
            .iter()
            .filter(|n| !del.contains(n))
            .filter_map(|n| parse_object_name(n))
            .collect();
        for i in 0..48 {
            assert!(kept.contains(&(now - i * 600)), "latest {i} missing");
        }
        let today = now.div_euclid(86_400);
        let cutoff_day = today - (KEEP_DAYS - 1);
        // Nothing older than the window survives unless it is among the newest 48.
        assert!(
            kept.iter()
                .all(|t| t.div_euclid(86_400) >= cutoff_day || *t >= now - 47 * 600)
        );
        // Every day in the window still has a backup.
        for day in cutoff_day..=today {
            assert!(
                kept.iter().any(|t| t.div_euclid(86_400) == day),
                "day {day} lost"
            );
        }
        assert!(kept.len() <= 48 + 30);
        // Fewer than 48 backups: nothing is deleted.
        let few: Vec<String> = (0..10).map(|i| object_name(now - i * 600)).collect();
        assert!(to_delete(&few, now).is_empty());
    }

    type Store = Arc<Mutex<BTreeMap<String, Vec<u8>>>>;

    async fn fake_s3(
        State(store): State<Store>,
        method: Method,
        uri: Uri,
        headers: HeaderMap,
        body: Bytes,
    ) -> (StatusCode, Vec<u8>) {
        let auth = headers
            .get("authorization")
            .and_then(|v| v.to_str().ok())
            .unwrap_or("");
        if !auth.starts_with("AWS4-HMAC-SHA256 Credential=AK/")
            || !auth.contains("/auto/s3/aws4_request")
            || headers.get("x-amz-date").is_none()
        {
            return (StatusCode::FORBIDDEN, Vec::new());
        }
        let key = uri
            .path()
            .strip_prefix("/trickcal-backup")
            .unwrap()
            .trim_start_matches('/')
            .to_string();
        let mut s = store.lock().unwrap();
        match method {
            Method::PUT => {
                s.insert(key, body.to_vec());
                (StatusCode::OK, Vec::new())
            }
            Method::DELETE => {
                s.remove(&key);
                (StatusCode::NO_CONTENT, Vec::new())
            }
            Method::GET if key.is_empty() => {
                assert!(uri.query().unwrap().contains("list-type=2"));
                let xml: String = s
                    .keys()
                    .map(|k| format!("<Contents><Key>{k}</Key></Contents>"))
                    .collect();
                (
                    StatusCode::OK,
                    format!("<ListBucketResult>{xml}</ListBucketResult>").into_bytes(),
                )
            }
            Method::GET => match s.get(&key) {
                Some(b) => (StatusCode::OK, b.clone()),
                None => (StatusCode::NOT_FOUND, Vec::new()),
            },
            _ => (StatusCode::METHOD_NOT_ALLOWED, Vec::new()),
        }
    }

    async fn spawn_fake() -> (String, Store) {
        let store: Store = Arc::default();
        let app = Router::new().fallback(fake_s3).with_state(store.clone());
        let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url = format!("http://{}", l.local_addr().unwrap());
        tokio::spawn(async move { axum::serve(l, app).await.unwrap() });
        (url, store)
    }

    fn cfg(endpoint: String) -> S3Config {
        S3Config {
            endpoint,
            access_key: "AK".into(),
            secret_key: "SK".into(),
        }
    }

    fn make_admin(dir: &Path) {
        std::fs::create_dir_all(dir.join("data")).unwrap();
        std::fs::create_dir_all(dir.join("keys")).unwrap();
        std::fs::write(dir.join("keys").join("backup.key"), KEY).unwrap();
        let conn = rusqlite::Connection::open(dir.join("data").join("trickcal.db")).unwrap();
        conn.pragma_update(None, "journal_mode", "WAL").unwrap();
        conn.execute_batch("CREATE TABLE t(v TEXT); INSERT INTO t VALUES ('hello');")
            .unwrap();
    }

    #[tokio::test]
    async fn uploads_to_fake_s3_and_restores_same_data() {
        let (url, store) = spawn_fake().await;
        let tmp = tempfile::tempdir().unwrap();
        make_admin(tmp.path());
        // Three old backups on the same old day plus a foreign file: with fewer than 48
        // backups in total nothing may be deleted.
        let old_day = now_secs() - 40 * 86_400;
        {
            let mut s = store.lock().unwrap();
            for i in 0..3 {
                s.insert(object_name(old_day + i * 600), vec![1]);
            }
            s.insert("foreign.txt".into(), vec![2]);
        }
        let backup = Backup::new(tmp.path(), Some(cfg(url.clone())));
        backup.run_once().await;
        let st = backup.status_json();
        assert_eq!(st["backup_enabled"], true);
        assert!(st["last_backup_error"].is_null(), "{st}");
        assert!(st["last_backup_at"].as_str().unwrap().ends_with('Z'));
        {
            let s = store.lock().unwrap();
            assert!(s.contains_key("foreign.txt"));
            assert_eq!(s.keys().filter(|k| k.ends_with(SUFFIX)).count(), 4);
        }

        // Restore through the CLI path into a different folder.
        let restore_dir = tempfile::tempdir().unwrap();
        let target = restore_dir.path().join("restored.db");
        std::fs::write(
            tmp.path().join("secrets.env"),
            format!("R2_ENDPOINT={url}\nR2_ACCESS_KEY=AK\nR2_SECRET_KEY=SK\n"),
        )
        .unwrap();
        let msg = restore_cli(
            tmp.path(),
            &["--to".into(), target.to_string_lossy().into()],
        )
        .await
        .unwrap();
        assert!(msg.starts_with("restored trickcal-"), "{msg}");
        let conn = rusqlite::Connection::open(&target).unwrap();
        let v: String = conn.query_row("SELECT v FROM t", [], |r| r.get(0)).unwrap();
        assert_eq!(v, "hello");
    }

    #[tokio::test]
    async fn disabled_without_r2_keys_is_quiet() {
        let tmp = tempfile::tempdir().unwrap();
        make_admin(tmp.path());
        let backup = Backup::new(tmp.path(), None);
        backup.run_once().await;
        let st = backup.status_json();
        assert_eq!(st["backup_enabled"], false);
        assert!(st["last_backup_at"].is_null());
        assert!(st["last_backup_error"].is_null());
        assert!(S3Config::from_secrets_text("R2_ENDPOINT=http://x\nR2_ACCESS_KEY=a\n").is_none());
        assert!(
            S3Config::from_secrets_text(
                "# c\nR2_ENDPOINT=http://x/\nR2_ACCESS_KEY=a\nR2_SECRET_KEY=b\n"
            )
            .is_some()
        );
    }

    #[tokio::test]
    async fn upload_failure_is_reported_without_secrets() {
        let tmp = tempfile::tempdir().unwrap();
        make_admin(tmp.path());
        let backup = Backup::new(tmp.path(), Some(cfg("http://127.0.0.1:9".into())));
        backup.run_once().await;
        let st = backup.status_json();
        let err = st["last_backup_error"].as_str().unwrap();
        assert!(!err.contains("SK") && !err.contains("AK"), "{err}");
        assert!(st["last_backup_at"].is_null());
    }
}
