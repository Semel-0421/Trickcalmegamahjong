# M6 Ability System Core Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking. Builder: **Cursor** (via Orca). One commit per task, report in `.superpowers/sdd/07_m6-ability-core/task-N-report.md`.

**Goal:** The engine runs apostle abilities: SP gauge, per-game limits, hooks at every trigger point, simultaneous-trigger order, seals, personality payment multipliers, and 10 representative apostles (one per race + 2 extra Eldain) fully working, played by bots in simulation and visible in the web UI.

**Architecture:** All ability logic lives in `engine/src/ability/`. Metadata (name, trigger, limit, kind, personality, eldain) comes from `data/abilities.csv` via `include_str!` — the parser moves from `bot::ability` into `engine::ability::meta` (bot re-exports it). Each implemented apostle is one file implementing `trait Ability`; a registry maps apostle name → implementation. The round calls hooks at fixed points; hook results modify state, legal actions or the score through a small set of typed effects, never by reaching into unrelated state. Ability randomness uses the reserved `"ability"` RNG stream (`round_rng(seed, "ability", round_index)`), so the base wall order is unchanged.

**Tech Stack:** Rust (engine, bot, sim, protocol, server), TypeScript client (DOM HUD only).

**Spec:** `docs/design/02_능력시스템.md`, `docs/design/01_대국규칙.md` §2 (score order) and §5 (personality), `docs/design/08_기술설계.md` §3.3–4, `docs/design/10_참고분석.md` §1.3 and §3, `data/abilities.csv`, `docs/plans/03_m2-bot-sim.md` Task 4 (bot ability framework), `docs/plans/06_m5-lobby.md` (apostle choice stored on the game).

## Decisions made in this plan (recorded in 05_결정기록 by Task 1)

1. **Reactive vs. active.** Abilities whose trigger is `임의` or `내 차례` (or "… 임의") are **active**: offered as `Action::UseAbility { target: Option<Seat>, choice: Option<u8> }` when the condition holds. All other triggers (첫 쯔모, 리치 시, 퐁/울 때, 깡 할 때, 화료/론/쯔모 시, 방총 시, 상대가 울 때, 패를 버릴 때) are **reactive**: they fire automatically when SP is full, uses remain and the condition holds. (Whether players may switch reactive abilities off is left to M8 playtests.)
2. **SP placeholder values** (tuned in M8): `sp_max = 100`, `+10` per own draw (rinshan included), full SP is spent to 0 on use; SP carries over between rounds. Values live in `AbilityConfig` inside `Rules`.
3. **Ability tables:** `Rules.abilities: bool` — `false` = plain table (no SP, no hooks, M4 behaviour). Default `true` only when every seat has an apostle (server); engine tests set it explicitly.
4. **Personality multiplier** (01 §5) applies to the hand's payment **after** honba han (order step 6), excluding riichi sticks; per payer on tsumo; each multiplied payment is rounded up to 100. Pao portions are multiplied by the same winner/payer relation.
5. **Simultaneous triggers:** dealer first, then counter-clockwise seat order (02 §5).
6. **Seals** ("능력 봉인 N순"): a sealed seat's abilities neither fire nor are offered; "N순" counts the sealed seat's own draws.

## Representative apostles (all others: metadata only, no effect yet — M7)

| Race | Apostle | Trigger → effect (from CSV) | Hook / kind |
|---|---|---|---|
| 요정 | 슈팡 | 방총 시, 손패에 슌쯔 2개 이상 → 지불 −2판 | `on_deal_in` 방어 |
| 수인 | 코미 | 한 국 세 번째 울기 → 이번 국 화료 +2판 | `on_call` → `on_score` 가산 |
| 엘프 | 칸나 | 리치 시 → 이 리치로 화료하면 리치 4판 | `on_riichi` → `on_score` 치환 |
| 정령 | 라이카 | 일색 손패일 때 임의 → 상대 1명 능력 3순 봉인 | active 봉인 |
| 유령 | 레테 | 임의 → 내 강의 패 1장 기록 삭제(후리텐 해제) | active 후리텐 |
| 용족 | 다야(퓨어샤인) | 첫 쯔모 → 이번 국 내 백을 도라 취급 | `on_hand_start` 도라 |
| 마녀 | 벨리타 | 화료 시 → 멘젠 +2판, 1위면 +3판 | `on_score` 가산 |
| 미스틱 (엘다인) | 요미 | 리치 시 → 리치 후 쯔모기리는 뒷면(론 당하면 공개), 리치 후 첫 쯔모 3장 중 1장 선택 | `on_riichi`, view filter, wall choice |
| 엘다인 | 이드 | 패산 8장 이하일 때 → 해저패가 내 쯔모가 되도록 1장을 왕패로; 해저·하저 4판 | wall 조작, 치환 |
| 엘다인 | 에피카 | 한 국 세 번째 울기 → 3순 동안 내 화료패 확률 상승 | 확률 (ability RNG) |

"확률 상승" (에피카) = on each of the next 3 own draws, with probability 1/3 (from the ability stream) swap the next live-wall tile with the nearest tile ahead that is one of the seat's winning tiles, if any. The swap is logged as an event visible only to the server log (not to players).

## Global Constraints

- Score order stays 01 §2: yaku (incl. replacement) → dora (incl. ability dora) → ability bonus han → honba han → points → personality.
- `Ability` implementations may only return typed effects (`Effect::{AddHan(u32), ReplaceYakuHan(Yaku, u32), ReducePaymentHan(u32), ExtraDoraKind(TileKind), Seal{seat, draws}, EraseRiverTile(TileId), HideDiscards, WallChoice(u8), MoveTileToDeadWall(TileId), OddsBoost{draws}}`) or new legal actions; the round applies them.
- Every ability use emits `Event::AbilityUsed { seat, apostle, ability, target: Option<Seat> }` (public) — except hidden effects whose own rule says otherwise (요미's discards stay face down).
- `PlayerView` gains `sp: [u8; 4]`, `uses_left: [Option<u8>; 4]`, `effects: Vec<VisibleEffect>`; 요미's face-down discards appear as `RiverTile { tile: None /* hidden */, .. }` to other seats until revealed. Protocol types regenerate.
- Bots use `bot::ability::should_use` for active abilities (reactive ones are automatic).
- Determinism: same seed + same apostles + same actions → same events.
- Do not change non-ability rules. Do not implement apostles outside the table.
- Client work is limited to the DOM HUD and must not touch `client/src/scene/` (the 3D table is another session's work).

## Review Focus

1. Ability off (`Rules.abilities = false`) reproduces M4 games exactly: the random-play test and a fixed-seed event log comparison with the pre-M6 engine (Task 2).
2. Two reactive abilities on the same event (e.g. two 코미 seats calling): dealer-first order, both apply (Task 2 test).
3. Score order with ability han, honba and personality together: one hand-computed example per representative that adds han (Tasks 4–5).
4. 요미 face-down discards never leak to other seats' views or events before reveal, and are revealed when ronned (Task 5 test).
5. SP/limit edge cases: limit reached → never offered; sealed seat → reactive abilities do not fire; SP not spent when an ability is refused (Task 2/4 tests).

---

### Task 1: Metadata in engine, seat apostles, rules flag, decisions

**Files:** create `engine/src/ability/{mod,meta}.rs`; move parser from `bot/src/ability.rs` (bot re-exports `engine::ability::meta::*`); `engine/src/{rules,game}.rs`; `docs/design/05_결정기록.md` (append the six decisions above).

**Produces:** `SeatApostle { apostle: String, personality: Personality }` (engine type; protocol maps to it), `Game::new_with_apostles(rules, seed, [Option<SeatApostle>; 4])` (`Game::new` keeps working = no apostles), `Rules { abilities: bool, ability: AbilityConfig { sp_max: u8, sp_per_draw: u8 } }`, `meta::by_name(&str) -> Option<&'static AbilityMeta>`, `ActivationKind { Active, Reactive }` derived from the trigger text (rule: contains `임의` or starts with `내 차례` → Active).

**Tests (first):** `meta_137_and_same_as_before` (bot tests still pass), `activation_kind_examples` (라이카 Active, 레테 Active, 슈팡 Reactive, 다야(퓨어샤인) Reactive), `game_new_without_apostles_unchanged`.

Commit `feat(engine): ability metadata and seat apostles`.

### Task 2: SP, limits, hooks, ordering, seals

**Files:** `engine/src/ability/{state,hooks,registry}.rs`, `engine/src/{round,action,event,view}.rs`.

**Produces:** `trait Ability { fn name(&self) -> &'static str; fn on_hand_start(..), on_draw(..), on_discard(..), on_call(..), on_opponent_call(..), on_riichi(..), on_win_check(..), on_score(..), on_deal_in(..), on_hand_end(..) -> Vec<Effect> }` (default no-op), `fn active_option(&self, ctx) -> Option<UseOption>`, registry `fn implementation(apostle: &str) -> Option<&'static dyn Ability>`. Per-seat `AbilityState { sp, uses_left, sealed_draws, round_flags }`. `Action::UseAbility{target, choice}`, `Event::AbilityUsed{..}`, `Event::SpChanged` (not needed if in view). View fields as in Global Constraints.

**Tests (first):** `abilities_off_identical_log` (fixed seeds, compare event logs to a fixture recorded before the change); `sp_fills_after_10_draws`; `use_spends_sp_and_limit`; `limit_reached_not_offered`; `sealed_seat_no_fire_no_offer`; `simultaneous_dealer_first` (test-only dummy abilities); `random_play_with_dummy_abilities` (proptest still conserves points).

Commit `feat(engine): ability state, hooks and ordering`.

### Task 3: Personality multiplier

**Files:** `engine/src/settle.rs` (+ tests), `engine/src/ability/personality.rs`.

**Produces:** `fn multiplier(winner: Personality, payer: Personality) -> (u32 /*num*/, u32 /*den*/)` = 12/10, 9/10 or 1/1 per 01 §5; applied per payment after rounding the base payment, then rounded up to 100 again; deposits untouched; pao portion uses the winner/pao-payer relation. Only when `Rules.abilities` is true and both seats have apostles.

**Tests (first):** `cycle_pure_cool_mad` (6 pairs), `cheerful_gloomy_both_ways`, `same_personality_one`, `tsumo_per_payer` (child winner 순수, 1 han 30 fu tsumo, base payments dealer 500 / children 300 / 300; dealer 냉정 ×1.2 → 600, child 광기 ×0.9 → 270 → 300, child 순수 ×1.0 → 300), `deposits_not_multiplied`, `resonance_uses_chosen_personality`.

Commit `feat(engine): personality payment multiplier`.

### Task 4: Representatives A — 슈팡, 코미, 칸나, 다야(퓨어샤인), 벨리타

**Files:** `engine/src/ability/apostles/{shupang,komi,kanna,daya_pureshine,belita}.rs` (ASCII file names), registry.

For each: one test where the condition holds (exact han/points), one where it does not, one where SP is not full. Score-order example per apostle with honba 1.

Commit `feat(engine): representative abilities A`.

### Task 5: Representatives B — 라이카, 레테, 요미, 이드, 에피카

**Files:** `engine/src/ability/apostles/{raika,rete,yomi,ide,epica}.rs`, view filtering for hidden discards, wall choice action (`UseAbility{choice}` for 요미's 3-tile pick).

**Tests (first):** 라이카 seals target for 3 of its draws; 레테 erase removes furiten for that tile only; 요미 hidden discards hidden in other views/events, revealed on ron, choice among next 3 tiles puts the chosen tile as draw and keeps the other two in order; 이드 haitei becomes own draw, haitei/houtei counted as 4 han; 에피카 swaps happen only from the ability RNG stream (same seed same swaps; base wall unchanged when 에피카 absent); each with condition not met / SP not full.

Commit `feat(engine): representative abilities B`.

### Task 6: Wiring — protocol, server, bot, sim, HUD

**Files:** `protocol` (regenerate TS), `server/src/play.rs` (pass M5 seat apostles into `Game::new_with_apostles`, `Rules.abilities = true`), `bot/src/decide/` (active abilities via `should_use` with `AbilityContext` built from the view; target = highest-scoring opponent; 요미 choice = tile that lowers shanten most), `sim` (`--apostles random-representatives|none`, report ability uses and average han gained per apostle), client DOM HUD in `client/src/ui/` only (SP bar per seat, uses left, ability button with target picker when `UseAbility` is legal, text cut-in "◯◯ 능력 발동!" for 1.5 s, face-down river tiles).

**Tests (first):** server `game_starts_with_chosen_apostles`; bot `uses_active_when_should_use`; sim `representatives_2000_games_no_errors` (release run recorded in report, debug test runs 50); client `hud_shows_sp_and_uses`, `ability_button_with_target_picker`, `cutin_shown_on_ability_used`, `hidden_river_tile_rendered_as_back`.

- [ ] Release sim: `cargo run -p sim --release -- --games 2000 --length hanchan --apostles random-representatives` → 0 errors; put per-apostle use counts and win rates in the report.
- [ ] Browser check with `python tools/dev.py`: choose 요미 and play until an ability fires; record what was seen.

Commit `feat: ability wiring for server, bot, sim and HUD`.

## Done when

`python tools/check.py` prints OK, the 2,000-game representative simulation has 0 errors, and the browser check shows an ability firing.
