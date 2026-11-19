# Task 1 follow-up: Sari, Rebi, and Neti

## Result
- Starting HEAD: `b2785e8` (`docs: record two confirmed M7 ability rules`, cherry-pick of `bf3e97e`).
- Correction commit: `73f4d26616e2f2af7a7c61bfce316c7603bceaa1`.
- Final HEAD: the commit that adds this report. Its parent is `73f4d26616e2f2af7a7c61bfce316c7603bceaa1`.
- Confirmed text, from `docs/design/05_결정기록.md`:
  - 사리·레비의 첫 바퀴는 친이 두 번째 타패를 하기 직전까지다.
  - 네티는 새 깡도라가 공개될 때 이미 버린 패도 새 도라 기준으로 다시 센다.
- `cargo test -p engine --lib` with `CARGO_TARGET_DIR=C:\Users\Administrator\orca\target\m7-all-abilities-task2` → 366 passed, 0 failed.

## What changed
- `first_round` is `discards[dealer] < 2`. The dealer's second discard has already incremented the count by the time a ron on that tile is scored, so that discard is outside. Other seats' discards do not close the window. Called tiles still count as discards because the count increments when the tile is thrown.
- 사리 still needs a ron. 레비 still needs a menzen ron. Both use the same window.
- 네티 no longer stores a dora count at discard time. At score time the river is counted again with the current indicators. Red fives count. Ura does not. A tile that was called stays in the river and is still counted.

## Tests
- `sari_condition_met` / `rebi_condition_met`: the dealer's first discard is inside.
- `sari_condition_not_met` / `rebi_condition_not_met`: that scripted discard is the dealer's second, so the bonus is absent.
- `sari_other_discards_stay_inside_until_the_dealer_throws_again` and the 레비 twin: the dealer has discarded once, two other seats have discarded, and the winning tile is not the dealer's second discard. The bonus still applies (+2 / +3).
- `neti_later_dora_recounts_old_discards`: an east thrown while it was dora drops to 0 when the indicator changes, and a later 9s indicator makes the newly thrown 9s count without restoring the east.
- `neti_called_discard_is_recounted_too`: a called east still counts, then drops to 0 when it is no longer dora.
- `neti_condition_met` / `neti_condition_not_met` still cover one current dora in the river and an empty river.

## Deviations
None. The two Task 1 questions are closed by the recorded decision.

## Remaining
Tasks 3–8 are not started. One non-blocking Task 2 question remains in `task-2-report.md`: whether 네르's kotsu family includes the triplet yakuman and 소삼원·혼노두.
