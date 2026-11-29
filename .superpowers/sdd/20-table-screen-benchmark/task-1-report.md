# Task 1 report: phone round result, "다음" button vs score table

## Finding
On this branch (master + plan/capture tool) the round result was already structurally correct: `.hand-result` is a
column flex limited by `max-height: calc(100dvh - 1.4rem)`, `.hand-result-content` has `min-height: 0; overflow: auto`,
and "다음" is a direct child of the panel after the scroll region with `flex: none`. The reported overlap comes from
`measure.json` comparing the table's **unclipped** layout box (y 245-433, taller than the 375 px viewport) with the
button box (y 311-355). The table is clipped by its scroll region, so nothing is painted under the button.
`next_overlaps_table` stays `true` in `measure.json` after this change for that reason.

## Changes (hardening, no PC visual change)
- `client/src/styles/room.css`: `.hand-result-content` gets `flex: 1 1 auto; overscroll-behavior: contain`;
  `.hand-result > button` gets `position: static` (explicitly never overlaid).
- `client/src/styles/hud.css`: `.hand-result` gets `min-height: 0`.
- `client/src/overlay/winScreen.test.ts`: new test asserting the button is a panel child after (not inside) the scroll
  region, the scroller has `min-height: 0` + `overflow: auto`, the button rule has `flex: none` and no
  absolute/fixed/sticky position, and the panel is a column flex.
- `client/src/style.css` `--clay-*` block untouched.

## Commands and results
- `npm ci`; wasm built with `cargo build -p protocol --target wasm32-unknown-unknown` + `python tools/build_wasm.py`.
- `npx vitest run`: 331 passed (34 files).
- Own stack: server `127.0.0.1:8801`, vite `5301` (both stopped afterwards); `capture.py --steps 08` run before and
  after (outputs in `.superpowers/sdd/20-table-screen-benchmark/{before,after}/`, not committed).
- Playwright fixture (7 yaku, 13 tiles, dora/ura) injecting `buildResultDialog` into the app page, measured at
  812x375, 667x375 and 1920x1080: button `position: static`, not inside the scroll region, `elementFromPoint` at the
  button centre is the button, scroll region bottom <= button top, and after scrolling the region to its end all 4
  table rows are fully inside it (reachable).

## Measured boxes (CSS px, 812x375 real capture, phone)
| | panel (y..bottom) | result_table (unclipped box) | next button |
|---|---|---|---|
| before | 11.2..363.8 | y 244.7, h 188.2 | y 310.8, h 44 |
| after  | 11.2..363.8 | y 209.8, h 188.2 (scroll offset differs per run) | y 310.8, h 44 |

Fixture (812x375 and 667x375 identical): panel 11.2..363.8, scroll region 20.2..306 (scrollHeight 408, clientHeight
286), button 310.8..354.8, so region bottom (306) <= button top (310.8). PC 1920x1080: no scrolling needed
(scrollHeight = clientHeight = 484), button 765..809.

## Follow-up for the planner
- `next_overlaps_table` in `tools/screen-capture/capture.py` should clip the table box to `.hand-result-content`
  (or test `elementFromPoint`); until then it reports a false positive.
- The visible scroll region on phones is only ~286 px, so the score table starts below the fold. Task 6 (two-column
  result layout) is the real readability fix; this task only guarantees no overlap and reachability.
