# Task 3 report
Files: `client/src/scene/{layout,director,fixtures}.ts`, `layout.test.ts`, `director.test.ts`.
Tests: client `npm test` 67/67 pass (layout 7, director 6 new), `npm run typecheck` and `npm run build` pass.

## What
- `layout(view)`: wall ring (122 live + 14 dead, 34 slots/side, clockwise from a fixed break; live tiles keep their ring slot key `w<slot>` so a draw removes exactly one key), hand/draw/meld/river/dora slots. Keys: `t<id>`, `h<seat>-<i>` (hidden hands), `w<slot>`, `d<n>` (hidden dead wall). Total is always 136 (live + 14 + hands + meld tiles + un-called river tiles).
- `applyEvent(view, event)` (exported from layout.ts) builds intermediate views so each Step gets a `to` layout; the last event of an update uses the real `view`.
- `Director`: queue, `>2` pending -> speed 2, `>6` pending plain steps -> drop + snap to latest, my turn (Discard/Tsumo/Ron legal) -> drop plain steps + flush + snap, Win/Draw never dropped/flushed, `onPresentationDone` once per update after the last Win/Draw, always snaps to the latest layout when the queue drains (unless the last step was a win/draw presentation). Director calls overlay `cutIn(riichi)`, `callPopup`, `winScreen`.

## Deviations / decisions (please review)
1. `SceneSink` gained `setSpeed(speed)` and `flush()` (the plan lists only `snap`/`animate`, but the catch-up rules need speed and finish-now). Task 4/5 sink must implement them (`Tweens.speed`, `Tweens.finishAll`).
2. `Slot` has no rotX: zones `hand`/`draw` are standing, all others flat; `sideways` adds a quarter turn over `rotY`. The scene (Task 4) decides this.
3. Assumptions about server data, worth confirming: `wall_remaining` is the live wall only (confirmed in `engine/src/wall.rs`; dead wall is always 14); `my_hand` is sorted ascending by id (used when merging the draw in `applyEvent`); river tiles that were called stay in `rivers` with `called_by` set (layout hides them, the meld shows them); `Dealt.hands[me]` has the real tiles and the dealer's 14th is the draw.
4. Kakan tiles are laid out in a row (the added tile is not stacked on the sideways one); meld rows may overlap the hand when 4 kans exist. Cosmetic, left for Task 4.
5. The first push when no view is known and the update does not start with `Dealt` snaps (treated like reconnect), so a Win in such an update is not played.
6. Test fixture helper `fixtures.ts` is shared by both test files.
