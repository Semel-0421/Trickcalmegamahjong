# Task 13 - First win raster stalls

Builder Codex on codex/room-picker after f08c05e. No server, rules, asset or release changes.

## Reproduction and diagnosis

Use a production preview at an isolated address, then run `python tools/phone-smoke/replay.py http://127.0.0.1:5294 cold.json --cold` in a fresh browser. Repeat with `--tiers --cycles 1` for five grades and a draw. No extra warmup or longer game time. Trace rows give phase, function, relative start ms, duration ms and estimated transfer MiB. Only expensive ticks and scene asset replacements are logged.

Local evidence in D:/Trickcalmegamahjong/asset-work/cold-20261213. Baseline before.json reproduced a 566.5 ms gap. It did not coincide with a model or atlas swap. profile.trace showed GPU raster flushes of 591 and 407 ms, plus 105 and 76 ms WebP decodes during commits. A 2048-square pose atlas was painted into a 40 px profile. compacttrace.trace still showed a 540 ms raster flush just after the animated cut-in was painted. These overlapping events cannot be added together or attributed to a single asset. Forcing CPU canvas raster did not resolve the delay and was discarded.

## Changes

- On low spec reuse portrait thumbnails for small profiles and result art, keeping gesture motion but omitting pose swaps and blinks. Simplify the impact ring, cut-in masks and result shadow. Decode mobile sprite sheets as bitmaps when supported with the existing image fallback.
- Skip unchanged impact coordinates. Composite high-grade phone zoom on the existing board and scale the projected tile anchor with it. Keep flip invalidations, cleanup and desktop camera zoom.
- The intermediate tiers.json recorded a 3250 ms gap at yakuman entry with a 3216 ms animation callback, and generic fallback. The video was not playing during that gap. Keep the existing one-second deadline. No host settings were changed.
- Avoid competing poster fetches on budget devices and use the thumbnail for generic fallback. In verified.json, T03.mp4 became playable after 874 ms but the effect-to-video handoff had a 1650 ms interval. Composite the mobile canvas fade instead of repainting the held stamp every tick and isolate the video layer. Trace video readiness, including off-DOM events.

## Verification

Production Chromium, 568x320 DPR 2, GTX 1070, 4x CDP CPU slowdown, simulated 35 MP/s fill and 320 MiB/s transfer pressure. Values are active scene ticks including holds, not displayed FPS. Compare single-run samples cautiously because cold GPU and host load vary.

| First mangan | ticks/s | p95 ms | worst ms | over 100 ms |
| --- | ---: | ---: | ---: | ---: |
| Cold before.json | 34.05 | 50.1 | 566.5 | 5 |
| Cold repeat.json | 53.41 | 33.3 | 116.7 | 1 |
| Full sequence handoff.json | 52.79 | 33.4 | 83.3 | 0 |

Full sequence after changes averaged 56.02 ticks/s with p95 16.8 ms. 6/3465 intervals exceeded 100 ms (haneman 1, yakuman 1, settlement 3, dice 1), worst 399.9 ms at yakuman +350 ms. T03.mp4 canplay after 277 ms and playback advanced. All six post-deal counts stayed at 11 textures, 12 geometries, 14 owned materials, 136 tiles and one canvas. The separate cold repeat saw a 433.2 ms dice gap. Neither run guarantees sustained 30 fps, battery performance or thermal stability on a phone. Follow up remaining raster stalls on physical hardware. No push, merge or deployment.

Production build, TypeScript, 559 tests across 55 files and quick 667x375 no-scroll checks passed. Spelling review retained the Three.js metalness property.
