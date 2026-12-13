# Table rendering refactor, task 2

Codex on codex/room-picker, base 2b5aedf. Local only. Planner review, merge and release pending.

- Share one instanced draw per material group for the wall and other hidden faces. Keep individual transforms for deal, draws, reveals and picking. Dispose of batches on model/atlas replacement. Retain source positions during the wall break and exclude them from duplicate rendering.
- Separate the animated wind halo from the score texture. Address the latest discard by key. Avoid duplicate viewport resets and reuse projected bounds for the three portraits. Win effects skip identical frames while retaining moving anchors, late image arrival, sound, shake, fade and skip.
- Evidence in D:/Trickcalmegamahjong/asset-work/render-perf-20261212. bench.py bundled the actual table and fixture via Vite. Chromium SwiftShader, 568x320 CSS, DPR 2, low-spec, both models loaded, 136 logical pieces including 20 discards, active wind and latest discard. ABBA, 5 s per run after warmup. Before 14.2 / 14.6 fps, after 26.2 / 25.6. Renderer calls per frame 375 to 76. Canvas fillText calls per 5 s 792 / 803 to 0 / 0 after initial paint. See after.jsonl, before.png and after.png. These measurements isolate steady table rendering before the final resize and portrait cleanup.
- WebKit SE bot smoke in development mode passed portrait and rotation checks. C16 failed at 17.3 fps over 6.1 s. No SP label sampled. Synthetic result only in this short run. Unauthenticated requests returned 401. No physical phone, power measurement or full device matrix.
- 530 client tests across 53 suites, type check, production build and diff check passed. Spelling check identified only an existing Three.js material property. tools/check.py stopped at step 4 on unrelated Rust formatting.
- Isolated 1280x720 no-scroll bot match passed all six screens through final standings. Local test servers shut down.
