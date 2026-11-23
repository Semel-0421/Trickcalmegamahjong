# Task 6 — Corner numbers

- `tools/tiles/build_faces.py`: `corner_number()` draws an Arabic 1–9 (M PLUS Rounded 1c, 30 px in the 128×172 cell, ivory halo) at the top-left of every man, pin and sou face, red on red fives. Honors and the back are untouched.
- Only the script is committed. The private atlas was rebuilt locally into `client/assets-private/tiles/atlas.png` (ignored); the public `client/public/tiles/atlas.png` was regenerated and then restored, per the plan's rule. Rebuild: `python tools/tiles/build_faces.py <MPLUSRounded1c-ExtraBold.ttf>`.
- Test: `test_build_faces.py CornerNumberTest` (needs `TRICKCAL_PUBLIC_FONT`, skipped otherwise). Not part of `check.py`.
- Screenshots: `shots/t6-*` (private atlas, served by the Vite dev plugin).
- Known: the 7-pin's top-left coin sits under the numeral; the halo keeps the digit readable, the coin is partly covered.
- Question: should the regenerated public atlas be committed too? The plan says script only, so the public build still lacks corner numbers.
