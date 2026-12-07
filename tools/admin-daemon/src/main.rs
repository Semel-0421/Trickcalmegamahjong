//! Admin daemon: a plain always-on program (no AI) that starts and stops the test
//! server stack (Rust server, Vite in tunnel mode, cloudflared) and reports its state.
//!
//! Listeners:
//! - 127.0.0.1:8790, no token: for the tray app and the pairing page.
//! - <Tailscale IPv4>:8790, Bearer token: for the Android app. Never exposed through the tunnel.
#![forbid(unsafe_code)]

mod apk;
mod backup;
mod deploy;
mod ports;
mod procs;
mod tunnel;

use axum::{
    Json, Router,
    extract::{Query, Request, State},
    http::{StatusCode, header},
    middleware::{self, Next},
    response::{Html, IntoResponse, Response},
    routing::{get, post},
};
use procs::Stack;
use std::{collections::HashMap, net::SocketAddr, path::PathBuf, sync::Arc, time::Duration};
use tokio::sync::RwLock;

pub const PORT: u16 = 8790;

#[derive(Clone)]
struct App {
    stack: Arc<Stack>,
    token: Arc<String>,
    /// Tailscale control URL (`http://100.x.y.z:8790`) once the phone remote listener is up.
    remote_url: Arc<RwLock<Option<String>>>,
    /// Addresses the phone may use, MagicDNS name first (it survives Tailscale IP changes).
    remote_urls: Arc<RwLock<Vec<String>>>,
    /// Phone app builds served at /app/version and /app/apk.
    apk: apk::Builder,
    /// Public player APK builds written to downloads/ for the game server.
    player_apk: apk::PlayerBuilder,
    /// Encrypted R2 backups of the login database.
    backup: Arc<backup::Backup>,
}

/// The PC's MagicDNS name (`pc.tailnet.ts.net`, no trailing dot) from `tailscale status --json`.
pub fn magic_dns_name_from_status_json(text: &str) -> Option<String> {
    let v: serde_json::Value = serde_json::from_str(text).ok()?;
    let name = v.get("Self")?.get("DNSName")?.as_str()?.trim();
    let name = name.trim_end_matches('.');
    (!name.is_empty()).then(|| name.to_owned())
}

/// Phone-facing control URLs: MagicDNS name first, then the raw IP.
pub fn remote_url_list(dns_name: Option<&str>, ip: Option<std::net::Ipv4Addr>) -> Vec<String> {
    let mut urls: Vec<String> = dns_name
        .map(|n| format!("http://{n}:{PORT}"))
        .into_iter()
        .chain(ip.map(|ip| format!("http://{ip}:{PORT}")))
        .collect();
    urls.dedup();
    urls
}

/// Path written by PowerShell. Strips a UTF-8 BOM, quotes, and surrounding whitespace.
pub fn marker_path(text: &str) -> Option<PathBuf> {
    let text = text.trim_start_matches('\u{feff}').trim().trim_matches('"');
    if text.is_empty() {
        None
    } else {
        Some(PathBuf::from(text))
    }
}

fn data_dir() -> PathBuf {
    let base = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir);
    base.join("trickcal-admin")
}

/// Pure rules for boot auto-start (env wins over the marker file when set).
pub fn auto_start_from(env: Option<&str>, marker_exists: bool) -> bool {
    if let Some(raw) = env {
        let v = raw.trim();
        if v.is_empty()
            || v.eq_ignore_ascii_case("0")
            || v.eq_ignore_ascii_case("false")
            || v.eq_ignore_ascii_case("no")
        {
            return false;
        }
        return true;
    }
    marker_exists
}

/// Boot the play stack without a tray click: `TRICKCAL_AUTO_START=1` or a marker file
/// `%LOCALAPPDATA%/trickcal-admin/auto-start` (created by `tools/install-always-on.ps1`).
pub fn auto_start_enabled(dir: &std::path::Path) -> bool {
    let env = std::env::var("TRICKCAL_AUTO_START").ok();
    auto_start_from(env.as_deref(), dir.join("auto-start").is_file())
}

fn load_or_create_token(dir: &std::path::Path) -> std::io::Result<String> {
    let path = dir.join("token");
    if let Ok(token) = std::fs::read_to_string(&path) {
        let token = token.trim().to_owned();
        if token.len() >= 32 {
            return Ok(token);
        }
    }
    use rand::RngExt;
    let mut rng = rand::rng();
    let token: String = (0..40)
        .map(|_| {
            const A: &[u8] = b"ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz23456789";
            A[rng.random_range(0..A.len())] as char
        })
        .collect();
    std::fs::write(&path, &token)?;
    Ok(token)
}

/// The machine's Tailscale IPv4, from the `tailscale` CLI. None when Tailscale is not running.
fn tailscale_ip() -> Option<std::net::Ipv4Addr> {
    // PATH may not include Tailscale until the next sign-in, so also try its install path.
    let out = ["tailscale", r"C:\Program Files\Tailscale\tailscale.exe"]
        .iter()
        .find_map(|exe| {
            std::process::Command::new(exe)
                .args(["ip", "-4"])
                .output()
                .ok()
                .filter(|o| o.status.success())
        })?;
    let text = String::from_utf8_lossy(&out.stdout);
    text.lines().next()?.trim().parse().ok()
}

fn router(app: App, local: bool) -> Router {
    let mut r = Router::new()
        .route("/status", get(status))
        .route("/start", post(start))
        .route("/stop", post(stop))
        .route("/restart", post(restart))
        .route("/logs", get(logs))
        .route("/events", get(events))
        .route("/app/version", get(app_version))
        .route("/app/apk", get(app_apk));
    if local {
        r = r.route("/pair", get(pair));
    } else {
        r = r.layer(middleware::from_fn_with_state(app.clone(), require_token));
    }
    r.with_state(app)
}

async fn require_token(State(app): State<App>, req: Request, next: Next) -> Response {
    let ok = req
        .headers()
        .get(header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer "))
        .is_some_and(|t| constant_eq(t.as_bytes(), app.token.as_bytes()));
    if ok {
        next.run(req).await
    } else {
        StatusCode::UNAUTHORIZED.into_response()
    }
}

fn constant_eq(a: &[u8], b: &[u8]) -> bool {
    a.len() == b.len() && a.iter().zip(b).fold(0u8, |acc, (x, y)| acc | (x ^ y)) == 0
}

async fn status(State(app): State<App>) -> Json<serde_json::Value> {
    let mut s = app.stack.status().await;
    s["commit"] = app.stack.cached_commit().into();
    s["phone_remote"] = app.remote_url.read().await.clone().into();
    s["remote_urls"] = app.remote_urls.read().await.clone().into();
    if let (Some(dst), Some(src)) = (s.as_object_mut(), app.backup.status_json().as_object()) {
        dst.extend(src.clone());
    }
    Json(s)
}
async fn start(State(app): State<App>) -> Json<serde_json::Value> {
    app.stack.start().await;
    Json(app.stack.status().await)
}
async fn stop(State(app): State<App>) -> Json<serde_json::Value> {
    app.stack.stop("stopped by admin").await;
    app.backup.run_once().await;
    Json(app.stack.status().await)
}
async fn restart(State(app): State<App>) -> Json<serde_json::Value> {
    app.stack.stop("restarting").await;
    app.backup.run_once().await;
    app.stack.start().await;
    Json(app.stack.status().await)
}
async fn logs(State(app): State<App>, Query(q): Query<HashMap<String, String>>) -> Response {
    let proc = q.get("proc").map(String::as_str).unwrap_or("server");
    let lines = q
        .get("lines")
        .and_then(|n| n.parse().ok())
        .unwrap_or(200usize)
        .min(1000);
    match app.stack.tail(proc, lines).await {
        Some(text) => text.into_response(),
        None => (
            StatusCode::BAD_REQUEST,
            "proc must be server, client or tunnel",
        )
            .into_response(),
    }
}
async fn events(State(app): State<App>) -> Json<serde_json::Value> {
    Json(app.stack.events().await)
}

/// Pairing page (localhost only): a QR with the remote address and token for the phone app.
async fn pair(State(app): State<App>) -> Response {
    let Some(url) = app.remote_url.read().await.clone() else {
        return Html(
            "<meta charset=utf-8><p>Tailscale이 아직 잡히지 않았습니다. PC와 휴대폰에서 Tailscale에 \
             같은 계정으로 로그인한 뒤 이 페이지를 새로고침하세요. 관리 프로그램을 다시 켤 필요는 없습니다.</p>",
        )
        .into_response();
    };
    let mut urls = app.remote_urls.read().await.clone();
    if urls.is_empty() {
        urls.push(url.clone());
    }
    let payload = serde_json::json!({ "url": urls[0], "urls": urls, "token": app.token.as_str() })
        .to_string();
    let svg = qrcode::QrCode::new(payload.as_bytes())
        .map(|c| {
            c.render::<qrcode::render::svg::Color>()
                .min_dimensions(280, 280)
                .build()
        })
        .unwrap_or_default();
    let shown = urls.join("<br>");
    Html(format!(
        "<meta charset=utf-8><title>관리자 앱 연결</title><body style='font-family:sans-serif;text-align:center'>\
         <h2>관리자 앱에서 이 QR을 스캔하세요</h2>{svg}<p>{shown}</p>\
         <p style='color:#a00'>이 화면을 다른 사람에게 보여 주지 마세요.</p></body>"
    ))
    .into_response()
}

async fn app_version(State(app): State<App>) -> Json<serde_json::Value> {
    Json(app.apk.status_json().await)
}

async fn app_apk(State(app): State<App>) -> Response {
    let Some(meta) = app.apk.meta() else {
        return StatusCode::NOT_FOUND.into_response();
    };
    match tokio::fs::read(app.apk.apk_path()).await {
        Ok(bytes) => (
            [
                (
                    header::CONTENT_TYPE,
                    "application/vnd.android.package-archive".to_owned(),
                ),
                (header::ETAG, format!("\"{}\"", meta.sha256)),
                (
                    header::CONTENT_DISPOSITION,
                    format!(
                        "attachment; filename=\"trickcal-admin-{}.apk\"",
                        meta.version_name
                    ),
                ),
            ],
            bytes,
        )
            .into_response(),
        Err(_) => StatusCode::NOT_FOUND.into_response(),
    }
}

/// When Tailscale comes online after the tray started, bind the phone-remote listener.
async fn serve_phone_remote(app: App) {
    loop {
        let ip = tokio::task::spawn_blocking(tailscale_ip)
            .await
            .ok()
            .flatten();
        let Some(ip) = ip else {
            if app.remote_url.read().await.is_some() {
                *app.remote_url.write().await = None;
                app.remote_urls.write().await.clear();
                eprintln!("Tailscale gone: phone remote paused");
            }
            tokio::time::sleep(Duration::from_secs(5)).await;
            continue;
        };
        let url = format!("http://{ip}:{PORT}");
        let dns = tokio::task::spawn_blocking(tunnel::tailscale_status_json)
            .await
            .ok()
            .flatten()
            .and_then(|t| magic_dns_name_from_status_json(&t));
        *app.remote_urls.write().await = remote_url_list(dns.as_deref(), Some(ip));
        let fresh = {
            let mut slot = app.remote_url.write().await;
            let changed = slot.as_deref() != Some(url.as_str());
            if changed {
                *slot = Some(url.clone());
            }
            changed
        };
        match tokio::net::TcpListener::bind(SocketAddr::from((ip, PORT))).await {
            Ok(listener) => {
                if fresh {
                    println!("remote admin (Tailscale only): {url}");
                    app.stack
                        .log_event("phone-remote", format!("listening on {url}"))
                        .await;
                }
                if let Err(e) = axum::serve(listener, router(app.clone(), false)).await {
                    eprintln!("phone remote listener ended: {e}");
                }
                *app.remote_url.write().await = None;
                app.remote_urls.write().await.clear();
            }
            Err(e) => {
                eprintln!("phone remote bind {ip}:{PORT}: {e}");
                tokio::time::sleep(Duration::from_secs(5)).await;
            }
        }
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let dir = data_dir();
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().map(String::as_str) == Some("restore-db") {
        // `admin-daemon restore-db [--file name] [--to path]`; see tools/restore-db.ps1.
        return match backup::restore_cli(&dir, &args[1..]).await {
            Ok(msg) => {
                println!("{msg}");
                Ok(())
            }
            Err(e) => {
                eprintln!("restore-db failed: {e}");
                std::process::exit(1);
            }
        };
    }
    std::fs::create_dir_all(dir.join("logs"))?;
    let token = load_or_create_token(&dir)?;
    // The live checkout follows GitHub; set it with TRICKCAL_ROOT or %LOCALAPPDATA%/trickcal-admin/live-root.
    // Windows PowerShell 5 writes that file as UTF-8 with a BOM. Leaving the BOM on the path
    // makes CreateProcess fail with "The directory name is invalid" (os error 267).
    let live = std::env::var_os("TRICKCAL_ROOT")
        .map(PathBuf::from)
        .or_else(|| {
            std::fs::read_to_string(dir.join("live-root"))
                .ok()
                .and_then(|s| marker_path(&s))
        })
        .filter(|path| path.is_dir());
    let root = live
        .clone()
        .unwrap_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../.."));
    let app = App {
        stack: Arc::new(Stack::new(root.clone(), dir.join("logs"))),
        token: Arc::new(token),
        remote_url: Arc::new(RwLock::new(None)),
        remote_urls: Arc::new(RwLock::new(Vec::new())),
        apk: apk::Builder::new(root.clone(), dir.join("apk")),
        player_apk: apk::PlayerBuilder::new(
            root,
            dir.clone(),
            apk::PlayerBuilder::default_download_dir(&dir),
        ),
        backup: backup::Backup::from_admin_dir(&dir),
    };
    tokio::spawn(app.stack.clone().watch());
    tokio::spawn(app.backup.clone().run_forever());
    tokio::spawn(serve_phone_remote(app.clone()));
    if live.is_some() {
        // Prefer main (auto-deploy target). Override with TRICKCAL_DEPLOY_BRANCH when needed.
        let branch = std::env::var("TRICKCAL_DEPLOY_BRANCH").unwrap_or_else(|_| "main".into());
        println!(
            "auto-deploy: {} follows origin/{branch}",
            app.stack.root().display()
        );
        let (stack, prep_root) = (app.stack.clone(), app.stack.root().to_path_buf());
        let builder = app.apk.clone();
        let player_builder = app.player_apk.clone();
        if builder.is_stale() {
            deploy::spawn_apk_build(stack.clone(), builder.clone());
        }
        tokio::spawn(async move {
            deploy::maybe_spawn_player_apk_build(stack.clone(), player_builder.clone(), false);
            if let Ok(Err(e)) =
                tokio::task::spawn_blocking(move || deploy::prepare(&prep_root)).await
            {
                stack.log_event("deploy-error", e).await;
            }
            deploy::watch(
                stack,
                builder,
                player_builder,
                branch,
                std::time::Duration::from_secs(30),
            )
            .await;
        });
    }

    if auto_start_enabled(&dir) {
        println!("auto-start: play stack will launch shortly (keep-alive on crash)");
        let stack = app.stack.clone();
        tokio::spawn(async move {
            // Let the status listener bind first so the tray can see Starting.
            tokio::time::sleep(Duration::from_secs(2)).await;
            stack
                .log_event("auto-start", "launching play stack at daemon boot")
                .await;
            stack.start().await;
        });
    }

    let local = tokio::net::TcpListener::bind(SocketAddr::from(([127, 0, 0, 1], PORT))).await?;
    println!("local admin: http://127.0.0.1:{PORT}  (pairing page: /pair)");
    println!("phone remote: waiting for Tailscale (same account on PC and phone)");
    axum::serve(local, router(app.clone(), true)).await?;
    app.stack.stop("daemon exit").await;
    app.backup.run_once().await;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use tower::ServiceExt;

    fn test_app() -> App {
        let tmp = std::env::temp_dir().join("trickcal-admin-test");
        App {
            stack: Arc::new(Stack::new(tmp.clone(), tmp.clone())),
            token: Arc::new("t".repeat(40)),
            apk: apk::Builder::new(tmp.clone(), tmp.join("apk-none")),
            player_apk: apk::PlayerBuilder::new(
                tmp.clone(),
                tmp.join("no-admin"),
                tmp.join("downloads-none"),
            ),
            backup: backup::Backup::new(&tmp.join("no-admin"), None),
            remote_url: Arc::new(RwLock::new(Some("http://100.64.0.1:8790".into()))),
            remote_urls: Arc::new(RwLock::new(vec![
                "http://pc.tail.ts.net:8790".into(),
                "http://100.64.0.1:8790".into(),
            ])),
        }
    }

    async fn call(r: Router, path: &str, auth: Option<&str>) -> StatusCode {
        let mut req = axum::http::Request::get(path);
        if let Some(a) = auth {
            req = req.header(header::AUTHORIZATION, a);
        }
        r.oneshot(req.body(axum::body::Body::empty()).unwrap())
            .await
            .unwrap()
            .status()
    }

    #[tokio::test]
    async fn app_update_routes_need_token_and_report_missing_apk() {
        let app = test_app();
        for path in ["/app/version", "/app/apk"] {
            assert_eq!(
                call(router(app.clone(), false), path, None).await,
                StatusCode::UNAUTHORIZED
            );
        }
        let good = format!("Bearer {}", app.token);
        assert_eq!(
            call(router(app.clone(), false), "/app/version", Some(&good)).await,
            StatusCode::OK
        );
        assert_eq!(
            call(router(app, false), "/app/apk", Some(&good)).await,
            StatusCode::NOT_FOUND
        );
    }

    #[tokio::test]
    async fn remote_requires_token() {
        let app = test_app();
        assert_eq!(
            call(router(app.clone(), false), "/status", None).await,
            StatusCode::UNAUTHORIZED
        );
        assert_eq!(
            call(router(app.clone(), false), "/status", Some("Bearer wrong")).await,
            StatusCode::UNAUTHORIZED
        );
        let good = format!("Bearer {}", app.token);
        assert_eq!(
            call(router(app, false), "/status", Some(&good)).await,
            StatusCode::OK
        );
    }

    #[tokio::test]
    async fn pairing_page_is_local_only() {
        let app = test_app();
        assert_eq!(
            call(router(app.clone(), true), "/pair", None).await,
            StatusCode::OK
        );
        let good = format!("Bearer {}", app.token);
        assert_eq!(
            call(router(app, false), "/pair", Some(&good)).await,
            StatusCode::NOT_FOUND
        );
    }

    #[tokio::test]
    async fn status_is_stopped_at_start() {
        let s = test_app().stack.status().await;
        assert_eq!(s["state"], "stopped");
        assert!(s["url"].is_null());
        assert_eq!(s["keep_alive"], false);
        assert_eq!(s["restart_failures"], 0);
    }

    #[test]
    fn remote_url_list_prefers_magic_dns() {
        let ip = Some("100.64.0.1".parse().unwrap());
        assert_eq!(
            remote_url_list(Some("pc.tail.ts.net"), ip),
            ["http://pc.tail.ts.net:8790", "http://100.64.0.1:8790"]
        );
        assert_eq!(remote_url_list(None, ip), ["http://100.64.0.1:8790"]);
        assert_eq!(
            remote_url_list(Some("pc.tail.ts.net"), None),
            ["http://pc.tail.ts.net:8790"]
        );
        assert!(remote_url_list(None, None).is_empty());
    }

    #[test]
    fn reads_magic_dns_name() {
        let json = r#"{"Self":{"DNSName":"pc.tail.ts.net."}}"#;
        assert_eq!(
            magic_dns_name_from_status_json(json).as_deref(),
            Some("pc.tail.ts.net")
        );
        assert_eq!(magic_dns_name_from_status_json("{}"), None);
        assert_eq!(
            magic_dns_name_from_status_json(r#"{"Self":{"DNSName":""}}"#),
            None
        );
    }

    #[tokio::test]
    async fn status_lists_remote_urls() {
        let app = test_app();
        let s = status(State(app)).await.0;
        assert_eq!(s["remote_urls"][0], "http://pc.tail.ts.net:8790");
        assert_eq!(s["remote_urls"][1], "http://100.64.0.1:8790");
    }

    #[tokio::test]
    async fn status_has_backup_fields() {
        let s = status(State(test_app())).await.0;
        assert_eq!(s["backup_enabled"], false);
        assert!(s["last_backup_at"].is_null());
        assert!(s["last_backup_error"].is_null());
    }

    #[test]
    fn token_compare() {
        assert!(constant_eq(b"abc", b"abc"));
        assert!(!constant_eq(b"abc", b"abd"));
        assert!(!constant_eq(b"abc", b"ab"));
    }

    #[test]
    fn marker_path_strips_powershell_bom() {
        let path = marker_path("\u{feff}D:\\Trickcalmegamahjong\r\n").unwrap();
        assert_eq!(path, PathBuf::from("D:\\Trickcalmegamahjong"));
        assert!(marker_path("\u{feff}  \r\n").is_none());
        assert_eq!(
            marker_path("\"D:\\\\Trickcalmegamahjong\"").unwrap(),
            PathBuf::from("D:\\\\Trickcalmegamahjong")
        );
    }

    #[test]
    fn auto_start_env_and_marker_rules() {
        assert!(!auto_start_from(None, false));
        assert!(auto_start_from(None, true));
        assert!(auto_start_from(Some("1"), false));
        assert!(auto_start_from(Some("yes"), false));
        assert!(!auto_start_from(Some("0"), true));
        assert!(!auto_start_from(Some("false"), true));
        assert!(!auto_start_from(Some(""), true));
    }
}
