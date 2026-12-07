//! Auto-deploy: follows a GitHub branch in the live checkout.
//!
//! Every `interval`, fetch `origin/<branch>`. When it moved, check it out (detached, clean tree
//! only), rebuild what the change needs, and restart only the affected processes:
//! - client files: restart the client (`npm run serve` rebuilds the static bundle and starts `vite preview`)
//! - client/package-lock.json: `npm ci`, then restart the client
//! - engine / engine-wasm: rebuild the wasm, then restart the client
//! - Rust crates or Cargo files: restart the server (`cargo run` rebuilds it)
//! - admin-app: rebuild the admin phone app APK in the background (served at /app/apk)
//! - player-app: rebuild the public player APK in the background (written to downloads/)
//! - tools/admin-daemon: log an operator notice to re-run `tools/install-always-on.ps1`
use crate::{apk, procs::Stack};
use std::{path::Path, process::Command, sync::Arc, time::Duration};

#[derive(Debug, Default, PartialEq)]
pub struct Plan {
    pub npm_ci: bool,
    pub build_wasm: bool,
    pub restart_client: bool,
    pub restart_server: bool,
    pub build_apk: bool,
    pub build_player_apk: bool,
    pub daemon_changed: bool,
}

/// What a set of changed paths requires.
pub fn plan(changed: &[&str]) -> Plan {
    let mut p = Plan::default();
    for f in changed {
        let f = f.replace('\\', "/");
        if f == "client/package-lock.json" || f == "client/package.json" {
            p.npm_ci = true;
            p.restart_client = true;
        }
        if f.starts_with("client/") {
            p.restart_client = true;
        }
        if f.starts_with("engine/") || f.starts_with("engine-wasm/") {
            p.build_wasm = true;
            p.restart_client = true;
        }
        let rust = ["engine/", "protocol/", "bot/", "server/"]
            .iter()
            .any(|d| f.starts_with(d));
        if rust || f == "Cargo.toml" || f == "Cargo.lock" {
            p.restart_server = true;
        }
        if f.starts_with("admin-app/") {
            p.build_apk = true;
        }
        if f.starts_with("player-app/") {
            p.build_player_apk = true;
        }
        if f.starts_with("tools/admin-daemon/") {
            p.daemon_changed = true;
        }
    }
    p
}

fn git(root: &Path, args: &[&str]) -> Result<String, String> {
    let out = Command::new("git")
        .args(args)
        .current_dir(root)
        .output()
        .map_err(|e| format!("git: {e}"))?;
    if out.status.success() {
        Ok(String::from_utf8_lossy(&out.stdout).trim().to_owned())
    } else {
        Err(format!(
            "git {}: {}",
            args.join(" "),
            String::from_utf8_lossy(&out.stderr).trim()
        ))
    }
}

fn run(root: &Path, program: &str, args: &[&str]) -> Result<(), String> {
    let out = Command::new(program)
        .args(args)
        .current_dir(root)
        .output()
        .map_err(|e| format!("{program}: {e}"))?;
    if out.status.success() {
        Ok(())
    } else {
        let tail: String = String::from_utf8_lossy(&out.stderr)
            .chars()
            .rev()
            .take(300)
            .collect::<String>()
            .chars()
            .rev()
            .collect();
        Err(format!("{program} {} failed: {tail}", args.join(" ")))
    }
}

fn npm() -> &'static str {
    if cfg!(windows) { "npm.cmd" } else { "npm" }
}

/// Windows often has `py -3` but not `python` on PATH; Unix prefers `python3`.
fn run_python(root: &Path, script_args: &[&str]) -> Result<(), String> {
    let candidates: &[&[&str]] = if cfg!(windows) {
        &[&["py", "-3"], &["python"], &["python3"]]
    } else {
        &[&["python3"], &["python"]]
    };
    let mut last = String::from("no Python interpreter found");
    for cmd in candidates {
        let (program, prefix) = cmd.split_first().expect("candidate non-empty");
        let mut args: Vec<&str> = prefix.to_vec();
        args.extend_from_slice(script_args);
        match run(root, program, &args) {
            Ok(()) => return Ok(()),
            Err(e) => last = e,
        }
    }
    Err(last)
}

fn checkout_detached(root: &Path, rev: &str) -> Result<(), String> {
    git(
        root,
        &[
            "-c",
            "advice.detachedHead=false",
            "checkout",
            "--quiet",
            "--detach",
            rev,
        ],
    )
    .map(|_| ())
}

/// Installs what a fresh checkout needs before its first start.
pub fn prepare(root: &Path) -> Result<(), String> {
    // A half-finished install leaves node_modules without the vite binary, and every start
    // then fails with "client exited (exit code: 1)". Check the binary, not the folder.
    if !client_deps_ready(root) {
        run(&root.join("client"), npm(), &["ci"])?;
    }
    if !root.join("client/src/wasm").exists() {
        run_python(root, &["tools/build_wasm.py"])?;
    }
    Ok(())
}

/// True when `client/node_modules` holds the vite launcher npm needs.
pub fn client_deps_ready(root: &Path) -> bool {
    let bin = root.join("client/node_modules/.bin");
    bin.join(if cfg!(windows) { "vite.cmd" } else { "vite" })
        .exists()
}

/// The served code must keep the tunnel-mode guards (private atlas blocked, host allow-list).
fn tunnel_safe(root: &Path) -> bool {
    std::fs::read_to_string(root.join("client/vite.config.ts"))
        .is_ok_and(|s| s.contains("TUNNEL") && s.contains("allowedHosts"))
}

/// One poll. Returns a short description when it deployed something.
fn step(root: &Path, branch: &str) -> Result<Option<(String, Plan)>, String> {
    git(root, &["fetch", "--quiet", "origin", branch])?;
    let head = git(root, &["rev-parse", "HEAD"])?;
    let target = git(root, &["rev-parse", &format!("origin/{branch}")])?;
    if head == target {
        return Ok(None);
    }
    if !git(root, &["status", "--porcelain", "--untracked-files=no"])?.is_empty() {
        return Err("live checkout has local edits; auto-deploy paused".into());
    }
    let changed = git(root, &["diff", "--name-only", &head, &target])?;
    checkout_detached(root, &target)?;
    let rollback = |err: String| -> Result<Option<(String, Plan)>, String> {
        let _ = checkout_detached(root, &head);
        Err(err)
    };
    if !tunnel_safe(root) {
        return rollback(format!(
            "origin/{branch} lacks tunnel-mode guards in client/vite.config.ts; kept {}",
            &head[..head.len().min(8)]
        ));
    }
    let lines: Vec<&str> = changed.lines().collect();
    let p = plan(&lines);
    if p.npm_ci
        && let Err(e) = run(&root.join("client"), npm(), &["ci"])
    {
        return rollback(e);
    }
    if p.build_wasm
        && let Err(e) = run_python(root, &["tools/build_wasm.py"])
    {
        return rollback(e);
    }
    let subject = git(root, &["log", "-1", "--format=%h %s", &target])?;
    Ok(Some((subject, p)))
}

pub async fn watch(
    stack: Arc<Stack>,
    app: apk::Builder,
    player_app: apk::PlayerBuilder,
    branch: String,
    interval: Duration,
) {
    let root = stack.root().to_path_buf();
    let mut last_error: Option<String> = None;
    loop {
        let r = {
            let (root, branch) = (root.clone(), branch.clone());
            tokio::task::spawn_blocking(move || step(&root, &branch))
                .await
                .unwrap_or_else(|e| Err(e.to_string()))
        };
        match r {
            Ok(Some((subject, p))) => {
                last_error = None;
                stack.log_event("deploy", subject).await;
                if p.daemon_changed {
                    stack
                        .log_event(
                            "daemon-update-needed",
                            "관리 프로그램 코드가 변경되었습니다. 일반 PowerShell에서 tools/install-always-on.ps1을 다시 실행하세요",
                        )
                        .await;
                }
                if p.build_apk {
                    spawn_apk_build(stack.clone(), app.clone());
                }
                if p.build_player_apk {
                    maybe_spawn_player_apk_build(stack.clone(), player_app.clone(), true);
                }
                if stack.is_live().await {
                    if p.restart_server {
                        stack.restart_proc("server").await;
                    }
                    if p.restart_client {
                        stack.restart_proc("client").await;
                    }
                }
            }
            Ok(None) => {
                last_error = None;
                // Retry once Tailscale Funnel comes online after boot if no player APK is built yet.
                maybe_spawn_player_apk_build(stack.clone(), player_app.clone(), false);
            }
            Err(e) => {
                // Log each distinct failure once, not every poll.
                if last_error.as_ref() != Some(&e) {
                    stack.log_event("deploy-error", e.clone()).await;
                    last_error = Some(e);
                }
            }
        }
        tokio::time::sleep(interval).await;
    }
}

/// Builds the admin phone app in the background and logs the outcome.
pub fn spawn_apk_build(stack: Arc<Stack>, app: apk::Builder) {
    tokio::spawn(async move {
        stack.log_event("app-build", "휴대폰 앱 빌드 시작").await;
        match app.build().await {
            Some(Ok(m)) => {
                stack
                    .log_event("app-build", format!("휴대폰 앱 {} 준비됨", m.version_name))
                    .await
            }
            Some(Err(e)) => stack.log_event("app-build-error", e).await,
            None => {}
        }
    });
}

/// Builds the public player APK in the background when needed (or forced by a `player-app/` deploy).
pub fn maybe_spawn_player_apk_build(
    stack: Arc<Stack>,
    player: apk::PlayerBuilder,
    force_clear_failed: bool,
) {
    tokio::spawn(async move {
        if !force_clear_failed && !player.should_trigger_auto_build().await {
            return;
        }
        stack
            .log_event("player-app-build", "플레이어 앱 빌드 시작")
            .await;
        match player.build(force_clear_failed).await {
            Some(Ok(outcome)) => {
                if outcome.created_key {
                    stack
                        .log_event(
                            "player-app-key-created",
                            "플레이어 앱 서명 키가 생성되었습니다. keys 폴더를 별도 안전한 곳에 백업하세요",
                        )
                        .await;
                }
                stack
                    .log_event(
                        "player-app-build",
                        format!("플레이어 앱 {} 준비됨", outcome.meta.version_name),
                    )
                    .await;
            }
            Some(Err(e)) => stack.log_event("player-app-build-error", e).await,
            None => {}
        }
    });
}

/// Current commit of the live checkout, for /status.
pub fn current_commit(root: &Path) -> Option<String> {
    git(root, &["log", "-1", "--format=%h %s"]).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn docs_only_needs_nothing_while_client_source_restarts_static_preview() {
        assert_eq!(plan(&["docs/x.md"]), Plan::default());
        assert_eq!(
            plan(&["client/src/main.ts", "docs/x.md"]),
            Plan {
                restart_client: true,
                ..Plan::default()
            }
        );
    }

    #[test]
    fn server_change_restarts_server_only() {
        assert_eq!(
            plan(&["server/src/lib.rs"]),
            Plan {
                restart_server: true,
                ..Plan::default()
            }
        );
    }

    #[test]
    fn engine_change_rebuilds_wasm_and_restarts_both() {
        assert_eq!(
            plan(&["engine/src/rules.rs"]),
            Plan {
                build_wasm: true,
                restart_client: true,
                restart_server: true,
                ..Plan::default()
            }
        );
    }

    #[test]
    fn admin_app_change_builds_apk_only() {
        assert_eq!(
            plan(&["admin-app/app/build.gradle.kts"]),
            Plan {
                build_apk: true,
                ..Plan::default()
            }
        );
    }

    #[test]
    fn player_app_and_daemon_changes_set_flags() {
        assert_eq!(
            plan(&["player-app/app/build.gradle.kts"]),
            Plan {
                build_player_apk: true,
                ..Plan::default()
            }
        );
        assert_eq!(
            plan(&["tools/admin-daemon/src/apk.rs"]),
            Plan {
                daemon_changed: true,
                ..Plan::default()
            }
        );
    }

    #[test]
    fn lockfile_change_reinstalls_client() {
        let p = plan(&["client/package-lock.json"]);
        assert!(p.npm_ci && p.restart_client && !p.restart_server);
    }
}

#[cfg(test)]
mod deps_tests {
    use super::client_deps_ready;

    #[test]
    fn node_modules_without_vite_is_not_ready() {
        let root = std::env::temp_dir().join(format!("trickcal-deps-{}", std::process::id()));
        let bin = root.join("client/node_modules/.bin");
        std::fs::create_dir_all(&bin).unwrap();
        assert!(!client_deps_ready(&root));
        std::fs::write(
            bin.join(if cfg!(windows) { "vite.cmd" } else { "vite" }),
            "",
        )
        .unwrap();
        assert!(client_deps_ready(&root));
        let _ = std::fs::remove_dir_all(&root);
    }
}
