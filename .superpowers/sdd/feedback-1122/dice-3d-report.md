# 3D dice in the table center

- `scene/dice3d.ts`: `DiceRig` (two rounded cubes, canvas pip textures, red 1-pip, result label sprite; built once, reused),
  `restingQuaternion(value, yaw)` / `topFaceValue(q)` (exact top face, opposite faces sum to 7).
- `Table3D.rollDice(rolls)`: tumble (first hand 650 ms + 450 ms, later 800 ms, eased, spin decays to the exact resting
  orientation), label "a + b = sum" (400 / 550 ms hold), 200 ms sink, removed from the scene. Totals: 2.1 s first hand, 1.55 s later.
  Reduced motion: no tumble, settled dice + label 500 ms per roll, no fade.
- Own `diceTweens` + `diceEpoch` (watchdog kept). Only public `snap()`/`flush()` cut a roll short. The late face-atlas load
  re-lays the table through private `snapLayout()`; before this it called `snap()` and killed the roll mid-way.
- Director: `SceneSink.rollDice?` is used when present (waits before the deal/break animation); otherwise the old 2D overlay
  (`overlay/dice.ts`) stays as the fallback for the non-WebGL board.
- Dealer caption ("... 친입니다") is no longer shown with the 3D dice; the seat badge "친" already shows it.

Tests: `scene/dice3d.test.ts` (8): top faces for all values, first hand/later hand sequences, removal, reduced motion,
flush, watchdog, Director ordering. Full suite 265 passed, typecheck and build OK.
Screenshots (1280x720, 812x375, CDP screencast): scratchpad `shots6/` (d1280-*, d812-*). Labels matched the visible top faces.

## Follow-up: hide the hand until the deal lands
- `Director.isDealing()` / `onDealingChange`: true from a queued dice or deal step until the deal step finishes (dropped steps
  and reconnect views end it). `table.ts` puts `.dealing` on the table screen (re-renders re-check it); CSS hides and disables
  hand row, hint, buttons, clocks. Canvas click and auto-play wait until it clears.
- Tests: director dealing state (2), table screen class (1). Hand 2 was not reached in the browser run.
