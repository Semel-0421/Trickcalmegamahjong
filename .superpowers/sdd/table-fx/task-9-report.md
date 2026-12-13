# Mobile frame stalls, task 9

Codex on codex/room-picker from 3367679. Local only, pending review. No changes to rules, timings, networking, assets or deployment.

- Use the CSS-sized canvas ResizeObserver entry for visibility and size. Keep the synchronous fallback for unobserved scenes and the one-frame resume guard after rotation.
- Read the win anchor before overlay insertion, pass the measured host rect to the effects player and skip duplicate hand construction during 3D reveals.
- Reuse the mounted 3D table through result display and dismissal. Preserve inert state, focus, ready callbacks and the separate reconnect path. Avoid unchanged score writes and stop counting on detached result tables.
- Production client build and 547 tests in 55 files passed. Added coverage for visibility without layout reads, reveal order, result lifecycle, score settlement and dismissal. Spelling flagged only an existing valid Three.js material property. Client scope only.

## Short simulations

Local evidence in D:/Trickcalmegamahjong/asset-work/stalls-20261213 (stats.json and per-run events.jsonl). Private loopback production preview 5294, server 8937, zero bot delay. Chromium 568 x 320 at DPR 2, touch, low graphics, 4x CPU slowdown plus simulated 35 MP/s and 320 MiB/s delays. Measured intervals between consecutive active animation ticks, excluding the initial sample of each phase. These are not displayed hardware frames. Diagnostic runs add Long Animation Frame and scene method tracing. Random matches and host load vary. Runs are not paired replays.

| Run | Limited seconds | Active ticks/s | P95 ms | Over 100 ms | Worst ms |
| --- | ---: | ---: | ---: | ---: | ---: |
| baseline, traced | 20 | 23.17 | 133.3 | 12/178 | 816.6 |
| after, visibility and reveal only, traced | 20 | 18.46 | 150 | 8/68 | 683.2 |
| final, result reuse before counter change, untraced | 30 | 27.58 | 133.2 | 11/154 | 216.7 |
| repeat, same build traced | 20 | 15.81 | 183.3 | 12/103 | 1050 |
| score, complete build traced | 20 | 36.08 | 66.7 | 2/98 | 183.4 |
| check, complete build untraced | 20 | 26.14 | 133.4 | 7/78 | 150 |

The two complete samples each included two wins. Descriptive pooled rate 30.88/s across 176 intervals, P95 100.1 ms, 9/176 above 100 ms. Zero page errors and context losses. No sustained 30 fps claim. Missed diagnostic targets of 35/s, P95 at most 50 ms and fewer than 1% above 100 ms. Earlier stalls clustered at wins, with a 687 ms tick and 492 ms forced layout in distinct frames in repeat. The last traced sample had long gaps on call and tsumogiri. Reproduce those with a fixed event sequence before attributing gains to individual changes. Device heat, power and actual presentation rate remain unmeasured. Both private servers stopped.
