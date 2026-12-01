# Plan 25 — Outside-Match Progression: Rank, Currencies, Daily Missions, Apostle Unlocks & Shop (Phase 1)
- Builder: Antigravity / Codex
- Model / effort: medium
- Branch: `feat/outside-match`
- May touch: `data/economy.json`, `server/src/db/`, `server/src/progression.rs`, `server/src/auth.rs`, `server/src/lib.rs`, `server/src/room.rs`, `server/tests/`, `protocol/src/`, `client/src/`
- Must not touch: `engine/` rules/scoring, `tools/admin-daemon/`, `admin-app/`
- Design refs: `docs/design/27_미실장사도_퀘스트해금_제안.md`, `docs/design/28_대국외요소_조사.md`, `docs/design/29_랭크_재화_기획.md`, `docs/design/05_결정기록.md` (2026-12-01)

## Goal

Build the server-authoritative outside-match progression loop on top of M9 login accounts (`users`, `progress`):
- **6-tier Rank**: `사도` → `이품사도` → `삼품사도` → `사제` → `사제장` → `교주`
- **2 Currencies**: Gold (`골드`, common) and Crepe Praise Stickers (`크레페 칭찬스티커`, rare)
- **3 Daily Missions** (KST daily reset): finish 1 match, win 1 hand, use ability or riichi 1 time (bot games count; completing all 3 grants 1 sticker + bonus gold)
- **Apostle Unlocks**: unlock any of the 117 unimplemented apostles via `data/apostle_quests.csv` OR sticker exchange (placeholder portrait allowed for unlocked apostles without fan art)
- **Phase 1 Shop**: 3 cosmetic categories — tile backs (`tile_back`), table mats (`table_mat`), and titles (`title`) — direct purchase only, zero gacha, zero gameplay advantage.

All numeric values live in `data/economy.json` so they can be tuned after playtesting without code changes. Guest play remains unchanged.

## Tasks

### Task 1 — Economy & Catalog Config (`data/economy.json`)
- Create `data/economy.json` containing:
  - `ranks`: 6 stages (`사도`..`교주`), `promo_points` (100/200/300/400/500), `start_points` (50), `bot_allowed` (true only for stage 0 `사도`), `demote_allowed` (false for stage 0, true for stage 1+), `rank_deltas` ([30, 10, -10, -30], floor 0 for stage 0).
  - `gold`: `by_rank` ([100, 70, 50, 30]), `bot_daily_game_cap` (10).
  - `daily_missions`: 3 mission definitions (`play_game`, `win_hand`, `ability_or_riichi`), per-mission gold (+30), all-clear bonus (+100 gold, +1 sticker).
  - `apostle_unlock_stickers`: by grade (`3`: 3, `2`: 10, `1`: 40).
  - `shop`: starter catalog for `tile_back` (3–4 variants), `table_mat` (3–4 variants), and `title` (4–6 titles, some gold, some sticker).
- Add `server/src/economy.rs` to load & validate `data/economy.json` (plus `data/apostle_quests.csv` & `data/apostle_grades.csv`).
- **Tests**: config parses cleanly, all 6 ranks present, every shop item has positive price and valid currency/category, every unimplemented apostle has a valid quest & grade.

### Task 2 — SQLite Migration `0003_outside_match.sql` & DB Layer
- Extend `progress` (already created in `0002_progress.sql`) and add tables in `server/src/db/migrations/0003_outside_match.sql`:
  - `daily_missions (user_id, day_kst, mission_id, count, claimed, PRIMARY KEY (user_id, day_kst, mission_id))`
  - `daily_bonus_claims (user_id, day_kst, PRIMARY KEY (user_id, day_kst))`
  - `bot_gold_daily (user_id, day_kst, games_rewarded, PRIMARY KEY (user_id, day_kst))`
  - `apostle_quest_progress (user_id, apostle_id, count, PRIMARY KEY (user_id, apostle_id))`
  - `unlocked_apostles (user_id, apostle_id, source, unlocked_at, PRIMARY KEY (user_id, apostle_id))`
  - `inventory (user_id, item_id, acquired_at, PRIMARY KEY (user_id, item_id))`
  - `equipped (user_id PRIMARY KEY, tile_back, table_mat, title)`
- All foreign keys `REFERENCES users(id) ON DELETE CASCADE` so `DELETE /me` continues to wipe 100% of user data.
- **Tests**: migration idempotency, cascade delete removes all new tables, atomic purchase/unlock prevents negative balances or duplicate buys.

### Task 3 — Match Settlement & Quest Engine (`server/src/progression.rs`, `room.rs`)
- Record per-seat match events during play (hands won, riichi/ability used, quest-matching win conditions, human vs bot seat count, disconnect → 4th place).
- On game end, for each logged-in human seat:
  1. Update rank stage & points (respecting `사도` bot-allowed/no-demote vs `이품사도`+ 4-human-only & demote).
  2. Award gold (enforcing `bot_daily_game_cap` when bots were present).
  3. Advance daily mission counters (KST date).
  4. Advance `apostle_quest_progress` and auto-unlock completed apostles (awarding optional first-unlock notification).
- Enforce unlock check on `choose_apostle` for logged-in accounts (21 starter fan-art apostles always allowed + unlocked apostles).
- **Tests**: `사도` promotes in bot game; `이품사도` ignores bot game and promotes/demotes in 4-human game; bot gold stops after daily cap; quest completion unlocks apostle; disconnect counts as 4th.

### Task 4 — Progression & Shop HTTP API (`server/src/auth.rs` / `progression.rs`)
- Add authenticated routes (all `POST` routes enforce existing `Origin` CSRF check):
  - `GET /me/progress`: rank stage/name/points/next target, gold, stickers, today's 3 daily missions + all-clear bonus state, unlocked apostles & quest progress, inventory & equipped items.
  - `POST /me/missions/claim`: claim completed daily missions and/or all-clear sticker bonus.
  - `POST /me/apostles/unlock`: unlock an apostle by spending stickers (`{ apostle }`).
  - `GET /shop`: full catalog from `data/economy.json` with owned/equipped flags for the logged-in user.
  - `POST /shop/buy`: purchase a cosmetic item (`{ item_id }`).
  - `POST /me/equip`: equip an owned item (`{ slot, item_id }`, `item_id: null` resets to default).
- **Tests**: end-to-end HTTP tests for claim, double-claim rejection, insufficient balance rejection, sticker unlock, shop buy, equip validation, and `401` when logged out.

### Task 5 — Client UI: Profile, Daily Missions, Codex Unlock & Shop
- **Lobby header / account strip**: show rank badge (`사도`..`교주`), gold & sticker balances (custom original SVG icons — no ripped assets), plus compact buttons for **임무** (Daily Missions) and **상점** (Shop) when logged in.
- **Daily Missions modal**: 3 missions with progress bars and one-click claim button; shows all-clear sticker reward.
- **Apostle Codex & Picker**: show quest progress (`count / target`) and a **"스티커 N장으로 해금"** button on locked apostles; allow selecting unlocked apostles using existing placeholder portrait styling when fan art is absent.
- **Shop modal**: tabs for **패 뒷면 / 테이블보 / 칭호**, direct buy with balance check, immediate equip toggle.
- Pass criteria: `npm run check:no-scroll` passes on all 5 viewports (no lobby scroll regression), all touch targets ≥ 44 px, `npm test` & `npm run build` pass.

### Task 6 — In-Match Cosmetic & Badge Display
- Broadcast equipped `tile_back`, `table_mat`, `title`, and `rank_stage` in room/seat metadata (optional fields, backwards-compatible for guests).
- Render equipped table mat theme & tile back color/pattern in 3D/DOM table view, and show rank badge + title on seat cards / profile plates.
- **Tests**: protocol serialization round-trip, client rendering tests for equipped cosmetics and guest fallback, full `cargo test` + `npm test`.
