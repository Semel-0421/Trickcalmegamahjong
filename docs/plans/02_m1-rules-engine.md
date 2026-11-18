# M1 Rules Engine (no abilities) Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking. Builder: Codex. One commit per task, report in `.superpowers/sdd/02_m1-rules-engine/task-N-report.md`.

**Goal:** A deterministic Rust engine that plays a full hanchan or tonpuu game of aotenjou riichi mahjong (no abilities) and scores every hand exactly per the rules doc.

**Architecture:** `engine` crate only. Bottom-up: tiles/wall → hand decomposition → yaku → fu → points → win evaluation → round state machine → settlement → game progression → per-player view. The game is a value (`Game: Clone`) driven by `apply(seat, action) -> Result<Vec<Event>, ActionError>`; all randomness comes from one seeded RNG created in `Game::new`.

**Tech Stack:** Rust 1.99.1, `rand_chacha` (ChaCha8Rng) + `rand` for shuffling, `serde` (derive) on public wire types, `proptest` (dev) for the random-play test.

**Spec:** `docs/design/09_구현규칙.md` (authoritative rule list), `docs/design/01_대국규칙.md` (wins on conflict), `docs/design/08_기술설계.md` §3–4.

## Global Constraints

- Requires M0 done (workspace, `tools/check.py`).
- No I/O, clocks, threads, `HashMap` iteration order in results, or floating point except final placement points.
- Points are `i64`. Start 25,000,000; riichi deposit 1,000,000; noten penalty total 3,000,000; honba han `min(honba, 3)`; uma `[30, 10, -10, -30]`; placement divisor 500,000.
- Ability (M6) and personality (M6) steps are not implemented; do not add placeholders for them.
- Any rule not answered by 09/01 → stop and ask Claude; never guess.
- Code/identifiers in English. Yaku enum names use romaji (`Riichi`, `Pinfu`, `Daisharin`), original yaku: `SevenSisters`, `WorldTreeEldr`, `Bolttagu`, `CultLeaderAdvent`.

## Review Focus

1. Kan edge cases: rinshan draw shifting haitei, 5th kan refused, chankan only on kakan, kokushi cannot rob ankan (Task 9 tests).
2. Riichi on the last tile refused; riichi deposit not paid when the declaration discard is ronned (Task 8 tests).
3. Atamahane: with two ron claims only the first seat after the discarder wins and takes deposits (Task 10 test).
4. Furiten through temporary (same-go-around) and riichi furiten while tsumo still allowed (Task 8 tests).
5. Point conservation: after every action, `sum(scores) + deposits_on_table == 100_000_000` (Task 12 property test).

---

### Task 1: Tiles, wall, dora

**Files:** Create `engine/src/tile.rs`, `engine/src/wall.rs`; modify `engine/src/lib.rs`, `engine/Cargo.toml`.

**Interfaces — Produces:**
- `pub struct TileId(pub u8)` (0..136). `kind() -> TileKind` = id/4. Red fives: ids 16 (5m), 52 (5p), 88 (5s). `is_red() -> bool`.
- `pub struct TileKind(pub u8)` (0..34): 0–8 man 1–9, 9–17 pin, 18–26 sou, 27–30 E S W N, 31–33 haku hatsu chun. Helpers `suit() -> Option<Suit>`, `number() -> Option<u8>`, `is_terminal`, `is_honor`, `is_yaochu`, `dora_from_indicator(self) -> TileKind`.
- `pub enum Suit { Man, Pin, Sou }`, `pub struct Seat(pub u8)` (0..4) with `next()`, `relative(from) -> u8`.
- `pub struct Wall` built by `Wall::shuffled(rng: &mut ChaCha8Rng) -> Wall`: live wall 122, dead wall 14, `draw() -> Option<TileId>`, `draw_rinshan() -> TileId` (moves the last live tile to the dead wall), `remaining() -> usize`, `reveal_kan_dora()`, `dora_indicators() -> &[TileId]`, `ura_indicators() -> Vec<TileId>` (same count as revealed).

**Tests (write first):** `dora_wraps` (9m→1m, N→E, chun→haku, W→N); `red_ids` (exactly 3 red, kinds 4/13/22); `same_seed_same_wall`; `rinshan_shortens_live_wall` (remaining 122→ after rinshan 121, dead wall still 14); `max_five_indicators`.

Commit `feat(engine): tiles, wall and dora`.

### Task 2: Hand decomposition and waits

**Files:** Create `engine/src/hand.rs`.

**Interfaces — Produces:**
- `pub type Counts = [u8; 34]`.
- `pub enum Meld { Chi{tiles:[TileId;3], called:TileId, from:Seat}, Pon{..}, Daiminkan{..}, Kakan{..}, Ankan{tiles:[TileId;4]} }` with `kind()`, `is_open()`.
- `pub enum Shape { Standard{ sets: Vec<Set>, pair: TileKind }, Chiitoi{ pairs: [TileKind;7] }, Kokushi{ pair: TileKind } }`, `pub enum Set { Shuntsu(TileKind /*lowest*/), Koutsu(TileKind) }` (melds are converted to Sets by the caller).
- `pub fn decompose(closed: &Counts, meld_count: usize) -> Vec<Shape>` — all complete readings of the closed part (14 − 3×melds tiles).
- `pub fn waits(closed: &Counts, meld_count: usize) -> Vec<TileKind>` (13-tile side).
- `pub fn is_pure_karaten(closed:&Counts, melds:&[Meld], waits:&[TileKind]) -> bool` (every wait's 4 copies held by the player).

**Tests:** `1112345678999m` waits on all 9 man; `chiitoi_and_ryanpeikou_both_listed` for `223344m556677p88s`... use `22334455667788p` → both `Chiitoi` and `Standard` readings returned; `kokushi_13_wait`; `no_waits_for_noten`; `karaten_1111m_tanki` (hand holds 4×2m, waits only on 2m → true).

Commit `feat(engine): hand decomposition and waits`.

### Task 3: Rules config

**Files:** Create `engine/src/rules.rs`.

**Produces:** `pub struct Rules { pub length: GameLength, pub local_yakuman: LocalYakumanSet }`, `pub enum GameLength { Hanchan, Tonpuu }`, `pub struct LocalYakumanSet` with one `bool` per local yakuman (`renhou, sekijou_sannen, daisharin, daichikurin, daisuurin, benikujaku, hyakumangoku, kinmonkyou, suurenkou, kokuiisou, daichisei`), `Default` = all `true`. `Rules::default()` = Hanchan, all local on. Constants module `consts` with the Global Constraints numbers. Derive serde.

Test: `default_rules_enable_all_local_yakuman`. Commit `feat(engine): rules config`.

### Task 4: Points (aotenjou)

**Files:** Create `engine/src/points.rs`.

**Produces:**
- `pub fn base_points(fu: u32, han: u32) -> i64` = `fu × 2^(han+2)` (use `i64`; han up to 200 must not overflow → use `i128` internally or checked math; document behavior: panics are not allowed, saturate at `i64::MAX` and note in report).
- `pub fn round_up_100(x: i64) -> i64`.
- `pub fn honba_han(honba: u32) -> u32` = `min(honba, 3)`.
- `pub enum Payment { Ron{ from: Seat, amount: i64 }, Tsumo{ dealer_pays: i64, child_pays: i64 } }` and `pub fn win_payment(base: i64, winner_is_dealer: bool, tsumo: bool, from: Option<Seat>) -> Payment`.

**Tests (exact values):** child ron 30 fu: 1 han 1,000; 8 → 122,900; 10 → 491,600; 12 → 1,966,100; 13 → 3,932,200; 14 → 7,864,400; 15 → 15,728,700; 16 → 31,457,300. Dealer ron 1 han 30 fu 1,500. Child tsumo 1 han 30 fu → dealer 500, child 300. Dealer tsumo 1 han 30 fu → 500 each. `honba_han(0)=0, (2)=2, (5)=3`.

Commit `feat(engine): aotenjou point math`.

### Task 5: Fu

**Files:** Create `engine/src/fu.rs`.

**Produces:** `pub struct WinContext { seat_wind: TileKind, round_wind: TileKind, tsumo: bool, menzen: bool, win_tile: TileKind, rinshan: bool, ... }` (shared with Task 6/7; define here) and `pub fn fu(shape: &Shape, melds: &[Meld], ctx: &WinContext, wait: WaitKind, is_pinfu: bool) -> u32`. `pub enum WaitKind { Ryanmen, Kanchan, Penchan, Tanki, Shanpon }` — the caller tries each wait reading.

Rules: 09 §7. Chiitoi 25, Kokushi 25, pinfu tsumo 20, open 20 → 30, round up to 10. A shanpon ron makes that koutsu open.

**Tests:** pinfu tsumo 20; pinfu ron 30; chiitoi 25; kokushi 25 (ron and tsumo); closed ron with closed haku koutsu and kanchan → 20+10+8+2 = 40; open tanyao all shuntsu ron 30; ankan of 1m + double-wind pair (E seat, E round) tsumo → 20+2+32+4 = 58 → 60; rinshan tsumo gets +2.

Commit `feat(engine): fu calculation`.

### Task 6: Yaku detection

**Files:** Create `engine/src/yaku/mod.rs`, `standard.rs`, `yakuman.rs`, `local.rs`, `original.rs`, `exclusion.rs`.

**Produces:**
- `pub enum Yaku { ... }` covering 09 §6.1–6.4 (yakuhai split per tile: `YakuhaiSeatWind, YakuhaiRoundWind, Haku, Hatsu, Chun`).
- `pub fn han(y: Yaku, menzen: bool) -> u32` (open −1 per 09 table; yakuman 13, doubles 26; `CultLeaderAdvent` 5/4).
- `pub fn detect(shape: &Shape, melds: &[Meld], ctx: &WinContext, rules: &Rules) -> Vec<Yaku>` then `exclusion::apply(&mut Vec<Yaku>)` using exactly the table in 09 §6.5 and nothing else. Disabled local yakuman are never returned. Situational yaku (riichi, ippatsu, haitei, houtei, rinshan, chankan, double riichi, tenhou, chiihou, renhou) come from `WinContext` flags filled by the round (Task 8).

**Tests (one per yaku at least, plus):**
- `shousangen_keeps_yakuhai`: shousangen + Haku + Hatsu all present.
- `ryanpeikou_excludes_iipeikou`, `chinitsu_excludes_honitsu`, `double_riichi_excludes_riichi`.
- `daisharin_keeps_tanyao_and_chinitsu` — `22334455667788p` closed. Daisharin is a tile condition, detected on every reading. Chiitoi reading → `Daisharin` + `Tanyao` + `Chinitsu` (no `Chiitoitsu`). Standard reading → also `Ryanpeikou` (not in the exclusion table). Task 7 picks the higher total.
- `daichisei_is_26_and_excludes_tsuuiisou_chiitoitsu`.
- `suuankou_tanki_26`, `kokushi_13_wait_26`, `junsei_chuuren_26`, `daisuushii_26`.
- `local_off_not_detected`: with `daisharin=false`, the same hand gives no `Daisharin`.
- `hyakumangoku_needs_sum_100`: 99 → no, 100 → yes.
- `seven_sisters`, `world_tree_eldr` (excludes Ittsu, Hatsu, Honitsu), `bolttagu`, `cult_leader_advent` (5 closed / 4 open, Chun koutsu adds `Chun`).

Commit per file group is allowed but the task's report is one: `feat(engine): yaku detection`.

### Task 7: Win evaluation

**Files:** Create `engine/src/win.rs`.

**Produces:** `pub struct WinResult { yaku: Vec<(Yaku, u32)>, dora: u32, red: u32, ura: u32, honba_han: u32, han: u32, fu: u32, base: i64 }` and `pub fn evaluate(closed: &Counts, closed_ids: &[TileId], melds: &[Meld], ctx: &WinContext, dora_kinds: &[TileKind], ura_kinds: &[TileKind], honba: u32, rules: &Rules) -> Option<WinResult>` — `None` when no yaku. Tries every shape × wait reading and returns the max `base` (tie → more han). Dora counted per tile including melds; ura only when `ctx.riichi`. Han = yaku + dora + red + ura + honba_han.

**Tests:** `no_yaku_returns_none` (open hand, no yaku, 3 dora); `dora_does_not_enable_win`; `honba_adds_han` (1 han 30 fu hand, honba 2 → han 3, child ron 3,900 via Task 4); `honba_cap` (honba 5 → +3, 7,700); `yakuman_plus_dora` (kokushi 13 + 2 dora = 15); `best_reading_chosen` (`22334455667788p` ron: compare chiitoi vs ryanpeikou readings, assert the higher base is returned).

Commit `feat(engine): win evaluation`.

### Task 8: Round core — draw, discard, riichi, tsumo, ron, furiten

**Files:** Create `engine/src/round.rs`, `engine/src/action.rs`, `engine/src/event.rs`.

**Produces:**
- `pub enum Action { Discard(TileId), Riichi(TileId), Tsumo, Ron, Pass, Chi([TileId;2]), Pon([TileId;2]), Daiminkan, Ankan(TileKind), Kakan(TileId) }` (calls used in Task 9).
- `pub enum Event { Dealt{..}, Drew{seat, tile /*hidden in views*/}, Discarded{seat, tile, tsumogiri: bool, riichi: bool}, Called{..}, DoraRevealed(TileId), RiichiAccepted{seat}, Win{..}, Draw{..} }`.
- `pub struct Round` with `legal_actions(seat) -> Vec<Action>` and `apply(seat, Action) -> Result<Vec<Event>, ActionError>`; `ActionError::{NotYourTurn, Illegal}`.
- River entries: `RiverTile { tile, tsumogiri: bool, riichi_declare: bool, called_by: Option<Seat> }`.
- `WinContext` flags: riichi, double_riichi, ippatsu, haitei, houtei, rinshan, chankan, tenhou, chiihou, renhou, menzen, tsumo.

Rules: 09 §3–5. After a discard, all three others must answer (`Pass` counts) before resolution.

**Tests:** `riichi_refused_on_last_tile`; `riichi_deposit_paid_after_pass`; `riichi_void_if_declaration_ronned` (no deposit, no riichi yaku); `riichi_allowed_with_negative_score`; `discard_furiten_blocks_ron_allows_tsumo`; `temporary_furiten_clears_after_own_discard`; `riichi_furiten_persists`; `ippatsu_lost_after_any_call`; `double_riichi_only_first_discard_without_calls`; `tenhou_chiihou_renhou_flags`; `exhaustive_draw_after_last_tile`.

Commit `feat(engine): round core flow`.

### Task 9: Calls and kans

**Files:** Modify `engine/src/round.rs`.

Rules: 09 §2–4. Priority ron > pon/daiminkan > chi; chi only from the left player (kamicha). Kuikae forbidden (same kind; for chi also the suji end); a call leaving no legal discard is not offered. Kan dora revealed immediately for every kan. Max 4 kans per round; 5th refused. Chankan on kakan only; kokushi cannot rob ankan. Riichi ankan only if the drawn tile is the 4th and waits are unchanged.

**Tests:** `pon_beats_chi`; `chi_only_from_kamicha`; `kuikae_same_kind_refused`; `kuikae_suji_refused` (chi 3 with 45 → 3 and 6 not discardable); `call_without_legal_discard_not_offered`; `kan_reveals_dora_immediately`; `rinshan_win_flag`; `fifth_kan_refused`; `four_kans_by_two_players_continue`; `chankan_on_kakan`; `kokushi_cannot_rob_ankan`; `riichi_ankan_wait_change_refused`.

Commit `feat(engine): calls and kans`.

### Task 10: Settlement — wins, pao, draws

**Files:** Create `engine/src/settle.rs`.

**Produces:** `pub fn settle_win(...) -> ScoreDelta` and `pub fn settle_draw(tenpai: [bool;4]) -> ScoreDelta` where `pub struct ScoreDelta { pub delta: [i64;4], pub deposits_taken: i64 }`. Pao per 09 §9 (including the [해석] split).

**Tests:**
- `atamahane_first_seat_wins`: discarder seat 0, ron claims by seats 2 and 3 → only seat 2 wins and takes all deposits; seat 3 gets nothing.
- `winner_takes_deposits` (3 sticks → +3,000,000).
- Noten: 1 tenpai `[+3_000_000, -1M, -1M, -1M]`; 2 tenpai ±1,500,000; 3 tenpai noten −3,000,000; 0/4 tenpai all zero.
- Pao tsumo (09 §9 example): dealer seat 0, seat 1 tsumo daisangen + 3 yakuhai = 16 han 40 fu, pao seat 2 → deltas seat0 −18,350,100, seat2 −14,418,000, seat3 −9,175,100, seat1 = sum of those.
- `pao_ron_by_other_splits_half` (single yakuman, no extra han: each pays half of the ron amount, rounded up to 100).
- `pao_suukantsu_only_on_daiminkan`.

Commit `feat(engine): settlement and pao`.

### Task 11: Game progression and final result

**Files:** Create `engine/src/game.rs`.

**Produces:** `pub struct Game` (`Clone`) with `Game::new(rules: Rules, seed: u64) -> Game`, `legal_actions(seat)`, `apply(seat, Action) -> Result<Vec<Event>, ActionError>`, `scores() -> [i64;4]`, `deposits() -> i64`, `honba() -> u32`, `round_label() -> (TileKind /*wind*/, u8 /*1..4*/)`, `result() -> Option<GameResult>`. `pub struct GameResult { pub final_scores: [i64;4], pub ranks: [u8;4], pub placement_points: [f64;4] }`.

Rules: 09 §1, §11, §12. Dealer keeps on win or tenpai; honba +1 on renchan or draw, 0 when a child wins. No agari-yame. Hanchan ends after South 4, tonpuu after East 4. Leftover deposits to 1st. Ties → closer to the first dealer (seat 0).

**Tests:** `dealer_renchan_on_tenpai_draw`; `child_win_resets_honba`; `tonpuu_ends_after_east4`; `hanchan_no_west`; `all_last_dealer_win_continues`; `placement_points` ([40M,30M,20M,10M] → [60, 20, −20, −60]); `tie_goes_to_seat_closer_to_first_dealer`; `leftover_deposits_to_first`.

Commit `feat(engine): game progression and final result`.

### Task 12: Player view and random-play test

**Files:** Create `engine/src/view.rs`, `engine/tests/random_play.rs`.

**Produces:** `pub fn view(&self, seat: Seat) -> PlayerView` on `Game`. `PlayerView { seat, my_hand: Vec<TileId>, my_draw: Option<TileId>, others_hand_sizes: [u8;4], melds: [Vec<Meld>;4], rivers: [Vec<RiverTile>;4], riichi: [bool;4], dora_indicators, scores, deposits, honba, round, wall_remaining, legal_actions }`. Never contains other players' concealed tiles, the wall, or ura indicators (until revealed in a `Win` event). Events are filtered the same way: `Game::events_for(seat, &[Event]) -> Vec<Event>` hides other seats' drawn tiles.

**Tests:** `view_hides_other_hands` (serialize the view to JSON, assert none of the other seats' concealed tile ids appear); `tsumogiri_flag_in_river`; random play with `proptest` (200 seeds, each step picks a uniformly random legal action from any seat that has one, `Pass` included): every game ends with `result().is_some()` within 20,000 actions, no panic, and after every action `scores().iter().sum::<i64>() + deposits() == 100_000_000`; same seed + same choices → identical event log.

Commit `test(engine): player views and random play`.

## Done when

`python tools/check.py` passes, including every test above, and the report lists each 09 rule section with the test names covering it.
