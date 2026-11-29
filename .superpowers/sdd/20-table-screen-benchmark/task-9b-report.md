# Task 9b report: kokushi theme clip draft

Commits: 351cafb (yaku names), 3093b1e (band/hand, double names), plus this commit (T01 clip).

## Encoded files (client/public/fx/yakuman/, from asset-work/yakuman/T01/kokushi_T01.mp4, 8.0 s 1280x720 silent)
- T01.webm: VP9 yuv420p, 1280x720, 8.0 s, no audio, 886,631 bytes (CRF 36)
- T01.mp4: H.264 yuv420p, 1280x720, 8.0 s, no audio, faststart, 878,336 bytes (CRF 26)
- T01-poster.webp: frame at 7.0 s, 102,770 bytes
All under 2 MB. ffprobe: webm `vp9,video,1280,720,yuv420p / 8.000000`; mp4 `h264,video,1280,720,yuv420p / 8.000000` (one video stream each).

## Behaviour
- Theme T01 registers the clip (webm, mp4, poster, 8000 ms); themed path: clip, skip from 3 s, then 3 s title card with the real hand.
- Generic band moved to top 66% (below the face); winning hand row under it at top 79% (tile ~7.1% vh, row <= 90vw).
- Double yakuman lists all yakuman names (excluded local ones too); theme follows the presented one.

## Tests
`npx vitest run`: 36 files, 372 tests passed. `npm run typecheck`: clean.

## Captures (scratch/t9b/, 1920x1080 and 812x375; measure in yakuman-measure.json)
- daisangen-band-{pc,phone}.png: band top 0.608/0.592 vh, hand tiles 0.071 vh
- kokushi13-band-{pc,phone}.png: T01 clip ~5 s in; kokushi13-title-*.png: title card
- double-local-title-*.png: 다이산겐 + 다이샤린 (excluded local) both named
- also double-, daichisei- sets. Tool: tools/screen-capture/yakuman.py (adds double-local case, clip warm-up, t9b output).
