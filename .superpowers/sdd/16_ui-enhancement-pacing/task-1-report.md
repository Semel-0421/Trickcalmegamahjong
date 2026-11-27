# Plan 16 Task 1 — Souzu remaster (report after the fact)

Builder: Codex (implementation commits on `main`). Report: Cursor 2026-11-27 status close-out.

## Scope

Plan 16 Task 1 asked for traditional riichi souzu layouts, thicker stalks, and stronger contrast so 1–9삭 stay readable on phone landscapes.

## Evidence on main

| Commit | Note |
|---|---|
| `f8aa490` | Distinguish 8삭; redraw atlases at double resolution |
| `38cb37c` | Facing M/W stalks for 8삭 |
| `5ec5aa7` | Match 8삭 to searched mahjong tile reference |
| `67f069c` | Reinforce 7삭 world-tree sprouts; finish art pass |
| `41c39fe` | World-tree sprout styling on 8삭 |
| `49b8318` | Align suit layouts with Japanese riichi tiles |

Public atlas currently shipped: `client/public/tiles/atlas.png` (also regenerated under plan 17 Task 1 as Hungeul raster).

## Verification (this report)

- `python3 tools/check_epid_assets.py` — OK (portraits/poses; unrelated to souzu glyphs).
- Tile pipeline / full `tools/check.py` not re-run solely for this backfill; atlas bytes are present and tracked.

## Status

Task 1 implementation is treated as **done on main**. This file closes the missing `task-1-report.md` gap so plan 16 can be marked complete except any later visual re-approval the user requests.
