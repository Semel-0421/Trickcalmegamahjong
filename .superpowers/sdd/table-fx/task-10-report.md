# Fixed mobile call replay and board updates, task 10

Codex on codex/room-picker from b834a92. Local only, pending review. No protocol, rule, timing, meld placement or deployment changes.

- Added a loopback Playwright replay. Inject full update messages through a fake socket into the real network handler. Reconnect to a fixed position, then burst five ordered steps (tsumogiri, pon, discard, hidden draw, tsumogiri). Check every step and exclude one warmup cycle. No live server or account needed. Use a local production preview and run python tools/phone-smoke/replay.py http://127.0.0.1:5294 result.json --cycles 6.
- Use 1x rendering during group calls on low-spec landscape phones. Restore the normal pixel budget on landing, snap or flush. Allocate source poses only for moving meshes. Coalesce plate and halo changes until the next draw.
- Cache one successful wait-kind result per shell and recompute visible counts. Retry failures. Reuse idle local portraits while tracking equipped title and seat. Active timers, notices and motions still refresh.

## Verification

Local evidence under D:/Trickcalmegamahjong/asset-work/replay-20261213. Chromium D3D11, 568 x 320 DPR 2, low graphics, 4x CPU slowdown and soak.js simulated 35 MP/s fill and 320 MiB/s transfer delays. Active tick intervals exclude idle time. Estimated traffic includes color and depth writes. Main-thread task seconds include all work during the sample. No hardware presentation or energy measurement.

| Six measured cycles | Ticks/s | P95 ms | Over 100 ms | Estimated MiB | Task s |
| --- | ---: | ---: | ---: | ---: | ---: |
| base.json | 46.58 | 50.0 | 0/250 | 242.19 | 4.411 |
| after.json | 50.57 | 33.4 | 0/268 | 207.38 | 4.671 |
| repeat.json | 48.60 | 50.0 | 0/260 | 207.71 | 4.767 |

Both runs met the fixed targets of 35/s, P95 at most 50 ms and fewer than 1% over 100 ms. Main-thread time increased with more draws. No claim of CPU savings. First local run with software rendering was discarded because the simulated delay produced no skipped ticks. No long soak.

Mixed bot sample (mixed/events.jsonl, 20 s limited, two wins and one call) reached 29.70/s, P95 100 ms, 4/98 over 100 ms, worst 216.7 ms. No page errors or context loss. Sustained 30 fps is still open. Next isolate win and round transitions in a fixed replay. After 60 accelerated resets there were zero residual tiles, owned materials or geometry growth. Fixed replay kept 292 DOM nodes and 10 geometries, but post-GC heap increased by about 0.7 MB in after.json. This does not establish long-term stability.

Client build and 549 tests in 55 files passed. Quick 667 x 375 no-scroll passed for lobby, room picker closed and open, and table. Spelling found only the existing valid Three.js material property. Private ports 5294 and 8937 released.
