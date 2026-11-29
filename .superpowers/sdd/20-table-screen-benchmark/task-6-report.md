# Task 6 report: two-column round result over a table strip

## Files
- `client/src/overlay/winScreen.ts`: `winnerArt()` (apostle art via `profilePortrait`, placeholder letter when the apostle/portrait is missing, name plate); win adds `.result-character` as a panel child, draw adds none; panel gets `has-character` on wins.
- `client/src/styles/room.css`: `.result-layer` aligns the panel to the bottom with a transparent top 34 %; `.hand-result` is a 2-column grid (68fr / 32fr), only `.hand-result-content` scrolls, art top-right, "다음" bottom-right in its own grid row (outside the scroll region, static, >= 44x44); yaku one per line, `font-size: max(14px, 3dvh)`.
- `client/src/styles/hud.css`: short-landscape block: strip 20 %, panel 80dvh, score table ordered before hand/yaku (`order`), yaku 14 px.
- `client/src/overlay/winScreen.test.ts`: Task 1 test adjusted (panel is now grid); new tests for win (character right, outside scroll region, before button) and exhaustive draw (no character, tenpai in content, button present).
- Untouched: lobby.css, table.css, scene/, ui/actions.ts, `--clay-*`.

## Commands
- `npx vitest run` (full, exit 0) and `npx vitest run src/overlay src/ui`: 168 passed in those 16 files.
- Own stack: server 127.0.0.1:8803 (CARGO_TARGET_DIR=D:/trickcal-cargo-target/task6, because the shared `check` dir has a locked server.exe from another session), vite 5303; both stopped afterwards.
- Playwright fixture (win with 7 yaku + dora/red/ura, 13 tiles; and draw) at 1920x1080, 812x375, 667x375; then `capture.py --steps 08` (real run: PC drew exhaustive draw, phone a ron win).

## Measured (fixture; real phone win capture matches)
| viewport | strip (panel top) | left column width | yaku font | button box (x,y,w,h) | result_table_visible_rows |
|---|---|---|---|---|---|
| 1920x1080 win | 36.0 % | 65.4 % | 32.4 px (3.0 %) | 1828,1009,66x44 | 0 of 4 without scrolling (scrollH 847 > 638; table below the 11-line yaku list; only phone rule applies) |
| 1920x1080 draw | 36.0 % | 65.4 % | n/a | same | 4 of 4 |
| 812x375 win | 20.0 % | 64.6 % | 14 px | 741,322,58x44 | 4 of 4 (score table ordered first; scrollH 537 > 282 so yaku below scrolls) |
| 812x375 draw | 20.0 % | 64.6 % | n/a | same | 4 of 4 |
| 667x375 win | 20.0 % | 63.9 % | 14 px | 596,322,58x44 | 4 of 4 |
| 667x375 draw | 20.0 % | 63.9 % | n/a | same | 4 of 4 |
Character art (812x375): x 551..798, y 84..317, name plate under it, button below at y 322..366 (button bottom 366 < 375).

## Notes
- Column width is 64-65 % of the viewport (68fr of the panel minus padding/gap), slightly under the 65-70 % target on phones.
- PC strip is 36 % (within 30-40 %).
- `next_overlaps_table` in measure.json still has the Task 1 false-positive nature (unclipped table box).
- Screenshots copied to `scratch/` (not committed): `08-result-pc.png`, `08-result-phone.png`, `fx-*.png`.
