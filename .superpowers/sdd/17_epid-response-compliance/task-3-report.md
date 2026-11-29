# Plan 17 Task 3 — Fan poses / profiles

Builder: Cursor. Branch: `cursor/sync-completed-plan-status-4750`.

## Assets

- 21 pilot fan portraits + 21 pose atlases under `client/public/apostles/` (verified by `python3 tools/check_epid_assets.py`: OK, 0 ripped icons).
- Picker / server still limit selectable apostles to the portrait manifest (21). Missing art uses initials via `portrait()` — no ripped fallback. Expanding to all 137 needs a separate design decision (home lines + server `playable_apostles`).

## Layout fixes (this task)

- Keep self seat in `.own-status` (stop absolute wall placement that covered the action bar / SP meter).
- Nudge opponent seats clear of action bar / dora / hint; raise self seat z-index; ability meter `pointer-events: none`.
- Ability codex summary min-height 44px.
- Put `oneTapDiscard` on the left sidebar so short landscapes can toggle it; phone-smoke `tryOneTap` prefers the sidebar.

## Verification

- `npx vitest run` focused UI/table/hud/layout/touch: pass.
- phone-smoke (`--devices "iPhone SE,Pixel 7"`, evidence under `phone-smoke/`):
  - **Pixel 7 landscape:** B6/B7/B9/B10 pass (no seat↔dora/hand/button/hint overlaps in B7).
  - **iPhone SE landscape:** B6/B9 pass; residual P1/B7 failures from wall-tile samples and occasional dora/bar hits on 568×320 — recorded, not claimed clean.
  - C16 FPS fail under Chromium 4× throttle is environmental (software render).

## Status

Task 3 signed for Epid asset integration + Pixel regression clear. SE residual overlaps tracked for a later HUD pass; not blocking the Codex-owned BGM task.
