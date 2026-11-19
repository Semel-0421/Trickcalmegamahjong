# Quick settings (auto win / no calls / auto discard)
Client tests 98/98, typecheck, build pass. Screenshot `quick-settings.jpg`. Reference: the augment game's settings menu (see `docs/design/11_이능마작분석.md`); auto-sort is not included (needs drag reorder).

## What
- `ui/settings.ts`: `QuickSettings`, `loadSettings`/`saveSettings` (localStorage in try/catch, all off by default) and the pure `autoActionFor(view, settings)`.
  - 자동화료: Tsumo, else Ron, as soon as legal (no yaku or points check, same warning as the reference).
  - 후로없음: Pass on chi/pon/kan chances; never passes a Ron or Tsumo.
  - 자동버림: discards the drawn tile; stops for Tsumo, Ron, Riichi, Ankan or Kakan.
- `ui/table.ts`: toggle row under the board (`aria-pressed`, tooltips); `autoPlay` sends after a 350 ms beat; `main.ts` already drops a send when a newer view has arrived, and `pending` blocks double sends. Toggling re-checks the current hand immediately.
- Tests: six pure tests in `settings.test.ts`, one DOM test (`quick_toggle_auto_discards_the_drawn_tile_once`).

## Manual check
Bot game with all three on: the hand played itself to an exhaustive draw in about 14 s with no clicks, and the result overlay appeared (so the next-round confirm stays manual).

## Notes
- Auto actions are client side only; the server turn timer still applies if the tab is hidden and timers are throttled.
- Auto discard in riichi: the only legal discard is the drawn tile, so it works as expected.
- Also corrected here: the earlier HUD change that divided scores by 1000 (see `hud-report.md`).
