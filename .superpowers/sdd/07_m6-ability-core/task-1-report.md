# Task 1 report: ability metadata, seat apostles, rules flag

## Result
- Files: `engine/src/ability/{mod,meta}.rs` (new), `engine/src/{lib,rules,game}.rs`, `bot/src/ability.rs` (re-exports meta), `docs/design/05_결정기록.md` (M6 decisions).
- Tests (TDD intent: named tests added with implementation; engine ability + game + bot ability all green):
  - `meta_137_and_same_as_before`, `activation_kind_examples`, `game_new_without_apostles_unchanged`
  - Bot `parses_137_abilities` and should_use suite still pass via re-export
- `python tools/check.py`: OK

## Implementation notes
- Parser moved to `engine::ability::meta`; bot keeps `AbilityContext` / `should_use` and `pub use engine::ability::meta::*`.
- `ActivationKind`: trigger contains `임의` OR starts with `내 차례` → Active; else Reactive.
- `Rules::default().abilities = false`; `AbilityConfig { sp_max: 100, sp_per_draw: 10 }`.
- `Game::new` → `new_with_apostles(..., [None; 4])`; stores `[Option<SeatApostle>; 4]`.
- Engine `Personality` / `SeatApostle` introduced; protocol still has its own (wired in Task 6).

## Deviations and open points
- **죠안** trigger is `… 때 내 차례` (does not start with `내 차례`, no `임의`). Under the plan’s literal ActivationKind rule she is Reactive; decision 1 text could be read as Active. Conservative: kept literal rule. Not a representative in M6.
- No open rule/protocol questions that block Task 1.
