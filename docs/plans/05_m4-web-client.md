# M4 Web Client (first playable) Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking. One commit per task, report in `.superpowers/sdd/05_m4-web-client/task-N-report.md`.

**Status:** Completed 2026-11-18. Reports: `.superpowers/sdd/05_m4-web-client/task-0-report.md` … `task-6-report.md`. `TimerConfig.result_ms` default is **30_000** since [ui-3d-table](ui-3d-table.md) Task 0 (2026-11-19); this plan originally specified 10_000 at M4 Task 0.

**Goal:** In a browser, a player enters a nickname, creates or joins a room by code, starts with bots, and plays one full ability-free aotenjou game to the end, with discard-source and tsumogiri hints and a result screen for every hand and the game.

**Architecture:** `client/` stays framework-free TypeScript. One WebSocket connection (`net.ts`) feeds `ServerMsg`s into a pure reducer `reduce(state, msg) -> state` (`state.ts`); `render(state, root)` rebuilds the DOM from state (`ui/*.ts`); user input becomes `ClientMsg`s. All game logic stays on the server: the client only shows `PlayerView` and sends one of `view.legal_actions`. Rendering method (decided here, master plan "나중에 정할 것"): **DOM + CSS grid**, tiles drawn as generated inline SVG placeholders (no image assets).

**Tech Stack:** TypeScript (strict), Vite 8 (dev proxy `/ws` → `ws://127.0.0.1:8787`), Vitest with jsdom for UI tests, generated protocol types in `client/src/protocol/`.

**Spec:** `docs/plans/00_master-plan.ko.md` (M4 row), `docs/design/00_개요.md` (대국 흐름 4–5), `docs/design/07_2차창작가이드라인.md`, `docs/plans/04_m3-server.md` (protocol), `client/src/protocol/*.ts`.

## Global Constraints

- UI text in Korean. No ripped assets or the 헌글 font; placeholder SVG tiles, system fonts. Fan notice (`FAN_NOTICE`) stays visible in the footer of every screen.
- The client never computes legality or scores; buttons come only from `view.legal_actions`.
- Point deltas on the result screen come from the `deltas` field of `Win`/`Draw` events (added in Task 0).
- Works at 1280×720 and at 375 px phone width (hand scrolls horizontally on phones; no page horizontal scroll).
- Do not edit generated `client/src/protocol/*.ts` by hand; protocol changes go through the `protocol` crate.
- No lobby board, apostle selection, accounts (M5/M9), no abilities (M6).
- If the server lacks something the UI needs (e.g. a field), stop and report instead of guessing.

## Review Focus

1. Reconnect: after a page reload, the client sends `Reconnect{code, token}` from `sessionStorage` and shows the current table, not the lobby (Task 2 test).
2. Response window: when `Ron`/`Pon`/`Chi`/`Daiminkan` are legal, buttons appear with `통과`; the timer keeps counting; a click sends exactly one message and disables the buttons until the next `Update` (Task 4 test).
3. Double click / stale input: an action sent for an old view must not be resent; ignore clicks while a send is pending (Task 4 test).
4. Riichi selection: choosing 리치 then a tile sends `Riichi(tile)`, only tiles listed in legal `Riichi` actions are clickable (Task 4 test).
5. Server error messages (`Error{code}`) show a Korean toast and never break the table state (Task 2 test).

---

### Task 0: Server/engine/protocol additions the UI needs (added 2026-11-18 after Builder preflight)

The preflight found four gaps. Decisions:

1. **Pause between rounds.** The engine no longer deals the next round inside the action that ends a round. After `Win`/`Draw` the game is in a between-rounds state: `legal_actions` is empty for every seat and `Game::is_between_rounds() -> bool` is true until `Game::start_next_round() -> Vec<Event>` is called (returns the next deal's events; at game end it is never needed). `sim` and engine tests call it immediately. The server waits until every connected human sent `ClientMsg::NextRound` or `result_ms` elapsed (`TimerConfig.result_ms`; **30_000** in code since ui-3d-table Task 0; was 10_000 at M4 Task 0 commit; paused-time test `next_round_after_30s`), then starts the next round and sends the new `WallCommit` + `Update`. Bots wait too.
2. **Settled points in events.** `Event::Win` and `Event::Draw` gain `deltas: [i64; 4]` (everything that hand moved, riichi sticks taken included) and `scores_after: [i64; 4]`. `GameResult` gains `leftover_deposits: i64` (given to 1st place at game end). The client uses these, not snapshot differences.
3. **Wall history on reconnect.** The room keeps every `WallCommit`/`WallReveal` of the game; on `Reconnect` it resends them in order before the current `Update`. The client marks verification "모든 국 일치" only when it holds a commit and a matching reveal for every finished round; otherwise "일부 국 확인 불가".
4. **Timer for all seats.** `TimerInfo` becomes `{ acting: Vec<Seat>, turn_ms_left: [u32; 4], reserve_ms_left: [u32; 4] }` filled for every seat (0 for seats not acting).

**Files:** `engine/src/{game,event,settle}.rs`, `sim/src/lib.rs`, `protocol/src/lib.rs` (+ regenerated `client/src/protocol/*.ts`), `server/src/{play,room,timer}.rs`, their tests; append these four decisions to `docs/design/05_결정기록.md`.

**Tests (first):** engine `round_end_waits_for_start_next_round`, `win_event_deltas_sum_zero_except_deposits` (sum of deltas = deposits taken from the table), `draw_event_deltas_match_noten`, `leftover_deposits_in_result`; server `next_round_after_all_ready`, `next_round_after_30s` (paused time; formerly `next_round_after_10s`), `reconnect_resends_wall_history`, `timer_info_all_seats`; existing random-play, sim and e2e tests stay green.

Commit `feat: round pause, settled deltas, wall history and full timer info`.

Task 5's overlay now closes on `다음` (sends `NextRound`) or when the next round's `Update` arrives.

### Task 1: Tile rendering and labels

**Files:** Create `client/src/tiles.ts`, `client/src/tiles.test.ts`, `client/src/style.css`; modify `client/package.json` (add `jsdom` dev dep), `vite.config.ts` (test environment jsdom).

**Produces:** `tileKind(id: number): number` (= id/4), `isRed(id): boolean` (ids 16, 52, 88), `tileLabel(kind): string` (Korean: `1만`…`9만`, `1통`, `1삭`, `동 남 서 북 백 발 중`), `tileSvg(id: number, opts?: {back?: boolean, sideways?: boolean, dim?: boolean}): SVGSVGElement` — rounded rect, suit color (만 red-brown, 통 blue, 삭 green, 자패 black), number/character text, red five marked with a red border, `title` = label.

**Tests (first):** kinds/labels for 0, 8, 9, 18, 27, 31, 33; `isRed` only for 16/52/88; `tileSvg(16)` has the red marker and `title="5만 (적)"`; back tile has no label.

Commit `feat(client): placeholder tile rendering`.

### Task 2: Connection and state

**Files:** Create `client/src/net.ts`, `client/src/state.ts`, `client/src/state.test.ts`, `client/src/toast.ts`; modify `vite.config.ts` (dev proxy `/ws`).

**Produces:**
- `type AppState = { screen: "lobby" | "room" | "table" | "gameover"; nickname: string; room?: RoomInfo; seat?: Seat; token?: string; view?: PlayerView; timer?: TimerInfo; log: Event[] /* last 200 events */; handResult?: HandResult; game?: {result: GameResult; seedHex: string}; commits: Record<number, string>; pending: boolean; error?: string }`.
- `type HandResult = { event: Event /* Win or Draw */; before: number[]; after?: number[] }`.
- `reduce(state, msg: ServerMsg): AppState` (pure). `Joined` → save `{code, token, seat}` to `sessionStorage` key `trickcal.session`; `Update` → `pending=false`; `Win`/`Draw` event → `handResult` with `before` = previous scores, filled `after` on the next `Update`; `WallCommit`/`WallReveal` → keep in `commits` and verify reveal with `crypto.subtle` SHA-256 (mismatch → `error`); `Error` → `error` + `pending=false`; `GameOver` → screen `gameover`.
- `Net` class: `connect(url)`, `send(msg: ClientMsg)`, auto `Ping` every 20 s, on open: if `sessionStorage` has a session → send `Reconnect`. Reconnect with backoff 1 s, 2 s, 4 s (max 10 s).
- `showToast(text)`; Korean messages for every `ErrorCode` (e.g. `room_full` → "방이 가득 찼습니다.").

**Tests (first):** reducer cases for each `ServerMsg` variant; `win_then_update_fills_after`; `reveal_mismatch_sets_error`; `error_keeps_view`; `joined_saves_session`; Net reconnect sends `Reconnect` when a session exists (mock WebSocket).

Commit `feat(client): websocket connection and state reducer`.

### Task 3: Lobby and room screens

**Files:** Create `client/src/ui/lobby.ts`, `client/src/ui/room.ts`, `client/src/ui/render.ts`, tests; modify `main.ts`.

- Lobby: nickname input (1–12 chars, trimmed; button disabled otherwise), length radio `반장전`/`동풍전`, `방 만들기`, code input (6 chars, uppercase on input) + `참가`.
- Room: big room code with a copy button, four seats (닉네임 / `봇` after start / `빈자리`), host sees `시작` (others see "방장이 시작하기를 기다리는 중"), fan notice.
- Engine version line from M0 moves to the footer next to the notice.

**Tests (first):** `nickname_validation`, `code_uppercased`, `create_sends_create_room`, `join_sends_join_room`, `only_host_sees_start`.

Commit `feat(client): lobby and room screens`.

### Task 4: Table screen and input

**Files:** Create `client/src/ui/table.ts`, `client/src/ui/actions.ts`, tests.

Layout (CSS grid, own seat at bottom, others placed by `(seat − mySeat) mod 4`: right/top/left):
- Center: round label (`동1국`, `남3국`), 본장 수, 공탁(리치봉 수), 남은 패 수, dora indicators, four scores with wind of each seat, turn/timer bar for the acting seat (`turn_ms_left` + reserve).
- Each seat: river in rows of 6. Tsumogiri tiles dimmed (`dim`); riichi declaration tile sideways; tiles that were called away shown with a strike mark and the caller's direction; melds at the hand edge with the called tile sideways toward its source.
- Others' hands: backs, count from `others_hand_sizes`.
- Own hand: `my_hand` sorted by kind, gap, then `my_draw`. Click a tile → `Act{Discard(id)}` if legal.
- Action bar from `legal_actions`: `쯔모`, `론`, `리치` (then tile selection mode, `취소`), `퐁`, `치` (if several `Chi` options: choose which pair), `깡`(Daiminkan/Ankan/Kakan options listed), `통과`.
- Pending: after a send, inputs disabled until the next `Update`.

**Tests (first, jsdom with fixture `PlayerView`s):** `seats_placed_relative_to_me`; `tsumogiri_dimmed`; `riichi_tile_sideways`; `called_tile_marked`; `discard_click_sends_once` (double click → one message); `illegal_tile_not_clickable`; `riichi_mode_only_legal_tiles`; `response_buttons_from_legal_actions`; `chi_choice_when_multiple`; `inputs_disabled_while_pending`.

Commit `feat(client): table screen and actions`.

### Task 5: Hand and game result screens

**Files:** Create `client/src/ui/result.ts`, tests.

- Hand result (overlay, `다음` button closes it; it also closes when the next round's `Update` arrives after the server `result_ms` cap, currently 30 s):
  - Win: winner name, 쯔모/론 (from whom), winning hand + melds + winning tile highlighted, dora/ura indicators, yaku list with han (Korean names; one map `yakuName(Yaku)` covering every variant of the generated `Yaku` type — a test fails if a variant is missing), dora/red/ura/honba han lines, total `N판 M부`, points (`toLocaleString("ko-KR")`), and per-seat deltas (`+1,234,500` / `−…`).
  - Draw: `유국`, tenpai seats with their hands, noten penalty deltas.
- Game over: final ranking (1–4위), final scores, placement points with one decimal, uma shown, seed hex and a note "패산 검증: 모든 국 일치" when every reveal matched (else a warning), `로비로` button (clears session).

**Tests (first):** `yaku_names_cover_all_variants`; `win_overlay_shows_han_fu_points`; `deltas_from_scores`; `draw_overlay_lists_tenpai`; `gameover_ranking_and_points`; `verification_note`.

Commit `feat(client): hand and game result screens`.

### Task 6: Full browser game check

**Files:** Create `tools/dev.py` (starts `cargo run -p server` and `npm run dev` together, Ctrl+C stops both); modify README (`## 브라우저에서 해보기`).

- [ ] Run `python tools/dev.py`, open the Vite URL, create a 동풍전 room, start with 3 bots, play to `게임 종료` (any legal choices). Record in the report: screenshots or text of lobby, table mid-hand, a win overlay, a draw overlay if one happened, game over; total time; any console errors (must be none).
- [ ] Phone width 375 px: table usable, hand scrolls, no page horizontal scroll (screenshot).
- [ ] Reload mid-game → back to the table (Review Focus 1).
- [ ] `python tools/check.py` OK. Commit `docs: browser play instructions and dev script`.

## Done when

A full 동풍전 game is played in the browser from lobby to game over with no console errors, and `python tools/check.py` prints OK.
