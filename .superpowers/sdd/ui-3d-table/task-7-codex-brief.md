# Task 7 brief for Codex: win and draw presentations, ready handshake

Plan: `docs/plans/ui-3d-table.md` Task 7 (read it first, plus the spec `docs/superpowers/specs/2026-11-18-3d-table-presentation-design.md` section 6 and the Korean decision notes in `docs/design/05_결정기록.md`). Rules from `AGENTS.md` apply: English code and commits, Korean UI text, commit by path, one commit, no push, no `git add -A`, report in `.superpowers/sdd/ui-3d-table/task-7-report.md`. Do not touch `client/assets-private/` or the untracked `Trickcalmegamahjong/` folder. If the plan and the code disagree, stop and write the question in the report instead of guessing.

Do **Task 6 first** (apostle clip cut-ins, popups, fallback art) or in the same session: tiers 2-5 need the cut-in, `overlay.cutIn(seat, "win", tier, clip?)`.

## Goal
When a `Win` or `Draw` event arrives, play a tiered presentation on the 3D table, never skip or shorten it, show the existing result overlay only afterwards, and send the existing `next_round` ready message only after that. No protocol change.

## What already exists (do not rebuild)
- `client/src/scene/winTier.ts`: `winTier(result)` (1-5) and `drawTier`.
- `client/src/scene/director.ts`: `Director` already turns `Win` into `{ kind: "win", event, tier, index }` and `Draw` into `{ kind: "draw-end", event, tier: 1, index: 0 }` (index counts wins inside one update, so double ron gives 0 then 1). It calls `overlay.winScreen(event, tier, index)` and `sink.animate(step)` in parallel, never flushes or drops these steps, and fires `onPresentationDone` once after the last win/draw step of an update. Catch-up rules only touch non-win steps.
- `client/src/ui/overlay.ts`: `domOverlay(host)` is a **placeholder**: `winScreen` resolves immediately. Replace it with the real thing (plan path: `client/src/overlay/winScreen.ts`; keep `domOverlay` as the entry point that delegates).
- `client/src/scene/table3d.ts`: `animate(step)` returns at once for `win`/`draw-end` steps. Add the scene side here (camera, shake, dim, flash, particles). Use `this.tweens` (speed is a multiplier, so slow-mo is `setSpeed`), keep the epoch guard and the per-tween watchdog pattern, and honor `lowSpec` (no shadows; cut particles).
- `client/src/ui/table.ts`: `feedStage(update)` sends every server `update` to the Director; `resetStage()` makes a new Director on leaving the game (re-register `onPresentationDone` there).
- `client/src/state.ts` `reduce`: on `update` it sets `state.handResult` immediately when the events contain `Win`/`Draw`, and `client/src/ui/render.ts` shows `handOverlay` right away (its button calls `send({ type: "next_round" })`; `main.ts` then clears `handResult`). This is the part to change: the overlay must wait for the presentation.
- Server (`server/src/room.rs`): after a win/draw it waits for every connected human's `next_round` or `result_ms` = 30 s, bots do not wait. Bots now pause `bot_ms` = 500 ms per action (`TRICKCAL_BOT_MS`). Do not change the server.

## Required behavior
1. **Tiers (cumulative)**, from the plan: 1 text "론"/"쯔모" + hand reveal + score; 2 + apostle cut-in (the declaration clip) and a light screen shake; 3 + 0.5 s slow-mo, flash, particles; 4 + camera zoom, strong shake, background dim; 5 + two-stage cut-in (declaration clip, then the `victory` clip), full-screen effect, layered sfx. Suggested lengths at speed 1 (tune if it feels wrong, but state them in the report): tier 1 about 1.8 s, 2 about 2.6 s, 3 about 3.6 s, 4 about 5 s, 5 about 7 s. A winning discard/tsumo should be visible on the table first; reveal the winner's hand (`Win.hand`, `Win.melds`) on the table or in the overlay.
2. **Draw** (`draw-end`): "유국" text plus the tenpai hands revealed (`Draw.tenpai`, `Draw.hands`), tier 1 level.
3. **Double ron**: the second win plays after the first at 0.6x durations (use `index`). `next_round` is sent once, after both.
4. **Handshake**: the result overlay (`handOverlay`) appears only after `onPresentationDone`. Its confirm button sends `next_round`. If the player does nothing, auto-send `next_round` 4 s after the overlay appears (once; clear the timer on confirm and on leaving the table). `next_round` must never be sent before the presentation is done, not even by an auto timer or a second click.
5. **Never skip**: presentation is exempt from catch-up (already true in the Director). A presentation that is running when the page goes to the background must still end (reuse the watchdog idea).
6. **Reconnect**: a reconnect update has `events: []`, so no presentation plays and `state.handResult` stays empty. Decide what the player should see if they reconnect during the result wait (server still waits up to 30 s) and write the choice in the report; do not leave them stuck without a way to send `next_round`.
7. **Sound**: extend `client/src/scene/sfx.ts` with win sounds per tier (WebAudio synth, no files, respects the "효과음끔" setting through the existing `Sfx` muted callback).
8. **Debug trigger** `?debug=win1` .. `?debug=win5` and `?debug=draw`: feed a synthetic update through `feedStage` so each tier can be seen without waiting for a real win (see `client/src/scene/fixtures.ts` for a `winEvent` helper; build `WinResult` values that `winTier` maps to each tier). Keep it out of production paths (only active with the query parameter).

## Tests first (TDD), plan names
- `double ron plays both then readies once`
- `next_round not sent before presentation done`
- `draw shows tenpai hands`
Add: overlay appears only after done; auto-send fires once 4 s after the overlay (fake timers) and not after a manual confirm; tier effects are cumulative (e.g. tier 3 includes the tier 2 cut-in call); durations at speed 1 per tier with a fake clock like the Task 5 tests in `table3d.test.ts`.
Run: `cd client && npm test`, `npm run typecheck`, `npm run build`. Server untouched, but run `cargo test -p server` once before the commit.

## Manual check
`cargo run -p server` (or start `target\debug\server.exe`; on this Windows machine start background processes with PowerShell `Start-Process`, `&` in the bash tool did not keep them alive), `cd client && npx vite --port 5173`, open `http://localhost:5173/`, bot game from the lobby (pick an apostle first). Use the debug triggers for tiers 1-5 and a double ron fixture. Note: the in-app browser pane was hidden and ran about 14 fps with software WebGL, so judge timing with the fake-clock tests and, if possible, in a real Chrome window. Put screenshots in the report; a GIF only if you can capture it smoothly.

## Gotchas learned in Tasks 4-5
- The table screen DOM is rebuilt on every server update (`render()` replaces `main`); anything that must survive (popups, timers, the scene) lives outside it: popups on `<body>`, the scene in the module singleton in `ui/table.ts`.
- Scores are shown exactly as sent (25,000,000 start, riichi stick 1,000,000 by design). Do not divide them.
- `Table3D.snap()` and `flush()` bump an epoch so a stale animation cannot overwrite a newer layout; keep that invariant.
- `KEEP_ON_MY_TURN` in `director.ts` keeps deal/riichi/call steps on my turn (a deviation from the plan, pending the planner's confirmation). Win steps are always kept.
- Slow-mo: `Tweens.speed` is global to the scene; restore it to what the Director set (`setSpeed`) when the effect ends.
- Do not use per-frame allocations in the particle code; the target is a mid-range phone at 30 fps (Task 9 measures it).

## Out of scope
Task 6 art generation beyond what the win cut-in needs, Task 8/8a assets, Task 9 low-spec toggle UI (only honor the existing `lowSpec` flag), any server or protocol change, settings UI.

## Report must include
What changed, test output summary, the chosen tier durations, the reconnect decision, screenshots, deviations from this brief, open questions.

## Updates (2026-11-19, after M6 merge; these override older lines)
- Branch and sync: see `work-split.md`. Continue on `Semel-0421/ui3d-presentation` after Task 6 is committed and reported; `git merge master` before you start.
- Task 6 now exists as a real overlay (`client/src/overlay/`); use its `cutIn(seat, "win", tier)` and its duration constants for the win cut-ins. Cut-ins are flat 2D frames facing the camera (see the Task 6 brief update); do not add 3D apostle meshes.
- `PlayerView` has `sp`, `uses_left`, `effects`; `RiverTile` has optional `face_down`. Nothing in the win flow depends on them, but test fixtures (`scene/fixtures.ts`) were extended; build new fixtures on `dealtView()`.
- Task 9 (Cursor) will edit `table3d.ts` and `ui/table.ts` after your branch is merged, so keep your `table3d.ts` changes grouped (one clearly named section for the win/draw effects) to make that merge easy.

## Planner decisions (2026-11-19, Claude Code; these override everything above)
- **No double ron.** The rules use atamahane (head bump): `docs/design/09_구현규칙.md` §3, decided 2026-11-18. The engine resolves it inside the round, so one update never carries two `Win` events. Drop requirement 3 and the test `double ron plays both then readies once`; replace it with `single win per update readies once`. Keep the Director's `index` handling as is (harmless), but do not build a 0.6x second-win path.
- **Reconnect during the result wait** (requirement 6): show the result overlay without the presentation if the reconnect `Update` arrives while the server is between rounds (the view's last log has the round-end event, or the client receives `Win`/`Draw` in the replayed history); its confirm sends `next_round`; the 4 s auto-send applies. If the client cannot tell, show a small "다음 국 준비" button that sends `next_round`. Record which case you implemented.
- **`KEEP_ON_MY_TURN`** (deal/riichi/call steps are not flushed on my turn): approved as is.

## Updates 2 (2026-11-19, apostle clips; these override older lines)
Task 6 now delivers real animated cut-in clips for apostles that have them (today only 다야(퓨어샤인): 13 clips, 352x352 WebP, `client/public/art/apostles/daya/`), with generated stills as the fallback; see the revised Task 6 brief. Use `cutIn(seat, "win", tier, clip)` with these clip actions:
- Win declaration, tier 2-5: the winner's `ron` (win by ron) or `tsumo_win` (tsumo) clip; tier 5 adds a second stage with `victory`. If the winner's apostle has no clips, the still fallback plus the text is used.
- The seat that dealt in (`Win.from`) gets a short `loss` clip just before the result overlay, tier 3 and above (optional if it makes the flow too long; say what you chose).
- Draw: my seat's `exhaustive` clip if I have clips; otherwise just the "유국" text.
- Tier 1: text only, no cut-in, as in the plan.
- The cut-in lasts the manifest `milliseconds`; the presentation length per tier must include the cut-in time (a 1.7 s declaration plus the effects), so revisit the suggested tier lengths: tier 2 about 3 s, tier 3 about 4 s, tier 4 about 5.5 s, tier 5 about 8 s. State the final numbers in the report.
- Win/draw steps still wait for their whole overlay (the 700 ms wait cap from Task 6 is for non-win steps only).

## Planner decision 2 (2026-11-19, user approved)
Last hand (`game_over` follows the last `Win`/`Draw`): keep the table, play the full presentation and the result overlay, then open the final standings on confirm or 4 s after the overlay appears. Do not send `next_round` in this case. No server or protocol change. Test: `last hand shows presentation then standings without next_round`.

