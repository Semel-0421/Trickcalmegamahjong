# Task 4 report: larger portraits and ability gauge

## Files
- `client/src/styles/table.css`: `--portrait` = `clamp(44px, 5.2vw, 8rem)` (PC / tablets), `clamp(44px, 7.2vw, 4.5rem)` on landscape phones (max-height 480). New gauge styles (`.seat-gauge`, `.seat-gauge-fill`, `.seat-gauge-uses`). My own portrait is placed in the hand row (`.hand-row > .seat-card.me`): wide screens above the ability button (left gutter), phones above the hand row; narrow phones (<= 780 px) portrait at left 36 px, ability button after it at left 86 px. Old own-status portrait sizing/margins and `.ability-meter` styles removed.
- `client/src/ui/hud3d.ts`: new `seatGauge(view, seat)` (reads only `view.sp[seat]` and `view.uses_left[seat]`), appended to every seat card that has an apostle; card `aria-label` includes SP and remaining uses.
- `client/src/ui/actions.ts`: `abilityMeter` removed from the action bar; river-count bubble avoidance list now uses `.seat-card.me`.
- `client/src/ui/table.ts`: my portrait is appended to `.hand-row` (no longer in `.own-status`, no longer projected onto the 3D wall); side/top portraits are pushed off the wall tiles with `gl.scene.tileRects()` (`clearWall`).
- `client/src/table-sidebar.css`: removed the `.ability-meter` hide rule; right opponent card on landscape phones moved from top 36 % to 28 % so it clears the turn-clock/hint column.
- `client/src/ui/hud3d.test.ts`: gauge tests (below). `touchTargets.test.ts` unchanged (the narrow-phone media query for my portrait uses a different literal than the ability-button one that test slices).

## Gauge behaviour
- Shown on every seat card whose seat has an apostle (4 seats); a bar along the foot of the portrait (width = SP / 100, `SP_MAX`) and, when `uses_left` is not null, a badge with the remaining uses at the card's lower right. Title: `SP n/100 · 남은 능력 k회` (or `SP n/100`).
- Data: `PlayerView.sp` and `PlayerView.uses_left` only (both are per-seat public arrays); no hand, wall or ability-state data is read. Seats without an apostle (empty seat) get no gauge.
- My own gauge is on my portrait; the action bar no longer has a meter.
- Tests (`hud3d.test.ts`): all four seats (fill widths 40/100/0/70 %, uses badge 2/1/none/0, titles, aria-label), no gauge for empty seats, action bar has no `.ability-meter`/`.sp-bar`, gauge text carries no hand/tile data.

## Portrait widths (measured with `capture.py --steps 05`)
| viewport | width | % of viewport | target |
|---|---|---|---|
| PC 1920x1080 | 99.8 px | 5.20 % | >= 5 % (before 70 px, 3.7 %) |
| phone 812x375 | 58.5 px | 7.20 % | >= 7 % (before 44 px, 5.4 %) |
Smaller devices (smoke): iPhone SE 568 -> 44 px (minimum, 7.7 %), Galaxy S9+ 658 -> 47.4 px (7.2 %), iPhone 14 750 -> 54 px, Pixel 7 863 -> 62.1 px, iPad Mini 1024 -> 53.2 px (5.2 %).
Own portrait box (PC): x 112..212, y 735..835, left of the hand row (x 220), above the ability button (x 20..212, y 865..961), no overlap. Phone 812x375: x 82..140, y 206..264, above the hand row (y 283); ability button x 3..76, y 297..350. PNGs: `scratch/05-ingame-pc.png`, `scratch/05-ingame-phone.png` (scratch is gitignored, so they are not in the commit).

## Overlap fixes
- The old own portrait sat on the right edge/on the 3D wall (`placeAcross` bottom card); that was the source of the seat/hint and seat/buttons/bar overlaps (iPhone SE, Galaxy S9+, iPad Mini). Moving it to the hand row removed those.
- Wall-tile overlaps (iPad Mini 1024x768 right/top cards, iPhone SE near-wall corner): side/top portraits slide off the wall rectangles; on narrow phones my portrait takes the old button position (x 50) and the button moves right of it.
- Right opponent card on phones moved up to 28 % (seat/hint 187 px2 on Galaxy S9+, 93 px2 on iPhone 14 with the turn clock showing).

## Commands and results
- Setup: `cd client && npm ci`, `python tools/build_wasm.py`.
- `npx vitest run`: 34 files / 343 tests pass.
- `BASE_URL=http://localhost:5309 npm run check:no-scroll` (the script defaults to port 5173, so it must be pointed at the private client): all cases pass (5 sizes, with and without the fullscreen toggle; lobby, picker, table, hand-result, gameover). An earlier run against the server with paced bots timed out on `gameover` at 1366x768 only because of bot pacing; the final run used `TRICKCAL_BOT_MS=0`.
- Private stack: server `127.0.0.1:8809` (`CARGO_TARGET_DIR=D:/trickcal-cargo-target/task4`), vite dev `5309` with `TRICKCAL_WS=ws://127.0.0.1:8809`. A `vite preview` build does not expose `window.__scene3d`, so P1 (wall tile overlaps) needs the dev server.
- `capture.py --base-url http://localhost:5309 --steps 05` -> PNGs above.
- `smoke.mjs --devices "<one device>"`, one device per run (final code, dev server):

| device | B6 | B7 | B9 | B10 | P1 |
|---|---|---|---|---|---|
| iPhone SE (568x320) | PASS | PASS | PASS | PASS | PASS |
| Galaxy S9+ (658x320) | PASS | PASS | PASS | PASS | PASS |
| iPad Mini (1024x768) | PASS | PASS | PASS | PASS | PASS |
| iPhone 14 (750x340) | PASS | PASS | PASS | PASS | PASS |
| Pixel 7 (863x360) | PASS | PASS | PASS | PASS | PASS |

Notes: a first Pixel 7 run reported B6 FAIL ("21 tile centres covered by DIV.toast", a transient game toast); the rerun passed all five. iPad Mini ran before the last two CSS edits (right card top 28 %, which only applies to landscape phones max-height 520), so it was not rerun. iPhone SE / Galaxy S9+ / iPhone 14 were rerun after those edits. C16 (fps) and the portrait-orientation rows are unchanged environment results and were not part of this task.
