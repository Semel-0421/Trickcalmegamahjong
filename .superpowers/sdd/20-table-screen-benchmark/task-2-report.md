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

## Follow-up: my river above the hand row on phones (user decision 2026-11-29)

Option 1 was enough; option 2 (table.css) was not used.

- `layout.ts`: new `TABLE_CAMERA.phone` and `cameraFor(width, height)`. Phone = canvas height < 480 px and aspect >= 1.5 (812x375, 667x375, 568x320). `Table3D.resize` and all tests use `cameraFor`, so there is one source of truth.
- Phone camera: position [0,38,29], lookAt [0,0,3.4], fov 36 (was position [0,40,29], lookAt [0,0,2], fov 33; note phone landscape never used `fovNarrow`, aspect is above 1.5). Tilt = atan(38/25.6) = 56.0 deg (inside 50-60). PC / tablet / portrait values unchanged (tilt 56.0, fov 33 / 50).
- Guard relaxed (one, phone only): plate text in `panel.test.ts` at 667x375, 12 px -> 11 px horizontal (about 11.8 measured), and its secondary vertical check 10 -> 9.5 (about 9.9). A PC test (1280x720, >= 12 px) was added so the PC guard stays. Far-meld margin (>= 14 px, now measured with `cameraFor`) and four-kan in-view still pass unchanged at all phone sizes.
- River vs hand (18 discards, projection test, fraction of stage height): bottom of last river row 0.828 -> about 0.765 at both 812x375 and 667x375; hand row top 0.776 (test limit 0.77). Test `my own river stays above the hand row` now covers 18 discards at 1822x977 (< 0.85), 812x375, 667x375 and 568x320 (< 0.77).
- Phone hand (unchanged by this follow-up): tile height 14.47 %, span 72.0 %. Buttons untouched.
- PC unchanged (measure.json step 05, 1920x1080): tile 11.15 %, span 66.4 %, tilt 56.0, camera values identical.
- Visual: `scratch/05-ingame-phone.png` viewed, all four rivers and panel in view, panel and hand not overlapping. 06 (call) was not offered within 20 s, so not re-checked.
- `npx vitest run`: 34 files / 338 tests pass. `check:no-scroll` was not re-run (DOM and CSS untouched in this change).
