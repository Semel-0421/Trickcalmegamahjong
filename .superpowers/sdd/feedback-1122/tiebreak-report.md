# Tie-break from the first dealer

- Rule source: docs/design/09_구현규칙.md line 173 ("동점은 기가(처음 친)에 가까운 사람이 위") - the FIRST dealer, not the dealer of the current hand. docs/design/02 only says ties follow a fixed seat order.
- `cond::ranks`, `leader`, `best_payer` now take `first_dealer` and order ties by `(seat - first_dealer) mod 4`.
- `Round` keeps `first_dealer` (new `Round::new_from`; `Round::new` keeps seat 0 for existing callers). `Game` passes its own `first_dealer` every round.
- `AbilityCtx.first_dealer` added; apostles mute, roni, shasha, sparat, ran and v2 use it. `Round::rank_of` reuses `cond::ranks`.
- Test: `ties_count_on_from_the_first_dealer` (first dealer seat 2).
