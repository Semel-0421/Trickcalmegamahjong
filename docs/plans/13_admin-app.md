# Plan 13 — Android admin app 

Builder: Codex. Depends on plan 12 (dev tunnel + tray) being merged.
Folders it may touch: `server/src/` (admin stats only), `tools/admin-agent/` (new), `admin-app/` (new), `docs/`.

## Goal
From an Android phone: see whether the test server is on, how many players and rooms there are, the current trycloudflare link, and start/stop/restart the server.

## The core problem
When the server is off, its tunnel is off too, so the phone cannot reach anything through the trycloudflare link. The phone needs a **control channel that stays up while the game server is down**, with a fixed address, and private (only the user's phone may switch the server).

## Architecture
```
Android app ──(private network: Tailscale)──> admin daemon on the PC (always on, small)
                                               ├─ starts/stops: Rust server, Vite (TUNNEL=1), cloudflared
                                               ├─ reads tunnel URL from logs
                                               └─ asks game server  GET 127.0.0.1:8787/admin/stats
```
- **Admin daemon** (a plain program, no AI; new, `tools/admin-agent/`, Rust + axum to match the repo): replaces the PowerShell process control from plan 12. The tray app becomes a thin client of the agent, so the tray and the phone always agree on state.
- **Game server stats endpoint** (`server/`): `GET /admin/stats` bound to localhost only: players connected, rooms (count, players per room, in game or waiting), uptime, version (git commit).
- **Control channel: Tailscale (free personal plan).** PC and phone join the user's tailnet; the agent listens only on the Tailscale interface. Fixed address, encrypted, nobody else can reach it, no port forwarding. Plus a random token stored in the app as a second lock.

## Daemon API (JSON, token in `Authorization: Bearer`)
| Method | Path | Does |
|---|---|---|
| GET | `/status` | state (stopped/starting/running/error), tunnel URL, uptime, players, rooms, per-process health, PC CPU/RAM, last error |
| POST | `/start` `/stop` `/restart` | process control; idempotent |
| GET | `/logs?proc=server&lines=200` | tail of a log |
| GET | `/events` | recent events (started, stopped, crashed, URL changed) |

## Android app screens
1. **Dashboard:** big state badge, Start / Stop / Restart, tunnel URL with Copy and Share, players online, rooms, uptime, PC CPU/RAM. Pull to refresh; polls every 5 s while open.
2. **Rooms:** list of rooms with player count and state.
3. **Logs:** pick a process, tail view.
4. **Settings:** agent address (Tailscale name), token (scan QR shown by the agent on the PC), poll interval.
- Optional later: notification when the server crashes or the URL changes (needs background polling or push; not in v1).

## Security of the public game link
- The daemon and `/admin/stats` are never reachable through the tunnel (localhost / Tailscale only); add a test that the Vite proxy does not forward `/admin`.
- Tunnel mode: Vite `server.fs.deny` also covers `.env*`, `*.pem`, `*.key`, `.git/**`.
- Server caps in tunnel mode (config, defaults): max 32 WebSocket connections, max 8 rooms; extra connections are refused with a clear message. The app shows the caps.
- Entry code: deferred by the user (closed beta; not needed now).

## Tasks
1. Server: `/admin/stats` on localhost and the tunnel-mode connection/room caps, with tests; extend the Vite `fs.deny` list.
2. Agent: process control + API + token + Tailscale-only bind, with tests; port the plan 12 launcher logic.
3. Tray app talks to the agent instead of starting processes itself.
4. Android app v1 (screens 1-4), debug APK built locally, installed by the user by hand.
5. README: Tailscale setup on PC and phone, pairing by QR, building/installing the APK.

## Decisions (user, 2026-11-23)
- D1 control channel: **Tailscale** (free personal plan).
- D2 app tech: **Kotlin + Jetpack Compose**. The Builder installs JDK 17 + Android command-line tools (or Android Studio) on this PC; no other build stack.
- D3 distribution: personal debug APK only (default; no Play Store).

## Done when
Phone on mobile data, server off → Start in the app → within ~30 s the app shows running, the new link, 0 players; a tester joins via the link → player count 1; Stop → all processes gone, app shows stopped. Same state shown in the tray. Agent unreachable from outside the tailnet.
