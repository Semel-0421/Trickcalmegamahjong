# Task 9 merge report

Merged `master` (`dc0c0a7`, apostle profile portraits and pose animation, plus `213ed18` landscape-only play) into `Semel-0421/ui3d-tile-faces`. Not merged back into master. Not pushed.

`python tools/check.py` finished OK. Client tests 164/164, typecheck, and production build passed.

## Conflicts

- `client/src/style.css`: default hint stays top-right (master). Short phone seat cards keep this branch's single-row layout, SP bar, and hidden ability/uses, plus master's smaller portraits. Those rules are scoped to landscape. The old portrait phone block (`max-width: 600px` and portrait) is a short landscape query instead, so play follows the landscape-only gate.
- `client/src/ui/hud3d.ts`: seat header uses `profilePortrait` with profile motion and `showProfileAbility`. Ability state stays this branch's SP bar, remaining-use line, and effect tooltip. The ability name is text only, so the portrait is not drawn twice.
- `client/src/ui/result.ts`: grouped dialog from `buildResultDialog` stays. Master's old list overlay is dropped.
- `client/src/overlay/winScreen.ts`: the grouped score table now prepends the apostle portrait (with motion) and the ability banner on the name cell.
- `client/src/ui/table.test.ts`: imports keep `reduce` from master and `loadLowSpec` / `saveLowSpec` from this branch.

## Kept from each side

- Master: apostle portraits, profile motion, ability banner cap, landscape-only gate (`#rotate-gate`, orientation lock).
- This branch: saved low-spec mode, ability state display, landscape phone layout (viewport fill, compact seat cards, stage menu), grouped result dialog.
