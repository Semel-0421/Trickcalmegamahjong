# Task 2 report: bigger hand and camera check

## Files
- `client/src/styles/table.css`: hand tile width now uses `--hand-tile-cap` / `--hand-tile-k` custom properties.
  - PC (`min-width:1100px` and `min-height:700px`): `.own-actions` left/right 12 %, cap 9rem, k = .92.
  - Phone (`max-height:480px`, landscape): `.own-actions` left/right 10 %, k = .9. Default rules (cap 3rem, k .85, 14 %) unchanged.
- `client/src/scene/tableFit.test.ts`: added "my own river stays above the hand row" (PC 18 discards, phone 12 discards).
- `layout.test.ts`, `table3d.test.ts`: no change needed. `layout.ts` / `table3d.ts`: unchanged.

## Camera
Unchanged: position [0,40,29], lookAt [0,0,2], fovWide 33, fovNarrow 50. Tilt = atan(40/27) = 56.0 deg.
Reason: the camera cannot move further without breaking existing guards. lookAt z 2.5 already fails the far-meld-below-top-edge test (>= 14 px; gives 11.6 / 13.6), and fov 35+ fails the 12 px plate-text test (panel.test.ts). Sweeps of position y 44-48, z 26-29, lookAt z 1-3.5 and fov 29-38 each broke at least one existing guard (far meld margin, four-kan in view, plate text).

## Measured (capture.py step 05, measure.json)
| | base (brief) | target | after |
|---|---|---|---|
| PC tile height | 5.1 % | 11-12 % | 11.15 % |
| PC hand span | 30.8 % | 60-67 % | 66.4 % |
| phone tile height | 13.7 % | >= 14 % | 14.47 % |
| phone hand span | 68.2 % | >= 70 % | 72.0 % (x 14.0 % .. 86.0 %, inside stage) |

## Rivers
Viewed the 05/06 PNGs at both sizes: all four rivers and the centre panel are visible; on PC the call buttons and hand do not overlap.
Projection test: my river bottom edge is above the hand row top on PC even with 18 discards (0.83 < 0.856 of stage height) and on phone with 12 discards (< 0.776).
Known limit: on the phone with 13-18 discards the last river row (bottom about 0.83) goes under the hand row (top 0.776). It was already so before (hand top 0.783). Fixing it needs a camera lift that violates the far-meld and plate-text guards, so it needs a Planner decision.

## Commands
- `python tools/build_wasm.py`, `cd client && npm ci`
- `npx vitest run`: 34 files / 332 tests pass.
- `BASE_URL=http://localhost:5302 npm run check:no-scroll` (private server with `TRICKCAL_BOT_MS=0`): 60/60 PASS.
- Private stack: server 127.0.0.1:8802, vite 5302; `python tools/screen-capture/capture.py --base-url http://localhost:5302 --steps 05,06`.
