# Plan 12 — Live dev server over Cloudflare Quick Tunnel

Builder: Codex (low effort). Folders it may touch: `client/vite.config.ts`, `tools/`, `docs/`.

## Goal
Share the running dev build with a few testers at no cost. Edits on the user's PC show up for testers right away (Vite HMR). One command starts everything.

## Decisions (user, 2026-11-20)
- Hosting: the user's PC + Cloudflare **Quick Tunnel** (`*.trycloudflare.com`). No account, no domain, no cost.
- The URL changes on every start. That is accepted. If a fixed free URL is needed later, use Tailscale Funnel (`*.ts.net`) as a separate plan.
- Share the URL only with testers; never post it publicly (fan-game rules, `docs/design/07_2차창작가이드라인.md`).

## Known facts
- One tunnel is enough: Vite (port 5173) already proxies `/ws` to the Rust server at `127.0.0.1:8787` (`client/vite.config.ts`), and `client/src/main.ts:120` picks `wss:` on https.
- Vite 8 rejects unknown Host headers, so the tunnel host must be allowed.
- **Risk:** the dev-only `privateAtlas()` plugin serves the 헌글 atlas. Through a tunnel that becomes public distribution of a ripped asset, which the fan-game rules forbid. It must be off whenever the tunnel is on.

## Tasks
1. **Vite tunnel mode.** In `client/vite.config.ts`, read env `TUNNEL=1`. When set: do not register `privateAtlas()`, and set `server.allowedHosts: [".trycloudflare.com"]`. Without `TUNNEL` nothing changes. Add a vitest or a small config check showing the atlas route is absent in tunnel mode.
2. **Start script.** Add `tools/dev-tunnel.ps1` that: checks `cloudflared` is installed (if not, prints `winget install --id Cloudflare.cloudflared` and exits); starts the Rust server (`cargo run -p server`), the client (`npm run dev` in `client/` with `TUNNEL=1`), then `cloudflared tunnel --url http://localhost:5173`; prints the trycloudflare URL; on Ctrl+C stops all three.
3. **Docs.** Add a short Korean section to `README.md` ("테스트 서버 열기"): install cloudflared, run the script, share the URL privately, PC must stay on, URL changes each run.

4. **Tray app.** Add `tools/dev-tunnel-tray.ps1` (PowerShell + WinForms `NotifyIcon`, no installs). Menu: Start, Stop, Restart, Copy URL, Open log folder, Quit. The icon colour shows the state (stopped / starting / running). It drives the task 2 script; split that script into start/stop functions if needed. Only one instance may run at a time. Add `tools/dev-tunnel-tray.cmd` so it can be launched by double-click, hidden console. Document it in the README section.

Later (user decision 2026-11-20): if traffic grows, replace the tray app with a standalone GUI (Rust egui or Tauri) with logs and player count. That is a separate plan, not part of this one.

## Done when
- The tray app starts, stops and restarts all three processes, leaves no stray `cargo`/`node`/`cloudflared` processes after Stop or Quit, and Copy URL puts the current trycloudflare URL on the clipboard.
- Running the script on Windows gives a URL that a phone on mobile data can open, join a game over `wss`, and see a code edit appear without a reload.
- `/tiles/private-atlas.png` returns 404 through the tunnel.
- `npm test` and `cargo test` pass.
