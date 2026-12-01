# Plan 25 — Outside-Match Progression: Rank, Currencies, Daily Missions, Apostle Unlocks & Shop (Phase 1)
- Builder: Antigravity / Codex
- Model / effort: medium
- Branch: `feat/outside-match`
- May touch: `data/economy.json`, `server/src/db/`, `server/src/progression.rs`, `server/src/auth.rs`, `server/src/lib.rs`, `server/src/room.rs`, `server/tests/`, `protocol/src/`, `client/src/`
- Must not touch: `engine/` rules/scoring, `tools/admin-daemon/`, `admin-app/`
- Design refs: `docs/design/27_미실장사도_퀘스트해금_제안.md`, `docs/design/28_대국외요소_조사.md`, `docs/design/29_랭크_재화_기획.md`, `docs/design/05_결정기록.md` (2026-12-01, 2026-12-02)

## Goal

Build the server-authoritative outside-match progression loop on top of M9 login accounts (`users`, `progress`):
- **6-tier Rank**: `사도` → `이품사도` → `삼품사도` → `사제` → `사제장` → `교주`
- **2 Currencies**: Gold (`골드`, common) and Crepe Praise Stickers (`크레페 칭찬스티커`, rare)
- **3 Daily Missions + Daily 1st-Place Sticker** (KST daily reset): finish 1 match, win 1 hand, use ability or riichi 1 time (bot games count; completing all 3 grants 1 sticker + 100G bonus, plus 1st place grants 1 daily sticker up to 2 stickers/day total)
- **Apostle Unlocks**: unlock any of the 117 unimplemented apostles via `data/apostle_quests.csv` OR sticker exchange (`3★: 3, 2★: 10, 1★: 25`; placeholder portrait allowed for unlocked apostles without fan art)
- **Phase 1 Shop**: 3 cosmetic categories — tile backs (`tile_back`), table mats (`table_mat`), and titles (`title`) — direct purchase only (`200–400G` general cosmetics, `2–5` stickers for Crepe/master items), zero gacha, zero gameplay advantage.

All numeric values live in `data/economy.json` so they can be tuned without code changes. Guest play remains unchanged.

## Tasks

### Task 1 — Economy & Catalog Config (`data/economy.json`)
- Create `data/economy.json` containing:
  - `ranks`: 6 stages (`사도`..`교주`), `promo_points` (`100 / 200 / 300 / 400 / 500 / null`), `start_points` (`0 / 100 / 150 / 200 / 250 / 250` — half of `promo_points`, `250` for `교주`), `bot_allowed` (true only for stage 0 `사도`), `demote_allowed` (false for stage 0, true for stage 1+), `rank_deltas` (`[30, 10, -10, -30]` for East-only / 동풍전, floor 0 for stage 0), `rank_deltas_hanchan` (`[45, 15, -15, -45]` for Hanchan / 반장전 1.5x).
  - `gold`: `by_rank` (`[100, 70, 50, 30]`), `bot_daily_game_cap` (`10`).
  - `daily_missions`: 3 mission definitions (`play_game`, `win_hand`, `ability_or_riichi`), `per_mission_gold` (`30`), `all_clear_gold` (`100`), `all_clear_stickers` (`1`), `first_place_daily_stickers` (`1`).
  - `apostle_unlock_stickers`: by grade (`"3": 3`, `"2": 10`, `"1": 25`).
  - `shop`: starter catalog for `tile_back` (4 variants), `table_mat` (4 variants), and `title` (5 titles; `200–400G` for gold items, `2–5` stickers for sticker items).
- Add `server/src/economy.rs` to load & validate `data/economy.json` (plus `data/apostle_quests.csv` & `data/apostle_grades.csv`).
- **Tests**: config parses cleanly, all 6 ranks present, every shop item has positive price and valid currency/category, every unimplemented apostle has a valid quest & grade.

### Task 2 — SQLite Migration `0003_outside_match.sql` & DB Layer
- Extend `progress` (already created in `0002_progress.sql`) and add tables in `server/src/db/migrations/0003_outside_match.sql`:
  - `daily_missions (user_id, day_kst, mission_id, count, claimed, PRIMARY KEY (user_id, day_kst, mission_id))`
  - `daily_bonus_claims (user_id, day_kst, all_clear_claimed, first_place_claimed, PRIMARY KEY (user_id, day_kst))` (or equivalent KST daily claim tracking for both all-clear and daily first-place stickers)
  - `bot_gold_daily (user_id, day_kst, games_rewarded, PRIMARY KEY (user_id, day_kst))`
  - `apostle_quest_progress (user_id, apostle_id, count, PRIMARY KEY (user_id, apostle_id))`
  - `unlocked_apostles (user_id, apostle_id, source, unlocked_at, PRIMARY KEY (user_id, apostle_id))`
  - `inventory (user_id, item_id, acquired_at, PRIMARY KEY (user_id, item_id))`
  - `equipped (user_id PRIMARY KEY, tile_back, table_mat, title)`
- All foreign keys `REFERENCES users(id) ON DELETE CASCADE` so `DELETE /me` continues to wipe 100% of user data.
- **Tests**: migration idempotency, cascade delete removes all new tables, atomic purchase/unlock prevents negative balances or duplicate buys.

### Task 3 — Match Settlement & Quest Engine (`server/src/progression.rs`, `room.rs`)
- Record per-seat match events during play (hands won, riichi/ability used, quest-matching win conditions, match length East-only vs Hanchan, human vs bot seat count, disconnect → 4th place).
- On game end, for each logged-in human seat:
  1. Update rank stage & points using `rank_deltas` (`[30, 10, -10, -30]`) for East-only or `rank_deltas_hanchan` (`[45, 15, -15, -45]`) for Hanchan, respecting `사도` bot-allowed/no-demote vs `이품사도`+ 4-human-only & demote, and applying each target stage's `start_points` (`0 / 100 / 150 / 200 / 250 / 250`) on promotion/demotion.
  2. Award gold (`[100, 70, 50, 30]`, enforcing `bot_daily_game_cap: 10` when bots were present) and award `first_place_daily_stickers` (`1`) on the user's first 1st-place finish of the KST day (bot games included).
  3. Advance daily mission counters (KST date).
  4. Advance `apostle_quest_progress` and auto-unlock completed apostles, returning a per-seat settlement summary (rank delta, promotion/demotion, gold & stickers earned, newly unlocked apostles) for the match-end UI.
- Enforce unlock check on `choose_apostle` for logged-in accounts (21 starter fan-art apostles always allowed + unlocked apostles).
- **Tests**: `사도` promotes in bot game to `이품사도` (`100pt`); Hanchan uses 1.5x deltas; `이품사도` ignores bot game and promotes/demotes in 4-human game to target `start_points`; bot gold stops after daily cap; daily 1st-place sticker awards once per KST day; quest completion unlocks apostle; disconnect counts as 4th.

### Task 4 — Progression & Shop HTTP API (`server/src/auth.rs` / `progression.rs`)
- Add authenticated routes (all `POST` routes enforce existing `Origin` CSRF check):
  - `GET /me/progress`: rank stage/name/points/next target, gold, stickers, today's 3 daily missions + all-clear & daily 1st-place sticker state, unlocked apostles & quest progress, inventory & equipped items.
  - `POST /me/missions/claim`: claim completed daily missions (`30G` each) and/or all-clear bonus (`100G` + `1` sticker).
  - `POST /me/apostles/unlock`: unlock an apostle by spending stickers (`{ apostle }`, costing `3 / 10 / 25` stickers by grade).
  - `GET /shop`: full catalog from `data/economy.json` with owned/equipped flags for the logged-in user.
  - `POST /shop/buy`: purchase a cosmetic item (`{ item_id }`).
  - `POST /me/equip`: equip an owned item (`{ slot, item_id }`, `item_id: null` resets to default).
- **Tests**: end-to-end HTTP tests for claim, double-claim rejection, insufficient balance rejection, sticker unlock, shop buy, equip validation, and `401` when logged out.

### Task 5 — Client UI: Lobby HUD, Account Window, Daily Missions, Codex Unlock & Shop
- **Lobby HUD / account strip**: show `[등급 · 현재/승급pt]` badge (`사도`..`교주`), gold & sticker balances (custom original SVG icons — no ripped assets), plus compact buttons for **임무** (Daily Missions) and **상점** (Shop) when logged in.
- **Account window (`내 계정`)**: show rank progress bar and full stage/rules table (6 tiers, East/Hanchan deltas, promotion/demotion start points, bot-match rule).
- **Daily Missions modal**: 3 missions with progress bars, one-click claim button (`+30G` each, `+100G` + `1` sticker all-clear), and daily 1st-place sticker status (`+1` sticker).
- **Apostle Codex & Picker**: show quest progress (`count / target`) and a **"스티커 N장으로 해금"** button (`3 / 10 / 25`) on locked apostles; allow selecting unlocked apostles using existing placeholder portrait styling when fan art is absent.
- **Shop modal**: tabs for **패 뒷면 / 테이블보 / 칭호**, direct buy with balance check, immediate equip toggle.
- Pass criteria: `npm run check:no-scroll` passes on all 5 viewports (no lobby scroll regression), all touch targets ≥ 44 px, `npm test` & `npm run build` pass.

### Task 6 — In-Match Cosmetics, Badges & Match-End Settlement Screen
- Broadcast equipped `tile_back`, `table_mat`, `title`, and `rank_stage` in room/seat metadata (optional fields, backwards-compatible for guests).
- Render equipped table mat theme & tile back color/pattern in 3D/DOM table view, and show rank badge + title on seat cards / profile plates.
- **Match-end screen (`대국 종료 화면`)**: display earned/lost rank points, promotion/demotion notice, earned gold & stickers, and newly unlocked apostles summary.
- **Tests**: protocol serialization round-trip, client rendering tests for equipped cosmetics, match-end settlement summary, and guest fallback, full `cargo test` + `npm test`.
