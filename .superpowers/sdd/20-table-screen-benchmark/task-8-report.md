# Task 8 report: re-capture missing steps

Branch: worktree-agent-a08be6e72b936c10f (merged plan branch Tasks 0-7). Stack: server 8811 (`TRICKCAL_BOT_MS=0`), client 5311. Both stopped afterwards.

## Commit A: readable disabled ability button
Cause: `base.css` `button:disabled { opacity: .55 }` stacked on the `.is3d .ability-slot button:disabled` colours, so the label was grey on grey. Fix in `client/src/styles/table.css`: `opacity: 1`, background `#2a3b36`, label `#d6dfdb` (about 10:1), `cursor: not-allowed` and the `title` kept. Enabled styling and sizes unchanged. The new capture (05 phone) shows the label "교단의 심판" readable.

## capture.py changes
- New steps: 01 opening, 04 game start (first frame while dealing), 07 cut-in, 09 final ranking, 10 back in lobby, 11 win result, 12 river 18 (see below). Default `--steps` now runs all.
- Game start now goes through the room flow with 동풍전 (Tonpuu); the quick start is always Hanchan.
- 07: polls for `.table-cutin`, waits 250 ms, re-checks it is still there, then shoots (clip is 900 ms or longer). `cutin_action` is recorded in measure.json.
- 09/10: shot at `.game-over`, then click "로비로", wait for `.lobby`, shoot.
- New `--viewports` option. Viewport sizes unchanged: 1920x1080 PC (not 1822x977) and 812x375 phone.

## Results (all captured in one run, about 6 min per viewport)
PC and phone: 01, 02, 04, 05, 06, 07, 08, 09, 10, 11 captured. 07 was an ability cut-in on both sizes (also seen during play: riichi, ron, tsumo_win on PC; riichi, pon on phone).
**Not captured: 12 (phone ~18 discards per river).** River tiles are drawn in 3D; there is no DOM `.river` (max seen 0) and no exposed discard count, so the trigger never fired. A 18-discard hand would need a hook in the client (for example a `data-` attribute with the river length) or a pixel/time heuristic. `07-cutin-phone.png` shows rivers of about 12 tiles, the longest seen. Not done; needs a decision.

PNG paths (all under `.superpowers/sdd/20-table-screen-benchmark/scratch/`, git-ignored; `measure.json` is there too):
01-opening-{pc,phone}.png, 02-lobby-{pc,phone}.png, 04-gamestart-{pc,phone}.png, 05-ingame-{pc,phone}.png, 06-call-{pc,phone}.png, 07-cutin-{pc,phone}.png, 08-result-{pc,phone}.png, 09-ranking-{pc,phone}.png, 10-backlobby-{pc,phone}.png, 11-winresult-{pc,phone}.png.
Note: the win results (08/11) were bot wins (reading "봇 3 · 쯔모"), not the human's. 08 and 11 are the same kind of screen here.

## Before/after (doc 18 vs new measure.json, all % of viewport)
| Item | Doc 18 (before) | Now PC | Now phone |
|---|---|---|---|
| Hand row (tile span) | PC 31%W x 5.5%H (y83-89); phone 63%W x 14%H | 61-66%W x 11.2%H (y77) | 66-72%W x 14.5%H (y78) |
| Ability button | none (toggle row / menu) | "교단의 심판", 10.0 x 8.9%, x1 y80 | 9.0 x 14%, x0 y79 |
| Portrait (seat card) | PC 3.6%W; phone 7 x 12% | 5.2 x 9.2% | 7.2 x 15.6% |
| Call buttons (치/취소) | PC 8 x 5%; phone 12 x 15% | 3.7 x 4.1% each | 5.4-6.3 x 11.7% each |
| Lobby practice button | PC 6.5 x 4.5%; phone 15 x 14% | 16.0 x 7.0% | 18.0 x 15.0% |
| Hand-result panel | PC 32 x 52%; phone 76 x 93% | 100 x 64% (y36) | 100 x 80% (y20) |
| Result table vs "다음" | phone: table clipped by button | no overlap; 1 visible row (sic: measure counts rows fully inside the scroll region) | no overlap; 4 of 4 rows visible |
| 07 cut-in | capture failed | captured (ability, PC and phone); ability cut-in is only a small "능력 발동" tag by the portrait on phone, and a "론" caption on PC | |
| 09 / 10 | not captured | captured | captured |

Flag: call buttons measure smaller than the doc 18 figures on PC (3.7 x 4.1% vs 8 x 5%). Check whether Task 7 shrank them or the old numbers were estimates.
PC portrait is 5.2% (goal 5-12%), PC hand height 11.2% (goal 14-16%), phone hand width 72% (goal 70-90%).

## 3D hand question
Yes. On the phone captures (e.g. `05-ingame-phone.png`, `07-cutin-phone.png`) a small row of 3D hand tiles with faces shows at the very bottom below the DOM hand row (about y93-96%), plus the drawn tile at the right. PC also shows a green row of tile backs under the DOM hand (`07-cutin-pc.png`).

## check:no-scroll (BASE_URL=http://localhost:5311)
- First full run (both passes): every case passed through `hand-result+fs 1280x720`, then `FAIL setup+fs 1280x720 ... page.waitForTimeout: Page crashed` (renderer crash after ~35 earlier swiftshader contexts in one browser; my `timeout 570` also cut the run short). The earlier non-fs pass showed no crash and gameover passed at all five sizes.
- Re-run `FS=1` alone: **all 30 cases pass**, no crash and no gameover timeout (TRICKCAL_BOT_MS=0 server).
- Cause: cumulative headless-Chromium/swiftshader memory exhaustion when one browser instance runs 10 sizes x 2 passes, not a layout regression. The gameover timeouts of the previous run came from the default paced bots (the script itself says to use BOT_MS=0). I did not compare with master (the failure does not depend on changed code); not fixed. Small possible fix for later: relaunch the browser per pass (`FS` loop) in `check-no-scroll.mjs`.

## Commands
- `npx vitest run` (client): 346 passed (346).
- `CARGO_TARGET_DIR=D:/trickcal-cargo-target/task8 python tools/check.py`: see final message (run last).
- `python tools/check.py`: steps 1-10 pass (unittest, epid assets, fmt, clippy, cargo test, TS export/drift, wasm). Step 11/13 `npm run typecheck` FAILS with 3 TS2345 errors in test files only (src/overlay/winScreen.test.ts x2, src/ui/hud3d.test.ts x1, room.seats tuple type). Not touched by this task (only table.css, capture.py, this report changed), so they predate it; steps 12-13 did not run. Vitest passes because it does not typecheck.
