# Blender assets report (plan Task 8 core, table/tile/stick design)
Requested by the user directly: research the AMOS REXX3 automatic table, restyle the table, design tiles and the riichi stick to the Trickcal concept, using Blender.

## Files
- `tools/blender/build_assets.py` (run `blender -b -P tools/blender/build_assets.py -- client/public/models [--preview <dir>]`, Blender 5.3 here). Generates everything from code.
- `client/public/models/tile.glb` (13.7 KB, 132 tris), `riichi_stick.glb` (14.3 KB, 244 tris), `table.glb` (94 KB, 1636 tris).
- `client/src/scene/models.ts` (GLTFLoader, merges primitives by material name, flips glTF v), `tileMesh.ts` (`TileFactory(atlas, model?)`), `table3d.ts` (async swap-in, procedural fallback on any load failure).
- Tests: `falls back to procedural tile when glb fails`, `swaps in the Blender tile and table when they load`. Client 87/87, typecheck, build pass.

## Design (reference research)
AMOS REXX3 (大洋技研) sources: my-best.com product page, manuals.plus manual copy. Features borrowed as composition only: sunken wall slots, central score panel, per-seat stick trays with a stick groove, cabinet frame. Dimensions of the real product were not found, so sizes follow the scene units.
Trickcal dressing: world-tree green felt, walnut frame, gold inlay, sprout caps on corners, ivory tile front + green back, stick with gold caps and a gold-ringed red dot.

## Verification
Blender preview renders and an in-game screenshot (bot game in the browser pane): `assets-blender-table.png`, `assets-in-game.jpg`. Tile print orientation checked on flat river tiles (upright); standing hand digits are too small to judge at this zoom.

## Notes / open points
1. The riichi stick GLB is built and loaded (`Models.stick`) but not placed yet; the stick animation is Task 5.
2. Tile faces are still the procedural atlas (Task 8a covers the Trickcal faces: coins, elif, element winds, sugar cube, sprout, seal).
3. Metallic is kept low (gold 0.35) because the scene has no environment map.
4. Table dimensions assume `layout.ts` constants (hand z 12.5, wall ring 9.5, river from 3.2); changing those means re-running the script.
5. In the live Blender session nothing was touched; all work ran headless.
