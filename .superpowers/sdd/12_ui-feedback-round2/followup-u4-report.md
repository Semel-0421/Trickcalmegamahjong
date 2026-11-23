# Follow-up U4 — public tile atlas regenerated

User decision 2026-11-20: commit the public atlas with the task 6–7 changes.

- `client/public/tiles/atlas.png` rebuilt with `python tools/tiles/build_faces.py <MPLUSRounded1c-ExtraBold.ttf>` (public font only, OFL). It now has the 1–9 corner numerals on suited tiles and the taller 東南西北 on lighter paper. 88 KB.
- `client/assets-private/` and font files are not committed.
- `test_build_faces.py`: all 8 tests OK with `TRICKCAL_PUBLIC_FONT` set.
- Known: on 1萬 the numeral touches the left end of the 一 stroke; the ivory halo keeps both readable.
