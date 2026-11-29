# Task 0 report: capture and measure script

## Built
- `tools/screen-capture/capture.py`: Playwright (Python) script. Per viewport (pc 1920x1080; phone 812x375 with is_mobile, has_touch, scale 2) it fills the nickname, picks the first confirmable apostle in the quick-start picker if one opens, starts a bot game, and plays (discards the drawn tile, passes calls, takes Tsumo/Ron) until it has saved `02-lobby`, `05-ingame`, `06-call`, `08-result` PNGs. Steps that do not appear are recorded under `skipped` in `measure.json`; the run never fails because of them.
- `tools/screen-capture/README.md`: private stack and run instructions.
- `measure.json` (in the out dir): fractional boxes (+ `px`) per viewport and step for hand tile, own hand, seat cards (slot, class), ability button, call buttons, `.hand-result`, result table, last button of `.hand-result` ("다음"), `next_overlaps_table`, lobby `[data-practice]`.

## Commands run
- `cd client && npm ci`; `CARGO_TARGET_DIR=D:/trickcal-cargo-target/check python tools/build_wasm.py`
- Server: `CARGO_TARGET_DIR=D:/trickcal-cargo-target/check TRICKCAL_BIND=127.0.0.1:8797 cargo run -p server`
- Client: `TRICKCAL_WS=ws://127.0.0.1:8797 npx vite --port 5299 --strictPort`. Port 5199 was already taken by another session, so 5299 was used (not touched/killed). Vite binds `localhost`, so the base URL is `http://localhost:5299`, not 127.0.0.1.
- `python tools/screen-capture/capture.py --base-url http://localhost:5299` twice. Both runs wrote the same 9 files (8 PNGs + measure.json), nothing skipped. Each run takes about 10 minutes because the bot round must finish. Both processes were stopped afterwards; ports 8797 and 5299 are free.

## Captured / skipped
pc: 02, 05, 06 (Chi + Pass offered), 08. phone: 02, 05, 06 (Chi + Pass), 08. Skipped: none. No ability button exists yet (null in all steps), as expected before Task 3.

## Measured (run 1; values stable across steps)
| Item | PC 1920x1080 | Phone 812x375 |
|---|---|---|
| Hand tile height | 55 px = 5.1 % of height | 51 px = 13.7 % |
| Hand tile width | 41 px | 38 px |
| `.own-hand` width | 1311 px = 68.3 % (x 13.3 %) | 648 px = 79.8 % (x 10.1 %) |
| `.seat-card` (portrait) width | 70 px = 3.67 % | 44 px = 5.42 % |
| Lobby "빠른 시작" | 120x48 px = 6.25 % x 4.4 % | 120x48 px = 14.8 % x 12.8 % |
| Call buttons | 70x44 px | 44x44 and 51x44 px |
| "다음" button | 66x44 px at y 736-780 | 58x44 px at y 311-355 |
| Result table | y 538-726 (bottom 67 %), h 188 px | y 245-433, h 188 px (bottom 433 > 375: cut off) |

"다음" overlaps the result table at 812x375: **yes** (`next_overlaps_table: true`; the table extends below the viewport and the button sits inside it). At PC: no overlap.

Note: the plan's "hand width 63 % on phone" differs from `.own-hand` (79.8 %); the 14 tiles themselves are what the plan means, so Task 2 should measure tile extents if that matters. `.hand-result` is a card of 32.5 % x 49 % on PC (not full-screen).

## Commit
Only `tools/screen-capture` and this report are committed; PNGs and `scratch/` are not.

## Addendum: hand_tiles_span
`measure.json` now has `hand_tiles_span` per step: union box of all `.own-hand button.hand-tile` (viewport fractions, `count`, `px`). Verified with `--steps 05` (out dir `scratch-span`, own stack on 8797 and 5299):
- PC 1920x1080: 14 tiles, x 616-1207 px, width 590.9 px = **30.8 %** of width (height 54.8 px = 5.1 %).
- Phone 812x375: 14 tiles, x 129-683 px, width 553.7 px = **68.2 %** of width (height 51.3 px = 13.7 %).
So the plan's "now" figures (31 % / 63 %) are tile spans; the phone span is 68.2 % here. Processes stopped; ports 8797 and 5299 free.
