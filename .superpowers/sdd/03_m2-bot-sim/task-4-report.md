# Task 4 report: ability use decision framework

## Result
- Files: `bot/src/ability.rs` (new), `bot/src/lib.rs` (`pub mod ability;`).
- Tests (TDD: stubs with `todo!()` first, all failed, then implemented):
  - Failed against stubs (10): `parses_137_abilities`, `csv_quoted_fields`, `all_kind_values_known`, `bonus_used_when_gain_exceeds_keep_value`, `bonus_saved_early_small_gain`, `last_round_uses_any_positive_gain`, `no_uses_left_never`, `wall_only_for_eldain_near_tenpai`, `seal_on_riichi_threat`, `relax_when_cannot_win_without`.
  - After implementation: `cargo test -p bot ability` 10 passed.
- `cargo build -p bot --target wasm32-unknown-unknown`: OK.
- `cargo clippy --workspace --all-targets -- -D warnings`: OK.
- `python tools/check.py`: OK.

## Implementation notes
- CSV: small quote-aware parser (`parse_records`, handles `""` escapes and newlines in quotes). No new dependency. The header is checked; each row must have 9 fields; unknown 유형 or 엘다인 values are errors.
- `all_abilities()` parses `include_str!("../../data/abilities.csv")` once through `OnceLock`.
- `Limit`: a numeric cell gives `PerGame(n)`, otherwise `Stack(text)`.
- `should_use` follows the plan: uses_left 0 → false; keep-value group (Bonus, Replace, Dora, Score, Defense, Counter) uses `gain_now > 0` when rounds_left ≤ 1, else `gain_now >= base_gain × rounds_left / uses_left`; Wall/Odds/Predict use eldain, shanten ≤ 2, draws_left ≥ 6; Seal/Disrupt/Info/Delay use threat ≥ 0.6; Relax/Furiten/Release use cannot_win_without; all others use rounds_left ≤ 2.

## Deviations and open points
- Extra test `csv_quoted_fields` added.
- Every 패산 row in the CSV is 엘다인, so the non-엘다인 Wall case clones a meta with `eldain = false`.
- Ambiguity: the last-round rule (`gain_now > 0`) is applied only inside the keep-value group, not to the category gates. For example, a Wall on the last round still needs eldain, shanten ≤ 2, and draws_left ≥ 6. Please confirm.
