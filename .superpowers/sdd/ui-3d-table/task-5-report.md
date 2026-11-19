# Task 5 report: event animations and sound
Client tests 113/113, typecheck, build pass. Live check in the browser pane: reconnect snaps without animation, no console errors during full bot games; see the open questions about pacing.

## What
- `scene/table3d.ts`: `animate(step)` for every kind. One planner (`plan`) pairs keys that appear with keys that vanish (hidden hand -> river, wall -> hand, dead wall -> dora, river -> meld), so a draw leaves the wall, a discard flies from the hand, a call flies to the meld, a dora flips from the dead wall. Durations in `STEP_MS`: deal 1200 (staggered 400 ms flights), draw 250 (+80 hop for my own draw = 330), discard 220 lift + 60 ms shake = 280, tsumogiri 200 straight, riichi 280 (rotates to sideways; the 900 ms cut-in runs in the Director), riichi stick 300, call 300, dora 300. `tick(now)` exposed; `autoRun:false` lets tests drive a fake clock. Epoch guard: `flush()`/`snap()` abandon a running animation so a stale one cannot overwrite a newer layout.
- `scene/layout.ts`: riichi sticks are layout slots (`s<seat>`, zone `stick`) lying in the stick-tray groove of the Blender table; the stick mesh uses `riichi_stick.glb` when loaded, otherwise a box.
- `scene/sfx.ts`: WebAudio-synthesized sounds (no files) per kind; resumes on first pointerdown; a quick toggle "효과음끔" (saved with the other settings).
- `ui/overlay.ts`: minimal DOM overlay for the Director: "리치" 900 ms, 치/퐁/깡 popup 600 ms (깡 x1.3), win screen placeholder (Task 7). Popups live on `<body>` because the table screen is rebuilt on every update.
- `ui/table.ts` + `main.ts`: `feedStage()` sends every `update` to the Director; the screen no longer snaps on each render; `resetStage()` on leaving the game.
- Tests: all 10 step cases resolve within duration (+1 frame) and end on the target layout, one sfx call each; flush-then-snap is not clobbered; stick layout; overlay tests; Director test for the rule change below.

## Deviation: my turn no longer drops deal / riichi / call
Plan Task 3 says non-win steps finish at once when it is my turn. With that rule the dealer's first update (`Dealt` + my first draw) skipped the deal entirely, and a riichi or call right before my turn lost its popup. Now `deal`, `riichi` and `call` steps still play on my turn (hand clicks never wait for animation anyway); other steps are dropped as before and the drain snap lands on the latest layout. Please confirm or revert (`KEEP_ON_MY_TURN` in `director.ts`).

## Open questions for the planner
1. **Bots act instantly.** `drive_bots` in `server/src/room.rs` loops with no delay, so after my discard all three bots' moves arrive within milliseconds. The Director then sees more than 6 queued steps and snaps (burst rule), so against bots most opponent animations never play (the log showed few `play:*` lines). Suggest a server-side bot think delay of about 400-600 ms per action (a design decision, so not done here), or raising the burst limit.
2. Frame rate in the browser pane was about 14 fps (software WebGL), so no timing judgement was possible there; Task 9 should measure on a real device.
3. A GIF was not recorded: the pane captures too slowly for 220-330 ms motions; the durations are covered by the fake-clock tests instead.
4. Popups and the stick slide were checked by unit tests and by code path only, not by a visible frame.
