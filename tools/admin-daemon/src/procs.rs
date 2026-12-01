//! Process control for the test server stack.
use serde_json::{Value, json};
use std::{
    collections::VecDeque,
    path::PathBuf,
    process::Stdio,
    sync::Arc,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};
use tokio::{process::Child, sync::Mutex};

use crate::ports::{free_ports, kill_tree};
use crate::tunnel::{
    TAILSCALE_TIMEOUT, TunnelMode, command_stdout, find_public_url, forced_tunnel_mode,
    funnel_url_from_status_json, select_tunnel_mode, tailscale_exe, tailscale_status_json,
};

/// Caps the game server applies while shared through the tunnel (plan 13).
const MAX_CONNECTIONS: &str = "32";
const MAX_ROOMS: &str = "8";
const PROCS: [&str; 3] = ["server", "client", "tunnel"];
const FUNNEL_PROBE_EVERY: Duration = Duration::from_secs(15);
const HEALTH_PROBE_EVERY: Duration = Duration::from_secs(15);
/// Consecutive failed probes of one part before it is restarted.
const UNHEALTHY_AFTER: u32 = 3;
const CLIENT_ADDR: &str = "127.0.0.1:5173";

/// Vite must bind IPv4 loopback explicitly: by default it can listen on [::1] only,
/// which leaves http://127.0.0.1:5173 and the tunnel unreachable (incident 2026-11-29).
fn client_args() -> [&'static str; 6] {
    ["run", "dev", "--", "--strictPort", "--host", "127.0.0.1"]
}

/// Pure rule: restart a part after enough consecutive probe failures.
fn should_restart_unhealthy(consecutive_failures: u32) -> bool {
    consecutive_failures >= UNHEALTHY_AFTER
}

fn parse_http_status(head: &[u8]) -> Option<u16> {
    let text = std::str::from_utf8(head).ok()?;
    text.strip_prefix("HTTP/1.")?.get(2..5)?.parse().ok()
}

struct Health {
    client_ok: bool,
    server_ok: bool,
    checked_at: u64,
    client_fails: u32,
    server_fails: u32,
    last_probe: Instant,
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum State {
    Stopped,
    Starting,
    Running,
    Error,
}
impl State {
    fn name(self) -> &'static str {
        match self {
            State::Stopped => "stopped",
            State::Starting => "starting",
            State::Running => "running",
            State::Error => "error",
        }
    }
}

struct Inner {
    state: State,
    children: Vec<(&'static str, Child)>,
    url: Option<String>,
    started: Option<Instant>,
    last_error: Option<String>,
    events: VecDeque<Value>,
    /// After an intentional start (or boot auto-start), restart the stack on crash
    /// until the user calls stop. Cleared by stop() except when why == "crashed".
    keep_alive: bool,
    /// Consecutive crash restarts since the last healthy Running state.
    restart_failures: u32,
    /// `tailscale funnel --bg` exited 0; the Tailscale service keeps the public URL up.
    funnel_background: bool,
}

pub struct Stack {
    root: PathBuf,
    logs: PathBuf,
    inner: Mutex<Inner>,
    sys: std::sync::Mutex<Option<sysinfo::System>>,
    /// Cached numbers refreshed by the watch loop so /status never does slow work.
    pc: std::sync::Mutex<(f32, u64, u64)>,
    game: std::sync::Mutex<Option<Value>>,
    /// Backed up once before a normal stop so the last writes are not lost.
    backup: std::sync::OnceLock<Arc<crate::backup::Backup>>,
    commit: std::sync::Mutex<Option<String>>,
    tunnel_mode: std::sync::Mutex<TunnelMode>,
    last_funnel_probe: std::sync::Mutex<Instant>,
    /// After Funnel fails, wait before trying it again so the quick tunnel can stay up.
    funnel_retry_after: std::sync::Mutex<Instant>,
    health: std::sync::Mutex<Health>,
}

fn now_s() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

impl Inner {
    fn event(&mut self, kind: &str, detail: impl Into<String>) {
        self.events
            .push_front(json!({ "at": now_s(), "kind": kind, "detail": detail.into() }));
        self.events.truncate(50);
    }
}

impl Stack {
    pub fn new(root: PathBuf, logs: PathBuf) -> Self {
        Self {
            root,
            logs,
            inner: Mutex::new(Inner {
                state: State::Stopped,
                children: Vec::new(),
                url: None,
                started: None,
                last_error: None,
                events: VecDeque::new(),
                keep_alive: false,
                restart_failures: 0,
                funnel_background: false,
            }),
            sys: std::sync::Mutex::new(sysinfo::System::new().ok()),
            pc: std::sync::Mutex::new((0.0, 0, 0)),
            game: std::sync::Mutex::new(None),
            backup: std::sync::OnceLock::new(),
            commit: std::sync::Mutex::new(None),
            tunnel_mode: std::sync::Mutex::new(TunnelMode::Quick),
            last_funnel_probe: std::sync::Mutex::new(Instant::now()),
            funnel_retry_after: std::sync::Mutex::new(Instant::now()),
            health: std::sync::Mutex::new(Health {
                client_ok: true,
                server_ok: true,
                checked_at: 0,
                client_fails: 0,
                server_fails: 0,
                last_probe: Instant::now(),
            }),
        }
    }

    /// Cap crash-loop restarts; after this the stack stays in Error until a manual start.
    const MAX_RESTART_FAILURES: u32 = 8;

    fn spawn(
        &self,
        name: &'static str,
        program: &str,
        args: &[&str],
        dir: PathBuf,
        envs: &[(&str, &str)],
    ) -> std::io::Result<Child> {
        let out = std::fs::File::create(self.logs.join(format!("{name}.log")))?;
        let err = out.try_clone()?;
        let mut cmd = tokio::process::Command::new(program);
        cmd.args(args)
            .current_dir(dir)
            .stdin(Stdio::null())
            .stdout(out)
            .stderr(err);
        for (k, v) in envs {
            cmd.env(k, v);
        }
        #[cfg(windows)]
        cmd.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
        cmd.spawn()
    }

    fn spawn_quick_tunnel(&self, root: PathBuf) -> std::io::Result<Child> {
        self.spawn(
            "tunnel",
            "cloudflared",
            &["tunnel", "--url", "http://127.0.0.1:5173"],
            root,
            &[],
        )
        .map_err(|e| {
            std::io::Error::new(
                e.kind(),
                format!("cloudflared: {e} (winget install --id Cloudflare.cloudflared)"),
            )
        })
    }

    /// Starts one part of the stack by name ("server", "client" or "tunnel").
    fn spawn_named(&self, name: &'static str) -> std::io::Result<Child> {
        let root = self.root.clone();
        match name {
            "server" => {
                let caps = [
                    ("TRICKCAL_MAX_CONNECTIONS", MAX_CONNECTIONS),
                    ("TRICKCAL_MAX_ROOMS", MAX_ROOMS),
                ];
                self.spawn("server", "cargo", &["run", "-p", "server"], root, &caps)
            }
            "client" => {
                let npm = if cfg!(windows) { "npm.cmd" } else { "npm" };
                self.spawn(
                    "client",
                    npm,
                    &client_args(),
                    root.join("client"),
                    &[("TUNNEL", "1")],
                )
            }
            _ => match *self.tunnel_mode.lock().expect("tunnel mode") {
                TunnelMode::Funnel => {
                    let exe = tailscale_exe().unwrap_or("tailscale");
                    let fallback = root.clone();
                    match self.spawn(
                        "tunnel",
                        exe,
                        &["funnel", "--bg", "--yes", "5173"],
                        root,
                        &[],
                    ) {
                        Ok(child) => Ok(child),
                        Err(e) => {
                            *self.tunnel_mode.lock().expect("tunnel mode") = TunnelMode::Quick;
                            self.spawn_quick_tunnel(fallback).map_err(|q| {
                                std::io::Error::new(
                                    q.kind(),
                                    format!("tailscale funnel: {e}; cloudflared: {q}"),
                                )
                            })
                        }
                    }
                }
                TunnelMode::Quick => self.spawn_quick_tunnel(root),
            },
        }
    }

    pub fn root(&self) -> &std::path::Path {
        &self.root
    }

    pub async fn is_live(&self) -> bool {
        matches!(
            self.inner.lock().await.state,
            State::Starting | State::Running
        )
    }

    pub async fn log_event(&self, kind: &str, detail: impl Into<String>) {
        self.inner.lock().await.event(kind, detail);
    }

    /// Restarts one process in place (the tunnel and its URL stay up).
    pub async fn restart_proc(&self, name: &'static str) {
        let mut g = self.inner.lock().await;
        if g.children.is_empty() {
            return;
        }
        if let Some(i) = g.children.iter().position(|(n, _)| *n == name) {
            let (_, child) = g.children.remove(i);
            if let Some(pid) = child.id() {
                let _ = tokio::task::spawn_blocking(move || kill_tree(pid)).await;
            }
        }
        if name == "server" {
            let _ = tokio::task::spawn_blocking(|| free_ports(&[8787])).await;
        }
        match self.spawn_named(name) {
            Ok(c) => {
                g.children.push((name, c));
                g.event("restarted", name);
            }
            Err(e) => {
                g.last_error = Some(e.to_string());
                g.event("error", e.to_string());
            }
        }
    }

    /// Probes client and server while Running; restarts a part that stays unresponsive.
    async fn probe_health(&self) {
        let running = self.inner.lock().await.state == State::Running;
        {
            let mut h = self.health.lock().expect("health");
            if !running || h.last_probe.elapsed() < HEALTH_PROBE_EVERY {
                return;
            }
            h.last_probe = Instant::now();
        }
        let (client, server) = tokio::join!(client_status(), server_stats());
        let (client_ok, server_ok) = (client.is_some_and(|c| c < 500), server.is_some());
        let mut sick: Vec<&'static str> = Vec::new();
        {
            let mut h = self.health.lock().expect("health");
            h.client_ok = client_ok;
            h.server_ok = server_ok;
            h.checked_at = now_s();
            h.client_fails = if client_ok { 0 } else { h.client_fails + 1 };
            h.server_fails = if server_ok { 0 } else { h.server_fails + 1 };
            if should_restart_unhealthy(h.client_fails) {
                h.client_fails = 0;
                sick.push("client");
            }
            if should_restart_unhealthy(h.server_fails) {
                h.server_fails = 0;
                sick.push("server");
            }
        }
        if sick.is_empty() {
            if client_ok && server_ok {
                self.inner.lock().await.restart_failures = 0;
            }
            return;
        }
        for name in sick {
            let port = if name == "client" { 5173 } else { 8787 };
            let msg = if name == "client" {
                format!("클라이언트({port})가 응답하지 않아 다시 시작합니다")
            } else {
                format!("게임 서버({port})가 응답하지 않아 다시 시작합니다")
            };
            let (give_up, n) = {
                let mut g = self.inner.lock().await;
                g.event("unhealthy", format!("{name}: no response on :{port}"));
                g.last_error = Some(msg.clone());
                if g.restart_failures >= Self::MAX_RESTART_FAILURES {
                    g.event(
                        "restart-gave-up",
                        format!("exceeded {} restarts", Self::MAX_RESTART_FAILURES),
                    );
                    (true, g.restart_failures)
                } else {
                    g.restart_failures += 1;
                    (false, g.restart_failures)
                }
            };
            if give_up {
                self.stop("unhealthy").await;
                let mut g = self.inner.lock().await;
                g.state = State::Error;
                g.last_error = Some(msg);
                return;
            }
            self.restart_proc(name).await;
            self.health.lock().expect("health").last_probe = Instant::now();
            tokio::time::sleep(Duration::from_secs(2u64.saturating_pow(n.min(5)))).await;
        }
    }

    pub async fn start(&self) {
        {
            let g = self.inner.lock().await;
            if matches!(g.state, State::Starting | State::Running) {
                return;
            }
        }
        // Repair a broken client install before launching (see deploy::client_deps_ready).
        if !crate::deploy::client_deps_ready(&self.root) {
            self.log_event("repair", "client packages missing; running npm ci")
                .await;
            let root = self.root.clone();
            if let Ok(Err(e)) =
                tokio::task::spawn_blocking(move || crate::deploy::prepare(&root)).await
            {
                self.log_event("error", e).await;
            }
        }
        // Probe Tailscale off the request thread and before taking the state lock.
        let mode = tokio::task::spawn_blocking(select_tunnel_mode)
            .await
            .unwrap_or(TunnelMode::Quick);
        *self.tunnel_mode.lock().expect("tunnel mode") = mode;
        *self.last_funnel_probe.lock().expect("funnel probe") = Instant::now();
        // Leftovers from an earlier run (tray crash, manual `npm run dev`) would hold the
        // ports. netstat/taskkill block, so run them off the executor and before the lock.
        let cleaned = tokio::task::spawn_blocking(|| free_ports(&[8787, 5173]))
            .await
            .unwrap_or_else(|e| Err(e.to_string()));
        let mut g = self.inner.lock().await;
        if matches!(g.state, State::Starting | State::Running) {
            return;
        }
        g.keep_alive = true;
        g.funnel_background = false;
        g.url = None;
        g.last_error = None;
        match cleaned {
            Ok(freed) => {
                for f in freed {
                    g.event("cleanup", f);
                }
            }
            Err(e) => {
                g.state = State::Error;
                g.last_error = Some(e.clone());
                g.event("error", e);
                return;
            }
        }
        let result = (|| -> std::io::Result<Vec<(&'static str, Child)>> {
            let mut v = Vec::new();
            for name in PROCS {
                match self.spawn_named(name) {
                    Ok(c) => v.push((name, c)),
                    Err(e) => return cleanup(v, e),
                }
            }
            Ok(v)
        })();
        match result {
            Ok(children) => {
                g.children = children;
                g.state = State::Starting;
                g.started = Some(Instant::now());
                g.event("starting", "server, client, tunnel launched");
            }
            Err(e) => {
                g.state = State::Error;
                g.last_error = Some(e.to_string());
                g.event("error", e.to_string());
            }
        }
    }

    pub fn set_backup(&self, backup: Arc<crate::backup::Backup>) {
        let _ = self.backup.set(backup);
    }

    pub async fn stop(&self, why: &str) {
        // A normal stop (not a crash or a hung server) takes one last backup first.
        // Bounded, so a slow upload can never keep the stack from stopping.
        if why != "crashed"
            && why != "unhealthy"
            && let Some(b) = self.backup.get()
            && !self.inner.lock().await.children.is_empty()
        {
            let _ = tokio::time::timeout(Duration::from_secs(60), b.run_once()).await;
        }
        let turn_off_funnel = why != "crashed"
            && *self.tunnel_mode.lock().expect("tunnel mode") == TunnelMode::Funnel;
        if turn_off_funnel && let Some(exe) = tailscale_exe() {
            let _ = tokio::task::spawn_blocking(move || {
                command_stdout(exe, &["funnel", "--https=443", "off"], TAILSCALE_TIMEOUT);
            })
            .await;
        }
        let mut g = self.inner.lock().await;
        g.funnel_background = false;
        let had = !g.children.is_empty();
        let pids: Vec<u32> = g.children.drain(..).filter_map(|(_, c)| c.id()).collect();
        if !pids.is_empty() {
            let _ = tokio::task::spawn_blocking(move || pids.into_iter().for_each(kill_tree)).await;
        }
        g.url = None;
        g.started = None;
        // Intentional stop (user/phone/tray/daemon exit) clears keep-alive.
        // Crash path leaves keep_alive set so watch() can restart.
        if why != "crashed" {
            g.keep_alive = false;
            g.restart_failures = 0;
        }
        if g.state != State::Error || why != "crashed" {
            g.state = State::Stopped;
        }
        if had {
            g.event("stopped", why);
        }
    }

    /// Replace a Quick Tunnel with Funnel once Tailscale has a stable name.
    /// Server and client stay up; only the tunnel process changes.
    async fn upgrade_to_funnel(&self, url: String) {
        *self.tunnel_mode.lock().expect("tunnel mode") = TunnelMode::Funnel;
        let spawned = self.spawn_named("tunnel");
        let mut g = self.inner.lock().await;
        match spawned {
            Ok(child) => {
                if let Some(i) = g.children.iter().position(|(name, _)| *name == "tunnel") {
                    let (_, old) = g.children.remove(i);
                    if let Some(pid) = old.id() {
                        kill_tree(pid);
                    }
                }
                g.children.push(("tunnel", child));
                g.funnel_background = false;
                g.url = Some(url.clone());
                g.event("url", url);
                g.event("funnel", "switched to the stable Tailscale address");
            }
            Err(e) => {
                *self.tunnel_mode.lock().expect("tunnel mode") = TunnelMode::Quick;
                g.event("error", format!("funnel upgrade failed: {e}"));
            }
        }
    }

    /// Background loop: notices crashes, picks up the tunnel URL, flips Starting -> Running.
    /// When keep_alive is set, restarts the whole stack after a crash (backoff).
    pub async fn watch(self: Arc<Self>) {
        let mut tick = 0u64;
        loop {
            tokio::time::sleep(Duration::from_secs(1)).await;
            tick += 1;
            self.refresh_caches(tick).await;
            let mut crashed = None;
            let (want_dns, want_promote) = {
                let mut g = self.inner.lock().await;
                if g.children.is_empty() {
                    let retry = g.keep_alive
                        && g.state == State::Error
                        && g.restart_failures < Self::MAX_RESTART_FAILURES;
                    if retry {
                        g.restart_failures += 1;
                        let n = g.restart_failures;
                        g.event(
                            "restarting",
                            format!("keep-alive retry {n}/{}", Self::MAX_RESTART_FAILURES),
                        );
                        drop(g);
                        let delay = 2u64.saturating_pow(n.min(5));
                        tokio::time::sleep(Duration::from_secs(delay)).await;
                        self.start().await;
                    }
                    continue;
                }
                let mode = *self.tunnel_mode.lock().expect("tunnel mode");
                let mut funnel_settled = false;
                let mut funnel_rejected = None;
                for (name, child) in g.children.iter_mut() {
                    if let Ok(Some(code)) = child.try_wait() {
                        // `--bg` configures Funnel inside the Tailscale service and then exits.
                        if *name == "tunnel" && mode == TunnelMode::Funnel && code.success() {
                            funnel_settled = true;
                            continue;
                        }
                        if *name == "tunnel" && mode == TunnelMode::Funnel {
                            funnel_rejected = Some(format!("{code}"));
                            continue;
                        }
                        crashed = Some(format!("{name} exited ({code})"));
                        break;
                    }
                }
                if funnel_settled {
                    g.funnel_background = true;
                    g.children.retain(|(name, _)| *name != "tunnel");
                }
                if let Some(code) = funnel_rejected {
                    let log =
                        std::fs::read_to_string(self.logs.join("tunnel.log")).unwrap_or_default();
                    let detail = log
                        .lines()
                        .rev()
                        .find(|line| !line.trim().is_empty())
                        .unwrap_or("no tunnel log");
                    g.children.retain(|(name, _)| *name != "tunnel");
                    g.funnel_background = false;
                    *self.tunnel_mode.lock().expect("tunnel mode") = TunnelMode::Quick;
                    *self.funnel_retry_after.lock().expect("funnel retry") =
                        Instant::now() + Duration::from_secs(300);
                    g.event(
                        "funnel-failed",
                        format!("Funnel 거부 ({code}): {detail}. Quick Tunnel로 계속합니다."),
                    );
                    match self.spawn_quick_tunnel(self.root.clone()) {
                        Ok(child) => {
                            g.children.push(("tunnel", child));
                            g.url = None;
                        }
                        Err(e) => crashed = Some(e.to_string()),
                    }
                }
                let want_dns = crashed.is_none() && g.url.is_none() && mode == TunnelMode::Funnel;
                let quick_url = g
                    .url
                    .as_deref()
                    .is_some_and(|url| url.contains("trycloudflare.com"));
                let probe_due = self
                    .last_funnel_probe
                    .lock()
                    .expect("funnel probe")
                    .elapsed()
                    >= FUNNEL_PROBE_EVERY;
                let funnel_ready =
                    Instant::now() >= *self.funnel_retry_after.lock().expect("funnel retry");
                let want_promote = crashed.is_none()
                    && mode == TunnelMode::Quick
                    && forced_tunnel_mode().is_none()
                    && funnel_ready
                    && matches!(g.state, State::Starting | State::Running)
                    && probe_due
                    && (g.url.is_none() || quick_url);
                if crashed.is_none() && g.url.is_none() {
                    let log =
                        std::fs::read_to_string(self.logs.join("tunnel.log")).unwrap_or_default();
                    if let Some(url) = find_public_url(&log) {
                        g.event("url", url.clone());
                        g.url = Some(url);
                    }
                }
                if g.state == State::Starting
                    && g.url.is_some()
                    && self.game.lock().expect("game").is_some()
                {
                    g.state = State::Running;
                    g.restart_failures = 0;
                    let url = g.url.clone().unwrap_or_default();
                    g.event("running", url);
                }
                (want_dns && g.url.is_none(), want_promote)
            };
            // Tailscale runs outside the state lock, with a timeout, so /status and /stop stay responsive.
            if want_dns || want_promote {
                let found = tokio::task::spawn_blocking(|| {
                    tailscale_status_json().and_then(|text| funnel_url_from_status_json(&text))
                })
                .await
                .ok()
                .flatten();
                *self.last_funnel_probe.lock().expect("funnel probe") = Instant::now();
                if let Some(url) = found {
                    if want_promote {
                        self.upgrade_to_funnel(url).await;
                    } else if want_dns {
                        let mut g = self.inner.lock().await;
                        if g.url.is_none() {
                            g.event("url", url.clone());
                            g.url = Some(url);
                        }
                    }
                }
            }
            if crashed.is_none() {
                self.probe_health().await;
            }
            if let Some(why) = crashed {
                let (should_restart, failures) = {
                    let g = self.inner.lock().await;
                    (
                        g.keep_alive && g.restart_failures < Self::MAX_RESTART_FAILURES,
                        g.restart_failures,
                    )
                };
                self.stop("crashed").await;
                {
                    let mut g = self.inner.lock().await;
                    g.state = State::Error;
                    g.last_error = Some(why.clone());
                    g.event("crashed", why.clone());
                    if should_restart {
                        g.restart_failures = failures + 1;
                        let n = g.restart_failures;
                        g.event(
                            "restarting",
                            format!("keep-alive retry {}/{}", n, Self::MAX_RESTART_FAILURES),
                        );
                    } else if g.keep_alive {
                        g.keep_alive = false;
                        g.event(
                            "restart-gave-up",
                            format!("exceeded {} crash restarts", Self::MAX_RESTART_FAILURES),
                        );
                    }
                }
                if should_restart {
                    let delay_secs = 2u64.saturating_pow((failures + 1).min(5));
                    tokio::time::sleep(Duration::from_secs(delay_secs)).await;
                    if self.inner.lock().await.keep_alive {
                        self.start().await;
                    }
                }
            }
        }
    }

    /// Slow lookups (sysinfo, game stats, git) happen here, off the request path.
    async fn refresh_caches(&self, tick: u64) {
        let sys = self.sys.lock().expect("sysinfo lock").take();
        if let Some(mut sys) = sys {
            let joined = tokio::task::spawn_blocking(move || {
                sys.refresh_cpu_usage();
                sys.refresh_memory();
                let v = (
                    sys.global_cpu_usage(),
                    sys.used_memory(),
                    sys.total_memory(),
                );
                (sys, v)
            })
            .await;
            if let Ok((sys, v)) = joined {
                *self.pc.lock().expect("pc") = v;
                *self.sys.lock().expect("sysinfo lock") = Some(sys);
            }
        }
        let live = matches!(
            self.inner.lock().await.state,
            State::Starting | State::Running
        );
        let stats = if live { server_stats().await } else { None };
        *self.game.lock().expect("game") = stats;
        if tick % 5 == 1 {
            let root = self.root.clone();
            let c = tokio::task::spawn_blocking(move || crate::deploy::current_commit(&root))
                .await
                .ok()
                .flatten();
            *self.commit.lock().expect("commit") = c;
        }
    }

    pub fn cached_commit(&self) -> Option<String> {
        self.commit.lock().expect("commit").clone()
    }

    pub async fn status(&self) -> Value {
        let (state, url, uptime, last_error, procs, keep_alive, restart_failures) = {
            let mut g = self.inner.lock().await;
            let procs: Vec<Value> = PROCS
                .iter()
                .map(|p| {
                    let alive = (*p == "tunnel" && g.funnel_background)
                        || g.children
                            .iter_mut()
                            .any(|(n, c)| n == p && matches!(c.try_wait(), Ok(None)));
                    json!({ "name": p, "alive": alive })
                })
                .collect();
            (
                g.state,
                g.url.clone(),
                g.started.map(|s| s.elapsed().as_secs()),
                g.last_error.clone(),
                procs,
                g.keep_alive,
                g.restart_failures,
            )
        };
        let stats = if state == State::Running {
            self.game.lock().expect("game").clone()
        } else {
            None
        };
        let (cpu, mem_used, mem_total) = *self.pc.lock().expect("pc");

        let health = {
            let h = self.health.lock().expect("health");
            json!({ "client": h.client_ok, "server": h.server_ok, "checked_at": h.checked_at })
        };
        json!({
            "health": health,
            "state": state.name(),
            "url": url,
            "uptime_s": uptime,
            "last_error": last_error,
            "keep_alive": keep_alive,
            "restart_failures": restart_failures,
            "processes": procs,
            "game": stats,
            "pc": { "cpu_percent": cpu, "mem_used_mb": mem_used / 1_048_576, "mem_total_mb": mem_total / 1_048_576 },
        })
    }

    pub async fn events(&self) -> Value {
        Value::Array(self.inner.lock().await.events.iter().cloned().collect())
    }

    pub async fn tail(&self, proc: &str, lines: usize) -> Option<String> {
        if !PROCS.contains(&proc) {
            return None;
        }
        let text = tokio::fs::read_to_string(self.logs.join(format!("{proc}.log")))
            .await
            .unwrap_or_default();
        let all: Vec<&str> = text.lines().collect();
        Some(all[all.len().saturating_sub(lines)..].join("\n"))
    }
}

fn cleanup(
    v: Vec<(&'static str, Child)>,
    e: std::io::Error,
) -> std::io::Result<Vec<(&'static str, Child)>> {
    for (_, c) in v {
        if let Some(pid) = c.id() {
            kill_tree(pid);
        }
    }
    Err(e)
}

/// GET http://127.0.0.1:5173/ and return the HTTP status code (3 s limit).
async fn client_status() -> Option<u16> {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    let fut = async {
        let mut s = tokio::net::TcpStream::connect(CLIENT_ADDR).await.ok()?;
        s.write_all(b"GET / HTTP/1.0\r\nHost: 127.0.0.1:5173\r\n\r\n")
            .await
            .ok()?;
        let mut buf = [0u8; 32];
        let n = s.read(&mut buf).await.ok()?;
        parse_http_status(&buf[..n])
    };
    tokio::time::timeout(Duration::from_secs(3), fut)
        .await
        .ok()
        .flatten()
}

/// GET http://127.0.0.1:8787/admin/stats with a tiny HTTP/1.0 client.
async fn server_stats() -> Option<Value> {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    let fut = async {
        let mut s = tokio::net::TcpStream::connect("127.0.0.1:8787")
            .await
            .ok()?;
        s.write_all(b"GET /admin/stats HTTP/1.0\r\nHost: 127.0.0.1\r\n\r\n")
            .await
            .ok()?;
        let mut buf = Vec::new();
        s.read_to_end(&mut buf).await.ok()?;
        let text = String::from_utf8_lossy(&buf);
        let body = text.split_once("\r\n\r\n")?.1;
        serde_json::from_str(body).ok()
    };
    tokio::time::timeout(Duration::from_secs(2), fut)
        .await
        .ok()
        .flatten()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn client_binds_ipv4_loopback() {
        let args = client_args();
        let host = args.iter().position(|a| *a == "--host").expect("--host");
        assert_eq!(args[host + 1], "127.0.0.1");
    }

    #[test]
    fn unhealthy_restarts_after_three_failures() {
        assert!(!should_restart_unhealthy(0));
        assert!(!should_restart_unhealthy(2));
        assert!(should_restart_unhealthy(3));
        assert!(should_restart_unhealthy(4));
    }

    #[test]
    fn parses_http_status_line() {
        assert_eq!(parse_http_status(b"HTTP/1.1 200 OK\r\n"), Some(200));
        assert_eq!(parse_http_status(b"HTTP/1.0 502 Bad Gateway"), Some(502));
        assert_eq!(parse_http_status(b"garbage"), None);
    }
}
