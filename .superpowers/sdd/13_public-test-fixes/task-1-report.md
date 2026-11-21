# Public-test fix 1 — tile-pick abilities could not be clicked

Reported on the test post: 신비비나/비비 abilities only worked after toggling 자동정리; 벨라 could not pick tiles.

- Cause: on the 3D table `.is3d .own-actions` has `pointer-events: none` (only the hand and action bar opt back in). The M7 ability prompt panel is appended inside it, so none of its buttons received clicks. Toggling 자동정리 calls `actions.refresh()`, which redrew the bar with the old plain "UseAbility" button; that legacy path still worked, which is why toggling seemed to fix it.
- Fix: `.is3d .ability-prompt { pointer-events: auto; }` in `client/src/style.css`; `table.ts` keeps the plain ability button out after a refresh while the panel is shown.
- Test: `abilityPrompt.test.ts` guards the CSS rule. Not reproduced in a live game with these apostles (needs the ability condition); the CSS cause is certain from the rules.
