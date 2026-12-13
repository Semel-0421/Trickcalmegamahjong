# Round transition replay and low-spec presentation, task 11

Codex on codex/room-picker from 0051c9c. Local only, awaiting review. No game rule, protocol, timing, scoring or meld layout changes. No push or deployment.

## Reproduce

Build the client and start a local production preview on an isolated port. From the checkout run:

```
python tools/phone-smoke/replay.py http://127.0.0.1:5294 rounds.json --rounds --cycles 2
```

The fake socket sends fixed end-of-hand snapshots and events for a mangan ron and a two-tenpai exhaustive draw per cycle. It checks the presentation, each settled score, focus, win stamp, exactly one next-round acknowledgement, completion of the next deal and retained table canvas. Score changes are fixture data, not engine calculations. The harness clicks next after settlement instead of waiting for the automatic 15 s timeout. No random bot play, live server, network delay or long soak. The fixture uses the default seat artwork and no equipped apostle. Background music and browser scheduling are not seeded.

Chromium D3D11 on a 568 x 320 touch viewport, DPR 2, low graphics, 4x CPU throttling, 35 MP/s and 320 MiB/s simulated wait budget via soak.js. Sample all admitted scene ticks in each phase, including stationary holds and DOM-only score changes. Values are 1000 divided by mean tick spacing, not display FPS or distinct WebGL renders. Cold and repeat cycles included. The diagnostic Long Animation Frame log is asynchronous. Original active animation durations remain in after.scene.durations.

## Implementation

- Reuse stationary wall matrices during dice rolls, invalidate on relayout and keep the preview when the same layout starts dealing. For phone tiers 2 and 3 without zoom, translate the existing board during shake, preserving full-resolution 3D flips and restoring styles on cleanup. Avoid repeated buffer resizing during the reveal.
- Half-size mobile WebP sprite grids for stamp and back layers. No change to timing or desktop assets. Each stamp decodes to about 6 MiB instead of 24 MiB RGBA. All nine sheets checked for alpha and exact half dimensions. Rebuild each back or stamp from the corresponding client/public/fx/win original with ffmpeg -i INPUT -vf "scale=iw/2:ih/2:flags=area,format=yuva420p" -c:v libwebp -q:v 88 -compression_level 4 mobile/OUTPUT. Match result crops and refresh preloads on quality changes.
- Keep the unchanged board inert under results, focus after layout, reuse score text nodes and formatter, limit low-spec counter changes to 30 per second and always apply final values. Use the loaded stamp immediately.
- Defer BGM loads until playback is possible, reject stale completions and retain up to two recent track buffers. Muted or suspended play requests keep only the latest request. Tracks evicted from the cache may need decoding again.

## Results

Local evidence in D:/Trickcalmegamahjong/asset-work/rounds-20261213. Compare before.json (rebuilt 0051c9c, index-C_fFH40R.js) with composite.json (final client build). Both use the same replay driver with saved nickname and result focus checks. Earlier exploratory samples without the saved nickname left a dialog open and are excluded.

| Phase | Before ticks/s | After ticks/s | Before P95 ms | After P95 ms | After >100 ms |
| --- | ---: | ---: | ---: | ---: | ---: |
| Win | 25.81 | 38.20 | 83.3 | 50.0 | 7/233 |
| Draw | 50.69 | 50.73 | 33.4 | 33.4 | 0/186 |
| Settlement | 48.30 | 56.43 | 16.8 | 16.8 | 1/300 |
| Next round and dice | 53.37 | 55.01 | 33.2 | 33.3 | 0/342 |
| Deal | 52.22 | 49.90 | 33.3 | 33.4 | 0/326 |
| All | 45.84 | 49.83 | 33.3 | 33.3 | 8/1387 |

First win 15.33 to 32.29/s, repeat 36.46 to 44.18/s. Main-thread task time 12.050 to 10.059 s, layout count 284 to 188. Original active-tween rate 44.50 to 47.75/s. No page errors or context loss. Aggregate targets met (35/s, P95 at most 50 ms, under 1% over 100 ms). Sustained 30 fps not demonstrated. Worst gap 1100 to 583.3 ms. Seven of eight remaining long gaps occurred during wins. Profile GPU submission and initial asset readiness on a real handset next. No physical heat or battery measurement.

Production build, 552 tests in 55 files, 667 x 375 quick no-scroll checks and two original call cycles passed. Spelling only flagged the existing valid Three.js material property. Private servers stopped.
