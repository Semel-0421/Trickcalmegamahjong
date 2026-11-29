# Task 3 report: dedicated ability button

## Files
- `client/src/ui/actions.ts`: `UseAbility` button (enabled, and disabled with its `title`) goes into a new `div.ability-slot` inside `.own-actions`, no longer into `.action-bar`. `abilityMeter` stays in `.action-bar`. Click guard uses `section.contains`; the river-count bubble avoidance list includes `.ability-slot button`. Picker flow (`picker = "ability"`) unchanged.
- `client/src/ui/table.ts`: moves the slot into `.hand-row` so it is positioned against the hand row.
- `client/src/styles/table.css`: `.ability-slot` styles (min 44x44, disabled style, hidden while dealing). Wide screens: left of the first tile, width 10vw. Landscape phones narrower than 780 px: 44x44 above the hand row at x = own-actions left + 36 px, clear of the quick-sidebar toggle.
- `client/src/ui/table.test.ts`: `ability_button_lives_outside_the_action_bar`.
- `client/src/touchTargets.test.ts`: button >= 44x44 and left of `.own-actions`; `the ability button never narrows the hand row` (pins the original hud.css gutter rules and the narrow-phone placement).
- `tools/screen-capture/capture.py`: `ability_button` selector checks `.ability-slot button` first.
- `hud.css` is unchanged: the earlier `left` shift was reverted, the hand row is never shifted or narrowed.
- Behaviour change: the disabled ability button used to be hidden in 3D (`table-sidebar.css`); it is now shown dimmed with its `title` reason. `abilityPrompt.test.ts` needed no change.

## Commands and results
- `python tools/build_wasm.py`, `cd client && npm ci`
- `npx vitest run`: 34 files / 338 tests pass.
- `npm run check:no-scroll`: "all cases pass".
- Private stack: server 127.0.0.1:8804, vite 5304 (stopped at the end).

## Button box (CSS px), final code
| viewport | x, y, w x h | note |
|---|---|---|
| 1920x1080 | 19.5, 864.6, 192x96 (10.0 %) | left of hand |
| 1024x768 | 45.9, 579.5, 92.2x69.1 | left of hand |
| 812x375 | 2.8, 296.5, 73.2x52.5 | left of hand |
| 667x375 | 51, 250.3, 44x44 | above hand row |
| 568x320 | 50, 198.6, 44x44 | above hand row |

Script overlap checks (button vs every `.seat-card`, every hand tile, the quick sidebar): none at all five sizes. 05/06 PNGs viewed earlier; call buttons stay on the right.

## phone-smoke
The machine was heavily loaded and most reruns stalled for minutes in the dealing phase or an early stage, so there is no single clean five-device run of the exact final code.
Last completed five-device run (identical except the narrow-phone button offset was 0 instead of 36 px): B6 PASS and B10 PASS on iPhone SE, Galaxy S9+, iPad Mini, iPhone 14, Pixel 7. B9 PASS on Galaxy S9+, iPad Mini, iPhone 14; Pixel 7 B9 FAIL ("one-tap toggle not tappable"); iPhone SE B9 not reached. In chromium the one-tap toggle in the expanded sidebar is covered by `.own-hand` with and without the ability slot, so that failure is not caused by the button. B7/P1/C16 fail as in the baseline. Two later iPhone SE reruns with the final code passed the first-tap and one-tap steps (screenshots) but were stopped before results were written.
