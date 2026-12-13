# Task 12 - Mobile win grades and hand transitions

Builder Codex on codex/room-picker, based on 901b856. Local only. No rules or server changes.

## Scope

- Run a production preview on an isolated port, then run `python tools/phone-smoke/replay.py http://127.0.0.1:5294 output.json --tiers --cycles 1`. The fixture uses synthetic server scores, Daya's ron image, five win grades including Daisangen, a draw, and six score confirmations, dice rolls and deals. The normal two-hand --rounds path remains available.
- Limit low-spec animated preloads, share pending sheet decodes, stagger stamps and warm one mobile background at idle. Prefer MP4 on low spec. Accept canplay within the existing one-second deadline, release abandoned and finished media, and skip video and hybrid requests under reduced motion.
- Stop scheduling table work when hidden, resolve pending animation steps and redraw on return. Finish hidden tier effects. Check post-deal resource counts and stale overlays. Log video mode and confirm playback advances for video presentations.

## Evidence

Local files under D:/Trickcalmegamahjong/asset-work/tiers-20261213. Chromium D3D11 GTX 1070, 568x320 DPR 2, low spec, CPU 4x slowdown and simulated fill and transfer pressure (35 MP/s and 320 MiB/s). Active scene ticks per second include holds. They do not measure displayed frames or the movie frame rate.

| Phase | before.json | final.json | Final worst gap ms |
| --- | ---: | ---: | ---: |
| Mangan | 22.90 | 34.76 | 566.6 |
| Haneman | 49.43 | 51.01 | 183.3 |
| Baiman | 47.39 | 53.66 | 133.3 |
| Sanbaiman | 49.68 | 50.27 | 316.7 |
| Yakuman | 20.32 | 55.52 | 316.6 |
| Draw | 41.38 | 49.73 | 66.7 |
| Settlement | 43.35 | 55.80 | 266.6 |
| Dice | 37.33 | 55.20 | 66.6 |
| Deal | 47.00 | 49.75 | 50.1 |
| Overall | 39.36 | 52.50 | 566.6 |

P95 33.4 to 33.3 ms. Gaps over 100 ms went from 45/2315 to 15/3246. Worst gap went from 2183.2 ms to 566.6 ms. The final run confirmed T03.mp4 playback at 960 px width. Baseline mode was unrecorded. An intermediate run (after.json) used generic fallback and reached only 6.81 ticks/s for mangan under host contention. Host load and playback duration vary, so these single runs cannot isolate the speedup or establish sustained 30 fps. First-win stalls remain a priority.

All six final post-deal snapshots had 11 textures, 12 geometries, 14 owned materials, 136 tiles and one canvas. No context loss or detached scene. This does not exclude leaks or establish device heat and battery behavior.

Production build, type check and 667x375 no-scroll checks passed. All 555 client tests passed in 55 files. No push, merge or deployment.
