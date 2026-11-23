# Phone smoke auto-report (plan 14 step 1) - after phone-fixes

Plan 14 bug-fix run (`phone-fixes` branch): portrait lobby gate, small-phone hand overflow, 44 px touch targets. Before = the first run (master + smoke tool). After = the run below.

## Before / after per criterion

| Criterion | Measure | iPhone SE | iPhone 14 | Pixel 7 | Galaxy S9+ | iPad Mini |
|---|---|---|---|---|---|---|
| P1.1 | no gate + all tappable in portrait lobby/picker/room | FAIL -> PASS | FAIL -> PASS | FAIL -> PASS | FAIL -> PASS | FAIL -> PASS |
| P1.2 | gate only on table, gone <= 500 ms | FAIL -> PASS | FAIL -> PASS | FAIL -> PASS | FAIL -> PASS | FAIL -> PASS |
| B5 | gate shows on table portrait, hides on rotate | PASS -> PASS/PASS | PASS -> PASS/PASS | PASS -> PASS/PASS | PASS -> PASS/PASS | PASS -> PASS/PASS |
| P2.1/P2.2 | B6: tiles inside viewport minus insets, topmost, >= 36x50 | FAIL -> PASS | PASS -> PASS | PASS -> PASS | FAIL -> PASS | PASS -> PASS |
| P2.3 | B7: zero overlap (incl. synthetic action bars) | PASS -> PASS | PASS -> PASS | PASS -> PASS | FAIL -> PASS | PASS -> PASS |
| P3.1 home/picker/room | A4 (L/P) | FAIL -> PASS/PASS | FAIL -> PASS/PASS | FAIL -> PASS/PASS | FAIL -> PASS/PASS | FAIL -> PASS/PASS |
| P3.1 table | B10: bar, toggles, menu | INFO -> PASS | FAIL -> PASS | FAIL -> PASS | FAIL -> PASS | FAIL -> PASS |
| P3.1 result | B12: dialog fits, buttons >= 44 | INFO -> PASS | FAIL -> PASS | FAIL -> PASS | INFO -> PASS | FAIL -> PASS |
| A1 | L/P | PASS/PASS -> PASS/PASS | PASS/PASS -> PASS/PASS | PASS/PASS -> PASS/PASS | PASS/PASS -> PASS/PASS | PASS/PASS -> PASS/PASS |
| A2 | L/P | PASS/PASS -> PASS/PASS | PASS/PASS -> PASS/PASS | PASS/PASS -> PASS/PASS | PASS/PASS -> PASS/PASS | PASS/PASS -> PASS/PASS |
| A3 | L/P | PASS/PASS -> PASS/PASS | PASS/PASS -> PASS/PASS | PASS/PASS -> PASS/PASS | PASS/PASS -> PASS/PASS | PASS/PASS -> PASS/PASS |

Before values for A1-A3 in portrait were measured with the gate forcibly bypassed. Desktop 1280x720 and 1000x640 (P2.4) are in the summary below: B6/B7/B10/B12 all PASS.

## Measured sizes (CSS px)

Min hand tile (landscape run), before -> after (before is the width/height only; on SE and S9+ the drawn tile was off-screen / covered):

| Device | before | after |
|---|---|---|
| iPhone SE | 36.0 x 50.0 | 36.3 x 50.0 |
| iPhone 14 | 36.2 x 50.0 | 36.3 x 50.0 |
| Pixel 7 | 42.0 x 56.5 | 42.0 x 56.5 |
| Galaxy S9+ | 36.0 x 50.0 | 36.3 x 50.0 |
| iPad Mini | 47.8 x 64.3 | 47.8 x 64.3 |
| Desktop 1280x720 | - | 47.8 x 64.3 |
| Desktop 1000x640 | - | 47.8 x 64.3 |

SE reaches 36.3 x 50.0, so the 32x45 fallback is not needed.

Smallest interactive control per screen (w x h), landscape / portrait:

| Screen | iPhone SE | iPhone 14 | Pixel 7 | Galaxy S9+ | iPad Mini |
|---|---|---|---|---|---|
| nickname dialog | 336.6x44.0 / 248.0x44.0 | 330.8x44.0 / 318.0x44.0 | 330.8x44.0 / 339.1x44.0 | 330.8x44.0 / 248.0x44.0 | 330.8x44.0 / 330.8x44.0 |
| apostle picker | 44.0x44.0 / 44.0x44.0 | 44.0x44.0 / 44.0x44.0 | 44.0x44.0 / 44.0x44.0 | 44.0x44.0 / 44.0x44.0 | 44.0x44.0 / 44.0x44.0 |
| home | 120.0x44.0 / 120.0x44.0 | 120.0x44.0 / 109.6x44.0 | 120.0x44.0 / 120.0x44.0 | 120.0x44.0 / 120.0x44.0 | 120.0x44.0 / 120.0x44.0 |
| public list | 65.6x44.0 / 65.6x44.0 | 65.6x44.0 / 65.6x44.0 | 65.6x44.0 / 65.6x44.0 | 65.6x44.0 / 65.6x44.0 | 65.6x44.0 / 65.6x44.0 |
| room | 44.0x44.0 / 44.0x44.0 | 44.0x44.0 / 44.0x44.0 | 44.0x44.0 / 44.0x44.0 | 44.0x44.0 / 44.0x44.0 | 44.0x44.0 / 44.0x44.0 |
| room settings | 59.8x44.0 / 59.8x44.0 | 59.8x44.0 / 59.8x44.0 | 59.6x44.0 / 59.6x44.0 | 59.6x44.0 / 59.6x44.0 | 59.8x44.0 / 59.8x44.0 |
| table toggles/menu | 54.4x44.0 / - | 54.4x44.0 / - | 54.4x44.0 / - | 54.4x44.0 / - | 62.8x44.0 / - |
| table action bar | 70.4x44.0 / - | 70.4x44.0 / - | 70.4x44.0 / - | 70.4x44.0 / - | 70.4x44.0 / - |
| result dialog (real result) | 65.6x44.0 / - | 65.6x44.0 / - | 65.6x44.0 / - | 65.6x44.0 / - | 65.6x44.0 / - |
| result dialog (synthetic worst case) | 65.6x44.0 / - | 65.6x44.0 / - | 65.6x44.0 / - | 65.6x44.0 / - | 65.6x44.0 / - |

Rotation (gate hides): in-page resize-to-frame time is about 15 ms (Chromium); harness-observed times include Playwright round trips and the busy 3D page (up to about 2 s under 4x CPU throttle). The gate is pure CSS on `body[data-rotate-gate]` plus `@media (orientation: portrait)`, so it drops in the same frame as the rotation.

## Limits

- The synthetic action bars (치/퐁/깡/론/통과, 리치/쯔모/능력/취소) and a worst-case result dialog are injected by the script because bots rarely offer calls or abilities in a run; real ones were measured when they appeared (B11 ability still n/a on most devices).
- Safe-area insets are assumed (iPhone 14: L44/R44/B21, iPad Mini B20, others 0); Playwright cannot emulate env(safe-area-inset-*). The CSS keeps `env()` padding on the table root.
- C16 fps is informational (WebKit/Chromium software rendering on this PC, CPU 4x throttle): iPhone 14, Pixel 7, S9+, iPad and desktop are below 30 fps here.
- The result dialog is measured both as a real one (when reached) and as a synthetic worst case.


Run: 2026-11-23T11:51:11.928Z, base http://127.0.0.1:5391. Chromium devices run with CPU 4x throttle; WebKit has none.
Landscape = lobby, picker, room, bot game, result dialog. Portrait = lobby, picker, room with no gate bypass, then the table (gate must show) and rotating to landscape (gate must go within 500 ms; in-page frame time where available, else harness-observed).
Safe-area is judged against assumed insets (Playwright cannot emulate env(safe-area-inset-*)). Virtual keyboard cannot be emulated (A1 checks position only).

## Summary (L = landscape run, P = portrait run)

| Item | iPhone SE | iPhone 14 | Pixel 7 | Galaxy S9+ | iPad Mini | Desktop 1280x720 | Desktop 1000x640 |
|---|---|---|---|---|---|---|---|
| P1.1 | P PASS | P PASS | P PASS | P PASS | P PASS | - | - |
| P1.2 | P PASS | P PASS | P PASS | P PASS | P PASS | - | - |
| A1 | L PASS / P PASS | L PASS / P PASS | L PASS / P PASS | L PASS / P PASS | L PASS / P PASS | L PASS | L PASS |
| A2 | L PASS / P PASS | L PASS / P PASS | L PASS / P PASS | L PASS / P PASS | L PASS / P PASS | L PASS | L PASS |
| A3 | L PASS / P PASS | L PASS / P PASS | L PASS / P PASS | L PASS / P PASS | L PASS / P PASS | L PASS | L PASS |
| A4 | L PASS / P PASS | L PASS / P PASS | L PASS / P PASS | L PASS / P PASS | L PASS / P PASS | L PASS | L PASS |
| B5 | L PASS / P PASS | L PASS / P PASS | L PASS / P PASS | L PASS / P PASS | L PASS / P PASS | L PASS | L PASS |
| B6 | L PASS | L PASS | L PASS | L PASS | L PASS | L PASS | L PASS |
| B7 | L PASS | L PASS | L PASS | L PASS | L PASS | L PASS | L PASS |
| B8 | L PASS | L PASS | L PASS | L PASS | L PASS | L info | L PASS |
| B9 | L PASS | L PASS | L PASS | L PASS | L PASS | L PASS | L PASS |
| B10 | L PASS | L PASS | L PASS | L PASS | L PASS | L PASS | L PASS |
| B11 | L n/a | - | L n/a | - | - | L n/a | - |
| B12 | L PASS | L PASS | L PASS | L PASS | L PASS | L PASS | L PASS |
| C16 | L PASS | L FAIL | L FAIL | L FAIL | L FAIL | L FAIL | L FAIL |
| fps (avg 10 s) | 32.2 | 17.5 | 15.1 | 16.5 | 14.8 | 9.5 | 11.1 |
| console errors | L0/P0 | L0/P0 | L0/P0 | L0/P0 | L0/P0 | L0/P- | L0/P- |

## iPhone SE (webkit)

### landscape 568x320@2, 39s

- A1 PASS: nickname modal input 337x44@y132, confirm in view=true; nickname box 112,11 160x44
- A2 PASS: confirm 66x44@y253 in view=true, close in view=true, scroll layers=1
- A3 PASS: hero/speech clear of buttons
- A4 PASS: nickname dialog: 2 controls, min 336.6x44.0; apostle picker: 33 controls, min 44.0x44.0; home: 6 controls, min 120.0x44.0; public list: 3 controls, min 65.6x44.0; room: 37 controls, min 44.0x44.0; room settings: 12 controls, min 59.8x44.0
- B10 PASS: table toggles/menu: 10 controls, min 54.4x44.0; action bar [치/퐁/깡/론/통과] min 70.4x44.0; action bar [리치/쯔모/능력/취소] min 70.4x44.0
- B11 n/a: ability button never offered during the sampled turns
- B12 PASS: result dialog (real result): 1 controls, min 65.6x44.0; result panel fits viewport=true, scrollable=false, buttons=1; result dialog (synthetic worst case): 1 controls, min 65.6x44.0
- B5 PASS: gate on table in portrait=true ("휴대폰을 가로로 돌려 주세요 이 게임은 가로 화면에서만 플레이할 수 있습"), app hidden=true, gate gone 28 ms after rotating back (in-page frame n/a ms; limit 500), hand tiles visible=14
- B6 PASS: min hand tile 36.3x50.0px (need 36x50), up to 14 tiles; inside viewport minus insets L0/R0/B0; every tile centre is topmost; 7 taps, 0 blocked
- B7 PASS: no overlap among seat cards/dora/hand/buttons/hint over 15 samples
- B8 PASS: dealing seen, hand shown while dealing in 0/26 polls
- B9 PASS: two-tap mode: first tap selects tile=true; one-tap toggle reachable by touch, pressed=true; later discards are single taps
- C16 PASS: avg 32.2 fps over 10.0s (no CPU throttle available on webkit); lowSpec pressed=false
- screenshots: 19

### portrait 320x568@2, 12s

- A1 PASS: nickname modal input 248x44@y256, confirm in view=true; nickname box 112,25 82x44
- A2 PASS: confirm 66x44@y501 in view=true, close in view=true, scroll layers=1
- A3 PASS: hero/speech clear of buttons
- A4 PASS: nickname dialog: 2 controls, min 248.0x44.0; apostle picker: 33 controls, min 44.0x44.0; home: 6 controls, min 120.0x44.0; public list: 3 controls, min 65.6x44.0; room: 37 controls, min 44.0x44.0; room settings: 12 controls, min 59.8x44.0
- B5 PASS: portrait table: gate covers=true, app hidden=true; after rotating to landscape gate gone in 58 ms (in-page frame n/a ms; limit 500), hand tiles=14, canvas width=566
- P1.1 PASS: lobby: rotate gate hidden; apostle picker: rotate gate hidden; apostle picker: 33 controls, all tappable=true; home: 6 controls, all tappable=true; room: rotate gate hidden; room: 37 controls, all tappable=true
- P1.2 PASS: gate on table only: covers=true, hides 58 ms after rotation (harness-observed 58 ms)
- screenshots: 11

## iPhone 14 (webkit)

### landscape 750x340@3, 56s

- A1 PASS: nickname modal input 331x44@y142, confirm in view=true; nickname box 112,11 160x44
- A2 PASS: confirm 66x44@y273 in view=true, close in view=true, scroll layers=1
- A3 PASS: hero/speech clear of buttons
- A4 PASS: nickname dialog: 2 controls, min 330.8x44.0; apostle picker: 33 controls, min 44.0x44.0; home: 6 controls, min 120.0x44.0; public list: 3 controls, min 65.6x44.0; room: 37 controls, min 44.0x44.0; room settings: 12 controls, min 59.8x44.0
- B10 PASS: table toggles/menu: 10 controls, min 54.4x44.0; action bar [치/퐁/깡/론/통과] min 70.4x44.0; action bar [리치/쯔모/능력/취소] min 70.4x44.0; real action buttons seen: min 70.4x44.0px (need >=44); max 2 at once
- B12 PASS: result dialog (real result): 1 controls, min 65.6x44.0; result panel fits viewport=true, scrollable=false, buttons=1; result dialog (synthetic worst case): 1 controls, min 65.6x44.0
- B5 PASS: gate on table in portrait=true ("휴대폰을 가로로 돌려 주세요 이 게임은 가로 화면에서만 플레이할 수 있습"), app hidden=true, gate gone 235 ms after rotating back (in-page frame n/a ms; limit 500), hand tiles visible=14
- B6 PASS: min hand tile 36.3x50.0px (need 36x50), up to 14 tiles; inside viewport minus insets L44/R44/B21; every tile centre is topmost; 13 taps, 0 blocked
- B7 PASS: no overlap among seat cards/dora/hand/buttons/hint over 31 samples
- B8 PASS: dealing seen, hand shown while dealing in 0/23 polls
- B9 PASS: two-tap mode: first tap selects tile=true; one-tap toggle reachable by touch, pressed=true; later discards are single taps
- C16 FAIL: avg 17.5 fps over 10.0s (no CPU throttle available on webkit); lowSpec pressed=true
- screenshots: 23

### portrait 390x664@3, 14s

- A1 PASS: nickname modal input 318x44@y304, confirm in view=true; nickname box 112,41 152x44
- A2 PASS: confirm 66x44@y597 in view=true, close in view=true, scroll layers=1
- A3 PASS: hero/speech clear of buttons
- A4 PASS: nickname dialog: 2 controls, min 318.0x44.0; apostle picker: 33 controls, min 44.0x44.0; home: 6 controls, min 109.6x44.0; public list: 3 controls, min 65.6x44.0; room: 37 controls, min 44.0x44.0; room settings: 12 controls, min 59.8x44.0
- B5 PASS: portrait table: gate covers=true, app hidden=true; after rotating to landscape gate gone in 257 ms (in-page frame n/a ms; limit 500), hand tiles=14, canvas width=662
- P1.1 PASS: lobby: rotate gate hidden; apostle picker: rotate gate hidden; apostle picker: 33 controls, all tappable=true; home: 6 controls, all tappable=true; room: rotate gate hidden; room: 37 controls, all tappable=true
- P1.2 PASS: gate on table only: covers=true, hides 257 ms after rotation (harness-observed 257 ms)
- screenshots: 11

## Pixel 7 (chromium)

### landscape 863x360@2.625, 63s

- A1 PASS: nickname modal input 331x44@y152, confirm in view=true; nickname box 112,11 160x44
- A2 PASS: confirm 66x44@y293 in view=true, close in view=true, scroll layers=1
- A3 PASS: hero/speech clear of buttons
- A4 PASS: nickname dialog: 2 controls, min 330.8x44.0; apostle picker: 33 controls, min 44.0x44.0; home: 6 controls, min 120.0x44.0; public list: 3 controls, min 65.6x44.0; room: 37 controls, min 44.0x44.0; room settings: 12 controls, min 59.6x44.0
- B10 PASS: table toggles/menu: 10 controls, min 54.4x44.0; action bar [치/퐁/깡/론/통과] min 70.4x44.0; action bar [리치/쯔모/능력/취소] min 70.4x44.0; real action buttons seen: min 70.4x44.0px (need >=44); max 2 at once
- B11 n/a: ability button never offered during the sampled turns
- B12 PASS: result dialog (real result): 1 controls, min 65.6x44.0; result panel fits viewport=true, scrollable=false, buttons=1; result dialog (synthetic worst case): 1 controls, min 65.6x44.0
- B5 PASS: gate on table in portrait=true ("휴대폰을 가로로 돌려 주세요 이 게임은 가로 화면에서만 플레이할 수 있습"), app hidden=true, gate gone 1974 ms after rotating back (in-page frame 20 ms; limit 500), hand tiles visible=14
- B6 PASS: min hand tile 42.0x56.5px (need 36x50), up to 14 tiles; inside viewport minus insets L0/R0/B0; every tile centre is topmost; 8 taps, 0 blocked
- B7 PASS: no overlap among seat cards/dora/hand/buttons/hint over 21 samples
- B8 PASS: dealing seen, hand shown while dealing in 0/8 polls
- B9 PASS: two-tap mode: first tap selects tile=true; one-tap toggle reachable by touch, pressed=true; later discards are single taps
- C16 FAIL: avg 15.1 fps over 10.0s (CPU 4x throttle); lowSpec pressed=true
- screenshots: 20

### portrait 412x839@2.625, 17s

- A1 PASS: nickname modal input 339x44@y391, confirm in view=true; nickname box 112,71 174x44
- A2 PASS: confirm 66x44@y772 in view=true, close in view=true, scroll layers=1
- A3 PASS: hero/speech clear of buttons
- A4 PASS: nickname dialog: 2 controls, min 339.1x44.0; apostle picker: 33 controls, min 44.0x44.0; home: 6 controls, min 120.0x44.0; public list: 3 controls, min 65.6x44.0; room: 37 controls, min 44.0x44.0; room settings: 12 controls, min 59.6x44.0
- B5 PASS: portrait table: gate covers=true, app hidden=true; after rotating to landscape gate gone in 1792 ms (in-page frame 12 ms; limit 500), hand tiles=14, canvas width=837
- P1.1 PASS: lobby: rotate gate hidden; apostle picker: rotate gate hidden; apostle picker: 33 controls, all tappable=true; home: 6 controls, all tappable=true; room: rotate gate hidden; room: 37 controls, all tappable=true
- P1.2 PASS: gate on table only: covers=true, hides 12 ms after rotation (harness-observed 1792 ms)
- screenshots: 11

## Galaxy S9+ (chromium)

### landscape 658x320@4.5, 77s

- A1 PASS: nickname modal input 331x44@y132, confirm in view=true; nickname box 112,11 160x44
- A2 PASS: confirm 66x44@y253 in view=true, close in view=true, scroll layers=1
- A3 PASS: hero/speech clear of buttons
- A4 PASS: nickname dialog: 2 controls, min 330.8x44.0; apostle picker: 33 controls, min 44.0x44.0; home: 6 controls, min 120.0x44.0; public list: 3 controls, min 65.6x44.0; room: 37 controls, min 44.0x44.0; room settings: 12 controls, min 59.6x44.0
- B10 PASS: table toggles/menu: 10 controls, min 54.4x44.0; action bar [치/퐁/깡/론/통과] min 70.4x44.0; action bar [리치/쯔모/능력/취소] min 70.4x44.0; real action buttons seen: min 70.4x44.0px (need >=44); max 2 at once
- B12 PASS: result dialog (real result): 1 controls, min 65.6x44.0; result panel fits viewport=true, scrollable=false, buttons=1; result dialog (synthetic worst case): 1 controls, min 65.6x44.0
- B5 PASS: gate on table in portrait=true ("휴대폰을 가로로 돌려 주세요 이 게임은 가로 화면에서만 플레이할 수 있습"), app hidden=true, gate gone 1593 ms after rotating back (in-page frame 32 ms; limit 500), hand tiles visible=14
- B6 PASS: min hand tile 36.3x50.0px (need 36x50), up to 14 tiles; inside viewport minus insets L0/R0/B0; every tile centre is topmost; 13 taps, 0 blocked
- B7 PASS: no overlap among seat cards/dora/hand/buttons/hint over 27 samples
- B8 PASS: dealing seen, hand shown while dealing in 0/8 polls
- B9 PASS: two-tap mode: first tap selects tile=true; one-tap toggle reachable by touch, pressed=true; later discards are single taps
- C16 FAIL: avg 16.5 fps over 10.1s (CPU 4x throttle); lowSpec pressed=true
- screenshots: 22

### portrait 320x658@4.5, 21s

- A1 PASS: nickname modal input 248x44@y301, confirm in view=true; nickname box 112,40 82x44
- A2 PASS: confirm 66x44@y591 in view=true, close in view=true, scroll layers=1
- A3 PASS: hero/speech clear of buttons
- A4 PASS: nickname dialog: 2 controls, min 248.0x44.0; apostle picker: 33 controls, min 44.0x44.0; home: 6 controls, min 120.0x44.0; public list: 3 controls, min 65.6x44.0; room: 37 controls, min 44.0x44.0; room settings: 12 controls, min 59.6x44.0
- B5 PASS: portrait table: gate covers=true, app hidden=true; after rotating to landscape gate gone in 1642 ms (in-page frame 34 ms; limit 500), hand tiles=14, canvas width=656
- P1.1 PASS: lobby: rotate gate hidden; apostle picker: rotate gate hidden; apostle picker: 33 controls, all tappable=true; home: 6 controls, all tappable=true; room: rotate gate hidden; room: 37 controls, all tappable=true
- P1.2 PASS: gate on table only: covers=true, hides 34 ms after rotation (harness-observed 1642 ms)
- screenshots: 11

## iPad Mini (webkit)

### landscape 1024x768@2, 57s

- A1 PASS: nickname modal input 331x44@y356, confirm in view=true; nickname box 88,38 160x44
- A2 PASS: confirm 66x44@y664 in view=true, close in view=true, scroll layers=0
- A3 PASS: hero/speech clear of buttons
- A4 PASS: nickname dialog: 2 controls, min 330.8x44.0; apostle picker: 33 controls, min 44.0x44.0; home: 6 controls, min 120.0x44.0; public list: 3 controls, min 65.6x44.0; room: 37 controls, min 44.0x44.0; room settings: 12 controls, min 59.8x44.0
- B10 PASS: table toggles/menu: 10 controls, min 62.8x44.0; action bar [치/퐁/깡/론/통과] min 70.4x44.0; action bar [리치/쯔모/능력/취소] min 70.4x44.0; real action buttons seen: min 70.4x44.0px (need >=44); max 2 at once
- B12 PASS: result dialog (real result): 1 controls, min 65.6x44.0; result panel fits viewport=true, scrollable=false, buttons=1; result dialog (synthetic worst case): 1 controls, min 65.6x44.0
- B5 PASS: gate on table in portrait=true ("휴대폰을 가로로 돌려 주세요 이 게임은 가로 화면에서만 플레이할 수 있습"), app hidden=true, gate gone 270 ms after rotating back (in-page frame n/a ms; limit 500), hand tiles visible=14
- B6 PASS: min hand tile 47.8x64.3px (need 36x50), up to 14 tiles; inside viewport minus insets L0/R0/B20; every tile centre is topmost; 13 taps, 0 blocked
- B7 PASS: no overlap among seat cards/dora/hand/buttons/hint over 29 samples
- B8 PASS: dealing seen, hand shown while dealing in 0/22 polls
- B9 PASS: two-tap mode: first tap selects tile=true; one-tap toggle reachable by touch, pressed=true; later discards are single taps
- C16 FAIL: avg 14.8 fps over 10.1s (no CPU throttle available on webkit); lowSpec pressed=true
- screenshots: 23

### portrait 768x1024@2, 17s

- A1 PASS: nickname modal input 331x44@y484, confirm in view=true; nickname box 80,38 160x44
- A2 PASS: confirm 66x44@y904 in view=true, close in view=true, scroll layers=0
- A3 PASS: hero/speech clear of buttons
- A4 PASS: nickname dialog: 2 controls, min 330.8x44.0; apostle picker: 33 controls, min 44.0x44.0; home: 6 controls, min 120.0x44.0; public list: 3 controls, min 65.6x44.0; room: 37 controls, min 44.0x44.0; room settings: 12 controls, min 59.8x44.0
- B5 PASS: portrait table: gate covers=true, app hidden=true; after rotating to landscape gate gone in 287 ms (in-page frame n/a ms; limit 500), hand tiles=14, canvas width=974
- P1.1 PASS: lobby: rotate gate hidden; apostle picker: rotate gate hidden; apostle picker: 33 controls, all tappable=true; home: 6 controls, all tappable=true; room: rotate gate hidden; room: 37 controls, all tappable=true
- P1.2 PASS: gate on table only: covers=true, hides 287 ms after rotation (harness-observed 287 ms)
- screenshots: 11

## Desktop 1280x720 (chromium)

### landscape 1280x720@1, 85s

- A1 PASS: nickname modal input 331x44@y332, confirm in view=true; nickname box 93,38 160x44
- A2 PASS: confirm 66x44@y640 in view=true, close in view=true, scroll layers=0
- A3 PASS: hero/speech clear of buttons
- A4 PASS: nickname dialog: 2 controls, min 330.8x44.0; apostle picker: 33 controls, min 44.0x44.0; home: 6 controls, min 120.0x44.0; public list: 3 controls, min 65.6x44.0; room: 37 controls, min 44.0x44.0; room settings: 12 controls, min 59.6x44.0
- B10 PASS: table toggles/menu: 10 controls, min 62.8x44.0; action bar [치/퐁/깡/론/통과] min 70.4x44.0; action bar [리치/쯔모/능력/취소] min 70.4x44.0; real action buttons seen: min 70.4x44.0px (need >=44); max 2 at once
- B11 n/a: ability button never offered during the sampled turns
- B12 PASS: result dialog (real result): 1 controls, min 65.6x44.0; result panel fits viewport=true, scrollable=false, buttons=1; result dialog (synthetic worst case): 1 controls, min 65.6x44.0
- B5 PASS: gate on table in portrait=true ("휴대폰을 가로로 돌려 주세요 이 게임은 가로 화면에서만 플레이할 수 있습"), app hidden=true, gate gone 2115 ms after rotating back (in-page frame 24 ms; limit 500), hand tiles visible=14
- B6 PASS: min hand tile 47.8x64.3px (need 36x50), up to 14 tiles; inside viewport minus insets L0/R0/B0; every tile centre is topmost; 11 taps, 0 blocked
- B7 PASS: no overlap among seat cards/dora/hand/buttons/hint over 30 samples
- B8 info: dealing phase not observed (too fast or skipped)
- B9 PASS: two-tap mode: first tap selects tile=true; one-tap toggle reachable by touch, pressed=true; later discards are single taps
- C16 FAIL: avg 9.5 fps over 10.1s (CPU 4x throttle); lowSpec pressed=true
- screenshots: 18

## Desktop 1000x640 (chromium)

### landscape 1000x640@1, 75s

- A1 PASS: nickname modal input 331x44@y292, confirm in view=true; nickname box 87,38 160x44
- A2 PASS: confirm 66x44@y573 in view=true, close in view=true, scroll layers=1
- A3 PASS: hero/speech clear of buttons
- A4 PASS: nickname dialog: 2 controls, min 330.8x44.0; apostle picker: 33 controls, min 44.0x44.0; home: 6 controls, min 120.0x44.0; public list: 3 controls, min 65.6x44.0; room: 37 controls, min 44.0x44.0; room settings: 12 controls, min 59.6x44.0
- B10 PASS: table toggles/menu: 10 controls, min 62.8x44.0; action bar [치/퐁/깡/론/통과] min 70.4x44.0; action bar [리치/쯔모/능력/취소] min 70.4x44.0; real action buttons seen: min 110.1x44.0px (need >=44); max 1 at once
- B12 PASS: result dialog (real result): 1 controls, min 65.6x44.0; result panel fits viewport=true, scrollable=false, buttons=1; result dialog (synthetic worst case): 1 controls, min 65.6x44.0
- B5 PASS: gate on table in portrait=true ("휴대폰을 가로로 돌려 주세요 이 게임은 가로 화면에서만 플레이할 수 있습"), app hidden=true, gate gone 1896 ms after rotating back (in-page frame 18 ms; limit 500), hand tiles visible=14
- B6 PASS: min hand tile 47.8x64.3px (need 36x50), up to 14 tiles; inside viewport minus insets L0/R0/B0; every tile centre is topmost; 13 taps, 0 blocked
- B7 PASS: no overlap among seat cards/dora/hand/buttons/hint over 24 samples
- B8 PASS: dealing seen, hand shown while dealing in 0/10 polls
- B9 PASS: two-tap mode: first tap selects tile=true; one-tap toggle reachable by touch, pressed=true; later discards are single taps
- C16 FAIL: avg 11.1 fps over 10.1s (CPU 4x throttle); lowSpec pressed=true
- screenshots: 21

