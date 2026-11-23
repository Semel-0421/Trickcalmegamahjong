# 14 ability v2 pilot - report

Branch `Semel-0421/ability-v2-pilot` (from master b93c08a). Nothing pushed or merged.

## What was built
- `data/abilities_v2.csv`: 21 rows (사도, 패시브조건, 패시브효과, 액티브조건, 액티브효과, 액티브제한), exactly the confirmed table. `data/abilities.csv` untouched.
- `Rules.ability_version: V1|V2` (`#[serde(default)]`). **`Rules::default()` stays V1** so the 500+ M7 tests keep their meaning; server rooms and `sim --apostles pilot-v2` set V2. Only the 21 pilot apostles switch; the other 116 always play v1.
- `engine/src/ability/v2.rs`: one `Ability` impl table for the 21. Passive = `on_score` returns `AddHan(n)`; the round applies it at the win (`fire_v2`, Hook::Score) in the existing "능력 가산" step (`mods.bonus_han`), no SP, no use. Active = `active_option`/`on_use`, SP 100 and the CSV limit, A8 (no effect -> not offered, nothing spent). Stacks are gone for v2 seats (v1 stack accrual gated off).
- New effects: `DianaSwap` (no han, no stacks), `ImmunityFor{draws}` (비비(신성) 3 draws, expires), `OddsGoal::Kind` (다야 -> 백, existing B7 mechanism). Reused: odds B7, wall choice/reserve, call/ron block, dead-wall ops, LoadDraw, river exchange, silver indicator, indicator swap, FreezeWaits.
- R1: `Action::RiichiAbility(tile)` (riichi + 리뉴아 active in one action; spends SP/use, forbids calls from the riichi discard on, offers the designation pick). New `PromptKind::RiichiAbility`.
- R4 (이드 haitei only), R5 (시온's erased river tiles still count for furiten: `mods.erased`), R6 (아야 freeze still allows tsumo on the frozen tile; v1 Aya unchanged), R7, R8 (우이(기억) only swaps with open rinshan tiles), R9 (다야 백 han separate from table dora), R10 (ankan clears ippatsu as usual; no change needed) applied.
- `hand_waits` now excludes the drawn tile on a 14-tile turn (needed for 아야's freeze when used on her turn).
- Client (minimal): `abilityPrompt.ts` shows the riichi+ability tile picker; generated `Action.ts` and `PromptKind.ts` regenerated (the check.py drift step requires it). No other client file touched.
- Bot: actives go through the existing `should_use` path; riichi picks `RiichiAbility` when offered; 비비's free swap only after her active. Sim: `--apostles pilot-v2`, per-apostle table (sorted by average rank).

## Tests
- engine lib 557 tests (was 495): new `v2_tests.rs` (helpers, 클로에, selection/limits, determinism), `v2_passive_tests_a.rs` / `_b.rs` (Haiku-written, reviewed: met + not-met with exact han difference for the other 20), `v2_active_tests.rs` (usable + A8 not-usable for all 21 incl. 벨라 and 리뉴아 riichi+ability; leak tests: 비비 dead-wall note visible only to her, 요미 face-down discard shows FACE_DOWN_TILE to others; 아야 R6; 시온 R5). Existing determinism/random_play tests stay green.
- bot: `hundred_random_pilot_v2_games_never_get_an_illegal_bot_action` (100 seeded games, random pilot apostles): 0 illegal actions. Actives seen for every apostle except 이드 and 티그(영웅) (very narrow windows, see questions).
- `python tools/check.py`: OK before each commit.

## Sim: `sim --apostles pilot-v2 --games 2000 --seed 1 --length hanchan` -> 0 errors (second run seed 100001 also 0 errors)
Columns: games played, mean placement points, mean rank, win rate per hand, average han added per win (ability han beyond yaku+dora+honba, i.e. passive), actives used. Full outputs: `sim_seed1.txt`, `sim_seed100001.txt` in this folder.

Seed 1:
```
아야               416판    3.40 평균순위 2.35 화료율 24.0% 가산판 0.77 사용 717
  티그(영웅)           391판    2.15 평균순위 2.41 화료율 22.5% 가산판 0.00 사용 19
  디아나(왕년)          376판    5.89 평균순위 2.42 화료율 24.3% 가산판 0.00 사용 346
  시온 더 다크불릿        388판    1.51 평균순위 2.43 화료율 23.0% 가산판 0.00 사용 1164
  비비(신성)           353판    0.22 평균순위 2.45 화료율 23.1% 가산판 0.75 사용 335
  벨라               404판    0.70 평균순위 2.47 화료율 24.5% 가산판 0.05 사용 404
  에피카              401판    0.58 평균순위 2.47 화료율 24.5% 가산판 0.00 사용 401
  실비아              369판    1.34 평균순위 2.48 화료율 22.3% 가산판 0.06 사용 738
  요미               379판    2.07 평균순위 2.49 화료율 23.3% 가산판 0.26 사용 659
  다야(퓨어샤인)         349판   -0.22 평균순위 2.51 화료율 22.4% 가산판 0.22 사용 482
  우로스              372판   -3.25 평균순위 2.52 화료율 23.9% 가산판 0.00 사용 284
  죠안               370판    2.33 평균순위 2.52 화료율 22.6% 가산판 0.03 사용 403
  리뉴아              381판   -0.32 평균순위 2.52 화료율 23.8% 가산판 0.70 사용 378
  비비               400판   -1.70 평균순위 2.52 화료율 23.1% 가산판 0.07 사용 400
  이드               368판   -0.65 평균순위 2.52 화료율 22.2% 가산판 0.01 사용 0
  우이               396판    0.04 평균순위 2.53 화료율 24.1% 가산판 0.01 사용 792
  에르핀(왕도)          404판   -1.32 평균순위 2.56 화료율 22.7% 가산판 0.03 사용 404
  네르(빡침)           350판   -4.76 평균순위 2.58 화료율 24.3% 가산판 0.07 사용 700
  란                382판   -3.34 평균순위 2.59 화료율 22.6% 가산판 0.07 사용 764
  클로에              365판   -2.44 평균순위 2.60 화료율 23.2% 가산판 0.79 사용 365
  우이(기억)           386판   -2.87 평균순위 2.61 화료율 23.8% 가산판 0.00 사용 1156
```

Seed 100001:
```
아야               381판    3.88 평균순위 2.31 화료율 24.3% 가산판 0.76 사용 648
  클로에              390판    3.31 평균순위 2.36 화료율 24.5% 가산판 0.77 사용 390
  우이(기억)           384판    2.83 평균순위 2.39 화료율 23.9% 가산판 0.00 사용 1150
  에피카              396판    1.74 평균순위 2.42 화료율 24.1% 가산판 0.00 사용 393
  비비               408판 -525.32 평균순위 2.43 화료율 23.1% 가산판 0.07 사용 408
  죠안               391판    1.31 평균순위 2.45 화료율 23.1% 가산판 0.04 사용 460
  시온 더 다크불릿        396판    0.65 평균순위 2.46 화료율 23.7% 가산판 0.00 사용 1188
  란                376판    1.26 평균순위 2.47 화료율 23.4% 가산판 0.07 사용 752
  리뉴아              389판    0.26 평균순위 2.49 화료율 21.7% 가산판 0.70 사용 384
  네르(빡침)           365판   -0.16 평균순위 2.49 화료율 24.5% 가산판 0.07 사용 730
  요미               395판   -1.51 평균순위 2.49 화료율 23.4% 가산판 0.24 사용 723
  우로스              387판   -0.18 평균순위 2.50 화료율 23.4% 가산판 0.00 사용 295
  비비(신성)           380판   -0.12 평균순위 2.51 화료율 23.0% 가산판 0.76 사용 364
  디아나(왕년)          389판  551.29 평균순위 2.53 화료율 22.1% 가산판 0.00 사용 355
  이드               372판   -0.45 평균순위 2.55 화료율 23.1% 가산판 0.01 사용 0
  티그(영웅)           387판   -2.01 평균순위 2.58 화료율 23.2% 가산판 0.01 사용 19
  우이               356판   -2.34 평균순위 2.58 화료율 24.0% 가산판 0.00 사용 712
  벨라               350판   -2.52 평균순위 2.60 화료율 23.8% 가산판 0.05 사용 350
  다야(퓨어샤인)         362판   -0.37 평균순위 2.63 화료율 22.8% 가산판 0.26 사용 476
  에르핀(왕도)          378판   -3.23 평균순위 2.63 화료율 22.6% 가산판 0.01 사용 376
  실비아              368판   -3.31 평균순위 2.65 화료율 22.7% 가산판 0.05 사용 736
```
Reading: with ~370 games per apostle the standard error of mean rank is ~0.06, so differences below ~0.15 are noise. Persistent: 아야 is best in both runs (2.35, 2.31; menzen riichi +1 fires on almost every bot win). Placement-point means are unusable in aotenjou: one 28-han game moved a seat by +-214,000 points (seed 101133 puts 디아나 at +551 and 비비 at -525 in the means); use mean rank. 이드 never uses its active (0 uses) and 티그(영웅) only ~19 times in 2000 games. Average added han per win is high for 아야/비비(신성)/클로에/리뉴아 (~0.7-0.8: riichi/ippatsu/shuntsu conditions are common) and about 0 for 에피카/디아나/우로스/시온/우이(기억) (3-meld or exact-tile conditions are rare for these bots).

## Open questions (spec silent; nothing guessed beyond the note)
1. 네르(빡침) passive wording "직전 국에 나에게 방총시킨 상대" is ambiguous. Implemented the v1 meaning: ron from the player who won off her last round. Confirm.
2. 티그(영웅) +4 threshold: v2 says "내 점수 500만 이하" (winner's own score); v1 used the payer's. Implemented the winner's own score (<= 5,000,000).
3. 이드 active window: moving one tile to the dead wall only fixes parity when exactly 5 live tiles remain (mid-turn). With "8장 이하" as written it is almost never usable (0 uses in sim). Options: arm it and resolve at her next draw, or allow moving 1-3 tiles. Needs a decision.
4. Does a seal (봉인) block passives? Implemented: yes (as in M7, seals block all ability effects). Alternative: passives ignore seals.
5. No UI event is emitted when a passive adds han (only the win result shows it). A "패시브 발동" notice needs a new Event/log line (client work). Not added.
6. A8 for 죠안/우이(기억) offers the button only when the wanted tile exists in the next 3 live tiles / open dead wall, which leaks that fact via `legal_actions` (same as M7's 우이(기억)). Alternative: always offer and allow a no-effect spend (breaks A8).
7. 에피카/디아나/우로스 count "울기" as open melds (a kakan upgrade does not add a call).
8. 실비아: a second use in the same round reveals another slot but only the last silver slot gets her double count.
9. Aotenjou outliers make M8 balance on mean placement points meaningless; use rank or median.
10. `Rules::default()` is V1; the room default (V2) is set in `server/src/play.rs`. Is a lobby toggle wanted?
11. The C: drive filled during the run; builds used `CARGO_TARGET_DIR=D:/cargo-target/ability-v2-pilot`.

## User decisions applied (2026-11-20)
1. 이드: active offered whenever live wall <= 8 and at least one tile must move (`live % 4 != 0`, `Effect::MoveBackToDead(live % 4)`), so the haitei tile becomes her draw. Already-hers (8 left) and >8 are not offered. Tests: 1, 2 and 3 tiles moved, 8 and 9 left not offered.
2. 죠안 / 우이(기억): offered on SP, limit, hand condition and `live >= 4` only. If the wanted tile is not there the use resolves as `Effect::NoEffect`, spending SP and the use (A8 exception). Leak test `legal_actions_do_not_depend_on_hidden_wall_contents` compares legal actions for two different hidden walls and dead walls.
3. 실비아: `mods.silver` is now a list; each use adds its own slot, and both the passive and the v1 double count sum over all of her slots. Tests: second use adds a new slot, passive counts every slot (+4 in the two-slot case).
4. Passive-han notice deferred to the ability-card UI work. Accepted: 네르 reading, 티그 own score, seals block passives, kakan is not a call, no lobby toggle.
