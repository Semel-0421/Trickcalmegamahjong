# Phone smoke auto-report (plan 14 step 1)

Run: 2026-11-23T21:28:16.458Z, base http://127.0.0.1:5188. Chromium devices run with CPU 4x throttle; WebKit has none.
Landscape = lobby, picker, room, bot game, result dialog. Portrait = lobby, picker, room with no gate bypass, then the table (gate must show) and rotating to landscape (gate must go within 500 ms; in-page frame time where available, else harness-observed).
Safe-area is judged against assumed insets (Playwright cannot emulate env(safe-area-inset-*)). Virtual keyboard cannot be emulated (A1 checks position only).

## Summary (L = landscape run, P = portrait run)

| Item | iPhone SE | Pixel 7 |
|---|---|---|
| P1.1 | P PASS | P PASS |
| P1.2 | P PASS | P PASS |
| A1 | L PASS / P PASS | L PASS / P PASS |
| A2 | L PASS / P PASS | L PASS / P PASS |
| A3 | L PASS / P PASS | L PASS / P PASS |
| A4 | L PASS / P PASS | L PASS / P PASS |
| B5 | L PASS / P PASS | P PASS |
| B6 | L PASS | - |
| B7 | L PASS | - |
| B8 | L PASS | - |
| B9 | L PASS | - |
| B10 | L PASS | - |
| B11 | L n/a | - |
| B12 | L PASS | - |
| C16 | L FAIL | - |
| fps (avg 10 s) | 17.1 | - |
| console errors | L0/P0 | L0/P0 |

## iPhone SE (webkit)

### landscape 568x320@2, 39s

- A1 PASS: nickname modal input 356x44@y132, confirm in view=true; nickname box 112,11 160x44
- A2 PASS: confirm 58x44@y244 in view=true, close in view=true, scroll layers=1
- A3 PASS: hero/speech clear of buttons
- A4 PASS: nickname dialog: 2 controls, min 356.4x44.0; apostle picker: 33 controls, min 44.0x44.0; home: 7 controls, min 89.7x44.0; public list: 3 controls, min 57.6x44.0; room: 38 controls, min 44.0x44.0; room settings: 12 controls, min 57.6x44.0
- B10 PASS: table toggles/menu: 9 controls, min 44.0x44.0; action bar [치/퐁/깡/론/통과] min 70.4x44.0; action bar [리치/쯔모/능력/취소] min 70.4x44.0; real action buttons seen: min 70.4x44.0px (need >=44); max 2 at once
- B11 n/a: ability button never offered during the sampled turns
- B12 PASS: result dialog (synthetic worst case): 1 controls, min 57.6x44.0; result panel fits viewport=true, scrollable=false, buttons=1
- B5 PASS: gate on table in portrait=true ("휴대폰을 가로로 돌려 주세요 이 게임은 가로 화면에서만 플레이할 수 있습"), app hidden=true, gate gone 327 ms after rotating back (in-page frame n/a ms; limit 500), hand tiles visible=14
- B6 PASS: min hand tile 36.3x50.0px (need 36x50), up to 14 tiles; inside viewport minus insets L0/R0/B0; every tile centre is topmost; 10 taps, 0 blocked
- B7 PASS: no overlap among seat cards/dora/hand/buttons/hint over 16 samples
- B8 PASS: dealing seen, hand shown while dealing in 0/22 polls
- B9 PASS: two-tap mode: first tap selects tile=true; one-tap toggle reachable by touch, pressed=true; later discards are single taps
- C16 FAIL: avg 17.1 fps over 3.0s (no CPU throttle available on webkit); lowSpec pressed=null
- notes: no real result within 15s / 8 discards; only the synthetic dialog was measured
- screenshots: 20

### portrait 320x568@2, 15s

- A1 PASS: nickname modal input 248x44@y256, confirm in view=true; nickname box 112,21 82x44
- A2 PASS: confirm 66x44@y501 in view=true, close in view=true, scroll layers=1
- A3 PASS: hero/speech clear of buttons
- A4 PASS: nickname dialog: 2 controls, min 248.0x44.0; apostle picker: 33 controls, min 44.0x44.0; home: 7 controls, min 97.7x44.0; public list: 3 controls, min 65.6x44.0; room: 38 controls, min 44.0x44.0; room settings: 12 controls, min 59.8x44.0
- B5 PASS: portrait table: gate covers=true, app hidden=true; after rotating to landscape gate gone in 58 ms (in-page frame n/a ms; limit 500), hand tiles=14, canvas width=566
- P1.1 PASS: lobby: rotate gate hidden; apostle picker: rotate gate hidden; apostle picker: 33 controls, all tappable=true; home: 7 controls, all tappable=true; room: rotate gate hidden; room: 38 controls, all tappable=true
- P1.2 PASS: gate on table only: covers=true, hides 58 ms after rotation (harness-observed 58 ms)
- screenshots: 11

## Pixel 7 (chromium)

### landscape 863x360@2.625, 42s

- A1 PASS: nickname modal input 356x44@y152, confirm in view=true; nickname box 112,11 160x44
- A2 PASS: confirm 58x44@y284 in view=true, close in view=true, scroll layers=1
- A3 PASS: hero/speech clear of buttons
- A4 PASS: nickname dialog: 2 controls, min 356.4x44.0; apostle picker: 33 controls, min 44.0x44.0; home: 7 controls, min 78.2x44.0; public list: 3 controls, min 57.6x44.0; room: 38 controls, min 44.0x44.0; room settings: 12 controls, min 57.6x44.0
- notes: run aborted: page.waitForSelector: Timeout 30000ms exceeded.
- screenshots: 10

### portrait 412x839@2.625, 20s

- A1 PASS: nickname modal input 339x44@y391, confirm in view=true; nickname box 112,43 174x44
- A2 PASS: confirm 66x44@y772 in view=true, close in view=true, scroll layers=1
- A3 PASS: hero/speech clear of buttons
- A4 PASS: nickname dialog: 2 controls, min 339.1x44.0; apostle picker: 33 controls, min 44.0x44.0; home: 7 controls, min 86.2x44.0; public list: 3 controls, min 65.6x44.0; room: 38 controls, min 44.0x44.0; room settings: 12 controls, min 59.6x44.0
- B5 PASS: portrait table: gate covers=true, app hidden=true; after rotating to landscape gate gone in 2054 ms (in-page frame 57 ms; limit 500), hand tiles=14, canvas width=837
- P1.1 PASS: lobby: rotate gate hidden; apostle picker: rotate gate hidden; apostle picker: 33 controls, all tappable=true; home: 7 controls, all tappable=true; room: rotate gate hidden; room: 38 controls, all tappable=true
- P1.2 PASS: gate on table only: covers=true, hides 57 ms after rotation (harness-observed 2054 ms)
- screenshots: 11

