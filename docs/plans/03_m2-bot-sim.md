# M2 Bot and Simulator Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking. One commit per task, report in `.superpowers/sdd/03_m2-bot-sim/task-N-report.md`.

**Goal:** A rule-based bot that plays any seat from its `PlayerView` alone, and a simulator that runs 10,000 bot games with zero errors and reports statistics.

**Architecture:** Two new crates. `bot` (library) depends on `engine` and decides one `Action` from a `PlayerView`; it never sees `Game`, so it is fair and reusable by the server (M3) for empty and disconnected seats. `sim` (binary + library) owns `Game`s, asks the bot for every seat that has legal actions, catches panics per game, and aggregates stats in seed order so results are deterministic.

**Tech Stack:** Rust 1.99.1, `engine` crate, `serde`/`serde_json` (report output), std only for CLI parsing and threads (`std::thread::scope`).

**Spec:** `docs/plans/00_master-plan.ko.md` (M2 row: "봇끼리 1만 판을 오류 없이 완주"), `docs/design/08_기술설계.md` §5, `docs/design/09_구현규칙.md`, M1 reports in `.superpowers/sdd/02_m1-rules-engine/`.

## Global Constraints

- The bot reads only `PlayerView` (`seat, my_hand, my_draw, others_hand_sizes, melds, rivers, riichi, dora_indicators, scores, deposits, honba, round, wall_remaining, legal_actions`). It must return an action contained in `view.legal_actions`.
- The bot is deterministic: same view → same action. No RNG inside the bot.
- Engine changes are allowed only as bug fixes found by the simulator: separate `fix(engine): ...` commit with a regression test reproducing the seed.
- No abilities, no personality (M6).
- `bot` and `sim` must not break the wasm build (`bot` must compile for wasm32: no threads, no I/O; threads only in `sim`).
- Add `bot` and `sim` to the workspace `members`.

## Review Focus

1. Response windows: when another seat discards, the bot is asked with `Ron/Pon/Chi/Daiminkan/Pass` options — it must pick `Pass` unless a rule below says otherwise (Task 2 test).
2. Stuck games: a game exceeding 50,000 applied actions counts as an error with its seed, not an infinite loop (Task 3 test with a tiny limit).
3. Panics inside the engine are caught per game and reported with the seed; the run continues (Task 3 test using an injected panicking step).
4. Determinism across thread counts: the report for `--threads 1` and `--threads 4` is byte-identical (Task 3 test).
5. Point conservation and `result().is_some()` checked after every game in the simulator, counted as errors when violated (Task 3).

---

### Task 1: `bot` crate and shanten

**Files:** Create `bot/Cargo.toml`, `bot/src/lib.rs`, `bot/src/shanten.rs`; modify root `Cargo.toml`.

**Interfaces — Produces:**
- `pub fn shanten(counts: &engine::hand::Counts, meld_count: usize) -> i8` — minimum of standard, chiitoi (only when `meld_count == 0`), kokushi (only when `meld_count == 0`). Complete hand = −1, tenpai = 0. Input is the 13- or 14-tile closed part (14 − 3×melds or 13 − 3×melds).

**Tests (first):** use `counts_from_notation`:
- `123456789m1234p` → 0; `123456789m123p44s` (14 tiles) → −1.
- `19m19p19s1234567z` → 0 (kokushi 13-wait); `19m19p19s123456z1m` → 0.
- `1122m3344p5566s7z` → 0 (chiitoi).
- `147m258p369s1234z` → 6 (standard 8, chiitoi 6, kokushi 7).
- `123m456p789s2z` with `meld_count = 1` (10 tiles) → 0.
- `proptest`: for random 13-tile hands, `shanten == 0` ⇔ `!engine::hand::waits(..).is_empty()` (ignoring karaten).

Commit `feat(bot): add bot crate and shanten`.

### Task 2: Bot decision

**Files:** Create `bot/src/decide.rs`; modify `bot/src/lib.rs`.

**Interfaces — Produces:** `pub fn choose(view: &engine::view::PlayerView) -> engine::action::Action`.

Rules, in order (first match wins):
1. `Tsumo` or `Ron` in legal actions → take it.
2. Own turn, `Riichi(t)` legal for a tile `t` that keeps shanten 0 → riichi with the `t` that leaves the most remaining wait tiles (count visible tiles from hand, melds, rivers, dora indicators); tie → lowest `TileId`.
3. Response window: `Pon` only when the tile is a yakuhai for this seat (haku, hatsu, chun, seat wind, round wind) and the hand is not riichi; everything else `Pass`. Never `Chi`, `Daiminkan`, `Ankan`, `Kakan`.
4. Defense: if any opponent is in riichi and own shanten after the best discard is ≥ 2, discard a tile that is in every riichi opponent's river (genbutsu); if none, fall through.
5. Discard: among legal `Discard(t)`, minimize resulting shanten; tie → maximize count of useful tiles (tiles that lower shanten, minus visible copies); tie → prefer honors that are not yakuhai, then terminals, then the tile kind farther from 5; final tie → `my_draw` first (tsumogiri), then lowest `TileId`.
6. Fallback: first legal action (should be unreachable; count it in a debug counter test).

**Tests (first):** build views by driving `Game::new(Rules::default(), seed)` to a target state, or construct `PlayerView` directly:
- `takes_tsumo_when_legal`, `takes_ron_when_legal`.
- `riichi_when_tenpai_menzen`.
- `pons_dragon`, `passes_on_non_yakuhai_pon`, `never_chis`.
- `defends_with_genbutsu_against_riichi`.
- `discards_isolated_honor_first` (hand with one lone non-yakuhai wind and connected shapes).
- `always_legal`: run 50 seeded games where every seat uses `choose`; assert each returned action is in `legal_actions` (the engine would reject otherwise).
- `deterministic`: same view twice → same action.

Commit `feat(bot): rule-based decision`.

### Task 3: `sim` crate: runner, stats, CLI

**Files:** Create `sim/Cargo.toml`, `sim/src/lib.rs`, `sim/src/stats.rs`, `sim/src/main.rs`, `sim/tests/run.rs`.

**Interfaces — Produces:**
- `pub struct SimConfig { pub games: u32, pub first_seed: u64, pub length: GameLength, pub threads: usize, pub max_actions: u32 /* default 50_000 */ }`.
- `pub fn run(config: &SimConfig) -> SimReport` — game `i` uses seed `first_seed + i`; each game in `std::panic::catch_unwind`; results merged in seed order.
- `pub struct SimReport { games, completed, errors: Vec<GameError>, hands, wins, tsumo_wins, ron_wins, draws, deal_ins_by_seat: [u64;4], wins_by_seat: [u64;4], rank_counts: [[u64;4];4] /* seat × rank */, avg_placement_points: [f64;4], han_histogram: BTreeMap<u32,u64>, yaku_counts: BTreeMap<String,u64>, yakuman_count: u64, max_han: u32, max_han_seed: u64 }` (serde).
- `pub struct GameError { seed: u64, kind: ErrorKind /* Panic(String), Stuck, Conservation, NoResult */ }`.
- CLI: `cargo run -p sim --release -- --games 10000 --seed 1 --length hanchan|tonpuu --threads N --json out.json` → prints a Korean summary table to stdout; `--json` writes `SimReport`. Exit code 1 if `errors` is non-empty.
- Driver loop per game: while `result().is_none()`: for seats 0..4 in order, if `legal_actions(seat)` non-empty → `apply(seat, bot::choose(&game.view(seat)))`. Stats come from `Event::Win` / `Event::Draw`.

**Tests (first):**
- `twenty_games_complete` (seeds 0..20, hanchan, no errors).
- `same_report_any_threads` (`threads 1` vs `4`, 40 games, `serde_json` strings equal).
- `stuck_detected` (`max_actions = 10` → every game is `Stuck`).
- `panic_captured`: add `#[cfg(test)]` hook `run_with(config, step: impl Fn(&mut Game) ...)` or a feature flag that panics on seed 3 → report has exactly one `Panic` error with seed 3 and 19 completed.
- `conservation_checked`.

Commit `feat(sim): simulator runner and report`.

### Task 4: 10,000-game run and report

**Files:** Create `docs/reports/m2-sim.ko.md`; engine fixes as needed.

- [ ] Run `cargo run -p sim --release -- --games 10000 --seed 1 --length hanchan --threads <cores> --json target/m2-hanchan.json` and the same for `tonpuu` with 2,000 games.
- [ ] For every error: reproduce with `--seed <s> --games 1`, add a regression test in `engine` (or `bot`), fix, commit `fix(engine): ...` separately, rerun the full 10,000.
- [ ] Write `docs/reports/m2-sim.ko.md` (Korean): run commands, run time, error count (must be 0), win/tsumo/ron/draw rates, deal-in rate by seat, rank distribution by seat, han histogram summary, top 15 yaku by frequency, yakuman count, max han with seed. Add one paragraph "봇 수준의 한계" (no chi, no kan, simple defense).
- [ ] Add a link to the report in `README.md` docs table.
- [ ] Commit `docs: M2 simulation report`.

## Done when

`python tools/check.py` prints OK, and the 10,000-game hanchan run reports 0 errors (report committed).
