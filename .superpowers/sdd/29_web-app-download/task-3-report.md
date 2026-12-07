# Task 3 Report — Server `/download/*` Streaming/Range Routes & Vite Proxy

## Summary
- Enabled `tokio` `"fs"` and `"io-util"` features and moved `futures-util = { version = "0.3", features = ["sink"] }` to `[dependencies]` in `server/Cargo.toml` without changing `Cargo.lock`.
- Added `Config.download_dir` (`TRICKCAL_DOWNLOAD_DIR` override, defaulting to `secrets::admin_dir().join("downloads")`) in `server/src/config.rs`.
- Implemented `server/src/download.rs` and merged it in `server/src/lib.rs` (updating the router doc comment):
  - `GET /download/meta.json` (`200 OK`, `Cache-Control: no-store`, never 404) resolving `player-app.json` (`apk_file` single-filename traversal validation) or falling back to manual `trickcal-mahjong.apk`, only exposing `sha256` when `meta.size_bytes == actual_file_len`.
  - `GET` / `HEAD` `/download/trickcal-mahjong.apk` guarded by `Semaphore::new(4)` (`503 Service Unavailable` + `Retry-After: 5` when saturated), opening the resolved APK handle once, reading `file.metadata().await` on that open handle, supporting HTTP `Range: bytes=start-[end]` + `If-Range` against quoted `ETag: "<sha256>"` (`206 Partial Content` / `416 Range Not Satisfiable`), and streaming in 64 KiB chunks.
- Added `"^/download(/|$)": { target: httpTarget, timeout: 120_000, proxyTimeout: 120_000 }` to `gameProxy` in `client/vite.config.ts` and updated `tools/test-tunnel-config.mjs`.
- Added 4 integration tests in `server/tests/download.rs` covering unavailable meta + 404, versioned APK headers + `HEAD` + `Range` `206` + `If-Range` `200` + invalid `Range` `416`, 4-stream `Semaphore` `503` + `Retry-After: 5`, manual `trickcal-mahjong.apk` fallback, path-traversal `apk_file` rejection, and `/admin/stats` isolation.

## Files Changed
- `server/Cargo.toml`
- `server/src/config.rs`
- `server/src/download.rs`
- `server/src/lib.rs`
- `server/tests/download.rs`
- `client/vite.config.ts`
- `tools/test-tunnel-config.mjs`
- `.superpowers/sdd/29_web-app-download/task-3-report.md`

## Verification
- `rustfmt.exe --edition 2024 --check server/src/config.rs server/src/download.rs server/src/lib.rs server/tests/download.rs`: passed.
- `cargo clippy --locked -p server --no-deps --lib --bins --test download -- -D warnings -A clippy::should_implement_trait`: passed with 0 warnings.
- `cargo test --locked -p server --test download --lib`: `78 passed` (lib) + `4 passed` (`tests/download.rs`), `0 failed`.
- `node tools/test-tunnel-config.mjs`: passed.
- `git diff Cargo.lock`: empty (0 lines changed).
