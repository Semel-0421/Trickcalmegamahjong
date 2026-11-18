# M3 Game Server Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking. One commit per task, report in `.superpowers/sdd/04_m3-server/task-N-report.md`.

**Goal:** An authoritative Rust game server: create/join a room by code, start a game with bots in empty seats, send each player only their own view, enforce the turn timer, let a bot play for a disconnected player, and publish wall commitments.

**Architecture:** New crate `protocol` (serde message types shared by server and client; TypeScript types generated with `ts-rs` into `client/src/protocol/`). New crate `server` (axum + WebSocket on tokio). Each room is one tokio task (actor) that owns its `engine::Game` and receives commands over an mpsc channel; sockets never touch the game directly. Bots (`bot::choose` with `BotProfile::standard()`) play empty and disconnected seats inside the room task. All judging stays in the engine.

**Tech Stack:** Rust 1.99.1, tokio, axum (ws feature), serde/serde_json, ts-rs, rand (OsRng) for game seeds, salts, room codes and reconnect tokens, tokio-tungstenite (dev) for end-to-end tests.

**Spec:** `docs/plans/00_master-plan.ko.md` (M3 row), `docs/design/08_기술설계.md` §1, §4, `docs/design/09_구현규칙.md` §13, `docs/design/10_참고분석.md` §1.3, M2 reports.

## Global Constraints

- Server is authoritative: clients send intents only; every action is checked by `Game::apply`.
- A client never receives another seat's concealed tiles, the wall, or ura indicators before they are revealed (send `Game::view(seat)` and `Game::events_for(seat, ..)` only).
- Timer: each turn 5 s; each player has a 20 s reserve per round, reset at round start; when both run out → auto action: own turn `Discard(drawn tile)` (tsumogiri; if no drawn tile, the rightmost hand tile), response window `Pass`. Timer values in one `TimerConfig { turn_ms: 5_000, reserve_ms: 20_000 }`.
- Disconnect: the seat is played by the bot until the same player reconnects with their token; control returns at the next decision.
- Wall commitment (10_참고분석 §1.3): at round start broadcast `SHA-256(salt ‖ notation)` with a fresh 16-byte salt; at round end broadcast notation + salt; at game end broadcast the game seed.
- Room code: 6 characters from `23456789ABCDEFGHJKMNPQRSTUVWXYZ` (no 0/O/1/I/L), unique among live rooms.
- Nickname: 1–12 characters after trimming, no control characters.
- Limits: WebSocket message ≤ 16 KiB; rooms idle > 30 min are closed.
- No accounts, public room board, or apostle selection (M5/M9). No abilities (M6).
- `protocol` must build for wasm32 (it may be used by `engine-wasm` later).

## Review Focus

1. A malformed or illegal message gets an `Error` reply and never panics the room task or affects other rooms (Task 4 test).
2. Two players acting at once (both answering a response window) are serialized by the room actor (Task 4 test).
3. Timer with `tokio::time::pause()`: exact auto action at 5 s + 20 s, reserve consumed only beyond 5 s, reset each round (Task 5 tests).
4. Reconnect mid-response-window: bot already answered → the human sees the result, not a stale prompt (Task 6 test).
5. Commitment check: the revealed notation + salt hash equals the commitment sent at round start, for every round of a full game (Task 7 e2e test).

---

### Task 1: `protocol` crate

**Files:** Create `protocol/Cargo.toml`, `protocol/src/lib.rs`; modify root `Cargo.toml`, `tools/check.py` (generate TS types before client typecheck), `.gitignore` if generated files are not committed (they **are** committed: `client/src/protocol/*.ts`).

**Produces:**
- `enum ClientMsg { CreateRoom{nickname: String, length: GameLength}, JoinRoom{code: String, nickname: String}, StartGame, Act{action: Action}, Reconnect{code: String, token: String}, Ping }`
- `enum ServerMsg { Joined{code, seat: Seat, token: String, room: RoomInfo}, Room(RoomInfo), Started, Update{view: PlayerView, events: Vec<Event>, timer: TimerInfo}, WallCommit{round_index: u32, hash_hex: String}, WallReveal{round_index: u32, notation: String, salt_hex: String}, GameOver{result: GameResult, seed_hex: String}, Error{code: ErrorCode, message: String}, Pong }`
- `RoomInfo { code, length, host: Seat, seats: [SeatInfo; 4], started: bool }`, `SeatInfo { nickname: Option<String>, kind: SeatKind /* Human, Bot, Disconnected, Empty */ }`, `TimerInfo { seat: Option<Seat>, turn_ms_left: u32, reserve_ms_left: [u32;4] }`, `ErrorCode { BadMessage, RoomNotFound, RoomFull, NotHost, NotStarted, AlreadyStarted, IllegalAction, NotYourTurn, BadNickname, BadToken }`.
- JSON shape: `#[serde(tag = "type")]`, snake_case.
- `ts-rs` export test writes `client/src/protocol/*.ts`; `tools/check.py` runs `cargo test -p protocol export_ts` before the client steps and fails if `git diff --exit-code client/src/protocol` shows drift.

**Tests (first):** `client_msg_round_trip` for each variant; `server_msg_json_shape` (e.g. `{"type":"error","code":"room_full",...}`); `export_ts` writes files.

Commit `feat(protocol): client/server message types`.

### Task 2: Server skeleton

**Files:** Create `server/Cargo.toml`, `server/src/{main,lib,config}.rs`.

**Produces:** `pub fn app(state: AppState) -> axum::Router` with `GET /health` → `200 "ok"` and `GET /ws` (upgrade; handler stub replies `Pong` to `Ping`). `Config { bind: SocketAddr /* env TRICKCAL_BIND, default 127.0.0.1:8787 */, timer: TimerConfig }`. `main` starts tokio and serves.

**Tests (first):** `health_ok` (tower `oneshot`); `ws_ping_pong` (bind 127.0.0.1:0, tokio-tungstenite client).

Commit `feat(server): axum skeleton with health and websocket`.

### Task 3: Rooms (lobby part)

**Files:** Create `server/src/rooms.rs`, `server/src/room.rs`, `server/src/code.rs`.

**Produces:** `Rooms` registry (`Arc<Mutex<HashMap<String, RoomHandle>>>`), `fn new_code(rng, taken) -> String`, room actor `spawn_room(length, host) -> RoomHandle` handling `CreateRoom`, `JoinRoom` (seat = first empty, `RoomFull` when 4 humans), `StartGame` (host only; empty seats become `Bot`), broadcasting `Room(RoomInfo)` on every change. Each joined player gets a random 32-hex-char token.

**Tests (first):** `code_alphabet_and_length`; `codes_unique` (10,000 codes with collisions forced by a tiny alphabet stub → still unique); `join_fills_seats_in_order`; `fifth_join_room_full`; `non_host_cannot_start`; `start_fills_bots`; `bad_nickname_rejected` (empty, 13 chars, control char); `unknown_code_room_not_found`.

Commit `feat(server): rooms and lobby`.

### Task 4: Game loop in the room actor

**Files:** Modify `server/src/room.rs`; create `server/src/play.rs`.

**Produces:** On `StartGame`: seed from `OsRng` (`GameSeed`), `Game::new(Rules{length, ..Default}, seed)`, send `Started`, then `WallCommit` and per-seat `Update`. On `Act`: `Game::apply(seat, action)`; on error reply `Error{IllegalAction|NotYourTurn}` to that socket only; on success send each human seat its filtered `Update`. After every change, loop: while some bot seat has legal actions → `bot::choose` → apply (bots act instantly; no artificial delay in M3). Round end → `WallReveal`; next round → new salt + `WallCommit`; game end → `GameOver` with `seed_hex`, room stays open 5 minutes then closes.

**Tests (first):** `one_human_three_bots_progress` (drive the human with `bot::choose` through the channel API, no sockets; the game reaches `GameOver`); `illegal_action_only_errors_sender`; `other_rooms_unaffected_by_bad_message`; `simultaneous_responses_serialized`; `views_never_leak` (for every `Update` sent to seat s, JSON contains none of the other seats' concealed tile ids at that moment).

Commit `feat(server): authoritative game loop`.

### Task 5: Turn timer

**Files:** Create `server/src/timer.rs`; modify `play.rs`.

Rules: Global Constraints timer line. The clock runs only for human seats that currently have legal actions; in a response window each asked seat has its own clock. Remaining times go out in `TimerInfo`.

**Tests (first, `tokio::time::pause`):** `auto_tsumogiri_after_25s`; `reserve_used_only_after_5s` (act at 7 s → reserve 18 s left); `reserve_resets_each_round`; `response_window_auto_pass`; `bots_have_no_timer`.

Commit `feat(server): turn timer and auto actions`.

### Task 6: Disconnect and reconnect

**Files:** Modify `room.rs`, `play.rs`.

Rules: socket closed → seat kind `Disconnected`, bot plays it from the next decision; `Reconnect{code, token}` with the right token → seat back to `Human`, full `Room` + current `Update` sent; wrong token → `BadToken`. If all humans are disconnected for 2 minutes the room closes.

**Tests (first):** `bot_takes_over_on_disconnect`; `reconnect_restores_control_and_view`; `wrong_token_rejected`; `reconnect_mid_response_window`; `all_disconnected_closes_room` (paused time).

Commit `feat(server): bot takeover on disconnect and reconnect`.

### Task 7: End-to-end test and run docs

**Files:** Create `server/tests/e2e.rs`; modify `README.md` (`## 서버 실행`).

- e2e: start the server on port 0; two WebSocket clients create/join a tonpuu room, host starts (2 bots fill in); both clients play with `bot::choose` on the views they receive until `GameOver`. Assert: every `WallReveal` hashes to its `WallCommit`; `GameOver.result` scores sum + 0 deposits = 100,000,000; no client ever received another seat's concealed tiles.
- README: `cargo run -p server --release` and `TRICKCAL_BIND`.

Commit `test(server): end-to-end game over websocket`.

## Done when

`python tools/check.py` prints OK including the e2e test, and a manual run accepts two WebSocket clients (report shows the transcript).
