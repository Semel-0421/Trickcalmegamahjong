# Public-test fix 7 — 白 tile readable

Reported: the white "sugar cube" tile was not recognised as 白 (author: a design miss).

- `tools/tiles/build_faces.py`: 白 is now the classic blank tile, a blue double frame, with a small sugar cube kept inside as the Trickcal touch. Public atlas regenerated and committed (private atlas rebuilt locally, not committed). Tile tests OK.
- `shots/t7-haku.png` shows 北 and the new 白.
