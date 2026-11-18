# Task 4 report
Tests: client `npm test` 85/85, `npm run typecheck`, `npm run build` pass. Screenshots: `task-4-desktop.jpg` (1280-class pane), `task-4-phone-landscape.jpg` (812x375).

## What
- `scene/tileMesh.ts`: `RoundedBoxGeometry` tile (segments 1 = 108 tris), 8x5 procedural atlas (34 kinds + 3 red fives + back cell), `TileFactory`. Print on +z, plain back on -z.
- `scene/table3d.ts`: `createTableScene(canvas, {renderer?, lowSpec})` returns null when WebGL is missing. Fixed camera behind my seat, felt plane, `snap`, `pick`, `resize`, `setLowSpec`, rAF loop (renders only while the canvas is connected). `animate` just snaps to `step.to` (motion is Task 5); `setSpeed`/`flush` delegate to `Tweens`.
- `ui/table.ts`: the scene and canvas live in a module-level singleton (render() rebuilds the DOM each update; the canvas is re-attached, scene not rebuilt). 3D mode: canvas + HUD overlay (`.table-center.hud`), `snap(layout(view))` per render, canvas click -> `pick` -> clicks the matching `button.hand-tile` so riichi mode / pending checks stay in `actions.ts`. Without WebGL the old `.board` is rendered (tested in jsdom).
- `layout.ts`: my hand is now sorted ascending for display (matches `ownActions`).
- CSS: stage 16:9, HUD, visually hidden DOM hand row in 3D mode (kept for keyboard/screen reader), compact HUD for max-height 480px.

## Manual check
Server + `vite dev`, bot game from the lobby (needs apostle pick): tiles, walls, rivers, riichi sideways tile, dim tsumogiri render; clicking a hand tile discarded it and the game advanced. Phone landscape 812x375 fits after the compact-HUD rule (screenshot taken before that rule was added; not re-shot).

## Deviations / notes
1. Faces are drawn with 2D canvas text, not by converting `tileSvg` output (sync, no Image decode). Same colors/labels.
2. Tests add `meshCount()`/`project()` to `TableScene` (debug helpers) and a `low spec turns shadows off` test that belongs to Task 9 scope but is trivial.
3. Camera/layout are placeholders: no event animation, riichi sticks, scores on table, or per-seat labels yet. Other seats' hands at the left/right are partly hidden behind the HUD on narrow canvases.
4. No frame-rate measurement yet (Task 9).
