# Public-test fix 10 — bigger table view, sharper tiles

Requested: NPC discards and called tiles too small; bigger table, higher tile resolution.

- `client/src/scene/table3d.ts`: the camera moved closer and steeper (position (0,40,29) → look at (0,0,4), was (0,42,34) → (0,0,5)), so rivers and melds render about 8% larger. A tighter FOV (31) made them larger still but pushed the right player's hand under the right-hand profile cards (`profile_overlap.py` failed), so the FOV stays 34 on wide screens.
- `client/src/scene/tileMesh.ts`: face textures use anisotropic filtering (8×), which keeps faces readable at the table's grazing angle.
- Not done: a higher-resolution atlas (cells are 128×172; doubling needs every drawing coordinate in `build_faces.py` scaled). Left for the next plan, with a bigger layout redesign if larger rivers are still wanted.
- Checks: scene tests pass; `profile_overlap.py` OK. Screenshots `shots/t10-table-*`.
