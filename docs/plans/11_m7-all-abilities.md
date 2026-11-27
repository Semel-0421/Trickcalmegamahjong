# M7 All 137 Abilities Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax. Builder: **Cursor** (Orca worktree `m7-all-abilities`). One commit per task, report in `.superpowers/sdd/11_m7-all-abilities/task-N-report.md`.

**Status:** Complete (tasks 1–8; 2,000 random-apostle games with 0 errors; reports under `.superpowers/sdd/11_m7-all-abilities/`).

**Goal:** Every apostle in `data/abilities.csv` (137) has a working ability in the engine with at least one "condition met" and one "condition not met" test, the special views work for all of them, bots can use every active ability, and 2,000 simulated games with random apostles finish with 0 errors.

**Architecture:** Extend the M6 ability core (`engine/src/ability/`: `hooks.rs` trait `Ability` + `Effect`, `registry.rs`, `state.rs`, `apostles/*.rs`) bundle by bundle, following `docs/design/11_능력구현분류.md` §1–2 (which apostle needs which hook, effect, state, view). New capabilities are added as new `Effect` variants, new hook context fields or new per-seat state — always with a test that pins the shared mechanism before the apostles that use it. Apostle files stay one-per-apostle with ASCII names (romanized, e.g. `ricotta.rs`, `sion_dark_bullet.rs`).

**Tech Stack:** Rust engine/bot/sim/protocol/server, TypeScript client (ability prompt UI only).

**Spec (authoritative order):** `docs/design/12_M7_규칙질문.md` (confirmed answers A1–A14, B1–B28; rule text = the "추천" column) → `data/abilities.csv` (effect text) → `docs/design/02_능력시스템.md` → `docs/design/01_대국규칙.md` §2 (score order) → `docs/design/09_구현규칙.md`. Classification: `docs/design/11_능력구현분류.md`. M6 plan and reports: `docs/plans/07_m6-ability-core.md`, `.superpowers/sdd/07_m6-ability-core/`.

## Global Constraints

- Score order (01 §2 + A13): yaku (incl. replacement) → dora (incl. ability dora) → ability bonus han → honba han → points → **payment adjustments (reduction already applied as han; halving, extra payer, fixed transfers here)** → personality multiplier; round up to 100 at the end of each step.
- Randomness only from the `"ability"` RNG stream; the base wall order of a seed must not change when no wall/odds ability fires.
- "Odds up" abilities use one mechanism (B7): for N own draws, with probability 1/3 swap the next live-wall tile with the nearest matching tile ahead.
- Reactive vs active: M6 rule (trigger contains `임의` or starts with `내 차례` → active), except B1 (죠안 is reactive at turn start).
- No effect, no cost (A8); nullified use still costs (A9).
- Never leak hidden information: each new view rule has a test that serializes other seats' views and finds no hidden tile id / hidden value.
- Rules not answered by the spec chain: stop and write the question in the task report.
- Do not change non-ability rules. Do not touch `client/src/scene/**`, `client/src/overlay/**`, art folders or `asset-work/`. Client work is limited to a new `client/src/ui/abilityPrompt.ts` (+ test) and the minimal wiring in `client/src/ui/table.ts` (one clearly marked section; other sessions edit this file too — merge master before committing).
- Bots: active abilities go through `bot::ability::should_use`; target/choice rules per task.

## Review Focus

1. Simulation with all 137 apostles at random: 0 panics, 0 conservation errors, 0 stuck games (Task 8).
2. Hidden-information views (요미, 에스피, 바롱, 셰이디, 리스티, 롤렛, 아네트 prediction) never leak to other seats or bots (Task 6 tests).
3. Wall manipulation keeps 136 tiles, 14 dead-wall tiles and the haitei position consistent after every effect (Task 5 property test).
4. Payment adjustments keep point conservation exact including rounding (Task 2 property test).
5. Determinism: same seed + same apostles + same actions → same event log (every task's tests keep the M6 determinism test green).

---

### Task 1: Bundle 1 — the 79 apostles covered by M6 effects

**Files:** `engine/src/ability/apostles/*.rs` (one per apostle), `registry.rs`, shared condition helpers in `engine/src/ability/cond.rs` (yaku family checks per A10, meld counts per A11, hand dora per A12, rank per A1, turn counting per A2/A3).

Apostles: the `AddHan`, `Seal`, `ReplaceYakuHan`, `ReducePaymentHan`, `EraseRiverTile`, `ExtraDoraKind` lists in 11 §1 (M6 representatives already done). Per apostle: `<name>_condition_met` and `<name>_condition_not_met` tests with exact han/points where scoring changes. Helpers get their own unit tests first (A1 tie order, A2 own-draw counting, A10 family list, A11/A12 counting).

Split into commits by effect type if large (each commit green), one report.

### Task 2: Score context and payment adjustments

**Files:** `engine/src/ability/hooks.rs` (score context: winner, payer list, per-payer amounts, ippatsu window, rank-before-bonus snapshot), `engine/src/settle.rs` (payment-adjustment step per A13), new effects (`HalvePayment`, `ExtraPayerHan{seat, han}`, `FixedTransfer{from, to, points}`, `StorePayment`, `ReduceOpponentHan{seat, han}`, `DisableDora{seat}`, `ExtendIppatsu`).

Apostles: 네르, 샤샤, 비비 (dora part), 페스타 (score branches), 바리에 (B14), 마요, 카렌, 미로, 이드(재활) (B13), 아일라, 앨리스 (score branches), 시스트.

Tests: per apostle met/not met; property test: random hands × each payment effect → conservation exact.

### Task 3: Resources, persistent state and ability control

**Files:** `engine/src/ability/state.rs` (stacks with lifetime per A6/A7, per-game history, stored amounts, predictions), new effects (`ChangeSp{seat, delta|half}`, `TransferSp`, `NullifyNext{seat}`, `Immunity`, `ClearDebuffs`, `CopyAbility{from}`, `RiichiWithoutDeposit`, `HiddenRiichi`).

Apostles: 캬롯, 시저, 스피키, 클로에 (stack part), 우이(기억) (stack part), 시온 더 다크불릿 (stack part), 마요(멋짐), 코페, 쥬비, 제이드, 네르(빡침) (record part), 헤일리(멀쩡), 피라, 아네트 (B4), 레비(졸업), 스키아 (A9), 비비(신성) (B20), 아멜리아(R41) (B20), 슈로 (B21), 포셔 (B18), 롤렛 (B19, engine state only; view in Task 6).

Tests: per apostle; stack carry-over across rounds per CSV; copy uses its own limit.

### Task 4: Action and judgement changes

**Files:** `engine/src/round.rs` legal-action generation and call resolution (one hook point each: `on_legal_calls`, `on_call_resolution`, `on_win_check` furiten exceptions), new effects (`ForbidCalls{seat|all, draws}`, `AllowChiFromAny`, `InterceptCall`, `TreatPonAsConcealed` (B15), `FuritenException{tile|from_seat}`, `ForbidRonOnMyDiscard{draws}`).

Apostles: 디아나(왕년) (no calls after), 우로스 (opponents cannot call or ron my discards for 3 of my draws, A2), 리뉴아 (no calls one go-around, A3), 아야 (frozen tile forced tsumogiri), 티그, 모모, 베니(베니), 그윈 (B16), 림(혼돈) (B17), 스피키(메이드), 에스피 (B25), 셀리네 (B2, B17), 프리클, 롤렛 (legality part).

Tests: per apostle; server-side: an action made illegal by an ability is rejected by `Game::apply` and absent from `legal_actions`.

### Task 5: Wall — odds, live-wall order, dead wall and reservations

**Files:** `engine/src/wall.rs` (reserve/pull/cycle/swap operations with invariants), `engine/src/ability/odds.rs` (generalized from 에피카 per B7), new effects (`PullToNextDraw{tile}`, `ChooseFromNext{n}` (exists as WallChoice; generalize), `CycleFront`, `ReserveDraw{draw_index, tile}`, `SwapDeadWall{slot}`, `AddDoraIndicator{private_double}` (B9 slots)).

Apostles: 클로에, 네르(빡침), 에르핀(왕도), 티그(영웅), 우이 (odds); 죠안 (B1), 란, 우로스 (cycle), 리뉴아 (designate ippatsu draw); 우이(기억), 시온 더 다크불릿 (B8), 벨라 (B8), 비비 (B9), 실비아 (B9), 아야.

Tests: per apostle; **property test**: random sequences of wall effects keep 136 tiles, dead wall 14, haitei index consistent, and no tile duplicated or lost; base wall unchanged when no effect fires.

### Task 6: Views, choices and random branches

**Files:** `engine/src/view.rs` (per-seat filters), `protocol` (new `VisibleEffect` variants, `UseAbility` choice payloads if needed; regenerate TS), `engine/src/ability/branch.rs` (B22), `client/src/ui/abilityPrompt.ts` (+ test) and a marked section in `client/src/ui/table.ts`.

Apostles/features: 리스티 (own seat only), 오팔 (all, B23), 셰이디 (river permutation + hints hidden, B27), 셰이디(역전) (branches B22), 바롱 (one disguise for all, B26), 에스피 (face-down until flip), 스피키(메이드) (clear river view, B27), 롤렛 (hidden riichi view), 란·스패럿 marks public, 아네트 prediction private (B28), 페스타, 앨리스 (branches public, B22), plus choice prompts for reactive abilities that need a target/tile (란, 우로스, 리뉴아, 벨라, 비비, 셀리네).

Tests: leak tests per hidden feature (serialize other seats' views/events); reconnect gets the same filtered view; client: prompt renders choices from `legal_actions` and sends exactly one `UseAbility`.

### Task 7: Bots for every active ability

**Files:** `bot/src/ability.rs`, `bot/src/decide/`.

For each active ability: build `AbilityContext` from the view, choose target (highest threat opponent; for "1위" abilities the leader per A1), choose tile (lowest shanten after), and respect A8 (do not use when the effect would be empty). Tests: one per ability kind that bots use it when `should_use` is true and never return an illegal action (100 seeded games, random apostles).

### Task 8: Full simulation and report

- [ ] `sim --apostles random-all` mode (each seat a uniformly random apostle from all 137; 공명 random personality).
- [ ] Release run: 2,000 hanchan games → 0 errors. Report per-apostle: games, uses, average han added, win rate, average placement points (input for M8).
- [ ] Test coverage table in the report: each of the 137 apostles with its met/not-met test names.
- [ ] `python tools/check.py` OK.

## Done when

All 137 apostles registered (a test asserts `registry::implementation(name)` exists for every CSV row), every task's tests pass, the 2,000-game simulation has 0 errors, and `python tools/check.py` prints OK.
