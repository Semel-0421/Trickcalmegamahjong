# Wall break every hand, reconnect, break animation (feedback 2026-11-22)

## Commit 1: server + client
- engine `dice.rs`: `WallBreak { seat, stacks }`, `hand_wall_break(seed, round_index, dealer)` (stream "break",
  deterministic per seed/hand); break seat = counted from the dealer by the dice sum. Hand 0 uses the opening
  dice (`DiceRoll::wall_break`); a game without dice derives hand 0 from the same stream (no event).
- `Event::WallBreakRolled { roll, dealer, break_at }` is the first event of every later hand
  (`start_next_round`); `DiceRolled` stays the first-hand event.
- `PlayerView.wall_break` (all seats, public) so a reconnect view carries the break.
- ability-off event-log fixtures regenerated (they now include the new event).
- client: `layout(view)` uses `view.wall_break`; Director no longer remembers a break; `applyEvent` handles the
  dice events so the deal step's layouts use the new break. New `showBreakDice` overlay (one pair, 1.2 s,
  caption names the break wall; calm under reduced motion), `OverlaySink.breakDice`.
- tests: engine (determinism, break per hand, view field), server play (every seat's update opens with
  `WallBreakRolled`, view matches), client layout/director/overlay (reconnect uses view.wall_break, second hand
  uses the new break, dice overlay).

## Commit 2: break animation
- `table3d.ts` `breakWall()` before the deal: the stacks w0/w1 and d12/d13 slide apart along the wall and
  settle back (400 ms, `STEP_MS.wallBreak`), via the existing `run` (tween + watchdog) with the epoch `alive()`
  check. Skipped for reduced motion and low-spec. Ends on the layout pose, so the deal never starts displaced.
- `meshPosition(key)` test hook. Tests with a fake clock: slide and settle, skipped for reduced motion/low-spec,
  snap abandons it, watchdog finishes without frames.

## Notes / open
- First hand now has both the dice overlay (1.5 s) and the break animation before dealing.
- Not visually checked in a browser.

## Tests
cargo test --workspace green (engine 571, server 48). client vitest 254 passed, typecheck and build OK.
