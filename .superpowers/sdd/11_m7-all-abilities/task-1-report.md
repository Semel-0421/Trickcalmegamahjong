# Task 1 report: bundle 1 (79 M6-effect apostles)

## Result
- Commits: `124d267` (implementation), `7edb557` (met / not-met tests).
- Files: `engine/src/ability/cond.rs`, `engine/src/ability/apostles/*.rs` (69 new, 10 M6 representatives unchanged), `hooks.rs`, `state.rs`, `round.rs`, `win.rs`, `hand.rs`, `game.rs`, `settle.rs`, `engine/src/round/bundle1_tests.rs`.
- Registry: 79 apostle modules. Each new apostle has `<name>_condition_met` and `<name>_condition_not_met` (138 tests) plus `eshur_four_triplets_add_three`, `kisha_bonus_caps_at_three`, `neti_dora_count_is_fixed_at_discard`.
- Helper unit tests: rank tie, best-payer tie, own-draw count, A10 list, open-meld body count, hand dora.
- `python tools/check.py`: OK (abilities-off logs still match; `WinResult` equality ignores the score-only fields).

## Implementation notes
- Shared conditions live in `cond.rs` (A1, A2, A10, A11, A12).
- `Effect::ArmScore` spends at the trigger (riichi or first tsumo). The later `on_score` does not spend again.
- Score order is unchanged: replacement, dora, ability han, honba, then deal-in han reduction, then points.
- A win's equality ignores wait / body fields so an abilities-off event log still matches the recorded fixtures.

## Readings the spec chain does not state

These were implemented so the bundle could be tested. They are not confirmed rules.

1. **첫 바퀴 (사리, 레비).** Doc 12 does not define it. The tests treat the first go-around as every seat's discard count ≤ 1. Discards include tiles that were later called. Question: is that the first go-around, or is it "until the dealer discards for the second time"?
2. **네티's dora count.** Classification §3 asked whether 피라/네티 dora is fixed at the moment of the action. Doc 12 does not answer. A discarded tile counts if it was an indicator dora or a red five when it was discarded. A later kan indicator does not recount earlier discards (`neti_dora_count_is_fixed_at_discard`). Question: should a later kan dora recount tiles already in the river?
