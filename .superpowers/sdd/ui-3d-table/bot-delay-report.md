# Bot pacing (server) and animation watchdog
Server `cargo test -p server`: 43 + integration tests pass, clippy clean, `cargo fmt -p server` applied. Client 114/114, typecheck, build pass.

## Server
- `TimerConfig.bot_ms` (default 0, so every existing test stays instant). `Config::from_env()` sets 500 ms, or `TRICKCAL_BOT_MS`.
- `room.rs`: `drive_bots` runs all bots at once when `bot_ms == 0`; otherwise it only schedules `bot_deadline`, and the room loop calls `step_bot` when it fires (one bot action, then the next is scheduled). Humans' actions, timers and result waits are unchanged; a bot response (e.g. pass) also waits 500 ms.
- Test `bots_wait_bot_ms_between_actions` (paused time): the first bot acts >= 500 ms after my discard and the second >= 500 ms after the first. It failed before the change.

## Client
Found while checking live: the Director queue stalled whenever frames were not drawn (background tab; the browser pane here is hidden), because a tween never finished. `Table3D` now has a watchdog per tween (2x duration + 500 ms) that finishes it; test `an animation still ends when no frames are drawn`. After the fix a bot game showed riichi, draw (9), tsumogiri (13), discard, win and deal steps all playing, instead of tsumogiri only.

## Notes
- A bot's discard that is immediately followed by my draw in the same update is still dropped by the my-turn rule (only deal/riichi/call are kept); the layout then snaps. Visible effect: the last bot's discard before my turn does not slide. If that matters, widen `KEEP_ON_MY_TURN` or keep the last bot step.
- 500 ms per bot action makes a round of three bots about 1.5 s; the value is a single env/config knob.
