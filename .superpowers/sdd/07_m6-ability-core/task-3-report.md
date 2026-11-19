# Task 3 report: personality payment multiplier

## Result
- Files: `engine/src/ability/personality.rs` (new), `engine/src/ability/mod.rs`, `engine/src/settle.rs`, `engine/src/event.rs`, `engine/src/round.rs` (stores personalities; `finish_win` uses `settle_with`).
- Tests: `cycle_pure_cool_mad`, `cheerful_gloomy_both_ways`, `same_personality_one`, `resonance_uses_chosen_personality`, `tsumo_per_payer`, `deposits_not_multiplied` — all pass.
- `python tools/check.py`: OK

## Implementation notes
- `multiplier` → (12/10), (9/10), or (1/1) per 01 §5.
- `settle_win` keeps the old signature (no multiplier). `settle_win_with` / `Event::settle_with` apply when `PersonalityCtx.abilities` and both seats have `Some(Personality)`.
- Each already-rounded payment is scaled, then `round_up_100` again. Deposits added after. Pao halves each use winner↔that-payer.

## Conservative edges
- Unrelated pairs (e.g. Pure vs Cheerful) stay ×1.0.
- Resonance never appears in settlement; seats store the chosen concrete personality.
