//! Process control for the test server stack.
use serde_json::{Value, json};
use std::{
    collections::VecDeque,
    io::Read,
    path::PathBuf,
    process::Stdio,
    sync::{Arc, OnceLock},
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};
use tokio::{process::Child, sync::Mutex};

/// Caps the game server applies while shared through the tunnel (plan 13).
const MAX_CONNECTIONS: &str = "32";
const MAX_ROOMS: &str = "8";
const PROCS: [&str; 3] = ["server", "client", "tunnel"];
const TAILSCALE_TIMEOUT: Duration = Duration::from_secs(3);
const FUNNEL_PROBE_EVERY: Duration = Duration::from_secs(15);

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
    tunnel_mode: std::sync::Mutex<TunnelMode>,
    last_funnel_probe: std::sync::Mutex<Instant>,
    /// After Funnel fails, wait before trying it again so the quick tunnel can stay up.
    funnel_retry_after: std::sync::Mutex<Instant>,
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

#[derive(Clone, Copy, PartialEq, Debug)]
enum TunnelMode {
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
fn command_stdout(program: &str, args: &[&str], timeout: Duration) -> Option<String> {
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

fn tailscale_exe() -> Option<&'static str> {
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

fn tailscale_status_json() -> Option<String> {
    let exe = tailscale_exe()?;
    command_stdout(exe, &["status", "--json"], TAILSCALE_TIMEOUT)
}

fn forced_tunnel_mode() -> Option<TunnelMode> {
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

fn select_tunnel_mode() -> TunnelMode {
    if let Some(mode) = forced_tunnel_mode() {
        return mode;
    }
    match tailscale_status_json() {
        Some(text) if funnel_url_from_status_json(&text).is_some() => TunnelMode::Funnel,
        _ => TunnelMode::Quick,
    }
}

fn kill_tree(pid: u32) {
    #[cfg(windows)]
    let _ = std::process::Command::new("taskkill")
        .args(["/PID", &pid.to_string(), "/T", "/F"])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
    #[cfg(not(windows))]
    let _ = std::process::Command::new("kill")
        .arg(pid.to_string())
        .status();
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
            tunnel_mode: std::sync::Mutex::new(TunnelMode::Quick),
            last_funnel_probe: std::sync::Mutex::new(Instant::now()),
            funnel_retry_after: std::sync::Mutex::new(Instant::now()),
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
            &["tunnel", "--url", "http://localhost:5173"],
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
                    &["run", "dev", "--", "--strictPort"],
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
                kill_tree(pid);
            }
        }
        if name == "server" {
            let _ = free_ports(&[8787]);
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

    pub async fn start(&self) {
        {
            let g = self.inner.lock().await;
            if matches!(g.state, State::Starting | State::Running) {
                return;
            }
        }
        // Probe Tailscale off the request thread and before taking the state lock.
        let mode = tokio::task::spawn_blocking(select_tunnel_mode)
            .await
            .unwrap_or(TunnelMode::Quick);
        *self.tunnel_mode.lock().expect("tunnel mode") = mode;
        *self.last_funnel_probe.lock().expect("funnel probe") = Instant::now();
        let mut g = self.inner.lock().await;
        if matches!(g.state, State::Starting | State::Running) {
            return;
        }
        g.keep_alive = true;
        g.funnel_background = false;
        g.url = None;
        g.last_error = None;
        // Leftovers from an earlier run (tray crash, manual `npm run dev`) would hold the ports.
        match free_ports(&[8787, 5173]) {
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

    pub async fn stop(&self, why: &str) {
        let turn_off_funnel = why != "crashed"
            && *self.tunnel_mode.lock().expect("tunnel mode") == TunnelMode::Funnel;
        if turn_off_funnel {
            if let Some(exe) = tailscale_exe() {
                let _ = tokio::task::spawn_blocking(move || {
                    command_stdout(exe, &["funnel", "--https=443", "off"], TAILSCALE_TIMEOUT);
                })
                .await;
            }
        }
        let mut g = self.inner.lock().await;
        g.funnel_background = false;
        let had = !g.children.is_empty();
        for (_, child) in g.children.drain(..) {
            if let Some(pid) = child.id() {
                kill_tree(pid);
            }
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
        loop {
            tokio::time::sleep(Duration::from_secs(1)).await;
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
                if g.state == State::Starting && g.url.is_some() && server_stats().await.is_some() {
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
            server_stats().await
        } else {
            None
        };
        let (cpu, mem_used, mem_total) = {
            let mut guard = self.sys.lock().expect("sysinfo lock");
            match guard.as_mut() {
                Some(sys) => {
                    sys.refresh_cpu_usage();
                    sys.refresh_memory();
                    (
                        sys.global_cpu_usage(),
                        sys.used_memory(),
                        sys.total_memory(),
                    )
                }
                None => (0.0, 0, 0),
            }
        };
        json!({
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

/// PIDs listening on `port`, from `netstat -ano` output.
pub fn listening_pids(netstat: &str, port: u16) -> Vec<u32> {
    let suffix = format!(":{port}");
    let mut pids: Vec<u32> = netstat
        .lines()
        .filter_map(|l| {
            let cols: Vec<&str> = l.split_whitespace().collect();
            (cols.len() >= 5
                && cols[0] == "TCP"
                && cols[1].ends_with(&suffix)
                && cols[3] == "LISTENING")
                .then(|| cols[4].parse().ok())
                .flatten()
        })
        .collect();
    pids.sort_unstable();
    pids.dedup();
    pids
}

/// Our own stack's programs. Anything else on our ports is left alone and reported.
fn is_ours(image: &str) -> bool {
    matches!(
        image.to_ascii_lowercase().as_str(),
        // cargo run -p server keeps cargo.exe as the child we track until the binary exits.
        "node.exe" | "server.exe" | "cargo.exe" | "node" | "server" | "cargo"
    )
}

/// Kills leftover game server / Vite processes holding `ports`. Returns what it freed,
/// or an error naming a foreign program it will not touch.
fn free_ports(ports: &[u16]) -> Result<Vec<String>, String> {
    if !cfg!(windows) {
        return Ok(Vec::new());
    }
    let out = std::process::Command::new("netstat")
        .args(["-ano", "-p", "TCP"])
        .output()
        .map_err(|e| e.to_string())?;
    let netstat = String::from_utf8_lossy(&out.stdout);
    let mut freed = Vec::new();
    for &port in ports {
        for pid in listening_pids(&netstat, port) {
            let list = std::process::Command::new("tasklist")
                .args(["/FI", &format!("PID eq {pid}"), "/FO", "CSV", "/NH"])
                .output()
                .map_err(|e| e.to_string())?;
            let line = String::from_utf8_lossy(&list.stdout);
            let image = line
                .split(',')
                .next()
                .unwrap_or("")
                .trim_matches(|c| c == '"' || c == '\r' || c == '\n')
                .to_owned();
            if !is_ours(&image) {
                return Err(format!(
                    "port {port} is used by another program ({image}, PID {pid}); close it and start again"
                ));
            }
            kill_tree(pid);
            freed.push(format!(
                "stopped leftover {image} (PID {pid}) on port {port}"
            ));
        }
    }
    if !freed.is_empty() {
        std::thread::sleep(Duration::from_millis(500));
    }
    Ok(freed)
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
    use super::{
        find_public_url, find_ts_net_url, find_tunnel_url, funnel_url_from_status_json, is_ours,
        listening_pids,
    };

    #[test]
    fn parses_netstat_listeners() {
        let n = "  Proto  Local Address          Foreign Address        State           PID\n\
                 \x20 TCP    127.0.0.1:8787         0.0.0.0:0              LISTENING       24724\n\
                 \x20 TCP    [::1]:5173             [::]:0                 LISTENING       21172\n\
                 \x20 TCP    127.0.0.1:51730        127.0.0.1:8787         ESTABLISHED     999\n\
                 \x20 TCP    0.0.0.0:15173          0.0.0.0:0              LISTENING       5\n";
        assert_eq!(listening_pids(n, 8787), vec![24724]);
        assert_eq!(listening_pids(n, 5173), vec![21172]);
        assert!(listening_pids(n, 9999).is_empty());
    }

    #[test]
    fn only_our_programs_are_killed() {
        assert!(is_ours("node.exe"));
        assert!(is_ours("server.exe"));
        assert!(is_ours("cargo.exe"));
        assert!(!is_ours("chrome.exe"));
    }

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
