# Task 3 — Profile size and position

- `client/src/style.css`: opponent cards scale with the viewport (`width: clamp(8.5rem, 16vw, 12rem)`, `font-size: clamp(10px, .75vw, 12px)`) and hug the stage corners: top-left column = left seat, then dora; top-right column = hint, top seat, right seat. Short landscape screens (≤480 px tall) get tighter offsets. The riichi badge moved inside the card's bottom-right corner so it no longer reaches the right player's hand.
- `client/src/scene/table3d.ts`: `TableScene.tileRects()` returns canvas-pixel boxes of every tile with zone and seat. `table.ts` exposes the scene as `window.__tableScene` only when a `?debug` parameter is present.
- Test: `profile_overlap.py` (Playwright) asserts no opponent card overlaps any hand/draw/river/meld tile or own hand button, and no card overlaps another overlay, at 1366×768 and 844×390 (landscape phone). Result: OK.
- Open question: portrait 390×844 shows the existing rotate gate over the whole table, so there are no profiles to test there; the script asserts the gate instead. Should portrait get a playable table layout? (Out of this plan's scope as written.)
- Screenshots: `shots/t3-*` with `?debug=riichi`.
