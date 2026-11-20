# Task 7 — Honor tiles (winds)

- `tools/tiles/build_faces.py`: 東南西北 are drawn by `tall_glyph()`, which renders the glyph on a mask and stretches it vertically by `WIND_STRETCH = 1.25`. Paper and motif colors are blended toward white by `WIND_LIGHTEN = 0.45`, so the ink stands out on a lighter background.
- Only the script is committed; the private atlas was rebuilt locally and the public atlas restored (same rule as task 6).
- Test: `WindGlyphTest.test_winds_tall_on_light_paper` (glyph bbox taller than wide, paper brightness > 215).
- Screenshots: `shots/t7-*`.
- Question: "match the original reference" — I had no reference image in the repo, so 1.25× is a judgment call; the Planner may want to compare with the reference and tune `WIND_STRETCH`.
