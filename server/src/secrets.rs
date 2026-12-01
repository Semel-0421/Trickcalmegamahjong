//! Provider secrets (env-style file) and locally generated key material.

use rand::{TryRng, rngs::SysRng};
use std::{
    collections::HashMap,
    fmt, fs, io,
    path::{Path, PathBuf},
};

const REDACTED: &str = "<redacted>";

/// `%LOCALAPPDATA%\trickcal-admin` (falls back to the temp dir when unset).
pub fn admin_dir() -> PathBuf {
    std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir)
        .join("trickcal-admin")
}

/// `TRICKCAL_SECRETS` if set, else `<admin dir>\secrets.env`.
pub fn default_secrets_path() -> PathBuf {
    std::env::var_os("TRICKCAL_SECRETS")
        .map(PathBuf::from)
        .unwrap_or_else(|| admin_dir().join("secrets.env"))
}

#[derive(Clone, Default)]
pub struct Secrets {
    pub google_client_id: Option<String>,
    pub google_client_secret: Option<String>,
    pub kakao_rest_key: Option<String>,
    pub kakao_client_secret: Option<String>,
    pub public_url: Option<String>,
    pub r2_endpoint: Option<String>,
    pub r2_access_key: Option<String>,
    pub r2_secret_key: Option<String>,
}

impl Secrets {
    /// Missing or unreadable file yields empty secrets (guest play only).
    pub fn load(path: &Path) -> Self {
        fs::read_to_string(path)
            .map(|text| Self::parse(&text))
            .unwrap_or_default()
    }

    pub fn load_default() -> Self {
        Self::load(&default_secrets_path())
    }

    pub fn parse(text: &str) -> Self {
        let mut map: HashMap<&str, String> = HashMap::new();
        for line in text.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            if let Some((k, v)) = line.split_once('=') {
                let v = v.trim().trim_matches(['"', '\'']);
                if !v.is_empty() {
                    map.insert(k.trim(), v.to_string());
                }
            }
        }
        let mut get = |k: &str| map.remove(k);
        Self {
            google_client_id: get("GOOGLE_CLIENT_ID"),
            google_client_secret: get("GOOGLE_CLIENT_SECRET"),
            kakao_rest_key: get("KAKAO_REST_KEY"),
            kakao_client_secret: get("KAKAO_CLIENT_SECRET"),
            public_url: get("TRICKCAL_PUBLIC_URL"),
            r2_endpoint: get("R2_ENDPOINT"),
            r2_access_key: get("R2_ACCESS_KEY"),
            r2_secret_key: get("R2_SECRET_KEY"),
        }
    }

    pub fn google_enabled(&self) -> bool {
        self.google_client_id.is_some() && self.google_client_secret.is_some()
    }

    pub fn kakao_enabled(&self) -> bool {
        self.kakao_rest_key.is_some()
    }

    /// Names of configured login providers.
    pub fn providers(&self) -> Vec<&'static str> {
        let mut v = Vec::new();
        if self.google_enabled() {
            v.push("google");
        }
        if self.kakao_enabled() {
            v.push("kakao");
        }
        v
    }
}

fn mark(o: &Option<String>) -> &'static str {
    if o.is_some() { REDACTED } else { "None" }
}

impl fmt::Debug for Secrets {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Secrets")
            .field(
                "google_client_id",
                &format_args!("{}", mark(&self.google_client_id)),
            )
            .field(
                "google_client_secret",
                &format_args!("{}", mark(&self.google_client_secret)),
            )
            .field(
                "kakao_rest_key",
                &format_args!("{}", mark(&self.kakao_rest_key)),
            )
            .field(
                "kakao_client_secret",
                &format_args!("{}", mark(&self.kakao_client_secret)),
            )
            .field("public_url", &format_args!("{}", mark(&self.public_url)))
            .field("r2_endpoint", &format_args!("{}", mark(&self.r2_endpoint)))
            .field(
                "r2_access_key",
                &format_args!("{}", mark(&self.r2_access_key)),
            )
            .field(
                "r2_secret_key",
                &format_args!("{}", mark(&self.r2_secret_key)),
            )
            .finish()
    }
}

impl fmt::Display for Secrets {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Secrets(providers={:?})", self.providers())
    }
}

/// Locally generated 32-byte keys.
#[derive(Clone)]
pub struct Keys {
    pub hmac: [u8; 32],
    pub backup: [u8; 32],
}

impl fmt::Debug for Keys {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Keys {{ hmac: {REDACTED}, backup: {REDACTED} }}")
    }
}

fn load_or_create(path: &Path) -> io::Result<[u8; 32]> {
    if let Ok(bytes) = fs::read(path)
        && let Ok(key) = <[u8; 32]>::try_from(bytes.as_slice())
    {
        return Ok(key);
    }
    let mut key = [0u8; 32];
    SysRng
        .try_fill_bytes(&mut key)
        .map_err(|e| io::Error::other(e.to_string()))?;
    fs::write(path, key)?;
    Ok(key)
}

impl Keys {
    /// Reads `hmac.key` / `backup.key` under `dir`, creating them on first run.
    pub fn load_or_create(dir: &Path) -> io::Result<Self> {
        fs::create_dir_all(dir)?;
        Ok(Self {
            hmac: load_or_create(&dir.join("hmac.key"))?,
            backup: load_or_create(&dir.join("backup.key"))?,
        })
    }

    pub fn default_dir() -> PathBuf {
        admin_dir().join("keys")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp(name: &str) -> PathBuf {
        tempfile::Builder::new()
            .prefix(name)
            .tempdir()
            .unwrap()
            .keep()
    }

    #[test]
    fn missing_file_means_no_providers() {
        let s = Secrets::load(&tmp("sec-missing").join("secrets.env"));
        assert!(s.providers().is_empty());
        assert!(s.public_url.is_none());
    }

    #[test]
    fn parses_and_detects_providers() {
        let s = Secrets::parse(
            "# c\nGOOGLE_CLIENT_ID=a\nGOOGLE_CLIENT_SECRET=b\nKAKAO_CLIENT_SECRET=z\n",
        );
        assert_eq!(s.providers(), vec!["google"]);
        let s = Secrets::parse("KAKAO_REST_KEY=k\nGOOGLE_CLIENT_ID=a\n");
        assert_eq!(s.providers(), vec!["kakao"]);
    }

    #[test]
    fn debug_and_display_redact() {
        let s = Secrets::parse(
            "GOOGLE_CLIENT_ID=SUPERSECRETID\nGOOGLE_CLIENT_SECRET=SUPERSECRETVAL\nR2_SECRET_KEY=R2VALUE\n",
        );
        let out = format!("{s:?} {s}");
        for v in ["SUPERSECRETID", "SUPERSECRETVAL", "R2VALUE"] {
            assert!(!out.contains(v));
        }
        let k = Keys::load_or_create(&tmp("sec-keys")).unwrap();
        assert!(!format!("{k:?}").contains(&format!("{:?}", k.hmac)));
    }

    #[test]
    fn keys_created_once_and_reused() {
        let dir = tmp("sec-keys2").join("keys");
        let a = Keys::load_or_create(&dir).unwrap();
        let b = Keys::load_or_create(&dir).unwrap();
        assert_eq!(a.hmac, b.hmac);
        assert_eq!(a.backup, b.backup);
        assert_ne!(a.hmac, a.backup);
        assert_ne!(a.hmac, [0; 32]);
    }
}
