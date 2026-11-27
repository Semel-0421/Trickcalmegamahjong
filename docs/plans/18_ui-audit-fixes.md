# UI audit fixes after the 2026-11-26 full play
- Builder: Cursor
- Model / effort: inherit, medium
- Branch: handoff-private-tile-sync (the live checkout at `D:/Trickcalmegamahjong`; do not open a second worktree)
- May touch: `client/src/style.css`, `client/src/table-sidebar.css`, `client/src/ui/table.ts`, `client/src/scene/layout.test.ts`, `client/src/ui/table.test.ts`
- Must not touch: `data/abilities.csv`, `docs/design/`, engine, server, bot. In `style.css`, do not revert or restyle the in-progress `--clay-*` token block; only edit the rules named in the tasks.
- Design refs: `DESIGN.md` (44px targets, 36×50 hand tiles, green `#245547` / ivory `#f4efe3` / ink `#20332b`), `docs/plans/15_ui-tooling.ko.md`

**Status:** Complete (landed on main via `dee0b90` and related commits).

## Goal

Clear the defects found by playing a full hanchan (East 1 through South 4, then the result screen) at 667×375 and running the UI inspection on that build.

## Pass criteria (667×375 landscape unless noted)

1. `.seat-card.me` does not intersect `.own-hand`.
2. `.quick-sidebar > button` and `.quick-sidebar .quick-toggle` are at least 44×44 CSS px. The closed control stays on the left edge, vertically centered.
3. `footer` does not cover `.game-over` actions or the hand row. The fan-work notice stays readable.
4. Table overlay surfaces (sidebar, seat card, result panel) use the existing palette tokens, not a new palette.
5. `node tools/phone-smoke/smoke.mjs` against the running client, `cd client && npm run check:no-scroll`, and `python tools/check.py` pass. `client` vitest for `table.test.ts` and `layout.test.ts` passes.

## Tasks

### Task 1: Keep my portrait off the hand

`placeAcross` in `client/src/ui/table.ts` pins `.seat-card[data-slot="bottom"]` to the near wall and only clamps it to `handTop - size`. On the 667×375 table that still overlaps the hand tiles.

- Clamp the bottom of the portrait to the top of `.own-hand` minus 4px, and keep its right edge inside the stage.
- Add a table test that builds a 3D screen and asserts the portrait element is not inside `.own-hand` (structural: the card is a direct child of `.table-stage`, not of `.own-hand`). A pixel intersection check belongs to the browser pass in Task 5, not to vitest.

### Task 2: Restore 44px option controls without moving the slide

`client/src/table-sidebar.css` sets the arrow button to 28px and each option row to 26px. `DESIGN.md` requires 44px.

- Set both to `min-width` / `min-height` 44px.
- Keep `left: max(0px, safe-area)` and `top: 50%` with `translateY(-50%)` in the short landscape query. Do not return to `left: 18%` / `bottom: 42%`.
- Let the open list scroll inside the stage (`max-height` already present). Do not cover the dora strip or the seat portraits.

### Task 3: Stop the footer covering the result and the hand

`footer` is in normal flow but the 3D stage and `.game-over` are tall enough that the notice draws over the lobby button and the bottom of the table at 667×375.

- Give `.table-main` and `.game-over` padding-bottom of at least `44px + 1rem` (the same reserve `footer` already uses for the fullscreen button).
- Do not hide the fan-work notice.

### Task 4: Point table overlays at existing colors

Sidebar, seat cards, and the result surface hard-code `#102941` and `#fff9e7`.

- Replace those two with the existing ink and paper values (`#20332b`, `#fffcf4`) or the variables that already resolve to them.
- Leave the green table felt and the gold turn glow alone.
- Do not add tokens and do not edit the clay-token block.

### Task 5: Verify on the phone viewport

- At 667×375, open a bot game and the result screen. Confirm criteria 1–3 by screenshot.
- Run the three commands in the pass criteria.
- One commit per task, path-scoped. Do not push.

## Out of scope

The 4px left border on two cards (`style.css` around the yaku and ability cards) and the button bounce easing. Both match the current design note. The lobby heading contrast warning from the detector (1:1 on gradient cards) was a sampler miss; do not restyle those headings in this plan.
