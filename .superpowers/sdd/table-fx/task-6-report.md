# Accelerated resource lifecycle regression, task 6

Builder Codex, codex/room-picker, base 5b61c27. Local only, pending review.

- Release the mutable face material and outline geometry/material when a tile leaves the board. Keep shared tile geometry, textures and back materials. Release temporary win/draw faces on cleanup. Cover model and atlas swaps and disposal.
- Dispose lobby account and progression subscriptions and matchmaking timers on screen replacement. Construct the lobby only during the winning view transition. The ten-visit test observed 140 stale callback invocations before and zero after, with one nickname update on the current view.
- Use the private preview setup from task 5 with python tools/phone-smoke/soak.py http://127.0.0.1:5294 <fresh-output-directory> --cycles 60. The fast path replaces timed play. A single synchronous browser task renders and clears 60 highlighted tiles per cycle, one warmup followed by 60 measured resets. This simulates resource churn, not elapsed time.
- Evidence in D:/Trickcalmegamahjong/asset-work/mobile-soak-20261213 under cycles-before and cycles-after. Same fixture in production builds. Before, zero tiles, 3660 retained face materials including warmup, 3672 renderer geometries (+3600 after warmup). After, zero tiles and face materials, 12 renderer geometries (+0). No WebGL context losses. Baseline failed the assertion as expected and the updated build passed.
- Build passed. The spelling checker flags the existing Three.js metalness property, which is valid. No UI layout, game rule or clock changes. No new full-match heap, FPS, battery or thermal claim. Prefer accelerated scenario tests for continued optimization.
- Final client tests passed, 537 tests across 53 files. Both private test servers stopped.
