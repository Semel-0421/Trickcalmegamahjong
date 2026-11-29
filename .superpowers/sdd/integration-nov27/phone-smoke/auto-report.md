# Phone smoke auto-report (plan 14 step 1)

Run: 2026-11-27T13:39:01.415Z, base http://127.0.0.1:5174. Chromium devices run with CPU 4x throttle; WebKit has none.
Landscape = lobby, picker, room, bot game, result dialog. Portrait = lobby, picker, room with no gate bypass, then the table (gate must show) and rotating to landscape (gate must go within 500 ms; in-page frame time where available, else harness-observed).
Safe-area is judged against assumed insets (Playwright cannot emulate env(safe-area-inset-*)). Virtual keyboard cannot be emulated (A1 checks position only).

## Summary (L = landscape run, P = portrait run)

| Item | iPhone SE | iPhone 14 | Pixel 7 | Galaxy S9+ | iPad Mini |
|---|---|---|---|---|---|
| P1 | L FAIL | L FAIL | L FAIL | L FAIL | L FAIL |
| P1.1 | P PASS | P PASS | P PASS | P PASS | P PASS |
| P1.2 | P PASS | P PASS | P PASS | P PASS | P PASS |
| A1 | L PASS / P PASS | L PASS / P PASS | L PASS / P PASS | L PASS / P PASS | L PASS / P PASS |
| A2 | L PASS / P PASS | L PASS / P PASS | L PASS / P PASS | L PASS / P PASS | L PASS / P PASS |
| A3 | L PASS / P PASS | L PASS / P PASS | L PASS / P PASS | L PASS / P PASS | L PASS / P PASS |
| A4 | L PASS / P PASS | L PASS / P PASS | L PASS / P PASS | L PASS / P PASS | L PASS / P PASS |
| B5 | L PASS / P PASS | L PASS / P PASS | L PASS / P PASS | L PASS / P PASS | L PASS / P PASS |
| B6 | L PASS | L PASS | L PASS | L PASS | L PASS |
| B7 | L FAIL | L PASS | L PASS | L PASS | L PASS |
| B8 | L info | L info | L PASS | L PASS | L PASS |
| B9 | L PASS | L PASS | L PASS | L PASS | L PASS |
| B10 | L PASS | L PASS | L PASS | L FAIL | L PASS |
| B11 | - | - | - | - | - |
| B12 | L PASS | L PASS | L PASS | L PASS | L PASS |
| C16 | L PASS | L PASS | L FAIL | L FAIL | L FAIL |
| fps (avg 10 s) | 41.8 | 30.7 | 17.4 | 17.7 | 22.8 |
| console errors | L1/P0 | L1/P0 | L0/P0 | L0/P0 | L1/P0 |

## iPhone SE (webkit)

### landscape 568x320@2, 47s

- A1 PASS: nickname modal input 356x45@y132, confirm in view=true; nickname box 112,11 160x44
- A2 PASS: confirm 58x44@y244 in view=true, close in view=true, scroll layers=1
- A3 PASS: hero/speech clear of buttons
- A4 PASS: nickname dialog: 2 controls, min 356.4x44.0; apostle picker: 33 controls, min 44.0x44.0; home: 7 controls, min 79.3x44.0; public list: 3 controls, min 57.6x44.0; room: 38 controls, min 44.0x44.0; room settings: 15 controls, min 57.6x44.0
- B10 PASS: table toggles/menu: 7 controls, min 44.0x44.0; seat portraits: 4 controls, min 44.0x44.0; action bar [치/퐁/깡/론/통과] min 44.0x44.0; action bar [리치/쯔모/능력/취소] min 44.0x44.0; real action buttons seen: min 44.0x44.0px (need >=44); max 3 at once
- B12 PASS: result dialog (real result): 1 controls, min 57.6x44.0; result panel fits viewport=true, scrollable=false, buttons=1; result dialog (synthetic worst case): 1 controls, min 57.6x44.0
- B5 PASS: gate on table in portrait=true ("휴대폰을 가로로 돌려 주세요 이 게임은 가로 화면에서만 플레이할 수 있습"), app hidden=true, gate gone 4 ms after rotating back (in-page frame 0 ms; limit 500), hand tiles visible=14
- B6 PASS: min hand tile 36.3x50.0px (need 36x50), up to 14 tiles; inside viewport minus insets L0/R0/B0; every tile centre is topmost; 12 taps, 0 blocked
- B7 FAIL: overlaps: seat/dora=269px2, [치/퐁/깡/론/통과] seat/dora=269px2, [리치/쯔모/능력/취소] seat/dora=269px2, seat/seat=86px2
- B8 info: dealing phase not observed (too fast or skipped)
- B9 PASS: two-tap mode: first tap selects tile=true; one-tap toggle reachable by touch, pressed=true; later discards are single taps
- C16 PASS: avg 41.8 fps over 10.0s (no CPU throttle available on webkit); lowSpec pressed=null
- P1 FAIL: portraits: 4 per sample over 16 samples, min side 44.0px, non-square 0, wall-tile overlaps 111 (79 wall tiles seen), fullscreen-toggle overlaps 0, SP label seen 16x bad 16 {"inView":true,"topmost":false,"textClipped":false,"text":"SP 10 · 2회","w":63.484375}, portrait overlaps with dora/hand/buttons/hint/bar 4 (seat/dora=269px2,[치/퐁/깡/론/통과] seat/dora=269px2,[리치/쯔모/능력/취소] seat/dora=269px2,seat/seat=86px2)
- console: pageerror: InvalidStateError: Failed to start the audio device
- screenshots: 19

### portrait 320x568@2, 13s

- A1 PASS: nickname modal input 248x45@y256, confirm in view=true; nickname box 112,21 83x44
- A2 PASS: confirm 66x44@y501 in view=true, close in view=true, scroll layers=1
- A3 PASS: hero/speech clear of buttons
- A4 PASS: nickname dialog: 2 controls, min 248.0x44.0; apostle picker: 33 controls, min 44.0x44.0; home: 7 controls, min 87.3x44.0; public list: 3 controls, min 65.6x44.0; room: 38 controls, min 44.0x44.0; room settings: 15 controls, min 58.0x44.0
- B5 PASS: portrait table: gate covers=true, app hidden=true; after rotating to landscape gate gone in 23 ms (in-page frame 1 ms; limit 500), hand tiles=14, canvas width=566
- P1.1 PASS: lobby: rotate gate hidden; apostle picker: rotate gate hidden; apostle picker: 33 controls, all tappable=true; home: 7 controls, all tappable=true; room: rotate gate hidden; room: 38 controls, all tappable=true
- P1.2 PASS: gate on table only: covers=true, hides 1 ms after rotation (harness-observed 23 ms)
- screenshots: 11

## iPhone 14 (webkit)

### landscape 750x340@3, 52s

- A1 PASS: nickname modal input 356x45@y142, confirm in view=true; nickname box 112,11 160x44
- A2 PASS: confirm 58x44@y264 in view=true, close in view=true, scroll layers=1
- A3 PASS: hero/speech clear of buttons
- A4 PASS: nickname dialog: 2 controls, min 356.4x44.0; apostle picker: 33 controls, min 44.0x44.0; home: 7 controls, min 79.3x44.0; public list: 3 controls, min 57.6x44.0; room: 38 controls, min 44.0x44.0; room settings: 15 controls, min 57.6x44.0
- B10 PASS: table toggles/menu: 7 controls, min 44.0x44.0; seat portraits: 4 controls, min 44.0x44.0; action bar [치/퐁/깡/론/통과] min 44.0x44.0; action bar [리치/쯔모/능력/취소] min 44.0x44.0; real action buttons seen: min 100.7x44.0px (need >=44); max 1 at once
- B12 PASS: result dialog (real result): 1 controls, min 57.6x44.0; result panel fits viewport=true, scrollable=false, buttons=1; result dialog (synthetic worst case): 1 controls, min 57.6x44.0
- B5 PASS: gate on table in portrait=true ("휴대폰을 가로로 돌려 주세요 이 게임은 가로 화면에서만 플레이할 수 있습"), app hidden=true, gate gone 108 ms after rotating back (in-page frame 1 ms; limit 500), hand tiles visible=14
- B6 PASS: min hand tile 36.3x50.0px (need 36x50), up to 14 tiles; inside viewport minus insets L44/R44/B21; every tile centre is topmost; 14 taps, 0 blocked
- B7 PASS: no overlap among seat cards/dora/hand/buttons/hint over 19 samples
- B8 info: dealing phase not observed (too fast or skipped)
- B9 PASS: two-tap mode: first tap selects tile=true; one-tap toggle reachable by touch, pressed=true; later discards are single taps
- C16 PASS: avg 30.7 fps over 10.0s (no CPU throttle available on webkit); lowSpec pressed=null
- P1 FAIL: portraits: 4 per sample over 19 samples, min side 44.0px, non-square 0, wall-tile overlaps 314 (79 wall tiles seen), fullscreen-toggle overlaps 0, SP label seen 19x bad 19 {"inView":true,"topmost":false,"textClipped":false,"text":"SP 10 · 2회","w":63.484375}, portrait overlaps with dora/hand/buttons/hint/bar 0
- console: pageerror: InvalidStateError: Failed to start the audio device
- screenshots: 18

### portrait 390x664@3, 15s

- A1 PASS: nickname modal input 318x45@y304, confirm in view=true; nickname box 112,29 153x44
- A2 PASS: confirm 66x44@y597 in view=true, close in view=true, scroll layers=1
- A3 PASS: hero/speech clear of buttons
- A4 PASS: nickname dialog: 2 controls, min 318.0x44.0; apostle picker: 33 controls, min 44.0x44.0; home: 7 controls, min 87.3x44.0; public list: 3 controls, min 65.6x44.0; room: 38 controls, min 44.0x44.0; room settings: 15 controls, min 58.0x44.0
- B5 PASS: portrait table: gate covers=true, app hidden=true; after rotating to landscape gate gone in 26 ms (in-page frame 1 ms; limit 500), hand tiles=14, canvas width=662
- P1.1 PASS: lobby: rotate gate hidden; apostle picker: rotate gate hidden; apostle picker: 33 controls, all tappable=true; home: 7 controls, all tappable=true; room: rotate gate hidden; room: 38 controls, all tappable=true
- P1.2 PASS: gate on table only: covers=true, hides 1 ms after rotation (harness-observed 26 ms)
- screenshots: 11

## Pixel 7 (chromium)

### landscape 863x360@2.625, 83s

- A1 PASS: nickname modal input 356x45@y152, confirm in view=true; nickname box 112,11 160x44
- A2 PASS: confirm 58x44@y284 in view=true, close in view=true, scroll layers=1
- A3 PASS: hero/speech clear of buttons
- A4 PASS: nickname dialog: 2 controls, min 356.4x44.0; apostle picker: 33 controls, min 44.0x44.0; home: 7 controls, min 79.2x44.0; public list: 3 controls, min 57.6x44.0; room: 38 controls, min 44.0x44.0; room settings: 15 controls, min 57.6x44.0
- B10 PASS: table toggles/menu: 7 controls, min 44.0x44.0; seat portraits: 4 controls, min 44.0x44.0; action bar [치/퐁/깡/론/통과] min 44.0x44.0; action bar [리치/쯔모/능력/취소] min 44.0x44.0; real action buttons seen: min 44.0x44.0px (need >=44); max 3 at once
- B12 PASS: result dialog (real result): 1 controls, min 57.6x44.0; result panel fits viewport=true, scrollable=false, buttons=1; result dialog (synthetic worst case): 1 controls, min 57.6x44.0
- B5 PASS: gate on table in portrait=true ("휴대폰을 가로로 돌려 주세요 이 게임은 가로 화면에서만 플레이할 수 있습"), app hidden=true, gate gone 18 ms after rotating back (in-page frame 2 ms; limit 500), hand tiles visible=14
- B6 PASS: min hand tile 42.0x56.5px (need 36x50), up to 14 tiles; inside viewport minus insets L0/R0/B0; every tile centre is topmost; 19 taps, 0 blocked
- B7 PASS: no overlap among seat cards/dora/hand/buttons/hint over 23 samples
- B8 PASS: dealing seen, hand shown while dealing in 0/10 polls
- B9 PASS: two-tap mode: first tap selects tile=true; one-tap toggle reachable by touch, pressed=true; later discards are single taps
- C16 FAIL: avg 17.4 fps over 10.0s (CPU 4x throttle); lowSpec pressed=null
- P1 FAIL: portraits: 4 per sample over 23 samples, min side 44.0px, non-square 0, wall-tile overlaps 198 (82 wall tiles seen), fullscreen-toggle overlaps 0, SP label seen 23x bad 23 {"inView":true,"topmost":false,"textClipped":false,"text":"SP 10 · 2회","w":63.6875}, portrait overlaps with dora/hand/buttons/hint/bar 0
- screenshots: 22

### portrait 412x839@2.625, 17s

- A1 PASS: nickname modal input 339x45@y391, confirm in view=true; nickname box 112,44 173x44
- A2 PASS: confirm 66x44@y772 in view=true, close in view=true, scroll layers=1
- A3 PASS: hero/speech clear of buttons
- A4 PASS: nickname dialog: 2 controls, min 339.1x44.0; apostle picker: 33 controls, min 44.0x44.0; home: 7 controls, min 87.2x44.0; public list: 3 controls, min 65.6x44.0; room: 38 controls, min 44.0x44.0; room settings: 15 controls, min 58.0x44.0
- B5 PASS: portrait table: gate covers=true, app hidden=true; after rotating to landscape gate gone in 67 ms (in-page frame 2 ms; limit 500), hand tiles=14, canvas width=837
- P1.1 PASS: lobby: rotate gate hidden; apostle picker: rotate gate hidden; apostle picker: 33 controls, all tappable=true; home: 7 controls, all tappable=true; room: rotate gate hidden; room: 38 controls, all tappable=true
- P1.2 PASS: gate on table only: covers=true, hides 2 ms after rotation (harness-observed 67 ms)
- screenshots: 11

## Galaxy S9+ (chromium)

### landscape 658x320@4.5, 102s

- A1 PASS: nickname modal input 356x45@y132, confirm in view=true; nickname box 112,11 160x44
- A2 PASS: confirm 58x44@y244 in view=true, close in view=true, scroll layers=1
- A3 PASS: hero/speech clear of buttons
- A4 PASS: nickname dialog: 2 controls, min 356.4x44.0; apostle picker: 33 controls, min 44.0x44.0; home: 7 controls, min 79.2x44.0; public list: 3 controls, min 57.6x44.0; room: 38 controls, min 44.0x44.0; room settings: 15 controls, min 57.6x44.0
- B10 FAIL: table toggles/menu: 9 controls, min 44.0x44.0; not tappable/in view: 치 44x44 (492,132 hit=SUMMARY.)
- B12 PASS: result dialog (real result): 1 controls, min 57.6x44.0; result panel fits viewport=true, scrollable=false, buttons=1; result dialog (synthetic worst case): 1 controls, min 57.6x44.0
- B5 PASS: gate on table in portrait=true ("휴대폰을 가로로 돌려 주세요 이 게임은 가로 화면에서만 플레이할 수 있습"), app hidden=true, gate gone 18 ms after rotating back (in-page frame 1 ms; limit 500), hand tiles visible=13
- B6 PASS: min hand tile 36.3x50.0px (need 36x50), up to 14 tiles; inside viewport minus insets L0/R0/B0; every tile centre is topmost; 11 taps, 0 blocked
- B7 PASS: no overlap among seat cards/dora/hand/buttons/hint over 36 samples
- B8 PASS: dealing seen, hand shown while dealing in 0/8 polls
- B9 PASS: two-tap mode: first tap selects tile=true; one-tap toggle reachable by touch, pressed=true; later discards are single taps
- C16 FAIL: avg 17.7 fps over 10.0s (CPU 4x throttle); lowSpec pressed=null
- P1 FAIL: portraits: 4 per sample over 36 samples, min side 44.0px, non-square 0, wall-tile overlaps 216 (81 wall tiles seen), fullscreen-toggle overlaps 0, SP label seen 36x bad 36 {"inView":true,"topmost":false,"textClipped":false,"text":"SP 0 · 2회","w":56.359375}, portrait overlaps with dora/hand/buttons/hint/bar 0
- screenshots: 22

### portrait 320x658@4.5, 17s

- A1 PASS: nickname modal input 248x45@y301, confirm in view=true; nickname box 76,29 118x44
- A2 PASS: confirm 66x44@y591 in view=true, close in view=true, scroll layers=1
- A3 PASS: hero/speech clear of buttons
- A4 PASS: nickname dialog: 2 controls, min 248.0x44.0; apostle picker: 33 controls, min 44.0x44.0; home: 7 controls, min 76.8x44.0; public list: 3 controls, min 65.6x44.0; room: 38 controls, min 44.0x44.0; room settings: 15 controls, min 58.0x44.0
- B5 PASS: portrait table: gate covers=true, app hidden=true; after rotating to landscape gate gone in 52 ms (in-page frame 2 ms; limit 500), hand tiles=14, canvas width=656
- P1.1 PASS: lobby: rotate gate hidden; apostle picker: rotate gate hidden; apostle picker: 33 controls, all tappable=true; home: 7 controls, all tappable=true; room: rotate gate hidden; room: 38 controls, all tappable=true
- P1.2 PASS: gate on table only: covers=true, hides 2 ms after rotation (harness-observed 52 ms)
- screenshots: 11

## iPad Mini (webkit)

### landscape 1024x768@2, 54s

- A1 PASS: nickname modal input 331x45@y356, confirm in view=true; nickname box 88,38 160x44
- A2 PASS: confirm 66x44@y669 in view=true, close in view=true, scroll layers=0
- A3 PASS: hero/speech clear of buttons
- A4 PASS: nickname dialog: 2 controls, min 330.8x44.0; apostle picker: 33 controls, min 44.0x44.0; home: 7 controls, min 87.3x44.0; public list: 3 controls, min 65.6x44.0; room: 38 controls, min 44.0x44.0; room settings: 15 controls, min 58.0x44.0
- B10 PASS: table toggles/menu: 7 controls, min 44.0x44.0; seat portraits: 4 controls, min 53.8x53.8; action bar [치/퐁/깡/론/통과] min 70.4x44.0; action bar [리치/쯔모/능력/취소] min 70.4x44.0; real action buttons seen: min 70.4x44.0px (need >=44); max 3 at once
- B12 PASS: result dialog (real result): 1 controls, min 65.6x44.0; result panel fits viewport=true, scrollable=false, buttons=1; result dialog (synthetic worst case): 1 controls, min 65.6x44.0
- B5 PASS: gate on table in portrait=true ("휴대폰을 가로로 돌려 주세요 이 게임은 가로 화면에서만 플레이할 수 있습"), app hidden=true, gate gone 11 ms after rotating back (in-page frame 0 ms; limit 500), hand tiles visible=14
- B6 PASS: min hand tile 48.0x64.5px (need 36x50), up to 14 tiles; inside viewport minus insets L0/R0/B20; every tile centre is topmost; 16 taps, 0 blocked
- B7 PASS: no overlap among seat cards/dora/hand/buttons/hint over 22 samples
- B8 PASS: dealing seen, hand shown while dealing in 0/19 polls
- B9 PASS: two-tap mode: first tap selects tile=true; one-tap toggle reachable by touch, pressed=true; later discards are single taps
- C16 FAIL: avg 22.8 fps over 10.0s (no CPU throttle available on webkit); lowSpec pressed=null
- P1 FAIL: portraits: 4 per sample over 22 samples, min side 53.8px, non-square 0, wall-tile overlaps 97 (80 wall tiles seen), fullscreen-toggle overlaps 0, SP label seen 22x bad 22 {"inView":true,"topmost":false,"textClipped":false,"text":"SP 10 · 2회","w":63.484375}, portrait overlaps with dora/hand/buttons/hint/bar 0
- console: pageerror: InvalidStateError: Failed to start the audio device
- screenshots: 22

### portrait 768x1024@2, 15s

- A1 PASS: nickname modal input 331x45@y484, confirm in view=true; nickname box 80,38 160x44
- A2 PASS: confirm 66x44@y911 in view=true, close in view=true, scroll layers=0
- A3 PASS: hero/speech clear of buttons
- A4 PASS: nickname dialog: 2 controls, min 330.8x44.0; apostle picker: 33 controls, min 44.0x44.0; home: 7 controls, min 87.3x44.0; public list: 3 controls, min 65.6x44.0; room: 38 controls, min 44.0x44.0; room settings: 15 controls, min 58.0x44.0
- B5 PASS: portrait table: gate covers=true, app hidden=true; after rotating to landscape gate gone in 31 ms (in-page frame 0 ms; limit 500), hand tiles=14, canvas width=1022
- P1.1 PASS: lobby: rotate gate hidden; apostle picker: rotate gate hidden; apostle picker: 33 controls, all tappable=true; home: 7 controls, all tappable=true; room: rotate gate hidden; room: 38 controls, all tappable=true
- P1.2 PASS: gate on table only: covers=true, hides 0 ms after rotation (harness-observed 31 ms)
- screenshots: 11

