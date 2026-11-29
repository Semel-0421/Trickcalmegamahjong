//! Tunnel (Cloudflare quick tunnel / Tailscale Funnel) URL parsing and mode selection.
use std::{
    io::Read,
    process::Stdio,
    sync::OnceLock,
    time::{Duration, Instant},
};

pub const TAILSCALE_TIMEOUT: Duration = Duration::from_secs(3);

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum TunnelMode {
    /// Cloudflare quick tunnel. The hostname changes whenever cloudflared restarts.
    Quick,
    /// Tailscale Funnel. `https://<machine>.<tailnet>.ts.net` stays the same across restarts.
    Funnel,
}

/// First `https://<name>.trycloudflare.com` in cloudflared output, ignoring its API host.
pub fn find_tunnel_url(text: &str) -> Option<String> {
    find_https_url(text, |url| {
        url.ends_with(".trycloudflare.com") && !url.starts_with("https://api.")
    })
}

/// Stable Funnel hostname printed by `tailscale funnel`.
pub fn find_ts_net_url(text: &str) -> Option<String> {
    find_https_url(text, |url| url.ends_with(".ts.net"))
}

/// Prefer the stable Funnel URL when both appear in a log.
pub fn find_public_url(text: &str) -> Option<String> {
    find_ts_net_url(text).or_else(|| find_tunnel_url(text))
}

fn find_https_url(text: &str, accept: impl Fn(&str) -> bool) -> Option<String> {
    let mut rest = text;
    while let Some(i) = rest.find("https://") {
        let cand = &rest[i..];
        let end = cand
            .find(|c: char| !(c.is_ascii_alphanumeric() || matches!(c, '-' | '.' | ':' | '/')))
            .unwrap_or(cand.len());
        let url = cand[..end].trim_end_matches(['/', '.']);
        if accept(url) {
            return Some(url.to_owned());
        }
        rest = &cand[8..];
    }
    None
}

/// `tailscale status --json` → `https://machine.tailnet.ts.net`.
pub fn funnel_url_from_status_json(text: &str) -> Option<String> {
    let v: serde_json::Value = serde_json::from_str(text).ok()?;
    let name = v.get("Self")?.get("DNSName")?.as_str()?.trim();
    let name = name.trim_end_matches('.');
    if name.ends_with(".ts.net") && !name[..name.len() - ".ts.net".len()].is_empty() {
        Some(format!("https://{name}"))
    } else {
        None
    }
}

/// Run a command and return stdout. Kills the process if it exceeds `timeout`, so a stuck
/// Tailscale CLI cannot freeze the admin API.
pub fn command_stdout(program: &str, args: &[&str], timeout: Duration) -> Option<String> {
    let mut child = std::process::Command::new(program)
        .args(args)
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    let started = Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(status)) => {
                let mut stdout = String::new();
                if let Some(mut out) = child.stdout.take() {
                    let _ = out.read_to_string(&mut stdout);
                }
                return status.success().then_some(stdout);
            }
            Ok(None) if started.elapsed() < timeout => {
                std::thread::sleep(Duration::from_millis(40))
            }
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                return None;
            }
        }
    }
}

pub fn tailscale_exe() -> Option<&'static str> {
    static FOUND: OnceLock<Option<&'static str>> = OnceLock::new();
    *FOUND.get_or_init(|| {
        ["tailscale", r"C:\Program Files\Tailscale\tailscale.exe"]
            .into_iter()
            .find(|exe| {
                std::path::Path::new(exe).is_file()
                    || (*exe == "tailscale"
                        && command_stdout("tailscale", &["version"], TAILSCALE_TIMEOUT).is_some())
            })
    })
}

pub fn tailscale_status_json() -> Option<String> {
    let exe = tailscale_exe()?;
    command_stdout(exe, &["status", "--json"], TAILSCALE_TIMEOUT)
}

pub fn forced_tunnel_mode() -> Option<TunnelMode> {
    match std::env::var("TRICKCAL_TUNNEL_MODE")
        .ok()
        .as_deref()
        .map(str::trim)
    {
        Some("quick") => Some(TunnelMode::Quick),
        Some("funnel") => Some(TunnelMode::Funnel),
        _ => None,
    }
}

pub fn select_tunnel_mode() -> TunnelMode {
    if let Some(mode) = forced_tunnel_mode() {
        return mode;
    }
    match tailscale_status_json() {
        Some(text) if funnel_url_from_status_json(&text).is_some() => TunnelMode::Funnel,
        _ => TunnelMode::Quick,
    }
}

#[cfg(test)]
mod tests {
    use super::{find_public_url, find_ts_net_url, find_tunnel_url, funnel_url_from_status_json};

    #[test]
    fn finds_quick_tunnel_url_not_api_host() {
        let log = "INF Requesting new quick Tunnel on trycloudflare.com...\n\
                   ERR retry https://api.trycloudflare.com/tunnel\n\
                   INF |  https://calm-river-1234.trycloudflare.com  |\n";
        assert_eq!(
            find_tunnel_url(log).as_deref(),
            Some("https://calm-river-1234.trycloudflare.com")
        );
        assert_eq!(find_tunnel_url("nothing here"), None);
    }

    #[test]
    fn prefers_stable_funnel_hostname() {
        let log = "Available on the internet:\nhttps://usermic.tailnet.ts.net\n\n\
                   https://api.trycloudflare.com/tunnel\n\
                   https://calm-river.trycloudflare.com\n";
        assert_eq!(
            find_ts_net_url(log).as_deref(),
            Some("https://usermic.tailnet.ts.net")
        );
        assert_eq!(
            find_public_url(log).as_deref(),
            Some("https://usermic.tailnet.ts.net")
        );
        assert_eq!(find_ts_net_url("https://login.tailscale.com/admin"), None);
    }

    #[test]
    fn reads_funnel_url_from_tailscale_status() {
        let json = r#"{"Self":{"DNSName":"usermic.tailnet.ts.net."}}"#;
        assert_eq!(
            funnel_url_from_status_json(json).as_deref(),
            Some("https://usermic.tailnet.ts.net")
        );
        assert_eq!(funnel_url_from_status_json("{}"), None);
        assert_eq!(
            funnel_url_from_status_json(r#"{"Self":{"DNSName":"not-a-funnel"}}"#),
            None
        );
    }
}
