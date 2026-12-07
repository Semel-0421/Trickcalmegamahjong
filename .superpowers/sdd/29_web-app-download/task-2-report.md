# Task 2 Report — `admin-daemon` Background Player APK Builder, Static Client Refresh & CLI Script

## Summary
- Extended `tools/admin-daemon/src/deploy.rs` `Plan` with `build_player_apk` (`player-app/`), `daemon_changed` (`tools/admin-daemon/`, emitting `"daemon-update-needed"`), and updated `client/` changes to set `restart_client = true` for static `npm run serve` (`vite preview`).
- Implemented `PlayerMeta` and `PlayerBuilder` in `tools/admin-daemon/src/apk.rs` with file-locked exclusive keystore bootstrap (`keys/player-release.jks` + `player-keystore.pass`), irreversible-loss guard when `.jks` exists without `.pass`, `TRICKCAL_SECRETS`/`secrets.env` overrides, `gameUrl` resolution (`env` > `secrets.env` > Tailscale Funnel), immutable versioned APK writes (`trickcal-mahjong-v<code>-<sha8>.apk` then `player-app.json`), old APK pruning, and secret-free error strings.
- Wired non-blocking post-bind startup checks and late-Tailscale Funnel retry into `tools/admin-daemon/src/main.rs` and `deploy::watch`.
- Added `tools/build_player_apk.py`, `tools/build-player-apk.ps1` (including `--release-copy` for GitHub Releases `trickcal-player-<ver>.apk` and MSIX `\Packages\Claude_` refusal guard), `tools/test_build_player_apk.py`, and wired `tools.test_build_player_apk` into `tools/check.py`.

## Verification
- `cargo clippy --locked -p admin-daemon --all-targets -- -D warnings`: passed (0 warnings, 0 `Cargo.lock` changes).
- `cargo test --locked -p admin-daemon`: 41 passed, 0 failed.
- `python3 -m unittest tools.test_build_player_apk tools.test_check`: 8 passed, 0 failed.
