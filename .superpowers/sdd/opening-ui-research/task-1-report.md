# Opening removal and UI research

- Base: `origin/master` at `8b54399`.
- Startup has no opening-video gate. The obsolete player, published video, unit tests, stylesheet and smoke-test bypass are removed.
- The browser checks wait for the rendered lobby before interacting with first-visit dialogs.
- The [UI research catalog](../../../docs/reference/04_마작_UI_UX_레퍼런스.md) contains official screen and interaction references for nine games.

## Verification

- WASM generation and the production client build passed. The build contains no opening video. Scoped spelling, script syntax, and diff whitespace checks passed.
- Fresh Chromium desktop and mobile landscape sessions reached the lobby with zero requests under `/opening/`, showed the lobby footer notice and nickname prompt, and reopened the lobby after reload without another nickname prompt.
- WebKit iPhone SE started on the portrait rotate message and reached the lobby and nickname prompt after rotation, with zero opening requests.
- `check:no-scroll` quick mode passed 40 checks across five viewports with and without fullscreen. The full 667×375 run passed all 12 checks including hand result and final standings.
- Vitest reported 513 passes and two failures in `src/ui/m5.test.ts`. Both failures reproduced in the unchanged release checkout with identical client sources before this task.
- The five-device legacy phone smoke reached nickname and lobby checks in landscape. The iPhone SE room check reported overlapping or obscured apostle controls at 568×320. Landscape runs stopped at the one-tap room exit in the harness, while portrait runs stopped waiting for a visible lobby under the rotate gate. The legacy run supplied no table or rotation result. The targeted WebKit check above exercised the current rotate flow.
- Browser checks used an isolated local backend and test data. The work is committed locally for review.
