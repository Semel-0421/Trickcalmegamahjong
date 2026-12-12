# Mobile sustained bot benchmark, task 5

Builder Codex on codex/room-picker at 03fe63f. Local instrumentation only. No client, gameplay, build, hardware or public server settings changed. Pending Planner review. No merge or push.

## Repeat

Use a production client build, a private release server with TRICKCAL_BIND=127.0.0.1:8937 and TRICKCAL_BOT_MS=0, and a Vite preview with TRICKCAL_WS=ws://127.0.0.1:8937 on 127.0.0.1:5294 (--strictPort). With Python Playwright and Chromium installed, run from the worktree root with a fresh output directory:

    python tools/phone-smoke/soak.py http://127.0.0.1:5294 D:/Trickcalmegamahjong/asset-work/mobile-soak-20261213/repeat --normal 120 --limited 600

Stop both test servers after the run. The tool uses a single touch-enabled Chromium page, 568x320 at DPR 2, low spec, muted, auto discard, auto win and no calls. Play successive bot games without reloading. Collect JS heap and DOM counters at ~15 s intervals, force GC at phase boundaries, roughly every minute and 1.2 s after returning to the lobby. The fixed order, different random hands, forced GC and growing session state confound direct comparisons.

## Interpretation

The second phase uses CDP 4x CPU slowdown and delays the next scene tick after each board render by pixels / 35 MP/s plus estimated bytes / 320 MiB/s. Count eight bytes per pixel and observed WebGL uploads. This models queued work, omitting overdraw, shader costs, caches and general CPU RAM traffic. No hardware underclock. Active rate is 1000 divided by mean milliseconds between consecutive active scene ticks. It includes stalls and excludes idle intervals, individual CSS effects and display presentation. The target is 30 updates/s. CDP task time is relative to elapsed time on the renderer main thread.

## Evidence

D:/Trickcalmegamahjong/asset-work/mobile-soak-20261213/run1 contains report.html, samples.csv, summary.json, events.jsonl, screenshots and sensor traces. See analyze.py and report.py in its parent. Supplemental native.csv samples private browser process bytes during part of the run. GPU readings include all desktop applications. The original nvidia-smi loop buffered output, so the analysis excludes incomplete records and joins later gpu-tail.csv samples after the last complete primary timestamp. The committed runner takes discrete samples to preserve the last block, checks for activity, prints phase summaries and rejects existing output directories.

- 120.30 s normal vs 600.87 s limited. Active scene updates 54.28 vs 21.35/s, P95 16.8 vs 150 ms, gaps over 100 ms 10/1801 vs 274/3270, task time 21.69% vs 72.11%. Five consecutive two-minute bins missed 30/s. No page errors or WebGL context losses recorded.
- Five completed matches. Lobby tiles always zero. GC heap 16.81, 25.39, 36.92, 48.55, 63.62 MiB. Owned materials 875 to 5181, renderer geometries 222 to 1205, DOM nodes 922 to 1878, listeners 258 to 374. Strong evidence of repeated retention. Exact heap ownership still open.
- GTX 1070 via ANGLE D3D11, Ryzen 7 2700, 16 GB RAM. Normal and limited mean board readings 15.94 and 16.18 W. Limited 44-46 C. No phone power or thermal inference.

## Investigation priorities

1. TileFactory.create appends face materials to owned. resetStage calls snap with an empty map and keeps the factory. Check material lifetime at mesh removal and reuse boundaries.
2. Inspect setCallOutline geometry and line material disposal in table3d.ts. Renderer geometry counts do not measure VRAM.
3. Inspect the lobby subscribeAccount callback in lobby.ts. Cleanup depends on account notifications and attached state. Verify retained paths with heap snapshots before assigning the full growth to any single source.
4. Repeat after fixes and test phone battery, temperature, throttling and frame presentation on physical devices. No battery or ADB handset available. This run cannot establish hour-long stability.

No gameplay edits or full client suite rerun for this tooling task.
Final harness smoke passed with 10 s normal and 15 s limited. Verified GPU rows, JavaScript syntax, spelling, report links and viewport overflow at 360 px.
