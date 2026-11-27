# Phone smoke auto-report (plan 14 step 1)

Run: 2026-11-27T12:40:38.716Z, base http://127.0.0.1:5173. Chromium devices run with CPU 4x throttle; WebKit has none.
Landscape = lobby, picker, room, bot game, result dialog. Portrait = lobby, picker, room with no gate bypass, then the table (gate must show) and rotating to landscape (gate must go within 500 ms; in-page frame time where available, else harness-observed).
Safe-area is judged against assumed insets (Playwright cannot emulate env(safe-area-inset-*)). Virtual keyboard cannot be emulated (A1 checks position only).

## Summary (L = landscape run, P = portrait run)

| Item | iPhone SE | Pixel 7 |
|---|---|---|
| P1 | L FAIL | L FAIL |
| P1.1 | P PASS | P PASS |
| P1.2 | P PASS | P PASS |
| A1 | L PASS / P PASS | L PASS / P PASS |
| A2 | L PASS / P PASS | L PASS / P PASS |
| A3 | L PASS / P PASS | L PASS / P PASS |
| A4 | L PASS / P PASS | L PASS / P PASS |
| B5 | L PASS / P PASS | L PASS / P PASS |
| B6 | L PASS | L PASS |
| B7 | L FAIL | L PASS |
| B8 | L info | L PASS |
| B9 | L PASS | L PASS |
| B10 | L FAIL | L PASS |
| B11 | - | - |
| B12 | L PASS | L PASS |
| C16 | L PASS | L FAIL |
| fps (avg 10 s) | 47.2 | 17.5 |
| console errors | L12/P0 | L0/P0 |

## iPhone SE (webkit)

### landscape 568x320@2, 36s

- A1 PASS: nickname modal input 356x45@y132, confirm in view=true; nickname box 112,11 160x44
- A2 PASS: confirm 58x44@y244 in view=true, close in view=true, scroll layers=1
- A3 PASS: hero/speech clear of buttons
- A4 PASS: nickname dialog: 2 controls, min 356.4x44.0; apostle picker: 33 controls, min 44.0x44.0; home: 7 controls, min 79.3x44.0; public list: 3 controls, min 57.6x44.0; room: 38 controls, min 44.0x44.0; room settings: 15 controls, min 57.6x44.0
- B10 FAIL: seat portraits: 4 controls, min 44.0x44.0; not tappable/in view: 봇 3 정보 보기 44x44 (456,3 hit=SUMMARY.)
- B12 PASS: result dialog (real result): 1 controls, min 57.6x44.0; result panel fits viewport=true, scrollable=false, buttons=1; result dialog (synthetic worst case): 1 controls, min 57.6x44.0
- B5 PASS: gate on table in portrait=true ("휴대폰을 가로로 돌려 주세요 이 게임은 가로 화면에서만 플레이할 수 있습"), app hidden=true, gate gone 4 ms after rotating back (in-page frame 0 ms; limit 500), hand tiles visible=14
- B6 PASS: min hand tile 36.3x50.0px (need 36x50), up to 14 tiles; inside viewport minus insets L0/R0/B0; every tile centre is topmost; 9 taps, 0 blocked
- B7 FAIL: overlaps: seat/dora=269px2, [치/퐁/깡/론/통과] seat/dora=269px2, [리치/쯔모/능력/취소] seat/dora=269px2, seat/hand=335px2, seat/bar=1601px2
- B8 info: dealing phase not observed (too fast or skipped)
- B9 PASS: two-tap mode: first tap selects tile=true; one-tap toggle reachable by touch, pressed=true; later discards are single taps
- C16 PASS: avg 47.2 fps over 3.0s (no CPU throttle available on webkit); lowSpec pressed=null
- P1 FAIL: portraits: 4 per sample over 12 samples, min side 44.0px, non-square 0, wall-tile overlaps 103 (80 wall tiles seen), fullscreen-toggle overlaps 0, SP label seen 12x bad 12 {"inView":true,"topmost":false,"textClipped":false,"text":"SP 10 · 2회","w":63.484375}, portrait overlaps with dora/hand/buttons/hint/bar 5 (seat/dora=269px2,[치/퐁/깡/론/통과] seat/dora=269px2,[리치/쯔모/능력/취소] seat/dora=269px2,seat/hand=335px2,seat/bar=1601px2)
- console: requestfailed: http://127.0.0.1:5173/node_modules/.vite/deps/three_examples_jsm_geometries_RoundedBoxGeometry__js.j || requestfailed: http://127.0.0.1:5173/src/ui/options.ts || requestfailed: http://127.0.0.1:5173/src/scene/layout.ts || requestfailed: http://127.0.0.1:5173/src/ui/hints.ts || requestfailed: http://127.0.0.1:5173/src/ui/overlay.ts || requestfailed: http://127.0.0.1:5173/src/ui/profile.ts || requestfailed: http://127.0.0.1:5173/node_modules/.vite/deps/three.module-Dl--ppud.js?v=ba06638b || requestfailed: http://127.0.0.1:5173/src/scene/winTier.ts || requestfailed: http://127.0.0.1:5173/src/scene/dice3d.ts || requestfailed: http://127.0.0.1:5173/src/ui/settings.ts || requestfailed: http://127.0.0.1:5173/src/overlay/winScreen.ts || requestfailed: http://127.0.0.1:5173/src/apostle-portraits.json?import
- screenshots: 19

### portrait 320x568@2, 11s

- A1 PASS: nickname modal input 248x45@y256, confirm in view=true; nickname box 112,21 83x44
- A2 PASS: confirm 66x44@y501 in view=true, close in view=true, scroll layers=1
- A3 PASS: hero/speech clear of buttons
- A4 PASS: nickname dialog: 2 controls, min 248.0x44.0; apostle picker: 33 controls, min 44.0x44.0; home: 7 controls, min 87.3x44.0; public list: 3 controls, min 65.6x44.0; room: 38 controls, min 44.0x44.0; room settings: 15 controls, min 58.0x44.0
- B5 PASS: portrait table: gate covers=true, app hidden=true; after rotating to landscape gate gone in 23 ms (in-page frame 0 ms; limit 500), hand tiles=14, canvas width=566
- P1.1 PASS: lobby: rotate gate hidden; apostle picker: rotate gate hidden; apostle picker: 33 controls, all tappable=true; home: 7 controls, all tappable=true; room: rotate gate hidden; room: 38 controls, all tappable=true
- P1.2 PASS: gate on table only: covers=true, hides 0 ms after rotation (harness-observed 23 ms)
- screenshots: 11

## Pixel 7 (chromium)

### landscape 863x360@2.625, 76s

- A1 PASS: nickname modal input 356x45@y152, confirm in view=true; nickname box 112,11 160x44
- A2 PASS: confirm 58x44@y284 in view=true, close in view=true, scroll layers=1
- A3 PASS: hero/speech clear of buttons
- A4 PASS: nickname dialog: 2 controls, min 356.4x44.0; apostle picker: 33 controls, min 44.0x44.0; home: 7 controls, min 79.2x44.0; public list: 3 controls, min 57.6x44.0; room: 38 controls, min 44.0x44.0; room settings: 15 controls, min 57.6x44.0
- B10 PASS: table toggles/menu: 7 controls, min 44.0x44.0; seat portraits: 4 controls, min 44.0x44.0; action bar [치/퐁/깡/론/통과] min 44.0x44.0; action bar [리치/쯔모/능력/취소] min 44.0x44.0; real action buttons seen: min 44.0x44.0px (need >=44); max 3 at once
- B12 PASS: result dialog (real result): 1 controls, min 57.6x44.0; result panel fits viewport=true, scrollable=false, buttons=1; result dialog (synthetic worst case): 1 controls, min 57.6x44.0
- B5 PASS: gate on table in portrait=true ("휴대폰을 가로로 돌려 주세요 이 게임은 가로 화면에서만 플레이할 수 있습"), app hidden=true, gate gone 20 ms after rotating back (in-page frame 1 ms; limit 500), hand tiles visible=14
- B6 PASS: min hand tile 42.0x56.5px (need 36x50), up to 14 tiles; inside viewport minus insets L0/R0/B0; every tile centre is topmost; 19 taps, 0 blocked
- B7 PASS: no overlap among seat cards/dora/hand/buttons/hint over 26 samples
- B8 PASS: dealing seen, hand shown while dealing in 0/8 polls
- B9 PASS: two-tap mode: first tap selects tile=true; one-tap toggle reachable by touch, pressed=true; later discards are single taps
- C16 FAIL: avg 17.5 fps over 3.0s (CPU 4x throttle); lowSpec pressed=null
- P1 FAIL: portraits: 4 per sample over 26 samples, min side 44.0px, non-square 0, wall-tile overlaps 86 (80 wall tiles seen), fullscreen-toggle overlaps 0, SP label seen 26x bad 26 {"inView":true,"topmost":false,"textClipped":false,"text":"SP 10 · 2회","w":63.6875}, portrait overlaps with dora/hand/buttons/hint/bar 0
- screenshots: 21

### portrait 412x839@2.625, 15s

- A1 PASS: nickname modal input 339x45@y391, confirm in view=true; nickname box 112,44 173x44
- A2 PASS: confirm 66x44@y772 in view=true, close in view=true, scroll layers=1
- A3 PASS: hero/speech clear of buttons
- A4 PASS: nickname dialog: 2 controls, min 339.1x44.0; apostle picker: 33 controls, min 44.0x44.0; home: 7 controls, min 87.2x44.0; public list: 3 controls, min 65.6x44.0; room: 38 controls, min 44.0x44.0; room settings: 15 controls, min 58.0x44.0
- B5 PASS: portrait table: gate covers=true, app hidden=true; after rotating to landscape gate gone in 51 ms (in-page frame 2 ms; limit 500), hand tiles=14, canvas width=837
- P1.1 PASS: lobby: rotate gate hidden; apostle picker: rotate gate hidden; apostle picker: 33 controls, all tappable=true; home: 7 controls, all tappable=true; room: rotate gate hidden; room: 38 controls, all tappable=true
- P1.2 PASS: gate on table only: covers=true, hides 2 ms after rotation (harness-observed 51 ms)
- screenshots: 11

