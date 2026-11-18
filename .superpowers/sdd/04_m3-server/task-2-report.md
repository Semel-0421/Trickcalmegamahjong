# Task 2 report: server skeleton

- Added axum Router/AppState, GET /health (200, `ok`) and GET /ws with JSON Ping/Pong.
- Incoming WebSocket messages and frames are limited to 16 KiB; malformed/unsupported text or binary gets BadMessage.
- Config reads TRICKCAL_BIND (default 127.0.0.1:8787); TimerConfig centrally defines 5,000/20,000 ms. Main binds and serves via tokio.
- Test-first: health_ok and ws_ping_pong both failed with 404 against an empty router. config_defaults failed against placeholder values. All 3 then passed.
- Verification: cargo test -p server; python tools/check.py -> OK before commit.
- No design questions. The lobby and game routing belong to Tasks 3/4; turn clock and reconnect remain Tasks 5/6.
