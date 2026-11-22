# Scene report: feedback 2026-11-22 items 2, 4, 5

## Changed (client/src/scene)
- layout.ts
  - Item 2: RIVER_SCALE 1.7 -> 1.45, river starts at z=5.95 (stick lane between panel edge 5.25 and river), WALL_Z 12.6 -> 13. Three rows of 6 fit before the wall. Discards past 18 extend the third row instead of opening a fourth, so 24+ tiles never reach the wall.
  - Item 4: meld tiles scale 1.45 (same as river), MELD_Z 14.8, MELD_X0 11.5. Four kans per seat stay inside the camera view at 1280x720 and 812x375 and clear walls/hands.
  - Item 5: one stick slot `s<seat>` at z=5.6 (in front of the declarer's river), scale 1.2.
  - New exported `TABLE_CAMERA`; table3d.ts uses it (so tests share the real camera).
- panel.ts: removed the 2D riichi stick (drawRiichiStick, STICK).
- table3d.ts: camera constants, stick fly-in starts further out.
- Tests: tableFit.test.ts (bounding boxes, view projection, single stick), panel.test.ts.

## Results
npm test 223 passed (needed `python tools/build_wasm.py` first), typecheck OK, build OK. Branch already contains master 164fa51.

## Open questions
- Visual check at 1280x720 / 812x375 not done (no screenshots saved).
- table.glb sunken wall slots are baked at z=12.6; wall now at 13 (0.4 off, Blender asset not touched).
- Overflow rule (4th row continues the 3rd row) is my choice; the reference may differ.
- Portrait phones (aspect < 1.5) are not covered by the meld-in-view test; at 390x844 melds are slightly cut.
- River tiles got smaller (1.7 -> 1.45) to make room.
