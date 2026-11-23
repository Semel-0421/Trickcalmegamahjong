# Wall break on the 3D wall (feedback 2026-11-22)

## Rule used
Common Japanese rule, from `Event::DiceRolled`: the wall of seat `break_at` is broken; the dice sum
(second roll) counts stacks from that wall's right end as its owner sees it. Dealing starts at the next
stack (top tile first) and continues leftwards, then on to the next wall. The 14 dead-wall tiles are the
14 slots just before the break, so the dead wall and dora indicator sit on the right of the break.

## Changes
- `client/src/scene/layout.ts`: `WallBreak`, `wallBreakOf(dice)`, `wallStartSlot(me, brk)`;
  `layout(view, wallBreak?)` rotates the ring by the start slot. Logical keys (`w0..`, `d`, dora) are
  unchanged, so a draw still removes exactly the next key. No break given = old behaviour (start 0).
- `client/src/scene/director.ts`: remembers the break from `DiceRolled` and passes it to every `layout` call.
- `client/src/scene/layout.test.ts`: 7 new tests (start slot, first tile position, vanishing order,
  dead wall side, right-hand seat break, no overlapping slots for every seat).

## Not done / open
- Break is unknown after a reconnect or for rounds 2+ (server sends dice only at game start); the last
  known break is kept, or the old fixed start if none. Per-round dice would need a server event each round.
- No break animation (optional).
- Direction of the ring follows the existing geometry (me, left, across, right).
