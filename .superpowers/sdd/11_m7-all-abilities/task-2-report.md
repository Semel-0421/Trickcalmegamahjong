# Task 2 report: score context and payment adjustments

## Result
- Starting HEAD: `b48c7a82ce42174585ac7c355b87b742933a223f`
- Final HEAD: the commit that adds this report. Its parent is `b48c7a82ce42174585ac7c355b87b742933a223f`.
- Engine library tests: `cargo test -p engine --lib` → 363 passed, 0 failed.
- Target directory: `C:\Users\Administrator\orca\target\m7-all-abilities-task2` (`CARGO_TARGET_DIR`). The repo `target/` directory was not used.

## Commands
```
$env:CARGO_TARGET_DIR = "C:\Users\Administrator\orca\target\m7-all-abilities-task2"
cargo test -p engine --lib --no-run
cargo test -p engine --lib
```
The first filtered runs failed on ron setup (a winning discard was passed before the claim) and on Varie's rank gap (a seat can rise because other seats pay down). Both were fixed and the full library run above is the recorded result.

## Paths
- `engine/src/ability/hooks.rs` — payment and score effects.
- `engine/src/ability/state.rs` — per-round mods and the stored amount that survives the round.
- `engine/src/ability/cond.rs` — kotsu-family yaku and triplet count.
- `engine/src/settle.rs` — `PaymentMods` and `settle_win_adjusted`.
- `engine/src/event.rs` — `Event::settle_adjusted`.
- `engine/src/round.rs` — effect application, rank preview, ippatsu grace.
- `engine/src/round/tests.rs` — includes `bundle2_tests.rs`.
- `engine/src/round/bundle2_tests.rs` — met / not-met and the rank boundary.
- `engine/src/ability/apostles/{ner,shasha,vivi,festa,varie,mayo,karen,miro,ide_rehab,aila,alice,syst}.rs`
- `engine/src/ability/apostles/mod.rs` — registry entries.

## What the tests cover
| Apostle | Met | Not met |
|---|---|---|
| 네르 | other kotsu win +1; own kotsu win +2 | non-kotsu win unchanged |
| 샤샤 | leader's win −2 | no triplet, no `UseAbility` |
| 비비 | toimen dora/red/ura are 0 | another seat keeps dora |
| 페스타 | red −2 deal-in; green +2; blue ippatsu lasts one extra discard | a call still clears ippatsu |
| 바리에 | menzen win that rises +1, one spend | rank stays (no spend); open win (no spend); gap that the +1 would cross is judged without that han |
| 마요 | exactly one tsumo payer pays more, total conserved | fewer than 3 sequences, no spend |
| 카렌 | last place pays `round_up_100(full/2)` | rank 1 pays in full, no spend |
| 미로 | one-suit tenpai deal-in pays half | mixed tenpai pays in full, no spend |
| 이드(재활) | stored amount equals the points paid; next ron payer adds that amount; 1,000 tsumo splits 334/333/333 | — |
| 아일라 | ron: discarder full, other two half each | non-itsu ron: discarder only |
| 앨리스 | umbrella −1; ember +1; scratch charges the marked discarder one extra han | scratch does not change a tsumo |
| 시스트 | 500,000 per hand dora from each other seat, including seats who are not the discarder | no hand dora, no spend; ura is not counted |

Settlement property tests: `payment_adjustments_conserve` (combined mods) and `each_payment_effect_conserves` (halve, extra han, ron-only extra han, fixed transfer, stored split, spread, each alone). Every case sums to the riichi deposits.

## Decisions
- Score order follows A13. Han reduction (샤샤, 페스타 red, 앨리스 umbrella, 네르's added han) is applied before points. After points and before personality: extra han, then spread, then halve, then fixed transfer. Each of those that divides rounds up to 100. Personality scales that sum. A stored amount is added after personality and is not scaled again, because it is the amount already paid.
- The stored split uses the ordinary (pre-personality) shares as weights. The remainder goes to the lowest seat index so the sum stays exact. A 1,000 three-way tsumo is 334/333/333.
- 이드(재활) stores `−delta` of the dealer-in seat, carries it on `AbilityState` (`carried_ability` keeps `stored`), and clears it when that seat next wins.
- 바리에 spends only when the preview rank is better (A8). The preview does not include her +1. It does include han already on the win and the payments other seats make, so passing someone who paid down counts as a rise (B14).
- 앨리스 scratch sets `extra_ron_han`. It applies only when that seat is the discarder, whoever wins. It does not add to a tsumo share. 마요's poison uses `extra_han` on one tsumo payer.
- 비비's wall swap is not in this task. The first tsumo still disables the seat across: indicator dora, red, and ura.
- 페스타 blue sets one grace discard. Her next discard keeps ippatsu; the discard after that clears it. `note_call` still clears ippatsu and the grace (A3's go-around, and a call still ends ippatsu).
- Kotsu-family yaku in this task are 삼색동각, 대대화, 삼암각, 삼깡쯔. 네르 herself scores +2 total, not +1 and then +2.

## Deviations
- Effect names follow the behaviour rather than the plan's exact tokens where the plan's shape did not fit the hook: `ReduceWinnerHan` (plan `ReduceOpponentHan`), `SpreadRon` (아일라), `RankRiseHan`, `KotsuBless`, `Spotlight`, `Fortune`, `PoisonHan`. `ExtraPayerHan` exists and is what a direct extra-han effect applies. Alice's deal-in-only charge is `extra_ron_han` on the mods, because `ExtraPayerHan` also covers 마요's tsumo share.
- 비비 does not offer the dead-wall swap. That stays in Task 5.

## Unresolved, not blocking
- Does 커쯔 계열 also include 소삼원, 혼노두, and the triplet yakuman (대삼원, 사암각, 소사희, 대사희, 자일색, 청노두, 녹일색, 사깡쯔)? This task counts only the four triplet yaku in the A10 list. Yakuman and 혼노두 do not gain 네르's han.
- A stored split can leave a share that is not a multiple of 100 (334). Rounding each share up to 100 would break the exact total. The remainder stays on the lowest seat index.

## Left for the next commit
The two Task 1 readings (사리/레비 첫 바퀴, 네티 dora count) are unchanged here. The confirmed answers are applied after this commit, from `bf3e97e`.

## Remaining Task 2 work
None. Tasks 3–8 are not started.
