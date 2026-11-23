# Phone smoke auto-report (plan 14 step 1)

Run: 2026-11-23T16:15:52.584Z, base http://127.0.0.1:5188. Chromium devices run with CPU 4x throttle; WebKit has none.
Landscape = lobby, picker, room, bot game, result dialog. Portrait = lobby, picker, room with no gate bypass, then the table (gate must show) and rotating to landscape (gate must go within 500 ms; in-page frame time where available, else harness-observed).
Safe-area is judged against assumed insets (Playwright cannot emulate env(safe-area-inset-*)). Virtual keyboard cannot be emulated (A1 checks position only).

## Summary (L = landscape run, P = portrait run)

| Item | iPhone SE | Pixel 7 | Desktop 1280x720 |
|---|---|---|---|
| P1.1 | P FAIL | P FAIL | - |
| P1.2 | P PASS | P PASS | - |
| A1 | L PASS / P PASS | L PASS / P PASS | L PASS |
| A2 | L PASS / P PASS | L PASS / P PASS | L PASS |
| A3 | L PASS / P PASS | L PASS / P PASS | L PASS |
| A4 | L FAIL / P FAIL | L PASS / P FAIL | L PASS |
| B5 | L PASS / P PASS | L PASS / P PASS | L PASS |
| B6 | L FAIL | L PASS | L PASS |
| B7 | L FAIL | L PASS | L PASS |
| B8 | L PASS | L PASS | L PASS |
| B9 | L FAIL | L PASS | L PASS |
| B10 | L PASS | L PASS | L PASS |
| B11 | L n/a | L n/a | L n/a |
| B12 | L PASS | L PASS | L PASS |
| C16 | L PASS | L FAIL | L FAIL |
| fps (avg 10 s) | 30.6 | 12.3 | 7.3 |
| console errors | L0/P0 | L0/P0 | L0/P- |

## iPhone SE (webkit)

### landscape 568x320@2, 47s

- A1 PASS: nickname modal input 356x44@y132, confirm in view=true; nickname box 112,11 160x44
- A2 PASS: confirm 58x44@y244 in view=true, close in view=true, scroll layers=1
- A3 PASS: hero/speech clear of buttons
- A4 FAIL: room: 38 controls, min 44.0x44.0; not tappable/in view: 교단의 심판 44x44 (31,143 hit=P.room-settings)
- B10 PASS: table toggles/menu: 7 controls, min 44.0x44.0; action bar [치/퐁/깡/론/통과] min 70.4x44.0; action bar [리치/쯔모/능력/취소] min 70.4x44.0
- B11 n/a: ability button never offered during the sampled turns
- B12 PASS: result dialog (synthetic worst case): 1 controls, min 57.6x44.0; result panel fits viewport=true, scrollable=false, buttons=1
- B5 PASS: gate on table in portrait=true ("휴대폰을 가로로 돌려 주세요 이 게임은 가로 화면에서만 플레이할 수 있습"), app hidden=true, gate gone 287 ms after rotating back (in-page frame n/a ms; limit 500), hand tiles visible=14
- B6 FAIL: min hand tile 36.0x50.0px (need 36x50), up to 14 tiles; inside viewport minus insets L0/R0/B0; 22 tile centres covered by SECTION.table-screen is3d; 20 taps, 21 blocked; 21 hand-tile taps hit an overlay instead
- B7 FAIL: overlaps: [치/퐁/깡/론/통과] 1 hand tiles outside/covered while the action bar is shown, [리치/쯔모/능력/취소] 1 hand tiles outside/covered while the action bar is shown
- B8 PASS: dealing seen, hand shown while dealing in 0/24 polls
- B9 FAIL: two-tap mode: first tap selects tile=false
- C16 PASS: avg 30.6 fps over 4.0s (no CPU throttle available on webkit); lowSpec pressed=null
- notes: hand tile covered at 519,236; hand tile covered at 519,234; no real result within 25s / 20 discards; only the synthetic dialog was measured
- screenshots: 18

### portrait 320x568@2, 14s

- A1 PASS: nickname modal input 248x44@y256, confirm in view=true; nickname box 112,22 82x44
- A2 PASS: confirm 66x44@y501 in view=true, close in view=true, scroll layers=1
- A3 PASS: hero/speech clear of buttons
- A4 FAIL: room: 38 controls, min 44.0x44.0; not tappable/in view: 네르(빡침)교단의 심판 44x44 (252,490 hit=DIV.apostle-selection apostl) | 다야(퓨어샤인)매지컬☆샤인 44x44 (252,490 hit=DIV.apostle-selection apostl) | 디아나(왕년)부순다 44x44 (252,490 hit=DIV.apostle-selection apostl) | 란몰이 사냥 44x44 (252,490 hit=DIV.apostle-selection apostl) | 리뉴아타임 브레이크 44x44 (252,490 hit=DIV.apostle-selection apostl) | 벨라앳된 존재의 증명 44x44 (252,490 hit=DIV.apostle-selection apostl) | 비비퀵실버랜스 44x44 (252,490 hit=DIV.apostle-selection apostl) | 비비(신성)모든 이를 굽어 44x44 (252,490 hit=DIV.apostle-selection apostl) | 시온 더 다크불릿종.말.의 44x44 (252,490 hit=DIV.apostle-selection apostl) | 실비아소녀에게 오시려고요? 44x44 (252,490 hit=DIV.apostle-selection apostl) | 아야만개설화 44x44 (252,490 hit=DIV.apostle-selection apostl) | 에르핀(왕도)에르피엔 펀치 44x44 (252,490 hit=DIV.apostle-selection apostl) | 에피카교주에게 바칩니다 44x44 (252,490 hit=DIV.apostle-selection apostl) | 요미보름달(가칭) 44x44 (252,490 hit=DIV.apostle-selection apostl) | 우로스압도 44x44 (252,490 hit=DIV.apostle-selection apostl) | 우이말하는대로! 44x44 (252,490 hit=DIV.apostle-selection apostl) | 우이(기억)이젠 피하지 않 44x44 (252,490 hit=DIV.apostle-selection apostl) | 이드너와 나의 우주 44x44 (252,490 hit=DIV.apostle-selection apostl) | 죠안제가 목도한 것을 44x44 (252,489 hit=DIV.apostle-selection apostl) | 클로에쁘띠 세바스티안 44x44 (252,490 hit=DIV.apostle-selection apostl) | 티그(영웅)맹호류 결착 44x44 (252,490 hit=DIV.apostle-selection apostl)
- B5 PASS: portrait table: gate covers=true, app hidden=true; after rotating to landscape gate gone in 56 ms (in-page frame n/a ms; limit 500), hand tiles=13, canvas width=493
- P1.1 FAIL: room: 38 controls, all tappable=false
- P1.2 PASS: gate on table only: covers=true, hides 56 ms after rotation (harness-observed 56 ms)
- screenshots: 11

## Pixel 7 (chromium)

### landscape 863x360@2.625, 55s

- A1 PASS: nickname modal input 356x44@y152, confirm in view=true; nickname box 112,11 160x44
- A2 PASS: confirm 58x44@y284 in view=true, close in view=true, scroll layers=1
- A3 PASS: hero/speech clear of buttons
- A4 PASS: nickname dialog: 2 controls, min 356.4x44.0; apostle picker: 33 controls, min 44.0x44.0; home: 7 controls, min 78.2x44.0; public list: 3 controls, min 57.6x44.0; room: 38 controls, min 44.0x44.0; room settings: 12 controls, min 57.6x44.0
- B10 PASS: table toggles/menu: 7 controls, min 44.0x44.0; action bar [치/퐁/깡/론/통과] min 70.4x44.0; action bar [리치/쯔모/능력/취소] min 70.4x44.0; real action buttons seen: min 70.4x44.0px (need >=44); max 2 at once
- B11 n/a: ability button never offered during the sampled turns
- B12 PASS: result dialog (synthetic worst case): 1 controls, min 57.6x44.0; result panel fits viewport=true, scrollable=false, buttons=1
- B5 PASS: gate on table in portrait=true ("휴대폰을 가로로 돌려 주세요 이 게임은 가로 화면에서만 플레이할 수 있습"), app hidden=true, gate gone 1747 ms after rotating back (in-page frame 25 ms; limit 500), hand tiles visible=14
- B6 PASS: min hand tile 36.3x50.0px (need 36x50), up to 14 tiles; inside viewport minus insets L0/R0/B0; every tile centre is topmost; 8 taps, 0 blocked
- B7 PASS: no overlap among seat cards/dora/hand/buttons/hint over 15 samples
- B8 PASS: dealing seen, hand shown while dealing in 0/8 polls
- B9 PASS: two-tap mode: first tap selects tile=true; one-tap toggle reachable by touch, pressed=true; later discards are single taps
- C16 FAIL: avg 12.3 fps over 4.1s (CPU 4x throttle); lowSpec pressed=null
- notes: no real result within 25s / 6 discards; only the synthetic dialog was measured
- screenshots: 18

### portrait 412x839@2.625, 19s

- A1 PASS: nickname modal input 339x44@y391, confirm in view=true; nickname box 112,44 174x44
- A2 PASS: confirm 66x44@y772 in view=true, close in view=true, scroll layers=1
- A3 PASS: hero/speech clear of buttons
- A4 FAIL: room: 38 controls, min 44.0x44.0; not tappable/in view: 네르(빡침)교단의 심판 44x44 (253,422 hit=DIV.apostle-selection apostl) | 다야(퓨어샤인)매지컬☆샤인 44x44 (253,471 hit=DIV.apostle-selection apostl) | 디아나(왕년)부순다 44x44 (253,520 hit=DIV.apostle-selection apostl) | 란몰이 사냥 44x44 (253,557 hit=DIV.apostle-selection apostl) | 리뉴아타임 브레이크 44x44 (253,556 hit=DIV.apostle-selection apostl) | 벨라앳된 존재의 증명 44x44 (253,556 hit=DIV.apostle-selection apostl) | 비비퀵실버랜스 44x44 (253,557 hit=DIV.apostle-selection apostl) | 비비(신성)모든 이를 굽어 44x44 (253,557 hit=DIV.apostle-selection apostl) | 시온 더 다크불릿종.말.의 44x44 (253,557 hit=DIV.apostle-selection apostl) | 실비아소녀에게 오시려고요? 44x44 (253,556 hit=DIV.apostle-selection apostl) | 아야만개설화 44x44 (253,556 hit=DIV.apostle-selection apostl) | 에르핀(왕도)에르피엔 펀치 44x44 (253,557 hit=DIV.apostle-selection apostl) | 에피카교주에게 바칩니다 44x44 (253,557 hit=DIV.apostle-selection apostl) | 요미보름달(가칭) 44x44 (253,557 hit=DIV.apostle-selection apostl) | 우로스압도 44x44 (253,556 hit=DIV.apostle-selection apostl) | 우이말하는대로! 44x44 (253,556 hit=DIV.apostle-selection apostl) | 우이(기억)이젠 피하지 않 44x44 (253,557 hit=DIV.apostle-selection apostl) | 이드너와 나의 우주 44x44 (253,557 hit=DIV.apostle-selection apostl) | 죠안제가 목도한 것을 44x44 (253,557 hit=DIV.apostle-selection apostl) | 클로에쁘띠 세바스티안 44x44 (253,556 hit=DIV.apostle-selection apostl) | 티그(영웅)맹호류 결착 44x44 (253,568 hit=DIV.apostle-selection apostl)
- B5 PASS: portrait table: gate covers=true, app hidden=true; after rotating to landscape gate gone in 1607 ms (in-page frame 77 ms; limit 500), hand tiles=14, canvas width=656
- P1.1 FAIL: room: 38 controls, all tappable=false
- P1.2 PASS: gate on table only: covers=true, hides 77 ms after rotation (harness-observed 1607 ms)
- screenshots: 11

## Desktop 1280x720 (chromium)

### landscape 1280x720@1, 62s

- A1 PASS: nickname modal input 331x44@y332, confirm in view=true; nickname box 93,38 160x44
- A2 PASS: confirm 66x44@y640 in view=true, close in view=true, scroll layers=0
- A3 PASS: hero/speech clear of buttons
- A4 PASS: nickname dialog: 2 controls, min 330.8x44.0; apostle picker: 33 controls, min 44.0x44.0; home: 7 controls, min 86.2x44.0; public list: 3 controls, min 65.6x44.0; room: 38 controls, min 44.0x44.0; room settings: 12 controls, min 59.6x44.0
- B10 PASS: table toggles/menu: 7 controls, min 44.0x44.0; action bar [치/퐁/깡/론/통과] min 70.4x44.0; action bar [리치/쯔모/능력/취소] min 70.4x44.0; real action buttons seen: min 70.4x44.0px (need >=44); max 2 at once
- B11 n/a: ability button never offered during the sampled turns
- B12 PASS: result dialog (synthetic worst case): 1 controls, min 65.6x44.0; result panel fits viewport=true, scrollable=false, buttons=1
- B5 PASS: gate on table in portrait=true ("휴대폰을 가로로 돌려 주세요 이 게임은 가로 화면에서만 플레이할 수 있습"), app hidden=true, gate gone 3658 ms after rotating back (in-page frame 54 ms; limit 500), hand tiles visible=14
- B6 PASS: min hand tile 48.0x64.5px (need 36x50), up to 14 tiles; inside viewport minus insets L0/R0/B0; every tile centre is topmost; 6 taps, 0 blocked
- B7 PASS: no overlap among seat cards/dora/hand/buttons/hint over 12 samples
- B8 PASS: dealing seen, hand shown while dealing in 0/8 polls
- B9 PASS: two-tap mode: first tap selects tile=true; one-tap toggle reachable by touch, pressed=true; later discards are single taps
- C16 FAIL: avg 7.3 fps over 4.1s (CPU 4x throttle); lowSpec pressed=null
- notes: no real result within 25s / 4 discards; only the synthetic dialog was measured
- screenshots: 19

