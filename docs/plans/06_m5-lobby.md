# M5 Lobby Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking. One commit per task, report in `.superpowers/sdd/06_m5-lobby/task-N-report.md`.

**Status:** Planned; Codex not started (no reports under `.superpowers/sdd/06_m5-lobby/`). **Interim client only:** commit `0492fb1` adds `봇과 바로 대국` (create room + auto `start_game`, no apostle/Catalog). Replace with the Quick play flow below when implementing Task 3.

**Goal:** A public room board, apostle selection per seat (duplicates allowed, 공명 apostles also pick a personality, locked when the table is full), every seat's apostle and ability shown to all, and a clear unofficial fan-game notice.

**Architecture:** The apostle catalog comes from `data/abilities.csv` through the existing Rust parser (`bot::ability::all_abilities`); the server sends it to clients as one `Catalog` message, so the CSV stays the single source. Rooms gain a `public` flag and per-seat apostle choice. A `Lobby` registry task keeps the public board and pushes changes to subscribed clients. Apostles have no in-game effect yet (abilities are M6); the chosen apostle and personality are stored on the seat and carried into the game for M6.

**Tech Stack:** existing `protocol`, `server`, `client` crates/app; no new dependencies.

**Spec:** `docs/plans/00_master-plan.ko.md` (M5 row), `docs/design/00_개요.md` (대국 흐름 1–4), `docs/design/01_대국규칙.md` §5 (공명), `docs/design/03_종족과설정.md`, `docs/design/07_2차창작가이드라인.md`, `docs/plans/04_m3-server.md`, `docs/plans/05_m4-web-client.md`.

## Global Constraints

- Catalog = 137 apostles from `abilities.csv` (fields: race, apostle, personality, eldain, ability name, trigger, limit, effect, kind). Do not copy the CSV into the client.
- Personalities: 순수, 냉정, 광기, 활발, 우울; 공명 apostles (우로스, 비비(신성)) must pick one of these five.
- Same apostle may be chosen by several seats.
- Lock rule ("탁이 차면 고정", revised after Builder preflight): the table becomes full only at start (bots fill empty seats), so choices stay editable until the host starts and lock at start. After the lock, `ChooseApostle` → `Error{Locked}`.
- Quick play: `ClientMsg::CreateRoom` gains `apostle: Option<ApostleChoice>` (`ApostleChoice { apostle: String, personality: Option<Personality> }`), validated like `ChooseApostle`. The lobby `봇과 바로 대국` button first opens the apostle picker (catalog from the board subscription), then sends `CreateRoom{public: false, apostle: Some(..)}` and `StartGame` after `Joined`.
- A human seat that is disconnected at start and has no apostle gets a random one like a bot (test `disconnected_unchosen_gets_random_on_start`); on reconnect the player keeps it.
- Start requires every connected human seat to have an apostle (and a personality for 공명). Bots get a uniformly random apostle (server `OsRng`; 공명 → random personality) at start.
- Public board shows only public, not-started rooms: code, host nickname, length, humans/4. Private rooms are joinable by code only (unchanged).
- Placeholder apostle portrait: a circle in the race color with the first character of the name. No game art.
- Fan notice: a first-visit modal with the full notice text (see Task 4) and `확인`; remembered in `localStorage` key `trickcal.notice.v1` (wrapped in try/catch); the footer notice stays.
- No accounts/matchmaking (M9), no ability effects or personality multipliers (M6).

## Review Focus

1. A room disappears from the board the moment it starts, fills, or closes; the board never lists a room that `JoinRoom` would reject (Task 2 test).
2. Lock race: a `ChooseApostle` arriving after `StartGame` was processed is rejected (Task 1 test).
3. A reconnecting player gets the current apostle choices (Room) and the catalog again (Task 1/3 test).
4. Many board subscribers: a slow socket must not block the lobby task (reuse the M3 bounded outbox; Task 2 test).
5. A 공명 apostle chosen without a personality cannot start the game; switching away from 공명 clears the personality (Task 1 test).

---

### Builder preflight (2026-11-19, Planner)

See `.superpowers/sdd/06_m5-lobby/preflight-2026-11-19.md`. **Task 1 must extend `bot::ability::AbilityMeta`** to retain CSV `성격` and `효과`, map resonance rows (`우로스`, `비비(신성)`), and build `Catalog` from `all_abilities()`. Do not ship `ApostleInfo` without `effect` and a displayable limit string.

---

### Task 1: Protocol and room apostle choice

**Files:** `protocol/src/lib.rs` (+ regenerated TS), `server/src/{room,rooms,play}.rs`, tests.

**Produces:**
- `ApostleInfo { name, race, personality: Personality /* Pure, Cool, Mad, Cheerful, Gloomy, Resonance */, eldain: bool, ability_name, trigger, limit, effect, kind }`; `Personality` serde names `pure, cool, mad, cheerful, gloomy, resonance`.
- `ServerMsg::Catalog{ apostles: Vec<ApostleInfo> }` sent once after `Joined`/`Reconnect` and on `Subscribe` (Task 2).
- `ClientMsg::ChooseApostle{ apostle: String, personality: Option<Personality> }`.
- `SeatInfo` gains `apostle: Option<String>`, `personality: Option<Personality>` (effective personality: own for normal apostles, chosen for 공명).
- `RoomInfo` gains `public: bool`, `locked: bool`. `ClientMsg::CreateRoom` gains `public: bool`.
- `ErrorCode` gains `UnknownApostle`, `NeedPersonality`, `Locked`, `ApostleMissing`.
- The room stores choices; `StartGame` checks `ApostleMissing`/`NeedPersonality`, assigns bots, locks, and keeps `[SeatApostle; 4]` on the game state (unused until M6).

**Tests (first):** `catalog_has_137`; `choose_updates_room`; `duplicate_apostles_allowed`; `unknown_apostle_rejected`; `resonance_needs_personality`; `switch_from_resonance_clears_personality`; `fourth_human_can_still_choose`; `locks_on_start`; `create_room_with_apostle`; `choose_after_lock_rejected`; `start_requires_all_humans_chosen`; `bots_get_random_apostles`; `reconnect_gets_catalog_and_choices`.

Commit `feat(server): apostle choice and catalog`.

### Task 2: Public room board

**Files:** `protocol/src/lib.rs`, create `server/src/board.rs`, modify `rooms.rs`, tests.

**Produces:** `ClientMsg::Subscribe` / `Unsubscribe` (board); `ServerMsg::Board{ rooms: Vec<BoardRoom> }` full list on subscribe and after every change (debounced to at most once per 250 ms); `BoardRoom { code, host: String, length, humans: u8 }`, sorted newest first, max 100 entries.

**Tests (first):** `public_room_listed`; `private_room_not_listed`; `started_room_removed`; `full_room_removed`; `closed_room_removed`; `slow_subscriber_does_not_block`; `debounce_coalesces_changes` (paused time).

Commit `feat(server): public room board`.

### Task 3: Client lobby with board and room apostle selection

**Files:** `client/src/ui/{lobby,room,apostle}.ts`, `client/src/state.ts`, tests.

- Lobby: board list (code, host, 반장전/동풍전, `n/4`) with `참가` per row; empty state "열린 방이 없습니다"; create form gains `공개 방` checkbox (default on); the M4 `봇과 바로 대국` stays: it opens the apostle picker first, then creates a private room with that apostle and starts (test `practice_picks_apostle_then_starts`).
- Room: own seat has an apostle picker — search box (name), race filter chips, grid of portraits; selecting shows ability card (ability name, trigger, limit, effect, kind, eldain badge); for 공명 a 5-personality selector appears and is required. Every seat shows its portrait, name, personality and ability card (visible to everyone). After lock: picker disabled with "탁이 찼습니다. 사도를 바꿀 수 없습니다." Host `시작` disabled with the reason until all humans chose.
- Table (from M4): each seat label shows the portrait and apostle name next to the nickname.

**Tests (first):** `board_renders_rows_and_empty_state`; `join_from_board_sends_join_room`; `public_checkbox_sent`; `picker_filters_by_race_and_search`; `choose_sends_choose_apostle`; `resonance_requires_personality_choice`; `locked_disables_picker`; `start_disabled_with_reason`; `ability_cards_for_all_seats`; `table_shows_apostle`.

Commit `feat(client): room board and apostle selection`.

### Task 4: Fan notice and browser check

**Files:** `client/src/ui/notice-modal.ts`, `client/src/notice.ts`, tests; README.

- Modal text (exact): "이 게임은 트릭컬 리바이브의 비공식 팬게임입니다. 트릭컬 리바이브와 등장인물에 관한 권리는 에피드게임즈에 있습니다. 이 게임은 무료이며 광고·후원·판매 등 어떤 상업적 이용도 하지 않습니다. 원작의 그림·음성·음악·글꼴은 사용하지 않습니다." Button `확인`.
- Tests: `modal_shown_first_visit`, `modal_hidden_after_confirm`, `modal_works_without_storage` (storage throws → modal shown, confirm still closes).
- Browser check with `python tools/dev.py` (two browser contexts): create a public room in A, see it on B's board, join, choose apostles (one 공명 with personality), host starts, both see all apostles and ability cards, play one round, phone width check. Record what was seen honestly.

Commit `feat(client): fan notice modal and M5 browser check`.

## Done when

`python tools/check.py` prints OK and the two-browser check in the Task 4 report shows board → join → apostle choice → lock → game start.
