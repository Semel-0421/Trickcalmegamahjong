# Phone smoke auto-report (plan 14 step 1)

Run: 2026-11-23T10:42:42.571Z, base http://127.0.0.1:5199. Chromium devices run with CPU 4x throttle; WebKit has none.
Landscape = full lobby + bot game flow; portrait = rotate gate check, then lobby layout with the gate bypassed (info only).
Safe-area is judged against assumed insets (Playwright cannot emulate env(safe-area-inset-*)). Virtual keyboard cannot be emulated (A1 checks position only).

## Summary (landscape run; A rows also from portrait with gate bypassed)

| Item | iPhone SE | iPhone 14 | Pixel 7 | Galaxy S9+ | iPad Mini |
|---|---|---|---|---|---|
| A1 | L PASS / P PASS | L PASS / P PASS | L PASS / P PASS | L PASS / P PASS | L PASS / P PASS |
| A2 | L PASS / P PASS | L PASS / P PASS | L PASS / P PASS | L PASS / P PASS | L PASS / P PASS |
| A3 | L PASS / P PASS | L PASS / P PASS | L PASS / P PASS | L PASS / P PASS | L PASS / P PASS |
| A4 | L FAIL / P FAIL | L FAIL / P FAIL | L FAIL / P FAIL | L FAIL / P FAIL | L FAIL / P FAIL |
| B5 | L PASS / P PASS | L PASS / P PASS | L PASS / P PASS | L PASS / P PASS | L PASS / P PASS |
| B6 | L FAIL | L PASS | L PASS | L FAIL | L PASS |
| B7 | L PASS | L PASS | L PASS | L FAIL | L PASS |
| B8 | L PASS | L PASS | L PASS | L PASS | L PASS |
| B9 | L FAIL | L PASS | L PASS | L FAIL | L PASS |
| B10 | L info | L FAIL | L FAIL | L FAIL | L FAIL |
| B11 | L n/a | L n/a | L n/a | L n/a | - |
| B12 | L info | L FAIL | L FAIL | L info | L FAIL |
| C16 | L PASS | L FAIL | L FAIL | L FAIL | L FAIL |
| fps (avg 10 s) | 32.2 | 17.7 | 15.9 | 17.2 | 15.8 |
| console errors | L0/P0 | L0/P0 | L0/P0 | L0/P0 | L0/P0 |

## iPhone SE (webkit)

### landscape 568x320@2, 72s

- A1 PASS: nickname modal input 337x41@y134, confirm in view=true; nickname box 112,11 160x44
- A2 PASS: confirm 88x44@y253 in view=true, close in view=true, scroll layers=1
- A3 PASS: hero/speech clear of buttons
- A4 FAIL: under 44px: 사도: 네르(빡침) 135x39; public dialog under 44px: room-code 160x41 | 참가 66x43
- B10 info: no action buttons appeared
- B11 n/a: ability button never offered during the sampled turns
- B12 info: no result screen within 150s / 40 discards (not reached)
- B5 PASS: gate in portrait=true ("휴대폰을 가로로 돌려 주세요 이 게임은 가로 화면에서만 플레이할 수 있습"), gate hidden after rotating back=true, hand tiles visible=14
- B6 FAIL: min hand tile 36.0x50.0px (need 36x50); 86 elements inside assumed safe-area insets L0/R0/B0; 40 taps, 41 blocked by overlays; 41 hand-tile taps hit an overlay instead
- B7 PASS: no overlap among seat cards/dora/hand/buttons/hint over 44 samples
- B8 PASS: dealing seen, hand shown while dealing in 0/2 polls
- B9 FAIL: two-tap mode: first tap selects tile=false
- C16 PASS: avg 32.2 fps over 10.0s (no CPU throttle available on webkit); lowSpec pressed=false
- notes: hand tile covered at 598,226
- screenshots: 13

### portrait 320x568@2, 8s

- A0-portrait info: portrait lobby is fully hidden by the rotate gate (plan 14 says the lobby must work in portrait)
- A1 PASS: nickname modal input 248x41@y258, confirm in view=true; nickname box 112,19 181x44
- A2 PASS: confirm 88x44@y501 in view=true, close in view=true, scroll layers=1
- A3 PASS: hero/speech clear of buttons
- A4 FAIL: under 44px: 사도: 네르(빡침) 135x39; public dialog under 44px: room-code 160x41 | 참가 66x43
- B5 PASS: portrait gate shown over app=true
- notes: portrait lobby metrics measured with the rotate gate forcibly bypassed
- screenshots: 8

## iPhone 14 (webkit)

### landscape 750x340@3, 52s

- A1 PASS: nickname modal input 331x41@y144, confirm in view=true; nickname box 112,11 160x44
- A2 PASS: confirm 88x44@y273 in view=true, close in view=true, scroll layers=1
- A3 PASS: hero/speech clear of buttons
- A4 FAIL: under 44px: 사도: 네르(빡침) 135x39; public dialog under 44px: room-code 160x41 | 참가 66x43
- B10 FAIL: action buttons min 70x37px (need >=44); max 2 at once; quick-settings controls min 74x32
- B11 n/a: ability button never offered during the sampled turns
- B12 FAIL: result panel fits=true, scrollable=false, buttons=1, under 44px: 다음 66x43
- B5 PASS: gate in portrait=true ("휴대폰을 가로로 돌려 주세요 이 게임은 가로 화면에서만 플레이할 수 있습"), gate hidden after rotating back=true, hand tiles visible=14
- B6 PASS: min hand tile 36.2x50.0px (need 36x50); clear of assumed safe-area insets; 13 taps, 0 blocked by overlays
- B7 PASS: no overlap among seat cards/dora/hand/buttons/hint over 33 samples
- B8 PASS: dealing seen, hand shown while dealing in 0/23 polls
- B9 PASS: two-tap mode: first tap selects tile=true; one-tap toggle reachable by touch, pressed=true; later discards are single taps
- C16 FAIL: avg 17.7 fps over 10.1s (no CPU throttle available on webkit); lowSpec pressed=true
- screenshots: 18

### portrait 390x664@3, 9s

- A0-portrait info: portrait lobby is fully hidden by the rotate gate (plan 14 says the lobby must work in portrait)
- A1 PASS: nickname modal input 318x41@y306, confirm in view=true; nickname box 112,41 152x44
- A2 PASS: confirm 88x44@y597 in view=true, close in view=true, scroll layers=1
- A3 PASS: hero/speech clear of buttons
- A4 FAIL: under 44px: 사도: 네르(빡침) 135x39; public dialog under 44px: room-code 160x41 | 참가 66x43
- B5 PASS: portrait gate shown over app=true
- notes: portrait lobby metrics measured with the rotate gate forcibly bypassed
- screenshots: 8

## Pixel 7 (chromium)

### landscape 863x360@2.625, 69s

- A1 PASS: nickname modal input 331x44@y153, confirm in view=true; nickname box 112,11 160x44
- A2 PASS: confirm 88x44@y293 in view=true, close in view=true, scroll layers=1
- A3 PASS: hero/speech clear of buttons
- A4 FAIL: under 44px: 사도: 네르(빡침) 133x38; public dialog under 44px: room-code 160x44 | 참가 66x41
- B10 FAIL: action buttons min 70x37px (need >=44); max 2 at once; quick-settings controls min 71x32
- B11 n/a: ability button never offered during the sampled turns
- B12 FAIL: result panel fits=true, scrollable=false, buttons=1, under 44px: 다음 66x41
- B5 PASS: gate in portrait=true ("휴대폰을 가로로 돌려 주세요 이 게임은 가로 화면에서만 플레이할 수 있습"), gate hidden after rotating back=true, hand tiles visible=14
- B6 PASS: min hand tile 42.0x56.5px (need 36x50); clear of assumed safe-area insets; 14 taps, 0 blocked by overlays
- B7 PASS: no overlap among seat cards/dora/hand/buttons/hint over 28 samples
- B8 PASS: dealing seen, hand shown while dealing in 0/8 polls
- B9 PASS: two-tap mode: first tap selects tile=true; one-tap toggle reachable by touch, pressed=true; later discards are single taps
- C16 FAIL: avg 15.9 fps over 10.1s (CPU 4x throttle); lowSpec pressed=true
- screenshots: 16

### portrait 412x839@2.625, 9s

- A0-portrait info: portrait lobby is fully hidden by the rotate gate (plan 14 says the lobby must work in portrait)
- A1 PASS: nickname modal input 339x44@y393, confirm in view=true; nickname box 112,71 174x44
- A2 PASS: confirm 88x44@y772 in view=true, close in view=true, scroll layers=1
- A3 PASS: hero/speech clear of buttons
- A4 FAIL: under 44px: 사도: 네르(빡침) 133x38; public dialog under 44px: room-code 160x44 | 참가 66x41
- B5 PASS: portrait gate shown over app=true
- notes: portrait lobby metrics measured with the rotate gate forcibly bypassed
- screenshots: 8

## Galaxy S9+ (chromium)

### landscape 658x320@4.5, 122s

- A1 PASS: nickname modal input 331x44@y133, confirm in view=true; nickname box 112,11 160x44
- A2 PASS: confirm 88x44@y253 in view=true, close in view=true, scroll layers=1
- A3 PASS: hero/speech clear of buttons
- A4 FAIL: under 44px: 사도: 네르(빡침) 133x38; public dialog under 44px: room-code 160x44 | 참가 66x41
- B10 FAIL: action buttons min 70x37px (need >=44); max 2 at once; quick-settings controls min 71x32
- B11 n/a: ability button never offered during the sampled turns
- B12 info: no result screen within 150s / 40 discards (not reached)
- B5 PASS: gate in portrait=true ("휴대폰을 가로로 돌려 주세요 이 게임은 가로 화면에서만 플레이할 수 있습"), gate hidden after rotating back=true, hand tiles visible=14
- B6 FAIL: 41 hand-tile taps hit an overlay instead
- B7 FAIL: overlaps: seat/hint=1324px2
- B8 PASS: dealing seen, hand shown while dealing in 0/8 polls
- B9 FAIL: two-tap mode: first tap selects tile=false
- C16 FAIL: avg 17.2 fps over 10.0s (CPU 4x throttle); lowSpec pressed=true
- notes: hand tile covered at 610,226
- screenshots: 16

### portrait 320x658@4.5, 11s

- A0-portrait info: portrait lobby is fully hidden by the rotate gate (plan 14 says the lobby must work in portrait)
- A1 PASS: nickname modal input 248x44@y302, confirm in view=true; nickname box 112,34 181x44
- A2 PASS: confirm 88x44@y591 in view=true, close in view=true, scroll layers=1
- A3 PASS: hero/speech clear of buttons
- A4 FAIL: under 44px: 사도: 네르(빡침) 133x38; public dialog under 44px: room-code 160x44 | 참가 66x41
- B5 PASS: portrait gate shown over app=true
- notes: portrait lobby metrics measured with the rotate gate forcibly bypassed
- screenshots: 8

## iPad Mini (webkit)

### landscape 1024x768@2, 52s

- A1 PASS: nickname modal input 331x41@y358, confirm in view=true; nickname box 88,38 160x44
- A2 PASS: confirm 88x44@y657 in view=true, close in view=true, scroll layers=0
- A3 PASS: hero/speech clear of buttons
- A4 FAIL: under 44px: 사도: 네르(빡침) 160x39; public dialog under 44px: room-code 160x41 | 참가 66x43
- B10 FAIL: action buttons min 70x37px (need >=44); max 2 at once; quick-settings controls min 63x28
- B12 FAIL: result panel fits=true, scrollable=false, buttons=1, under 44px: 다음 66x43
- B5 PASS: gate in portrait=true ("휴대폰을 가로로 돌려 주세요 이 게임은 가로 화면에서만 플레이할 수 있습"), gate hidden after rotating back=true, hand tiles visible=14
- B6 PASS: min hand tile 47.8x64.3px (need 36x50); clear of assumed safe-area insets; 15 taps, 0 blocked by overlays
- B7 PASS: no overlap among seat cards/dora/hand/buttons/hint over 33 samples
- B8 PASS: dealing seen, hand shown while dealing in 0/2 polls
- B9 PASS: two-tap mode: first tap selects tile=true; one-tap toggle reachable by touch, pressed=true; later discards are single taps
- C16 FAIL: avg 15.8 fps over 10.0s (no CPU throttle available on webkit); lowSpec pressed=true
- screenshots: 18

### portrait 768x1024@2, 9s

- A0-portrait info: portrait lobby is fully hidden by the rotate gate (plan 14 says the lobby must work in portrait)
- A1 PASS: nickname modal input 331x41@y486, confirm in view=true; nickname box 80,38 160x44
- A2 PASS: confirm 88x44@y897 in view=true, close in view=true, scroll layers=0
- A3 PASS: hero/speech clear of buttons
- A4 FAIL: under 44px: 사도: 네르(빡침) 160x39; public dialog under 44px: room-code 160x41 | 참가 66x43
- B5 PASS: portrait gate shown over app=true
- notes: portrait lobby metrics measured with the rotate gate forcibly bypassed
- screenshots: 8


## Findings (bugs, not fixed here)

1. Portrait lobby unreachable: `#rotate-gate` hides the whole app (including lobby) on coarse-pointer portrait, contradicting plan 14 (lobby must work in portrait). Lobby layout itself passes A1-A3 with the gate bypassed; A4 fails there too.
2. iPhone SE (568x320) landscape: the 14-tile hand overflows the right edge (drawn tile at x~598 > viewport 568), so that tile cannot be tapped (B6 FAIL, B9 FAIL). Galaxy S9+ (658x320) likewise (tap at x~610 blocked), and its seat card overlaps the hint text (B7 FAIL, 1324 px2).
3. Touch targets under 44 px: home "사도: <이름>" button (about 38 px high), public-dialog "참가" (66x41), result "다음" button (66x41-43), in-game action buttons (37 px high), quick-setting toggles (28-32 px).
4. Performance: avg fps 15-18 on Pixel 7 / Galaxy S9+ (CPU 4x) and on iPhone 14 / iPad Mini under WebKit on this PC (software rendering, not representative); lowSpec mode auto-enabled in all except iPhone SE (32 fps).
5. The bottom auto-setting toggle row on small landscape screens takes about 1/6 of the height and shrinks the table.

## Not covered / limits

A1 keyboard overlap and safe-area insets are approximations (assumed insets). B9 one-tap is checked by toggling the setting only. B11 ability and B10 chi/pon/kan depend on bot play and often did not appear. B12 reached on 3 of 5 devices within 150 s. C13-C15, C17 and D need real devices. Screenshots here are a subset (table, portrait gate, result per device); the script regenerates the full set.

## How to run

    cd tools/phone-smoke && npm ci && npx playwright install chromium webkit
    node smoke.mjs http://127.0.0.1:5173 --out ../../.superpowers/sdd/14_phone [--devices "Pixel 7"] [--play-s 150]
