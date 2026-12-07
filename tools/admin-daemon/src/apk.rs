//! Phone app updates: builds the admin APK and the public player APK from the live checkout.
//!
//! - `Builder` (`admin-app`): debug-signed with this PC's debug keystore, served privately at `/app/*`.
//! - `PlayerBuilder` (`player-app`): release-signed with `<admin_dir>/keys/player-release.jks`
//!   (auto-bootstrapped via `keytool` on first build or overridden via `secrets.env`), written as
//!   immutable versioned APKs + `player-app.json` into `TRICKCAL_DOWNLOAD_DIR` or `<admin_dir>/downloads`.
use rand::RngExt;
use sha2::{Digest, Sha256};
use std::{
    collections::HashMap,
    fs::OpenOptions,
    io::Write,
    path::{Path, PathBuf},
    process::Command,
    sync::Arc,
    time::{Duration, SystemTime, UNIX_EPOCH},
};
use tokio::sync::Mutex;

pub const APK_FILE: &str = "trickcal-admin.apk";
const META_FILE: &str = "meta.json";

pub const PLAYER_META_FILE: &str = "player-app.json";
const PLAYER_KEYSTORE_FILE: &str = "player-release.jks";
const PLAYER_PASS_FILE: &str = "player-keystore.pass";
const PLAYER_LOCK_FILE: &str = "player-keystore.lock";
const DEFAULT_PLAYER_KEY_ALIAS: &str = "trickcal-player";

#[derive(Debug, Clone, PartialEq)]
pub struct Meta {
    pub version_code: i64,
    pub version_name: String,
    pub size: u64,
    pub sha256: String,
    pub built_at: u64,
    pub commit: String,
}

impl Meta {
    pub fn to_json(&self) -> serde_json::Value {
        serde_json::json!({
            "version_code": self.version_code,
            "version_name": self.version_name,
            "size": self.size,
            "sha256": self.sha256,
            "built_at": self.built_at,
            "commit": self.commit,
        })
    }

    pub fn from_json(v: &serde_json::Value) -> Option<Meta> {
        Some(Meta {
            version_code: v.get("version_code")?.as_i64()?,
            version_name: v.get("version_name")?.as_str()?.to_owned(),
            size: v.get("size")?.as_u64()?,
            sha256: v.get("sha256")?.as_str()?.to_owned(),
            built_at: v.get("built_at")?.as_u64()?,
            commit: v.get("commit")?.as_str()?.to_owned(),
        })
    }
}

/// `(versionCode, versionName)` from Gradle's `output-metadata.json`.
pub fn parse_output_metadata(text: &str) -> Option<(i64, String)> {
    let v: serde_json::Value = serde_json::from_str(text).ok()?;
    let e = v.get("elements")?.as_array()?.first()?;
    Some((
        e.get("versionCode")?.as_i64()?,
        e.get("versionName")?.as_str()?.to_owned(),
    ))
}

pub fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

#[derive(Default)]
struct State {
    building: bool,
    /// Another build was asked for while one ran.
    again: bool,
    last_error: Option<String>,
}

#[derive(Clone)]
pub struct Builder {
    root: PathBuf,
    dir: PathBuf,
    state: Arc<Mutex<State>>,
}

impl Builder {
    /// `dir`: where the built APK and its meta live (`%LOCALAPPDATA%\trickcal-admin\apk`).
    pub fn new(root: PathBuf, dir: PathBuf) -> Self {
        Builder {
            root,
            dir,
            state: Arc::default(),
        }
    }

    pub fn apk_path(&self) -> PathBuf {
        self.dir.join(APK_FILE)
    }

    pub fn meta(&self) -> Option<Meta> {
        let text = std::fs::read_to_string(self.dir.join(META_FILE)).ok()?;
        Meta::from_json(&serde_json::from_str(&text).ok()?)
    }

    pub async fn status_json(&self) -> serde_json::Value {
        let s = self.state.lock().await;
        let mut v = self
            .meta()
            .map(|m| m.to_json())
            .unwrap_or_else(|| serde_json::json!({ "version_code": null }));
        v["building"] = s.building.into();
        v["last_error"] = s.last_error.clone().into();
        v
    }

    /// Latest commit that changed `admin-app/` in the live checkout.
    fn app_commit(&self) -> Option<String> {
        git_dir_commit(&self.root, "admin-app")
    }

    /// True when no APK was built yet or it predates the latest `admin-app/` commit.
    pub fn is_stale(&self) -> bool {
        match (self.meta(), self.app_commit()) {
            (Some(m), Some(c)) => m.commit != c || !self.apk_path().exists(),
            (None, Some(_)) => true,
            _ => false,
        }
    }

    /// Starts a background build; a request during a build runs once more afterwards.
    /// Returns the result of the last build it ran (for logging).
    pub async fn build(&self) -> Option<Result<Meta, String>> {
        {
            let mut s = self.state.lock().await;
            if s.building {
                s.again = true;
                return None;
            }
            s.building = true;
        }
        let mut last;
        loop {
            let me = self.clone();
            last = tokio::task::spawn_blocking(move || me.build_once())
                .await
                .unwrap_or_else(|e| Err(e.to_string()));
            let mut s = self.state.lock().await;
            s.last_error = last.as_ref().err().cloned();
            if s.again {
                s.again = false;
                continue;
            }
            s.building = false;
            break;
        }
        Some(last)
    }

    fn build_once(&self) -> Result<Meta, String> {
        let app = self.root.join("admin-app");
        let commit = self.app_commit().ok_or("git: no admin-app commit")?;
        let mut cmd = Command::new(app.join(if cfg!(windows) {
            "gradlew.bat"
        } else {
            "gradlew"
        }));
        cmd.args(["assembleDebug", "--no-daemon", "-q"])
            .current_dir(&app);
        if std::env::var_os("ANDROID_HOME").is_none()
            && std::env::var_os("ANDROID_SDK_ROOT").is_none()
            && let Some(sdk) = default_sdk()
        {
            cmd.env("ANDROID_HOME", sdk);
        }
        let out = cmd.output().map_err(|e| format!("gradle: {e}"))?;
        if !out.status.success() {
            let err = String::from_utf8_lossy(&out.stderr);
            let tail: String = err.lines().rev().take(6).collect::<Vec<_>>().join(" | ");
            return Err(format!("앱 빌드 실패: {tail}"));
        }
        let outputs = app.join("app/build/outputs/apk/debug");
        let (version_code, version_name) =
            std::fs::read_to_string(outputs.join("output-metadata.json"))
                .ok()
                .and_then(|t| parse_output_metadata(&t))
                .ok_or("앱 빌드 결과에 버전 정보가 없습니다")?;
        let bytes =
            std::fs::read(outputs.join("app-debug.apk")).map_err(|e| format!("apk: {e}"))?;
        std::fs::create_dir_all(&self.dir).map_err(|e| e.to_string())?;
        // Write next to the served file and rename, so a download never sees half a file.
        let tmp = self.dir.join(format!("{APK_FILE}.tmp"));
        std::fs::write(&tmp, &bytes).map_err(|e| e.to_string())?;
        rename_with_retry(&tmp, &self.apk_path())?;
        let meta = Meta {
            version_code,
            version_name,
            size: bytes.len() as u64,
            sha256: sha256_hex(&bytes),
            built_at: now_unix_secs(),
            commit,
        };
        let meta_tmp = self.dir.join(format!("{META_FILE}.tmp"));
        std::fs::write(&meta_tmp, meta.to_json().to_string()).map_err(|e| e.to_string())?;
        rename_with_retry(&meta_tmp, &self.dir.join(META_FILE))?;
        Ok(meta)
    }
}

// ---------------------------------------------------------------- player-app release builder

#[derive(Debug, Clone, PartialEq)]
pub struct PlayerMeta {
    pub apk_file: String,
    pub version_code: i64,
    pub version_name: String,
    pub size_bytes: u64,
    pub sha256: String,
    pub built_at: u64,
    pub commit: String,
    pub game_url: String,
    pub min_sdk: i64,
    pub guest_only: bool,
}

impl PlayerMeta {
    pub fn to_json(&self) -> serde_json::Value {
        serde_json::json!({
            "apk_file": self.apk_file,
            "version_code": self.version_code,
            "version_name": self.version_name,
            "size_bytes": self.size_bytes,
            "sha256": self.sha256,
            "built_at": self.built_at,
            "commit": self.commit,
            "game_url": self.game_url,
            "min_sdk": self.min_sdk,
            "guest_only": self.guest_only,
        })
    }

    pub fn from_json(v: &serde_json::Value) -> Option<PlayerMeta> {
        let apk_file = v.get("apk_file")?.as_str()?.to_owned();
        if !is_safe_apk_filename(&apk_file) {
            return None;
        }
        Some(PlayerMeta {
            apk_file,
            version_code: v.get("version_code")?.as_i64()?,
            version_name: v.get("version_name")?.as_str()?.to_owned(),
            size_bytes: v.get("size_bytes")?.as_u64()?,
            sha256: v.get("sha256")?.as_str()?.to_owned(),
            built_at: v.get("built_at")?.as_u64()?,
            commit: v.get("commit")?.as_str()?.to_owned(),
            game_url: v.get("game_url")?.as_str()?.to_owned(),
            min_sdk: v.get("min_sdk").and_then(|x| x.as_i64()).unwrap_or(26),
            guest_only: v
                .get("guest_only")
                .and_then(|x| x.as_bool())
                .unwrap_or(false),
        })
    }
}

pub struct PlayerBuildOutcome {
    pub meta: PlayerMeta,
    pub created_key: bool,
}

pub fn is_safe_apk_filename(name: &str) -> bool {
    !name.is_empty()
        && name.ends_with(".apk")
        && !name.contains('/')
        && !name.contains('\\')
        && !name.contains("..")
}

/// Validates an HTTPS origin and normalizes it with a trailing `/` (`https://host[:port]/`).
pub fn normalize_game_url(raw: &str) -> Result<String, String> {
    let trimmed = raw
        .trim_start_matches('\u{feff}')
        .trim()
        .trim_matches(['"', '\'']);
    let url = reqwest::Url::parse(trimmed)
        .map_err(|_| "유효하지 않은 공개 게임 주소 형식입니다".to_owned())?;
    if url.scheme() != "https"
        || url.host_str().is_none()
        || !url.username().is_empty()
        || url.password().is_some()
        || !matches!(url.path(), "" | "/")
        || url.query().is_some()
        || url.fragment().is_some()
    {
        return Err("공개 게임 주소는 쿼리·경로가 없는 https:// 출처여야 합니다".into());
    }
    Ok(format!("{}/", url.origin().ascii_serialization()))
}

pub fn parse_secrets_kv(text: &str) -> HashMap<String, String> {
    let mut map = HashMap::new();
    for line in text.lines() {
        let line = line.trim_start_matches('\u{feff}').trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if let Some((k, v)) = line.split_once('=') {
            let v = v.trim().trim_matches(['"', '\'']);
            if !v.is_empty() {
                map.insert(k.trim().to_owned(), v.to_owned());
            }
        }
    }
    map
}

pub fn resolve_game_url_from(
    env_url: Option<&str>,
    secrets_text: Option<&str>,
    tailscale_status: Option<&str>,
) -> Result<String, String> {
    if let Some(u) = env_url.map(str::trim).filter(|s| !s.is_empty()) {
        return normalize_game_url(u);
    }
    if let Some(text) = secrets_text {
        let kv = parse_secrets_kv(text);
        if let Some(u) = kv.get("TRICKCAL_PUBLIC_URL") {
            return normalize_game_url(u);
        }
    }
    if let Some(ts) = tailscale_status
        && let Some(funnel) = crate::tunnel::funnel_url_from_status_json(ts)
    {
        return normalize_game_url(&funnel);
    }
    Err("공개 게임 주소(TRICKCAL_PUBLIC_URL/Funnel)를 확인할 수 없습니다".into())
}

struct SigningCreds {
    keystore_path: PathBuf,
    store_password: String,
    key_alias: String,
    key_password: String,
    created_key: bool,
}

struct LockGuard(PathBuf);
impl Drop for LockGuard {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

fn acquire_key_lock(keys_dir: &Path) -> Result<LockGuard, String> {
    std::fs::create_dir_all(keys_dir).map_err(|e| format!("keys 폴더 생성 실패: {e}"))?;
    let lock_path = keys_dir.join(PLAYER_LOCK_FILE);
    for _ in 0..50 {
        match OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&lock_path)
        {
            Ok(mut f) => {
                let _ = writeln!(f, "{}", std::process::id());
                return Ok(LockGuard(lock_path));
            }
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
                if let Ok(meta) = std::fs::metadata(&lock_path)
                    && let Ok(modified) = meta.modified()
                    && modified
                        .elapsed()
                        .is_ok_and(|d| d > Duration::from_secs(600))
                {
                    let _ = std::fs::remove_file(&lock_path);
                    continue;
                }
                std::thread::sleep(Duration::from_millis(100));
            }
            Err(_) => return Err("플레이어 키스토어 잠금 파일을 열 수 없습니다".into()),
        }
    }
    Err("플레이어 키스토어 잠금 대기 시간을 초과했습니다".into())
}

fn clean_secret_file_text(raw: &str) -> String {
    raw.trim_start_matches('\u{feff}').trim().to_owned()
}

/// Ensures `player-keystore.pass` and `player-release.jks` exist without risking overwrite.
fn ensure_auto_keystore(
    keys_dir: &Path,
    generate_jks: impl FnOnce(&Path, &str) -> Result<(), String>,
) -> Result<(PathBuf, String, bool), String> {
    let _lock = acquire_key_lock(keys_dir)?;
    let jks_path = keys_dir.join(PLAYER_KEYSTORE_FILE);
    let pass_path = keys_dir.join(PLAYER_PASS_FILE);

    let password = if pass_path.exists() {
        let text = std::fs::read_to_string(&pass_path)
            .map_err(|_| "플레이어 키스토어 비밀번호 파일을 읽을 수 없습니다".to_owned())?;
        let cleaned = clean_secret_file_text(&text);
        if cleaned.len() < 16 {
            return Err("플레이어 키스토어 비밀번호 파일이 비어 있거나 손상되었습니다".into());
        }
        cleaned
    } else if jks_path.exists() {
        // Irreversible-loss guard: never regenerate the password when the keystore already exists.
        return Err(
            "플레이어 릴리즈 키스토어는 존재하나 비밀번호 파일이 없어 재생성을 중단했습니다".into(),
        );
    } else {
        let mut rng = rand::rng();
        let generated: String = (0..64)
            .map(|_| format!("{:x}", rng.random_range(0..16u8)))
            .collect();
        match OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&pass_path)
        {
            Ok(mut f) => {
                f.write_all(generated.as_bytes()).map_err(|_| {
                    "플레이어 키스토어 비밀번호 파일을 기록하지 못했습니다".to_owned()
                })?;
                generated
            }
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
                let text = std::fs::read_to_string(&pass_path)
                    .map_err(|_| "플레이어 키스토어 비밀번호 파일을 읽을 수 없습니다".to_owned())?;
                let cleaned = clean_secret_file_text(&text);
                if cleaned.len() < 16 {
                    return Err("플레이어 키스토어 비밀번호 파일이 손상되었습니다".into());
                }
                cleaned
            }
            Err(_) => {
                return Err("플레이어 키스토어 비밀번호 파일을 생성할 수 없습니다".into());
            }
        }
    };

    if jks_path.is_file() {
        return Ok((jks_path, password, false));
    }

    let tmp_jks = keys_dir.join(format!("player-release.{}.jks.tmp", std::process::id()));
    let _ = std::fs::remove_file(&tmp_jks);
    generate_jks(&tmp_jks, &password)?;
    if !tmp_jks.is_file() {
        return Err("플레이어 릴리즈 키스토어 생성 결과가 없습니다".into());
    }
    if jks_path.exists() {
        let _ = std::fs::remove_file(&tmp_jks);
        return Ok((jks_path, password, false));
    }
    std::fs::rename(&tmp_jks, &jks_path).map_err(|_| {
        let _ = std::fs::remove_file(&tmp_jks);
        "플레이어 릴리즈 키스토어 파일을 배치하지 못했습니다".to_owned()
    })?;
    Ok((jks_path, password, true))
}

fn find_keytool() -> PathBuf {
    let exe = if cfg!(windows) {
        "keytool.exe"
    } else {
        "keytool"
    };
    let java_home = std::env::var_os("JAVA_HOME").map(|h| Path::new(&h).join("bin").join(exe));
    let studio_prog = cfg!(windows)
        .then(|| PathBuf::from(r"C:\Program Files\Android\Android Studio\jbr\bin\keytool.exe"));
    let studio_local = cfg!(windows)
        .then(|| {
            std::env::var_os("LOCALAPPDATA")
                .map(|d| Path::new(&d).join(r"Programs\Android Studio\jbr\bin\keytool.exe"))
        })
        .flatten();
    [java_home, studio_prog, studio_local]
        .into_iter()
        .flatten()
        .find(|p| p.is_file())
        .unwrap_or_else(|| PathBuf::from(exe))
}

fn run_keytool_genkeypair(tmp_jks: &Path, password: &str) -> Result<(), String> {
    let out = Command::new(find_keytool())
        .args([
            "-genkeypair",
            "-noprompt",
            "-storetype",
            "PKCS12",
            "-keyalg",
            "RSA",
            "-keysize",
            "2048",
            "-validity",
            "10000",
            "-alias",
            DEFAULT_PLAYER_KEY_ALIAS,
            "-dname",
            "CN=TrickcalPlayer,O=UnofficialFanWork",
            "-storepass:env",
            "TRICKCAL_KEYSTORE_PASSWORD",
            "-keypass:env",
            "TRICKCAL_KEYSTORE_PASSWORD",
            "-keystore",
        ])
        .arg(tmp_jks)
        .env("TRICKCAL_KEYSTORE_PASSWORD", password)
        .output()
        .map_err(|_| "JDK keytool 실행에 실패했습니다(JDK 17 설치 확인)".to_owned())?;
    if !out.status.success() {
        let _ = std::fs::remove_file(tmp_jks);
        return Err(format!(
            "플레이어 키스토어 생성 실패 (keytool 종료 코드 {:?})",
            out.status.code()
        ));
    }
    Ok(())
}

#[derive(Default)]
struct PlayerState {
    building: bool,
    again: bool,
    last_error: Option<String>,
    last_failed_target: Option<(String, String)>,
}

#[derive(Clone)]
pub struct PlayerBuilder {
    root: PathBuf,
    admin_dir: PathBuf,
    download_dir: PathBuf,
    state: Arc<Mutex<PlayerState>>,
}

impl PlayerBuilder {
    pub fn new(root: PathBuf, admin_dir: PathBuf, download_dir: PathBuf) -> Self {
        Self {
            root,
            admin_dir,
            download_dir,
            state: Arc::default(),
        }
    }

    pub fn default_download_dir(admin_dir: &Path) -> PathBuf {
        std::env::var_os("TRICKCAL_DOWNLOAD_DIR")
            .map(PathBuf::from)
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or_else(|| admin_dir.join("downloads"))
    }

    pub fn meta(&self) -> Option<PlayerMeta> {
        let text = std::fs::read_to_string(self.download_dir.join(PLAYER_META_FILE)).ok()?;
        PlayerMeta::from_json(&serde_json::from_str(&text).ok()?)
    }

    fn secrets_path(&self) -> PathBuf {
        std::env::var_os("TRICKCAL_SECRETS")
            .map(PathBuf::from)
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or_else(|| self.admin_dir.join("secrets.env"))
    }

    fn read_secrets_text(&self) -> Option<String> {
        std::fs::read_to_string(self.secrets_path()).ok()
    }

    fn player_commit(&self) -> Option<String> {
        git_dir_commit(&self.root, "player-app")
    }

    pub fn resolve_game_url(&self) -> Result<String, String> {
        let env_url = std::env::var("TRICKCAL_PUBLIC_URL").ok();
        let secrets = self.read_secrets_text();
        // Avoid calling the Tailscale CLI when env or secrets.env already names the public URL.
        if let Ok(url) = resolve_game_url_from(env_url.as_deref(), secrets.as_deref(), None) {
            return Ok(url);
        }
        let ts = crate::tunnel::tailscale_status_json();
        resolve_game_url_from(env_url.as_deref(), secrets.as_deref(), ts.as_deref())
    }

    /// Blocking check: returns `Some((commit, game_url))` when an automatic rebuild is needed.
    /// Returns `None` when the current APK is up to date OR when the public URL is not online yet.
    pub fn pending_target(&self) -> Option<(String, String)> {
        let commit = self.player_commit()?;
        let current = self.meta();
        let has_apk = current
            .as_ref()
            .is_some_and(|m| self.download_dir.join(&m.apk_file).is_file());
        let Ok(game_url) = self.resolve_game_url() else {
            return None;
        };
        let up_to_date = has_apk
            && current
                .as_ref()
                .is_some_and(|m| m.commit == commit && m.game_url == game_url);
        (!up_to_date).then_some((commit, game_url))
    }

    /// Non-blocking check before spawning an automatic build from `main.rs` or `deploy::watch`.
    pub async fn should_trigger_auto_build(&self) -> bool {
        let failed = {
            let s = self.state.lock().await;
            if s.building {
                return false;
            }
            s.last_failed_target.clone()
        };
        let me = self.clone();
        let pending = tokio::task::spawn_blocking(move || me.pending_target())
            .await
            .ok()
            .flatten();
        match pending {
            Some(target) => failed.as_ref() != Some(&target),
            None => false,
        }
    }

    pub async fn build(&self, clear_failed: bool) -> Option<Result<PlayerBuildOutcome, String>> {
        {
            let mut s = self.state.lock().await;
            if clear_failed {
                s.last_failed_target = None;
            }
            if s.building {
                s.again = true;
                return None;
            }
            s.building = true;
        }
        let mut last;
        loop {
            let failed_snapshot = self.state.lock().await.last_failed_target.clone();
            let me = self.clone();
            let (outcome, attempted_target) =
                tokio::task::spawn_blocking(move || me.build_once(failed_snapshot.as_ref()))
                    .await
                    .unwrap_or_else(|e| (Err(e.to_string()), None));
            let mut s = self.state.lock().await;
            match &outcome {
                Ok(_) => {
                    s.last_error = None;
                    s.last_failed_target = None;
                }
                Err(e) => {
                    s.last_error = Some(e.clone());
                    if let Some(target) = attempted_target {
                        s.last_failed_target = Some(target);
                    }
                }
            }
            last = outcome;
            if s.again {
                s.again = false;
                continue;
            }
            s.building = false;
            break;
        }
        Some(last)
    }

    fn resolve_signing_creds(&self) -> Result<SigningCreds, String> {
        let env_non_empty = |k: &str| {
            std::env::var(k)
                .ok()
                .map(|v| v.trim().to_owned())
                .filter(|v| !v.is_empty())
        };
        if let (Some(path), Some(pass)) = (
            env_non_empty("TRICKCAL_KEYSTORE_PATH"),
            env_non_empty("TRICKCAL_KEYSTORE_PASSWORD"),
        ) {
            let alias = env_non_empty("TRICKCAL_KEY_ALIAS")
                .unwrap_or_else(|| DEFAULT_PLAYER_KEY_ALIAS.to_owned());
            let key_pass = env_non_empty("TRICKCAL_KEY_PASSWORD").unwrap_or_else(|| pass.clone());
            let keystore_path = PathBuf::from(path);
            if !keystore_path.is_file() {
                return Err("지정된 플레이어 키스토어 파일이 존재하지 않습니다".into());
            }
            return Ok(SigningCreds {
                keystore_path,
                store_password: pass,
                key_alias: alias,
                key_password: key_pass,
                created_key: false,
            });
        }

        if let Some(text) = self.read_secrets_text() {
            let kv = parse_secrets_kv(&text);
            if let (Some(path), Some(pass)) = (
                kv.get("PLAYER_KEYSTORE_PATH"),
                kv.get("PLAYER_KEYSTORE_PASSWORD"),
            ) {
                let keystore_path = PathBuf::from(path);
                if !keystore_path.is_file() {
                    return Err(
                        "secrets.env에 지정된 플레이어 키스토어 파일이 존재하지 않습니다".into(),
                    );
                }
                let alias = kv
                    .get("PLAYER_KEY_ALIAS")
                    .cloned()
                    .unwrap_or_else(|| DEFAULT_PLAYER_KEY_ALIAS.to_owned());
                let key_pass = kv
                    .get("PLAYER_KEY_PASSWORD")
                    .cloned()
                    .unwrap_or_else(|| pass.clone());
                return Ok(SigningCreds {
                    keystore_path,
                    store_password: pass.clone(),
                    key_alias: alias,
                    key_password: key_pass,
                    created_key: false,
                });
            }
        }

        let keys_dir = self.admin_dir.join("keys");
        let (keystore_path, password, created_key) =
            ensure_auto_keystore(&keys_dir, run_keytool_genkeypair)?;
        Ok(SigningCreds {
            keystore_path,
            store_password: password.clone(),
            key_alias: DEFAULT_PLAYER_KEY_ALIAS.to_owned(),
            key_password: password,
            created_key,
        })
    }

    fn build_once(
        &self,
        skip_target: Option<&(String, String)>,
    ) -> (Result<PlayerBuildOutcome, String>, Option<(String, String)>) {
        let Some(commit) = self.player_commit() else {
            return (
                Err("git: player-app 커밋을 확인할 수 없습니다".into()),
                None,
            );
        };
        let game_url = match self.resolve_game_url() {
            Ok(url) => url,
            Err(e) => return (Err(e), None),
        };
        let target = (commit.clone(), game_url.clone());
        if skip_target == Some(&target) {
            return (
                Err("이전과 동일한 실패 대상이어서 자동 재시도를 건너뜁니다".into()),
                Some(target),
            );
        }

        let creds = match self.resolve_signing_creds() {
            Ok(c) => c,
            Err(e) => return (Err(e), Some(target)),
        };

        let app = self.root.join("player-app");
        let mut cmd = Command::new(app.join(if cfg!(windows) {
            "gradlew.bat"
        } else {
            "gradlew"
        }));
        let game_prop = format!("-PgameUrl={game_url}");
        cmd.args(["assembleRelease", "--no-daemon", "-q", &game_prop])
            .current_dir(&app)
            .env("TRICKCAL_KEYSTORE_PATH", &creds.keystore_path)
            .env("TRICKCAL_KEYSTORE_PASSWORD", &creds.store_password)
            .env("TRICKCAL_KEY_ALIAS", &creds.key_alias)
            .env("TRICKCAL_KEY_PASSWORD", &creds.key_password);
        if std::env::var_os("ANDROID_HOME").is_none()
            && std::env::var_os("ANDROID_SDK_ROOT").is_none()
            && let Some(sdk) = default_sdk()
        {
            cmd.env("ANDROID_HOME", sdk);
        }
        let out = match cmd.output() {
            Ok(o) => o,
            Err(e) => return (Err(format!("gradle 실행 실패: {e}")), Some(target)),
        };
        if !out.status.success() {
            // Never echo raw Gradle arguments or environment variables; keep only a short sanitized tail.
            return (
                Err(format!(
                    "플레이어 앱 빌드 실패 (종료 코드 {:?}); 서버 로그를 확인하세요",
                    out.status.code()
                )),
                Some(target),
            );
        }

        let outputs = app.join("app/build/outputs/apk/release");
        let Some((version_code, version_name)) =
            std::fs::read_to_string(outputs.join("output-metadata.json"))
                .ok()
                .and_then(|t| parse_output_metadata(&t))
        else {
            return (
                Err("플레이어 앱 빌드 결과에 버전 정보가 없습니다".into()),
                Some(target),
            );
        };
        let bytes = match std::fs::read(outputs.join("app-release.apk")) {
            Ok(b) if !b.is_empty() => b,
            _ => {
                return (
                    Err("플레이어 앱 서명 APK 산출물(app-release.apk)을 읽을 수 없습니다".into()),
                    Some(target),
                );
            }
        };

        let prev_apk = self.meta().map(|m| m.apk_file);
        if let Err(e) = std::fs::create_dir_all(&self.download_dir) {
            return (Err(format!("downloads 폴더 생성 실패: {e}")), Some(target));
        }

        let commit8 = &commit[..commit.len().min(8)];
        let apk_file = format!("trickcal-mahjong-v{version_code}-{commit8}.apk");
        let apk_tmp = self.download_dir.join(format!("{apk_file}.tmp"));
        let apk_dst = self.download_dir.join(&apk_file);
        if let Err(e) = std::fs::write(&apk_tmp, &bytes) {
            return (Err(format!("APK 임시 파일 기록 실패: {e}")), Some(target));
        }
        if let Err(e) = rename_with_retry(&apk_tmp, &apk_dst) {
            let _ = std::fs::remove_file(&apk_tmp);
            return (Err(e), Some(target));
        }

        let meta = PlayerMeta {
            apk_file: apk_file.clone(),
            version_code,
            version_name,
            size_bytes: bytes.len() as u64,
            sha256: sha256_hex(&bytes),
            built_at: now_unix_secs(),
            commit,
            game_url,
            min_sdk: 26,
            guest_only: false,
        };
        let meta_tmp = self.download_dir.join(format!("{PLAYER_META_FILE}.tmp"));
        let meta_dst = self.download_dir.join(PLAYER_META_FILE);
        if let Err(e) = std::fs::write(&meta_tmp, meta.to_json().to_string()) {
            return (Err(format!("메타 임시 파일 기록 실패: {e}")), Some(target));
        }
        if let Err(e) = rename_with_retry(&meta_tmp, &meta_dst) {
            let _ = std::fs::remove_file(&meta_tmp);
            return (Err(e), Some(target));
        }

        prune_old_player_apks(&self.download_dir, &apk_file, prev_apk.as_deref());

        (
            Ok(PlayerBuildOutcome {
                meta,
                created_key: creds.created_key,
            }),
            None,
        )
    }
}

fn prune_old_player_apks(dir: &Path, keep_current: &str, keep_previous: Option<&str>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let name = entry.file_name();
        let Some(name_str) = name.to_str() else {
            continue;
        };
        if name_str.starts_with("trickcal-mahjong-v")
            && name_str.ends_with(".apk")
            && name_str != keep_current
            && Some(name_str) != keep_previous
        {
            let _ = std::fs::remove_file(entry.path());
        }
    }
}

fn rename_with_retry(src: &Path, dst: &Path) -> Result<(), String> {
    let mut last_err = None;
    for attempt in 0..6 {
        match std::fs::rename(src, dst) {
            Ok(()) => return Ok(()),
            Err(e) => {
                last_err = Some(e);
                if attempt < 5 {
                    std::thread::sleep(Duration::from_millis(100));
                }
            }
        }
    }
    Err(format!(
        "파일 교체 실패: {}",
        last_err
            .map(|e| e.to_string())
            .unwrap_or_else(|| "unknown".into())
    ))
}

fn git_dir_commit(root: &Path, subdir: &str) -> Option<String> {
    let out = Command::new("git")
        .args(["log", "-1", "--format=%H", "--", subdir])
        .current_dir(root)
        .output()
        .ok()?;
    let c = String::from_utf8_lossy(&out.stdout).trim().to_owned();
    (out.status.success() && !c.is_empty()).then_some(c)
}

fn now_unix_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// Android SDK on this PC when no env var names it.
fn default_sdk() -> Option<PathBuf> {
    let local = std::env::var_os("LOCALAPPDATA").map(|d| Path::new(&d).join("Android/Sdk"));
    [Some(PathBuf::from(r"D:\Android\android-sdk")), local]
        .into_iter()
        .flatten()
        .find(|p| p.is_dir())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_gradle_output_metadata() {
        let text = r#"{"version":3,"artifactType":{"type":"APK","kind":"Directory"},
            "applicationId":"dev.trickcal.admin","variantName":"debug",
            "elements":[{"type":"SINGLE","filters":[],"attributes":[],
            "versionCode":7,"versionName":"0.1.7","outputFile":"app-debug.apk"}],
            "elementType":"File","minSdkVersionForDexing":26}"#;
        assert_eq!(parse_output_metadata(text), Some((7, "0.1.7".into())));
        assert_eq!(parse_output_metadata("{}"), None);
    }

    #[test]
    fn meta_round_trips() {
        let m = Meta {
            version_code: 7,
            version_name: "0.1.7".into(),
            size: 10,
            sha256: "ab".into(),
            built_at: 1,
            commit: "c".into(),
        };
        assert_eq!(Meta::from_json(&m.to_json()), Some(m));
    }

    #[test]
    fn player_meta_round_trips_and_rejects_traversal() {
        let pm = PlayerMeta {
            apk_file: "trickcal-mahjong-v6-1a808323.apk".into(),
            version_code: 6,
            version_name: "0.1.11-alpha".into(),
            size_bytes: 3145728,
            sha256: "deadbeef".into(),
            built_at: 1796580000,
            commit: "1a808323991e961b659de4c3f0a4de0e9b4a836e".into(),
            game_url: "https://usermic-5aoinhp.tail53203b.ts.net/".into(),
            min_sdk: 26,
            guest_only: true,
        };
        assert_eq!(PlayerMeta::from_json(&pm.to_json()), Some(pm.clone()));

        let mut bad = pm.to_json();
        bad["apk_file"] = "../secret.apk".into();
        assert_eq!(PlayerMeta::from_json(&bad), None);
    }

    #[test]
    fn game_url_resolution_precedence_and_validation() {
        let secrets = "# comment\nTRICKCAL_PUBLIC_URL=\"https://from-secrets.ts.net\"\n";
        let ts = r#"{"Self":{"DNSName":"from-funnel.ts.net."}}"#;

        assert_eq!(
            resolve_game_url_from(Some("https://from-env.ts.net"), Some(secrets), Some(ts),)
                .unwrap(),
            "https://from-env.ts.net/"
        );
        assert_eq!(
            resolve_game_url_from(None, Some(secrets), Some(ts)).unwrap(),
            "https://from-secrets.ts.net/"
        );
        assert_eq!(
            resolve_game_url_from(None, Some("GOOGLE_CLIENT_ID=a\n"), Some(ts)).unwrap(),
            "https://from-funnel.ts.net/"
        );
        assert!(resolve_game_url_from(None, None, None).is_err());
        assert!(normalize_game_url("http://insecure.example.com/").is_err());
        assert!(normalize_game_url("https://user:pass@example.com/").is_err());
        assert!(normalize_game_url("https://example.com/subpath").is_err());
        assert!(normalize_game_url("https://example.com/?q=1").is_err());
    }

    #[test]
    fn auto_keystore_creates_once_and_refuses_orphan_jks_regeneration() {
        let dir = tempfile::tempdir().unwrap();
        let keys = dir.path().join("keys");

        let (jks1, pass1, created1) = ensure_auto_keystore(&keys, |tmp, pass| {
            assert_eq!(pass.len(), 64);
            std::fs::write(tmp, b"fake-pkcs12").unwrap();
            Ok(())
        })
        .unwrap();
        assert!(created1);
        assert!(jks1.is_file());

        let (jks2, pass2, created2) = ensure_auto_keystore(&keys, |_tmp, _pass| {
            panic!("should not invoke keytool when keystore already exists");
        })
        .unwrap();
        assert!(!created2);
        assert_eq!(jks1, jks2);
        assert_eq!(pass1, pass2);

        // Removing the password file while the JKS exists MUST abort rather than overwrite.
        std::fs::remove_file(keys.join(PLAYER_PASS_FILE)).unwrap();
        let err = ensure_auto_keystore(&keys, |_tmp, _pass| Ok(())).unwrap_err();
        assert!(err.contains("비밀번호 파일이 없어"));
        assert_eq!(std::fs::read(&jks1).unwrap(), b"fake-pkcs12");
    }

    #[test]
    fn prune_keeps_current_and_previous_versioned_apks() {
        let dir = tempfile::tempdir().unwrap();
        for f in [
            "trickcal-mahjong-v4-aaaa.apk",
            "trickcal-mahjong-v5-bbbb.apk",
            "trickcal-mahjong-v6-cccc.apk",
            "player-app.json",
        ] {
            std::fs::write(dir.path().join(f), b"x").unwrap();
        }
        prune_old_player_apks(
            dir.path(),
            "trickcal-mahjong-v6-cccc.apk",
            Some("trickcal-mahjong-v5-bbbb.apk"),
        );
        assert!(!dir.path().join("trickcal-mahjong-v4-aaaa.apk").exists());
        assert!(dir.path().join("trickcal-mahjong-v5-bbbb.apk").exists());
        assert!(dir.path().join("trickcal-mahjong-v6-cccc.apk").exists());
        assert!(dir.path().join("player-app.json").exists());
    }

    #[test]
    fn sha256_of_abc() {
        assert_eq!(
            sha256_hex(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }
}
