# Task 9 report: low-spec mode and performance

Branch `Semel-0421/ui3d-tile-faces`. Client tests 151/151, `npm run typecheck`, `npm run build` pass.

## What
- `scene/table3d.ts`: `setLowSpec(true)` turns `shadowMap` off, stops tile shadow casting, drops the pixel ratio to 1, and removes win sparks. High-spec keeps shadows, pixel ratio up to 2, and the existing tier 3–5 spark burst (24 points, 48 at tier 5). The real renderer is created with `antialias: !lowSpec`.
- Auto mode: when `watchPerf` is on, `tick` averages frame deltas over the first 3s (`LOW_SPEC_WINDOW_MS`). If the average is greater than 40ms (`LOW_SPEC_FRAME_MS`), the scene calls `setLowSpec(true)` once and `onAutoLowSpec`. Deltas of 250ms or more are ignored so a background tab does not count as a slow machine. An explicit `setLowSpec` after startup stops the measurement.
- `ui/table.ts`: toggle "저사양 모드" on the quick-settings bar. `localStorage` key `trickcal.lowSpec` (`"1"` / `"0"`), read and write wrapped in try/catch. No saved value means auto (`watchPerf`). A saved value is used as-is and is not overwritten when auto would have fired. Auto applies for the session only.

## Tests
- `low spec disables shadows and particles`: low-spec win tier 3 has 0 sparks and shadows off; high-spec has sparks during the effect and none after it.
- Slow frames (50ms) over 3s enable low-spec once. Frames of 40ms do not.
- `low_spec_toggle_is_saved` and storage throws are ignored.

## Manual fps
Chrome DevTools 4× CPU throttle was not available in this session (no attached DevTools protocol). The 40ms rule is covered by the fake-clock test above. A previous check of this machine's in-app browser pane (Task 5 report) was about 14fps on software WebGL, which would cross the threshold and auto-enable.

## Sync note
Master `e2e086a` was titled as the Task 6/7 merge but only added the tier-4 watchdog test. The presentation implementation was still on `Semel-0421/ui3d-presentation`. This branch merged that branch first (`9f662c2`) so the particle path and `winScreen.ts` exist before Task 9 and UI fix part 2.

## Deviations
- Pixel ratio 1 and no antialias on the initial low-spec renderer, in addition to shadows and particles. Antialias cannot be toggled later without recreating the renderer.
- Auto-enable is not written to `localStorage`, so a one-off hitch does not stick. The toggle shows the session choice.
