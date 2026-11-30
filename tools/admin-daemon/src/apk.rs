//! Phone app updates: builds the admin APK from the live checkout and serves it to the app.
//!
//! The APK is built on this PC with its debug keystore, the same key that signed the installed
//! app, so an update keeps the app's data (pairing). Builds run in the background; a failed build
//! keeps serving the previous APK.
use sha2::{Digest, Sha256};
use std::{
    path::{Path, PathBuf},
    process::Command,
    sync::Arc,
};
use tokio::sync::Mutex;

pub const APK_FILE: &str = "trickcal-admin.apk";
const META_FILE: &str = "meta.json";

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
        let out = Command::new("git")
            .args(["log", "-1", "--format=%H", "--", "admin-app"])
            .current_dir(&self.root)
            .output()
            .ok()?;
        let c = String::from_utf8_lossy(&out.stdout).trim().to_owned();
        (out.status.success() && !c.is_empty()).then_some(c)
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
        std::fs::rename(&tmp, self.apk_path()).map_err(|e| e.to_string())?;
        let meta = Meta {
            version_code,
            version_name,
            size: bytes.len() as u64,
            sha256: sha256_hex(&bytes),
            built_at: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_secs())
                .unwrap_or(0),
            commit,
        };
        std::fs::write(self.dir.join(META_FILE), meta.to_json().to_string())
            .map_err(|e| e.to_string())?;
        Ok(meta)
    }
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
    fn sha256_of_abc() {
        assert_eq!(
            sha256_hex(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }
}
