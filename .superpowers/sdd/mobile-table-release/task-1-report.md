# Mobile table alpha release

Based on origin/main at 7f1955d. Integrated the Cursor-reviewed mobile sidebar, self portrait offset and hand scaling. Preserved the integrated ability codex. Kept discarded-tile inspection available between turns. Placed the unofficial fan notice in options and documented seat-relative meld placement.

The portrait offset participates in layout so the turn hint stays clear. Wide landscape phones reserve space for the gesture bar. The smoke driver selects legal discard buttons on the active turn. CSS checks normalize Windows line endings. The public atlas server integration test uses the same timeout as the production preview test.

Validation on Windows: python tools/check.py printed OK, with 717 Rust workspace tests and 327 client tests. The no-scroll suite covered five resolutions in windowed and fullscreen modes. Three game-over deadlines passed on targeted retries using a zero-delay local bot server. Five device profiles were exercised in Playwright. Hand bounds, HUD clearance and discard input passed across the initial run and targeted reruns; iPhone SE and Pixel 7 confirmed both discard modes in a longer sample. The device runs reported zero browser console errors.

Remaining alpha limitations: emulated portrait bounds still intersect projected wall tiles, and the rendering samples fell below 30 fps. Physical devices and production deployment were not tested.
