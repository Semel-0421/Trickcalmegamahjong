# Always-on play server — task report

## Goal

Keep the Windows test-PC play stack up across logons and process crashes (without choosing a cloud host / D4).

## Changes

| Area | What |
|---|---|
| `tools/admin-daemon` | Boot auto-start (`TRICKCAL_AUTO_START` or `auto-start` marker); crash keep-alive with backoff (max 8); status exposes `keep_alive` / `restart_failures` |
| `tools/install-always-on.ps1` / `uninstall-always-on.ps1` | Release build, marker, scheduled task `TrickcalPlayServer` At logon |
| `tools/always-on-launch.*` | Logon entry → tray |
| `tools/dev-tunnel-tray.ps1` | Prefer release `admin-daemon.exe` from `daemon-exe` marker |
| Docs | `docs/auto-deploy.md`, `docs/plans/00_remaining-work.ko.md`, phone-remote setup hint |

## Verify

- `cargo test -p admin-daemon` — 12 passed
- Windows PC (operator): run `tools/install-always-on.ps1`, sign out/in, confirm tray + public URL; kill server child and confirm restart

## Limits (unchanged)

- PC must stay powered and signed in
- Quick Tunnel URL can change if the tunnel process fully exits
- Named tunnel / cloud hosting still D4
