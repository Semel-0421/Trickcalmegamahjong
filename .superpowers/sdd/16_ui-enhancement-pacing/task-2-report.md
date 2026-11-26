# Task 2: bot pacing

- Owner: Codex, branch `Semel-0421/nov26-codex-large-work`, initial base `fc337c9`. The user approved the minimal protocol change on November 26. Existing server integration fixtures cover the additional room field.
- New matches default to Normal, 800ms with ±150ms jitter; Fast uses 300ms and Instant uses 0ms. The room actor schedules one bot action per deadline and the existing client discard animation and highlight show the resulting updates.
- The personal settings dialog chooses the pace for subsequent rooms and private bot games. Before starting a room, its host can change the speed in Room Settings. Older clients can omit the field. `TRICKCAL_BOT_MS` still sets a fixed server default when a room omits it.
- Verification: `cargo test -p server --lib bots_` passed four tests, including the new room-speed test using Tokio's paused clock. `cargo test -p protocol` passed four tests including old-client and invalid-value handling. Client typecheck and 31 focused options/lobby tests passed. Cargo output uses `D:/trickcal-cargo-target/nov26-codex-large-work`.
- The first workspace run's 30-second WebSocket end-to-end test exposed a pacing regression for callers using `Config::default()`. The production preset now lives in `Config::from_env()`, preserving instant bots for existing in-process simulation and integration callers.
