# Task 2 report: SP, limits, hooks, ordering, seals

## Result
- Committed with this report.
- `python tools/check.py`: OK (verified by Builder before commit)
- Tests named in the plan:
  - `abilities_off_identical_log` (fixtures recorded before hooks: `engine/tests/fixtures/off-*-*.json`)
  - `sp_fills_after_10_draws` (10 own draws → 100; rinshan `+10`, and a full gauge spends)
  - `use_spends_sp_and_limit`
  - `limit_reached_not_offered`
  - `sealed_seat_no_fire_no_offer`
  - `simultaneous_dealer_first` (cfg(test) `test-call`; dealer 0 → seats 1 then 3, dealer 3 → 3 then 1)
  - `random_play_with_dummy_abilities` (proptest, 40 cases, points conserved)

## Files
- New: `engine/src/ability/{state,hooks,registry,tests}.rs`, `engine/tests/ability_off_log.rs`, `engine/tests/fixtures/off-{1-7-tonpuu,2-14-tonpuu,42-99-hanchan}.json`
- Engine: `ability/mod.rs`, `action.rs`, `event.rs`, `game.rs`, `round.rs`, `round/tests.rs`, `view.rs`
- Bot: `bot/src/testkit.rs` (new `PlayerView` fields on the empty view)
- Protocol TS regenerated: `client/src/protocol/{Action,Event,PlayerView,VisibleEffect}.ts`
- Client literals that build a `PlayerView`: `client/src/ui/{table.test,m5.test}.ts`, `client/src/state.test.ts`, `client/src/scene/fixtures.ts` (fields only; no scene logic)

## Behaviour
- Hooks run only when `Rules.abilities` is true. Off keeps the previous event log (fixture compare).
- SP: `sp_max` / `sp_per_draw` from `Rules.ability` (100 / 10). Own draws including rinshan. Full gauge required. Use sets SP to 0. SP and `uses_left` carry across rounds. `round_flags` clear each hand.
- `uses_left`: `Limit::PerGame(n)` → `Some(n)`; stack text → `None` (no numeric cap). `Some(0)` never fires and is never offered.
- Reactive (CSV kind, or test profile): auto hook, spend only when the hook returns a non-empty `Vec<Effect>`. Active: `Action::UseAbility` on that seat's discard turn; `on_use` produces effects. Illegal / refused `UseAbility` does not spend.
- Seal: no fire and no offer. `sealed_draws` is remaining own draws. The draw that finds the counter above 0 is sealed, then the counter decrements. SP still charges. The counter carries across rounds.
- Same-event hooks run dealer first, then `Seat((dealer + k) % 4)`.
- `Event::AbilityUsed { seat, apostle, ability, target }`. No `SpChanged` (SP is on the view).
- `PlayerView`: `sp`, `uses_left`, `effects` (`VisibleEffect::Sealed`). Abilities off → zeros / `None` / empty.
- `implementation(apostle)` is `None` for every real apostle. `cfg(test)` dummies: `test-active`, `test-reactive`, `test-call`, `test-seal`.

## Conservative edges (not guessed into scoring or the wall)
- `on_use` is on the trait. The plan named `active_option` but not a method that returns the effects of a confirmed use.
- Active offers exist only in `Phase::Turn` (own discard). They are not offered inside someone else's call window.
- `on_hand_start` runs on a seat's first non-rinshan draw (`draws == 1`), then `on_draw`. If the first spends SP, the second does not fire. Rinshan is `on_draw` only.
- `on_win_check` is called when a reactive fire would be legal, and the returned effects are ignored. Applying them from `legal_actions` would spend SP on every poll. No effect variant yet changes furiten or win legality.
- `AddHan`, `ReplaceYakuHan`, `ReducePaymentHan`, `ExtraDoraKind` are stored on the round (`AbilityMods` + `round_flags`) and are not written into `WinResult`. Points stay M4 until Tasks 4–5.
- `HideDiscards`, `WallChoice`, `OddsBoost`, `MoveTileToDeadWall` are stored only. The dead wall stays 14 tiles. View filtering is Task 5.
- `EraseRiverTile` does remove that id from the acting seat's river.
- A rinshan after the seal counter has already reached 0 on that turn is a new draw and is not sealed.
- Seals are not cleared at hand end. An apostle whose text says 이번 국 can clear the counter in its own effect later.
- `client/src/scene/fixtures.ts` gained `sp` / `uses_left` / `effects` so `tsc` accepts `dealtView()`. Layout, director, and 3D code were not changed.

## Open questions
- None that block Task 3. Whether `임의` may be used during another seat's response, and whether a seal of "이번 국" must die at hand end even if draws remain, are the two edges Task 4/5 should confirm before relying on them.
