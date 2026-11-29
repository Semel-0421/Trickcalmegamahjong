# Phone smoke auto-report (plan 14 step 1)

Run: 2026-11-23T21:31:40.071Z, base http://127.0.0.1:5188. Chromium devices run with CPU 4x throttle; WebKit has none.
Landscape = lobby, picker, room, bot game, result dialog. Portrait = lobby, picker, room with no gate bypass, then the table (gate must show) and rotating to landscape (gate must go within 500 ms; in-page frame time where available, else harness-observed).
Safe-area is judged against assumed insets (Playwright cannot emulate env(safe-area-inset-*)). Virtual keyboard cannot be emulated (A1 checks position only).

## Summary (L = landscape run, P = portrait run)

| Item | iPhone 14 | Galaxy S9+ | iPad Mini |
|---|---|---|---|
| P1.1 | P PASS | P PASS | P PASS |
| P1.2 | P PASS | P PASS | P PASS |
| A1 | L PASS / P PASS | L PASS / P PASS | L PASS / P PASS |
| A2 | L PASS / P PASS | L PASS / P PASS | L PASS / P PASS |
| A3 | L PASS / P PASS | L PASS / P PASS | L PASS / P PASS |
| A4 | L PASS / P PASS | L PASS / P PASS | L PASS / P PASS |
| B5 | L PASS / P PASS | L PASS / P PASS | L PASS / P PASS |
| B6 | L PASS | L PASS | L PASS |
| B7 | L PASS | L PASS | L PASS |
| B8 | L PASS | L PASS | L PASS |
| B9 | - | L PASS | L PASS |
| B10 | L PASS | L PASS | L PASS |
| B11 | L n/a | L n/a | L n/a |
| B12 | L PASS | L PASS | L PASS |
| C16 | L FAIL | L FAIL | L FAIL |
| fps (avg 10 s) | 10.1 | 14.1 | 15.4 |
| console errors | L0/P0 | L0/P0 | L0/P0 |

## iPhone 14 (webkit)

### landscape 750x340@3, 40s

- A1 PASS: nickname modal input 356x44@y142, confirm in view=true; nickname box 112,11 160x44
- A2 PASS: confirm 58x44@y264 in view=true, close in view=true, scroll layers=1
- A3 PASS: hero/speech clear of buttons
- A4 PASS: nickname dialog: 2 controls, min 356.4x44.0; apostle picker: 33 controls, min 44.0x44.0; home: 7 controls, min 89.7x44.0; public list: 3 controls, min 57.6x44.0; room: 38 controls, min 44.0x44.0; room settings: 12 controls, min 57.6x44.0
- B10 PASS: table toggles/menu: 11 controls, min 44.0x44.0; action bar [치/퐁/깡/론/통과] min 70.4x44.0; action bar [리치/쯔모/능력/취소] min 70.4x44.0; real action buttons seen: min 70.4x44.0px (need >=44); max 2 at once
- B11 n/a: ability button never offered during the sampled turns
- B12 PASS: result dialog (synthetic worst case): 1 controls, min 57.6x44.0; result panel fits viewport=true, scrollable=false, buttons=1
- B5 PASS: gate on table in portrait=true ("휴대폰을 가로로 돌려 주세요 이 게임은 가로 화면에서만 플레이할 수 있습"), app hidden=true, gate gone 40 ms after rotating back (in-page frame n/a ms; limit 500), hand tiles visible=13
- B6 PASS: min hand tile 36.3x50.0px (need 36x50), up to 13 tiles; inside viewport minus insets L44/R44/B21; every tile centre is topmost; 0 taps, 0 blocked
- B7 PASS: no overlap among seat cards/dora/hand/buttons/hint over 18 samples
- B8 PASS: dealing seen, hand shown while dealing in 0/11 polls
- C16 FAIL: avg 10.1 fps over 3.1s (no CPU throttle available on webkit); lowSpec pressed=null
- notes: no real result within 15s / 0 discards; only the synthetic dialog was measured
- screenshots: 16

### portrait 390x664@3, 20s

- A1 PASS: nickname modal input 318x44@y304, confirm in view=true; nickname box 112,29 152x44
- A2 PASS: confirm 66x44@y597 in view=true, close in view=true, scroll layers=1
- A3 PASS: hero/speech clear of buttons
- A4 PASS: nickname dialog: 2 controls, min 318.0x44.0; apostle picker: 33 controls, min 44.0x44.0; home: 7 controls, min 97.7x44.0; public list: 3 controls, min 65.6x44.0; room: 38 controls, min 44.0x44.0; room settings: 12 controls, min 59.8x44.0
- B5 PASS: portrait table: gate covers=true, app hidden=true; after rotating to landscape gate gone in 435 ms (in-page frame n/a ms; limit 500), hand tiles=14, canvas width=662
- P1.1 PASS: lobby: rotate gate hidden; apostle picker: rotate gate hidden; apostle picker: 33 controls, all tappable=true; home: 7 controls, all tappable=true; room: rotate gate hidden; room: 38 controls, all tappable=true
- P1.2 PASS: gate on table only: covers=true, hides 435 ms after rotation (harness-observed 435 ms)
- screenshots: 11

## Galaxy S9+ (chromium)

### landscape 658x320@4.5, 50s

- A1 PASS: nickname modal input 356x44@y132, confirm in view=true; nickname box 112,11 160x44
- A2 PASS: confirm 58x44@y244 in view=true, close in view=true, scroll layers=1
- A3 PASS: hero/speech clear of buttons
- A4 PASS: nickname dialog: 2 controls, min 356.4x44.0; apostle picker: 33 controls, min 44.0x44.0; home: 7 controls, min 78.2x44.0; public list: 3 controls, min 57.6x44.0; room: 38 controls, min 44.0x44.0; room settings: 12 controls, min 57.6x44.0
- B10 PASS: table toggles/menu: 9 controls, min 44.0x44.0; action bar [치/퐁/깡/론/통과] min 70.4x44.0; action bar [리치/쯔모/능력/취소] min 70.4x44.0; real action buttons seen: min 70.4x44.0px (need >=44); max 2 at once
- B11 n/a: ability button never offered during the sampled turns
- B12 PASS: result dialog (synthetic worst case): 1 controls, min 57.6x44.0; result panel fits viewport=true, scrollable=false, buttons=1
- B5 PASS: gate on table in portrait=true ("휴대폰을 가로로 돌려 주세요 이 게임은 가로 화면에서만 플레이할 수 있습"), app hidden=true, gate gone 1579 ms after rotating back (in-page frame 24 ms; limit 500), hand tiles visible=14
- B6 PASS: min hand tile 36.3x50.0px (need 36x50), up to 14 tiles; inside viewport minus insets L0/R0/B0; every tile centre is topmost; 5 taps, 0 blocked
- B7 PASS: no overlap among seat cards/dora/hand/buttons/hint over 8 samples
- B8 PASS: dealing seen, hand shown while dealing in 0/8 polls
- B9 PASS: two-tap mode: first tap selects tile=true; one-tap toggle reachable by touch, pressed=true; later discards are single taps
- C16 FAIL: avg 14.1 fps over 3.1s (CPU 4x throttle); lowSpec pressed=null
- notes: no real result within 15s / 3 discards; only the synthetic dialog was measured
- screenshots: 18

### portrait 320x658@4.5, 21s

- A1 PASS: nickname modal input 248x44@y301, confirm in view=true; nickname box 112,28 82x44
- A2 PASS: confirm 66x44@y591 in view=true, close in view=true, scroll layers=1
- A3 PASS: hero/speech clear of buttons
- A4 PASS: nickname dialog: 2 controls, min 248.0x44.0; apostle picker: 33 controls, min 44.0x44.0; home: 7 controls, min 86.2x44.0; public list: 3 controls, min 65.6x44.0; room: 38 controls, min 44.0x44.0; room settings: 12 controls, min 59.6x44.0
- B5 PASS: portrait table: gate covers=true, app hidden=true; after rotating to landscape gate gone in 1425 ms (in-page frame 35 ms; limit 500), hand tiles=14, canvas width=656
- P1.1 PASS: lobby: rotate gate hidden; apostle picker: rotate gate hidden; apostle picker: 33 controls, all tappable=true; home: 7 controls, all tappable=true; room: rotate gate hidden; room: 38 controls, all tappable=true
- P1.2 PASS: gate on table only: covers=true, hides 35 ms after rotation (harness-observed 1425 ms)
- screenshots: 11

## iPad Mini (webkit)

### landscape 1024x768@2, 36s

- A1 PASS: nickname modal input 331x44@y356, confirm in view=true; nickname box 88,38 160x44
- A2 PASS: confirm 66x44@y664 in view=true, close in view=true, scroll layers=0
- A3 PASS: hero/speech clear of buttons
- A4 PASS: nickname dialog: 2 controls, min 330.8x44.0; apostle picker: 33 controls, min 44.0x44.0; home: 7 controls, min 97.7x44.0; public list: 3 controls, min 65.6x44.0; room: 38 controls, min 44.0x44.0; room settings: 12 controls, min 59.8x44.0
- B10 PASS: table toggles/menu: 9 controls, min 44.0x44.0; action bar [치/퐁/깡/론/통과] min 70.4x44.0; action bar [리치/쯔모/능력/취소] min 70.4x44.0
- B11 n/a: ability button never offered during the sampled turns
- B12 PASS: result dialog (synthetic worst case): 1 controls, min 65.6x44.0; result panel fits viewport=true, scrollable=false, buttons=1
- B5 PASS: gate on table in portrait=true ("휴대폰을 가로로 돌려 주세요 이 게임은 가로 화면에서만 플레이할 수 있습"), app hidden=true, gate gone 43 ms after rotating back (in-page frame n/a ms; limit 500), hand tiles visible=14
- B6 PASS: min hand tile 48.0x64.5px (need 36x50), up to 14 tiles; inside viewport minus insets L0/R0/B20; every tile centre is topmost; 10 taps, 0 blocked
- B7 PASS: no overlap among seat cards/dora/hand/buttons/hint over 19 samples
- B8 PASS: dealing seen, hand shown while dealing in 0/2 polls
- B9 PASS: two-tap mode: first tap selects tile=true; one-tap toggle reachable by touch, pressed=true; later discards are single taps
- C16 FAIL: avg 15.4 fps over 3.1s (no CPU throttle available on webkit); lowSpec pressed=null
- notes: no real result within 15s / 8 discards; only the synthetic dialog was measured
- screenshots: 16

### portrait 768x1024@2, 15s

- A1 PASS: nickname modal input 331x44@y484, confirm in view=true; nickname box 80,38 160x44
- A2 PASS: confirm 66x44@y904 in view=true, close in view=true, scroll layers=0
- A3 PASS: hero/speech clear of buttons
- A4 PASS: nickname dialog: 2 controls, min 330.8x44.0; apostle picker: 33 controls, min 44.0x44.0; home: 7 controls, min 97.7x44.0; public list: 3 controls, min 65.6x44.0; room: 38 controls, min 44.0x44.0; room settings: 12 controls, min 59.8x44.0
- B5 PASS: portrait table: gate covers=true, app hidden=true; after rotating to landscape gate gone in 278 ms (in-page frame n/a ms; limit 500), hand tiles=14, canvas width=1022
- P1.1 PASS: lobby: rotate gate hidden; apostle picker: rotate gate hidden; apostle picker: 33 controls, all tappable=true; home: 7 controls, all tappable=true; room: rotate gate hidden; room: 38 controls, all tappable=true
- P1.2 PASS: gate on table only: covers=true, hides 278 ms after rotation (harness-observed 278 ms)
- screenshots: 11

