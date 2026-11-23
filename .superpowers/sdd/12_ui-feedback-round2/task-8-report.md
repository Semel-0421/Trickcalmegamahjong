# Task 8 — Riichi light burst

- `client/src/scene/table3d.ts`: after the `riichiStick` step flies the stick onto the center tray, `riichiBurst()` adds a ring of pale gold points at the stick, expands it and fades it over `STEP_MS.riichiBurst = 1000` ms, then removes it. It is not awaited, so the event queue does not wait an extra second. Low-spec mode uses 8 smaller points instead of 32. A new burst replaces an old one; `flush()`/dispose stop it via the epoch check.
- `TableScene.burstCount()` for tests.
- Test: `riichi light burst` (both modes: count while playing, gone after ~1 s).
- Screenshots: `shots/t8-*` are the standard set; the 1 s burst is not caught by a still frame. Verified by the unit test only, not by eye in the browser.
