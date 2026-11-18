# M2 Bot and Simulator Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking. One commit per task, report in `.superpowers/sdd/03_m2-bot-sim/task-N-report.md`.

**Goal:** Verifiable per-round walls, a rule-based bot (split into decision modules, with push/fold and an ability-use decision framework) that plays any seat from its `PlayerView` alone, and a simulator that runs 10,000 bot games with zero errors and reports statistics.

**Architecture:** Task 1 changes the engine's seeding (256-bit game seed, per-round wall derived by SHA-256 → ChaCha20, wall commitment hash). New crate `bot` (library): decision modules — win, riichi, call, kan, discard, ability — each scoring candidate actions; `BotProfile` holds the coefficients. The ability module works on `AbilityMeta` parsed from `data/abilities.csv` and an `AbilityContext`; the engine has no ability action until M6, which wires it. New crate `sim` (binary + library) runs games, catches panics per game, aggregates stats in seed order, and checks wall uniformity.

**Tech Stack:** Rust 1.99.1, `engine`, `sha2`, `rand_chacha` (ChaCha20Rng), `serde`/`serde_json`, `csv` (or a small hand parser) for `abilities.csv`, std threads in `sim` only.

**Spec:** `docs/design/10_참고분석.md` (analysis and adopted approach — §1.3 wall, §2.2 bot, §3 abilities), `docs/plans/00_master-plan.ko.md` (M2 row), `docs/design/09_구현규칙.md`, `docs/design/02_능력시스템.md`, M1 reports.

## Global Constraints

- The bot reads only `PlayerView` (plus `AbilityContext` for ability decisions) and must return an action contained in `view.legal_actions`. Deterministic: same input → same output, no RNG inside the bot.
- Engine changes beyond Task 1 only as bug fixes found by the simulator: separate `fix(engine): ...` commit with a seed-reproducing regression test.
- `engine` and `bot` must keep building for wasm32 (no threads, no file I/O at runtime; `abilities.csv` is embedded with `include_str!`).
- No abilities in the engine and no personality (M6).
- Add `bot` and `sim` to the workspace `members`.

## Review Focus

1. Changing the seed scheme must not break M1 tests: tests that relied on specific `u64` seeds are updated to the new derivation, and the random-play property test still passes (Task 1).
2. Response windows: the bot passes unless a rule says otherwise; it never returns an action outside `legal_actions` (Task 3 50-game test).
3. Stuck games (> 50,000 actions) and engine panics are recorded with the seed; the run continues (Task 5).
4. Report identical for `--threads 1` and `--threads 4` (Task 5).
5. Ability decision on the last round uses every remaining charge when the gain is positive (Task 4).

---

### Task 1: Engine seeding and wall commitment

**Files:** Modify `engine/src/wall.rs`, `engine/src/game.rs`, `engine/Cargo.toml`, affected tests. Create `engine/src/seed.rs`.

**Interfaces — Produces:**
- `pub struct GameSeed(pub [u8; 32])` with `impl From<u64>` (little-endian u64 in the first 8 bytes, rest zero) and serde.
- `Game::new(rules: Rules, seed: GameSeed)` (call sites with `u64` use `.into()`).
- `pub fn round_rng(seed: &GameSeed, stream: &str, round_index: u32) -> ChaCha20Rng` = `ChaCha20Rng::from_seed(SHA-256(seed ‖ stream bytes ‖ round_index as u32 LE))`. Streams: `"wall"` now, `"ability"` reserved for M6.
- `round_index`: 0 for the first round, +1 for every round played (renchan and draws included).
- `Wall::shuffled(rng)` unchanged (Fisher–Yates over sorted ids 0..136).
- `Wall::notation(&self) -> String` — all 136 tiles in draw order (live wall first, then dead wall), as kind notation with red fives as `0` (e.g. `"1m0p5s..."`, two characters per tile).
- `pub fn wall_commitment(salt: &[u8; 16], wall: &Wall) -> [u8; 32]` = `SHA-256(salt ‖ notation bytes)`.
- `Game::wall_commitment_inputs(&self) -> (u32 /*round_index*/, String /*notation*/)` for the current round (server-only; not in `PlayerView`).

**Tests (first):** `same_seed_same_walls_every_round`; `round_walls_independent_of_play` (two games, same seed, different legal action choices in round 0 → round 1 walls equal); `different_round_index_different_wall`; `commitment_known_vector` (fixed seed + zero salt → hex value recorded in the test after first computing it, plus check it changes when one byte of salt changes); `notation_is_272_chars`. Update existing seed-based tests; random-play test still green.

Commit `feat(engine): per-round wall derivation and commitment`.

### Task 2: `bot` crate and shanten

**Files:** Create `bot/Cargo.toml`, `bot/src/lib.rs`, `bot/src/shanten.rs`; modify root `Cargo.toml`.

**Produces:** `pub fn shanten(counts: &Counts, meld_count: usize) -> i8` (min of standard, chiitoi and kokushi — the last two only with `meld_count == 0`; complete −1, tenpai 0) and `pub fn ukeire(counts: &Counts, meld_count: usize, visible: &Counts) -> Vec<(TileKind, u8)>` (kinds that lower shanten, with remaining copies = 4 − own − visible).

**Tests (first):** `123456789m1234p` → 0; `123456789m123p44s` → −1; `19m19p19s1234567z` → 0; `19m19p19s123456z1m` → 0; `1122m3344p5566s7z` → 0; `147m258p369s1234z` → 6; `123m456p789s2z` with `meld_count = 1` → 0; ukeire of `23m` part with visible 1m×3 → `[(1m,1),(4m,4)]` in a full-hand fixture; proptest: `shanten == 0` ⇔ `!engine::hand::waits(..).is_empty()`.

Commit `feat(bot): shanten and ukeire`.

### Task 3: Decision modules, push/fold, profile

**Files:** Create `bot/src/profile.rs`, `bot/src/danger.rs`, `bot/src/decide/{mod,win,riichi,call,kan,discard}.rs`.

**Produces:**
- `pub struct BotProfile { pub fold_threshold: f32, pub call_yakuhai: bool, pub riichi_min_waits: u8, pub defend: bool }`, `BotProfile::standard()` and `BotProfile::weak()` (`defend: false`, `riichi_min_waits: 0`).
- `pub fn danger(view: &PlayerView, tile: TileKind) -> f32` in 0.0..=1.0 against the most threatening opponent: 0 if genbutsu for every riichi opponent; suji of a riichi opponent's discards ×0.4; honor with 3 visible ×0.1, 2 visible ×0.3; otherwise 1.0 for 4–6, 0.7 for 2–3/7–8, 0.5 terminals. Threat = 1.0 for riichi, 0.6 for 3+ open melds, else 0.
- `pub fn choose(view: &PlayerView, profile: &BotProfile) -> Action` — modules in order: win (Tsumo/Ron always) → riichi (tenpai, menzen, ukeire ≥ `riichi_min_waits`; pick the riichi tile with most remaining waits, tie lowest `TileId`) → call (Pon of own yakuhai only, when `call_yakuhai` and not riichi; never Chi) → kan (Ankan only when not riichi and shanten unchanged; never Daiminkan/Kakan) → discard. Discard score: if `defend` and max threat > 0 and own shanten ≥ 2 (or hand value estimate < `fold_threshold`) → minimize `danger`; else minimize resulting shanten, then maximize ukeire, then lower danger, then honors (non-yakuhai) → terminals → farther from 5, then tsumogiri, then lowest `TileId`. Fallback: first legal action.

**Tests (first):** `takes_tsumo`, `takes_ron`, `riichi_when_tenpai_menzen`, `pons_dragon`, `passes_non_yakuhai_pon`, `never_chis`, `folds_with_genbutsu_against_riichi`, `pushes_when_tenpai_against_riichi`, `weak_profile_does_not_fold`, `danger_ordering` (genbutsu < suji < middle tile), `discards_isolated_honor_first`, `always_legal_50_games`, `deterministic`.

Commit `feat(bot): decision modules with push/fold`.

### Task 4: Ability use decision framework

**Files:** Create `bot/src/ability.rs`.

**Produces:**
- `pub struct AbilityMeta { pub apostle: String, pub race: String, pub eldain: bool, pub name: String, pub trigger: String, pub limit: Limit, pub kind: AbilityKind }` parsed from `include_str!("../../data/abilities.csv")` (columns `종족,사도,성격,엘다인,능력명,발동시점,제한,효과,유형`). `pub enum Limit { PerGame(u8), Stack(String) }`. `pub enum AbilityKind` with one variant per value of the `유형` column (가산 Bonus, 치환 Replace, 방어 Defense, 패산 Wall, 봉인 Seal, 확률 Odds, 완화 Relax, 역전 Reversal, 후리텐 Furiten, SP Sp, 특수 Special, 랜덤 Random, 정보 Info, 교란 Disrupt, 도라 Dora, 양날 DoubleEdged, 해제 Release, 반격 Counter, 점수 Score, 예측 Predict, 지연 Delay, 비용 Cost); unknown value → parse error in a test.
- `pub fn all_abilities() -> &'static [AbilityMeta]` (137 entries).
- `pub struct AbilityContext { pub gain_now: f64 /* points, estimated by the caller */, pub uses_left: u8, pub rounds_left: u32, pub base_gain: f64, pub threat: f32, pub shanten: i8, pub draws_left: u8, pub cannot_win_without: bool }`.
- `pub fn should_use(meta: &AbilityMeta, ctx: &AbilityContext) -> bool` per `docs/design/10_참고분석.md` §3.2: keep value = `base_gain × rounds_left / uses_left` (if `uses_left == 0` → false; if `rounds_left <= 1` → `gain_now > 0`); Bonus/Replace/Dora/Score/Defense/Counter → `gain_now >= keep value`; Wall/Odds/Predict → `eldain && shanten <= 2 && draws_left >= 6`; Seal/Disrupt/Info/Delay → `threat >= 0.6`; Relax/Furiten/Release → `cannot_win_without`; everything else → `rounds_left <= 2`.
- `pub fn base_gain_default() -> f64` = 3,932,200 × 0.25 (a quarter of a 13-han child ron; documented placeholder, tuned in M8).

**Tests (first):** `parses_137_abilities`; `all_kind_values_known`; `bonus_used_when_gain_exceeds_keep_value`; `bonus_saved_early_small_gain`; `last_round_uses_any_positive_gain`; `no_uses_left_never`; `wall_only_for_eldain_near_tenpai`; `seal_on_riichi_threat`; `relax_when_cannot_win_without`.

Commit `feat(bot): ability use decision framework`.

### Task 5: `sim` crate

**Files:** Create `sim/Cargo.toml`, `sim/src/{lib,stats,main}.rs`, `sim/tests/run.rs`.

**Produces:**
- `SimConfig { games: u32, first_seed: u64, length: GameLength, threads: usize, max_actions: u32 /*50_000*/, profile: [BotProfile; 4] }`; `run(&SimConfig) -> SimReport`; game `i` uses `GameSeed::from(first_seed + i)`; each game inside `catch_unwind`; merge in seed order.
- `SimReport` (serde): `games, completed, errors: Vec<GameError{seed, kind: Panic(String)|Stuck|Conservation|NoResult}>, hands, wins, tsumo_wins, ron_wins, draws, deal_ins_by_seat, wins_by_seat, rank_counts [[u64;4];4], avg_placement_points [f64;4], han_histogram, yaku_counts, yakuman_count, max_han, max_han_seed, riichi_rate, call_rate`.
- `pub fn wall_uniformity(walls: u32, first_seed: u64) -> f64` — chi-square p-value over (position 0..136 × kind 0..34) counts from round-0 walls; reported in the CLI.
- CLI: `cargo run -p sim --release -- --games 10000 --seed 1 --length hanchan|tonpuu --threads N --profile standard|weak --json out.json`; Korean summary table on stdout; exit 1 when errors exist.

**Tests (first):** `twenty_games_complete`; `same_report_any_threads`; `stuck_detected` (`max_actions = 10`); `panic_captured` (test-only hook panics on seed 3 → one `Panic` error, 19 completed); `conservation_checked`; `wall_uniformity_passes` (20,000 walls, p > 0.001); `standard_beats_weak` (400 games, seats 0/2 standard vs 1/3 weak → standard average placement points higher; report the numbers).

Commit `feat(sim): simulator runner and report`.

### Task 6: 10,000-game run and report

- [ ] `cargo run -p sim --release -- --games 10000 --seed 1 --length hanchan --threads <cores> --json target/m2-hanchan.json`, then `tonpuu` 2,000 games.
- [ ] Every error: reproduce with `--seed <s> --games 1`, regression test, fix in a separate `fix(...)` commit, rerun the full 10,000.
- [ ] Write `docs/reports/m2-sim.ko.md` (Korean): commands, run time, error count (0), wall uniformity p-value, win/tsumo/ron/draw/riichi/call rates, deal-in by seat, rank distribution, han histogram summary, top 15 yaku, yakuman count, max han + seed, standard vs weak result, and "봇 수준의 한계".
- [ ] Link the report in the README docs table. Commit `docs: M2 simulation report`.

## Done when

`python tools/check.py` prints OK and the committed report shows 0 errors over 10,000 hanchan games.
