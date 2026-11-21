# Public-test fix 5 — river hints: tsumogiri grey, riichi blue

- `client/src/scene/layout.ts`: river slots get `riichiMark` for the riichi-declaring tile (tsumogiri already set `dim`).
- `client/src/scene/table3d.ts`: `styleFace()` runs on every layout pass (tiles move from hand to river without being rebuilt, so creation-time tint was not enough). Tsumogiri: pale grey `#c9c9c9`, roughness 1 (matte, no shine). Riichi tile: blue tint `#a9cbff`, face stays readable. Colors in `RIVER_TINT`.
- Test: `layout.test.ts` river slots carry the hints.
- Screenshot `shots/t5-river-1366x768.png` is from an early turn; the river tiles are still small on this table (the "bigger table / higher resolution" request is not done in this pass), so the tints are hard to judge by eye at this size.
