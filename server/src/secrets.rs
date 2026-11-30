//! Secrets and runtime configuration loaded from a dotenv-style file.
//! Secret values are never logged or Debug-printed.

use rand::RngExt;
use std::{
    collections::HashMap,
    fmt, fs, io,
    path::{Path, PathBuf},
};

#[derive(Debug, PartialEq, Eq)]
pub enum SecretsError {
    InvalidPublicUrl(String),
    Io(String),
}

impl fmt::Display for SecretsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidPublicUrl(u) => {
                write!(f, "invalid public url (need https:// origin, no path): {u}")
            }
            Self::Io(e) => write!(f, "io error: {e}"),
        }
    }
}

impl std::error::Error for SecretsError {}

#[derive(Default, Clone)]
pub struct Secrets {
    pub google_client_id: Option<String>,
    pub google_client_secret: Option<String>,
    pub kakao_rest_key: Option<String>,
    pub kakao_client_secret: Option<String>,
    pub public_urls: Vec<String>,
    pub r2_endpoint: Option<String>,
    pub r2_access_key: Option<String>,
    pub r2_secret_key: Option<String>,
}

fn redact(v: &Option<String>) -> &'static str {
    if v.is_some() { "<set>" } else { "<unset>" }
}

impl fmt::Debug for Secrets {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Secrets")
            .field("google_client_id", &redact(&self.google_client_id))
            .field("google_client_secret", &redact(&self.google_client_secret))
            .field("kakao_rest_key", &redact(&self.kakao_rest_key))
            .field("kakao_client_secret", &redact(&self.kakao_client_secret))
            .field("public_urls", &self.public_urls.len())
            .field("r2_endpoint", &redact(&self.r2_endpoint))
            .field("r2_access_key", &redact(&self.r2_access_key))
            .field("r2_secret_key", &redact(&self.r2_secret_key))
            .finish()
    }
}

fn parse_map(text: &str) -> HashMap<String, String> {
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
            m.insert(k.to_string(), v.to_string());
        }
    }
    m
}

fn parse_urls(list: &str) -> Result<Vec<String>, SecretsError> {
    let mut out = Vec::new();
    for item in list.split(',') {
        let item = item.trim();
        if item.is_empty() {
            continue;
        }
        let u = item.strip_suffix('/').unwrap_or(item);
        match u.strip_prefix("https://") {
            Some(r) if !r.is_empty() && !r.contains('/') => out.push(u.to_string()),
            _ => return Err(SecretsError::InvalidPublicUrl(item.to_string())),
        }
    }
    Ok(out)
}

impl Secrets {
    /// Parse file text. `env` supplies the legacy `TRICKCAL_PUBLIC_URL` fallback.
    pub fn parse(text: &str, env: impl Fn(&str) -> Option<String>) -> Result<Self, SecretsError> {
        let m = parse_map(text);
        let get = |k: &str| m.get(k).cloned();
        let public_urls = if let Some(list) = get("TRICKCAL_PUBLIC_URLS") {
            parse_urls(&list)?
        } else if let Some(one) = get("TRICKCAL_PUBLIC_URL")
            .or_else(|| env("TRICKCAL_PUBLIC_URL").filter(|v| !v.trim().is_empty()))
        {
            parse_urls(&one)?
        } else {
            Vec::new()
        };
        Ok(Self {
            google_client_id: get("GOOGLE_CLIENT_ID"),
            google_client_secret: get("GOOGLE_CLIENT_SECRET"),
            kakao_rest_key: get("KAKAO_REST_KEY"),
            kakao_client_secret: get("KAKAO_CLIENT_SECRET"),
            public_urls,
            r2_endpoint: get("R2_ENDPOINT"),
            r2_access_key: get("R2_ACCESS_KEY"),
            r2_secret_key: get("R2_SECRET_KEY"),
        })
    }

    /// Load from `path`; a missing file means everything is unset.
    pub fn load_from(
        path: &Path,
        env: impl Fn(&str) -> Option<String>,
    ) -> Result<Self, SecretsError> {
        match fs::read_to_string(path) {
            Ok(t) => Self::parse(&t, env),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Self::parse("", env),
            Err(e) => Err(SecretsError::Io(e.kind().to_string())),
        }
    }

    /// Load from the default path (or `TRICKCAL_SECRETS`) using the process env.
    pub fn load() -> Result<Self, SecretsError> {
        Self::load_from(&default_path(), |k| std::env::var(k).ok())
    }

    pub fn google_enabled(&self) -> bool {
        self.google_client_id.is_some() && self.google_client_secret.is_some()
    }

    pub fn kakao_enabled(&self) -> bool {
        self.kakao_rest_key.is_some() && self.kakao_client_secret.is_some()
    }

    pub fn default_public_url(&self) -> Option<&str> {
        self.public_urls.first().map(String::as_str)
    }
}

/// `TRICKCAL_SECRETS`, else `%LOCALAPPDATA%\trickcal-admin\secrets.env`.
pub fn default_path() -> PathBuf {
    if let Some(p) = std::env::var_os("TRICKCAL_SECRETS") {
        return PathBuf::from(p);
    }
    let base = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_default();
    base.join("trickcal-admin").join("secrets.env")
}

pub struct Keys {
    pub hmac: [u8; 32],
    pub backup: [u8; 32],
}

impl fmt::Debug for Keys {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Keys(<redacted>)")
    }
}

fn load_or_create_key(path: &Path) -> io::Result<[u8; 32]> {
    if let Ok(b) = fs::read(path)
        && let Ok(k) = <[u8; 32]>::try_from(b.as_slice())
    {
        return Ok(k);
    }
    let mut k = [0u8; 32];
    rand::rng().fill(&mut k);
    fs::write(path, k)?;
    Ok(k)
}

/// Load `<root>/keys/{hmac,backup}.key`, creating them on first use.
pub fn load_or_create_keys(root: &Path) -> io::Result<Keys> {
    let dir = root.join("keys");
    fs::create_dir_all(&dir)?;
    Ok(Keys {
        hmac: load_or_create_key(&dir.join("hmac.key"))?,
        backup: load_or_create_key(&dir.join("backup.key"))?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn none(_: &str) -> Option<String> {
        None
    }

    fn tmp(name: &str) -> PathBuf {
        let d =
            std::env::temp_dir().join(format!("trickcal-secrets-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn parses_comments_blanks_and_empty_values() {
        let s = Secrets::parse(
            "# c\n\n GOOGLE_CLIENT_ID = abc \nGOOGLE_CLIENT_SECRET=\nR2_ENDPOINT=x=y\n",
            none,
        )
        .unwrap();
        assert_eq!(s.google_client_id.as_deref(), Some("abc"));
        assert_eq!(s.google_client_secret, None);
        assert_eq!(s.r2_endpoint.as_deref(), Some("x=y"));
    }

    #[test]
    fn missing_file_is_all_unset() {
        let d = tmp("missing");
        let s = Secrets::load_from(&d.join("nope.env"), none).unwrap();
        assert!(!s.google_enabled() && !s.kakao_enabled());
        assert!(s.public_urls.is_empty());
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn url_list_rules() {
        let s = Secrets::parse(
            "TRICKCAL_PUBLIC_URLS=https://a.example.com/, https://b.example.com",
            none,
        )
        .unwrap();
        assert_eq!(
            s.public_urls,
            ["https://a.example.com", "https://b.example.com"]
        );
        assert_eq!(s.default_public_url(), Some("https://a.example.com"));
        for bad in [
            "http://a.com",
            "https://a.com/path",
            "a.com",
            "https://a.com,https://b.com/x",
        ] {
            let t = format!("TRICKCAL_PUBLIC_URLS={bad}");
            assert!(Secrets::parse(&t, none).is_err(), "{bad}");
        }
    }

    #[test]
    fn legacy_single_url() {
        let env = |k: &str| {
            (k == "TRICKCAL_PUBLIC_URL").then(|| "https://old.example.com/".to_string())
        };
        let s = Secrets::parse("", env).unwrap();
        assert_eq!(s.public_urls, ["https://old.example.com"]);
        let s = Secrets::parse("TRICKCAL_PUBLIC_URLS=https://new.example.com", env).unwrap();
        assert_eq!(s.public_urls, ["https://new.example.com"]);
    }

    #[test]
    fn provider_needs_both_values() {
        let s = Secrets::parse(
            "GOOGLE_CLIENT_ID=a\nKAKAO_REST_KEY=k\nKAKAO_CLIENT_SECRET=s",
            none,
        )
        .unwrap();
        assert!(!s.google_enabled());
        assert!(s.kakao_enabled());
    }

    #[test]
    fn debug_redacts() {
        let s = Secrets::parse("GOOGLE_CLIENT_SECRET=topsecret", none).unwrap();
        assert!(!format!("{s:?}").contains("topsecret"));
    }

    #[test]
    fn keys_created_then_reused() {
        let d = tmp("keys");
        let a = load_or_create_keys(&d).unwrap();
        let b = load_or_create_keys(&d).unwrap();
        assert_eq!(a.hmac, b.hmac);
        assert_eq!(a.backup, b.backup);
        assert_ne!(a.hmac, a.backup);
        assert_eq!(fs::read(d.join("keys").join("hmac.key")).unwrap().len(), 32);
        let _ = fs::remove_dir_all(&d);
    }
}
