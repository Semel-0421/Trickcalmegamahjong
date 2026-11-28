# Table screen fixes from the 2026-11-28 benchmark
- Builder: Claude subagent (Sonnet, low effort; Codex weekly usage is used up). One subagent per task, each in its own worktree branch cut from master.
- Model / effort: Sonnet, low (Task 2 camera tuning may step up to Sonnet medium if two low-effort attempts miss the numbers)
- Branch: `screen-benchmark/task-N-<slug>` per task, merged by the Planner into master after review and the user's yes
- May touch: `client/src/scene/layout.ts`, `client/src/scene/table3d.ts`, `client/src/scene/*.test.ts`, `client/src/ui/actions.ts`, `client/src/ui/table.ts`, `client/src/ui/hud3d.ts`, `client/src/ui/profile.ts`, `client/src/ui/lobby.ts`, `client/src/ui/result.ts`, `client/src/overlay/winScreen.ts`, `client/src/ui/*.test.ts`, `client/src/overlay/*.test.ts`, `client/src/styles/*.css`, `client/src/table-sidebar.css`, `client/src/table-layout-fix.css`, `tools/screen-capture/` (new), `.superpowers/sdd/20-table-screen-benchmark/`
- Must not touch: engine, server, bot, `data/abilities.csv`, `docs/design/` (Planner only), `client/public/` assets, the `--clay-*` token block in `client/src/style.css`, admin daemon and always-on scripts
- Design refs: [`docs/design/18_테이블화면_벤치마크.md`](../design/18_테이블화면_벤치마크.md) (measurements, 9 proposals, 10-step comparison, 8 implementation items), [`docs/design/17_후로패_배치.md`](../design/17_후로패_배치.md), [`docs/design/05_결정기록.md`](../design/05_결정기록.md) 2026-11-28 (landscape only), `DESIGN.md` (44 px targets, palette), [`reports/온라인 마작 화면 디자인 메타분석.md`](../../reports/온라인%20마작%20화면%20디자인%20메타분석.md), [`reports/온라인 마작 게임 디자인 메타분석.md`](../../reports/온라인%20마작%20게임%20디자인%20메타분석.md)

**Status:** Planned. Not started.

## Goal

Close the gaps found when our table screen was measured against Mahjong Soul, Tenhou, SEGA MJ and Touhou Genso Mahjong: a cut-off result table on phones, a PC hand that is too short, no dedicated ability button, small portraits, a small lobby start button, a plain result layout, and an unmarked default call. Then re-capture the steps the first study missed.

## Scope

- In: the eight implementation items in `18_테이블화면_벤치마크.md`, in that priority order, on PC (1920×1080) and phone landscape (812×375, plus the existing phone-smoke devices).
- Out: portrait (vertical) layouts. The 2026-11-28 decision stands: every screen is landscape and a touch device held upright shows the rotate notice. Do not add portrait rules.
- Out: new art. Portraits, cut-in art and result characters use the existing `client/public/apostles/` fan art or placeholders. No assets from the original game (`07_2차창작가이드라인.md`, Epid reply item 7).
- Out: cut-in length and skip settings (proposal 5) and the dora/riichi-stick HUD move (proposal 6, already matches). Cut-in length needs gameplay video we do not have; it stays an open item below.
- Out: tile face index digits (proposal 8). Already on by default (2026-11-20 decision).

## Pass criteria

Numbers are fractions of the viewport, measured from a screenshot with element bounding boxes (`getBoundingClientRect` for DOM, projected tile corners for the 3D hand).

| # | Item | PC 1920×1080 | Phone 812×375 |
|---|---|---|---|
| P1 | Round result table | — | Every row of the score table and the "다음" button are fully visible without overlap; if the table is taller than the space, it scrolls inside its own region and the button stays below it |
| P2 | My hand height (top of tallest tile to bottom of hand row) | 14–16 % of viewport height (now 5.5 %) | keep ≥ 14 % (now 14 %) |
| P2 | My hand width (14 tiles incl. draw) | not narrower than now (31 %) | ≥ 70 % of viewport width (now 63 %), and no tile outside the stage |
| P2 | Camera tilt | 50–60° from the table plane (now about 56° from `TABLE_CAMERA` position `[0,40,29]` → lookAt `[0,0,2]`); record the final value | same |
| P2 | Opposite river | all 4 rivers and the centre panel still fully in view | same |
| P3 | Ability button | dedicated button anchored bottom-left, width ≈ 10 % of viewport (9–12 %), ≥ 44×44 CSS px, on the opposite side from the call buttons | same anchor, ≥ 44×44 px; no longer only inside "메뉴" |
| P4 | Portraits | each seat portrait width ≥ 5 % of viewport width (now 3.6 %) | ≥ 7 % (keep current), no overlap with hand or rivers |
| P4 | Ability gauge | an SP/uses gauge is attached to each seated apostle's portrait | same |
| P5 | Lobby "빠른 시작" | button width ≥ 15 % of viewport width (now 6.5 %), height ≥ 6 % | keep ≥ 15×14 %, no scroll (`npm run check:no-scroll`) |
| P6 | Round result layout | table strip kept visible at the top (≈ 30–40 % height), yaku and points on the left, the winner's character on the right | same layout or a stacked variant that keeps P1 |
| P7 | Call buttons | when a call is offered, one button is visually marked as default (the non-pass call; "취소"/Pass stays present) and has keyboard focus | same, buttons ≥ 44×44 px |
| P8 | Re-capture | screenshots for steps 07 (cut-in at its peak), 09 (final ranking), 10 (back in lobby) at both sizes | same |

Always: `python tools/check.py` passes (use `CARGO_TARGET_DIR=D:/trickcal-cargo-target/check` because the play server locks the default target), `cd client && npx vitest run` passes, `cd client && npm run check:no-scroll` passes, `node tools/phone-smoke/smoke.mjs <baseUrl>` passes (44 px targets, hand tile size, overlaps, rotate gate). Never use ports 8787, 5173, 8790 or 3001; run the preview on 5199 (`npx vite --port 5199 --strictPort`) and stop it when done.

## Order and dependencies

```
T0 capture script ──┬─> T1 result table bug ──> T6 result layout
                    ├─> T2 hand + camera ──┬─> T3 ability button ──> T4 portraits + gauge
                    │                      └─> T7 default call highlight
                    ├─> T5 lobby button (independent)
                    └─> T8 re-capture (last, after T1–T7 merge)
```

- T0 first: every later task proves its numbers with it.
- T1 before T6: T6 rewrites the same result panel; fix the bug first so it ships alone.
- T2 before T3, T4 and T7: the camera and hand size decide how much room is left bottom-left (ability), at the corners (portraits) and on the right (calls).
- T3 before T4: the gauge moves next to the portrait and the ability button must not duplicate it.
- T5 touches only the lobby and can run in parallel with T1–T4 (different files).
- T7 touches `ui/actions.ts` like T3; run it after T3 merges, not in parallel.
- T8 runs on master after the others merge.

## Tasks

### Task 0: Capture and measure script

Add `tools/screen-capture/capture.py` (Python Playwright, already used by `tools/_shot.py`; the project skill `webapp-testing` describes the pattern).

- Inputs: `--base-url` (default `http://127.0.0.1:5199`), `--out` (default `.superpowers/sdd/20-table-screen-benchmark/scratch/`), `--steps` list.
- For each viewport (1920×1080, 812×375 with `isMobile`, `hasTouch`): open the client, start a bot game ("빠른 시작"), and save PNGs for steps 02 lobby, 05 in game, 06 call offered, 08 round result.
- Also write `measure.json`: viewport-relative boxes for `.own-hand` (and projected hand tiles for 3D), `.seat-card` per slot, the ability button, call buttons, `.hand-result` table and its "다음" button, lobby `[data-practice]`.
- Add `tools/screen-capture/README.md` (how to run, the port rule).
- Done when the script runs twice in a row against a 5199 preview and writes the same set of files. No test is required for the script itself.

### Task 1: Phone round result table is cut off (bug)

Where: `client/src/overlay/winScreen.ts` (builds the round result), `client/src/styles/room.css` (`.hand-result`, `.hand-result-content`, `.hand-result > button`), `client/src/styles/hud.css` (`.hand-result` max-height and the short-landscape block around lines 264 and 341).

- Make `.hand-result-content` the only scrolling region (`min-height: 0; overflow: auto`) inside a column flex `.hand-result` limited to the stage height, with the "다음" button `flex: none` after it, never overlaid.
- Add a vitest in `client/src/ui/result.test.ts` or `overlay/winScreen.test.ts` that asserts the button follows the content in DOM order and is not absolutely positioned over it.
- Pass: P1 by screenshot at 812×375 and 667×375 with a long yaku list (fixture with many yaku).

### Task 2: Bigger hand and camera check

Where: `client/src/scene/layout.ts` (`MY_HAND_SCALE` 1.3, `MY_HAND_Z` 17.2, `HAND_X0`, `TABLE_CAMERA` position/lookAt/`fovWide` 33/`fovNarrow` 50/`narrowBelow` 1.5), `client/src/scene/table3d.ts` (camera setup and resize), tests `client/src/scene/layout.test.ts`, `client/src/scene/tableFit.test.ts`, `client/src/scene/table3d.test.ts`.

- On PC the hand is short because the wide FOV keeps the whole table in frame. Raise the hand scale and/or bring my hand row toward the camera; move the camera only within 50–60° tilt.
- On phones widen the hand to ≥ 70 % by scale or by spreading `HAND_X0`; keep it inside the stage.
- Keep the meld placement rule (`17_후로패_배치.md`) and the opposite river in view; update `tableFit.test.ts` expectations instead of deleting them.
- The project skill `threejs-fundamentals` covers FOV and resize.
- Pass: P2 rows on both sizes, numbers from `measure.json`.

### Task 3: Dedicated ability button

Where: `client/src/ui/actions.ts` (the `UseAbility` button and `abilityMeter` are appended into `.action-bar` around lines 340–363), `client/src/ui/table.ts` (`stage-menu` "메뉴" around line 649 holds the toggle row on phones), `client/src/styles/table.css`, `client/src/table-sidebar.css`.

- Move the active-ability button out of `.action-bar` into its own element anchored bottom-left of `.table-stage` (safe-area aware), width ≈ 10 % of the viewport, min 44×44 px. Keep the disabled state and its `title` reason.
- On phones it is visible on the table, not only in "메뉴". The menu may keep the codex and toggles.
- It must not overlap the hand, the quick sidebar or the bottom-left portrait; if it meets the portrait, move the portrait (T4), not the button.
- Update `ui/abilityPrompt.test.ts`, `ui/table.test.ts`, `client/src/touchTargets.test.ts` where they look for the button inside `.action-bar`.
- Pass: P3 on both sizes; phone-smoke 44 px targets pass.

### Task 4: Larger portraits and ability gauge

Where: `client/src/styles/table.css` (`--portrait: clamp(44px, 7vh, 4.4rem)` for `.table-screen.is3d`, phone override `clamp(44px, 9vh, 3.6rem)` around line 223), `client/src/ui/hud3d.ts` (seat cards), `client/src/ui/profile.ts`, `client/src/ui/actions.ts` (`abilityMeter`).

- Raise the PC portrait so its width is ≥ 5 % of the viewport (≈ 96 px at 1920). Keep phones at ≥ 7 %.
- Show an SP/uses gauge on each seat card for seats with an apostle. My own gauge moves from the action bar to my portrait. Opponents' gauges show only public information (SP and uses already in `PlayerView`); do not expose hidden state.
- Pass: P4; no overlap in phone-smoke; `hud3d.test.ts` covers the gauge for all four seats.

### Task 5: Lobby start button

Where: `client/src/ui/lobby.ts` (`.home-practice` card, `button[data-practice]` around line 59), `client/src/styles/lobby.css` (`.home-practice`, `.home-practice button` around lines 83–96), `client/src/ui/lobby.test.ts`.

- Make the "빠른 시작" button the largest control on the lobby: width ≥ 15 % of the viewport on PC, height ≥ 6 %. Keep the existing colours.
- Pass: P5 on PC; phone stays ≥ 15×14 % with no scroll.

### Task 6: Round result layout

Where: same files as Task 1, plus `client/src/ui/result.ts` only if the final-ranking screen shares the styles.

- Layout: a strip of the table stays visible across the top (do not cover the whole stage), yaku/han/fu/points on the left, the winner's apostle art on the right (from `client/public/apostles/`; placeholder when missing). Exhaustive draw: no character, tenpai list on the left.
- Keep P1 (scroll region + button below) inside the left column.
- Pass: P6 and P1 on both sizes; `winScreen.test.ts` covers win and exhaustive draw.

### Task 7: Default call highlight

Where: `client/src/ui/actions.ts` (the call loop around lines 364–382: Tsumo, Ron, Riichi, Pon/Chi/Kan, then Pass "취소"), `client/src/styles/table.css` (action bar).

- Check first: if a default marker already exists, write that in the report and only add the test.
- Otherwise mark one button as default with a class (e.g. `is-default`) and move focus to it when the bar appears: Ron/Tsumo when offered, else the first call. Pass is never the default and always stays in the bar.
- Pass: P7; a vitest in `ui/table.test.ts` or a new `ui/actions.test.ts` asserts the class and focus.

### Task 8: Re-capture the missing steps

Where: `tools/screen-capture/capture.py` (extend), output to `.superpowers/sdd/20-table-screen-benchmark/scratch/`.

- 07 cut-in: capture in sync with the cut-in (wait for the cut-in element to appear, then shoot), not after it fades.
- 09 final ranking and 10 back to lobby: use the shortest available game length (East-only or the practice length picker) so the run ends in a few minutes.
- Write a short before/after table in the task report comparing `measure.json` with the numbers in `18_테이블화면_벤치마크.md`.
- 01 opening and 04 game start stay without a competitor comparison (no reference footage); capture ours only.

## Verification

1. Per task: the Builder runs the commands in "Always" and `capture.py` for the task's steps, writes `.superpowers/sdd/20-table-screen-benchmark/task-N-report.md` with the measured numbers next to the target, and commits by path, one commit per task. No push.
2. The Planner checks the report and the screenshots against the pass criteria, runs `git merge-base --is-ancestor master <branch>` before merging, and merges only after the user's yes.
3. After T8, the Planner updates `docs/design/18_테이블화면_벤치마크.md` with the new numbers.

## Risks and open items

- **Cut-in length (seconds) is unknown.** Store stills cannot show it. Proposal 5 (length cap, skip/shorten option) waits for gameplay video or the user's choice; this plan does not change cut-in timing.
- **Steps 01 and 04 have no competitor material.** Judgement stays pending; T8 captures ours only.
- **Hand size vs. table in view on PC.** A 14–16 % hand with the full table visible may require more tilt or a narrower FOV; if 50–60° tilt cannot reach 14 %, the Builder stops and reports the best numbers so the Planner can ask the user.
- **Ability button vs. bottom-left portrait and quick sidebar.** All three want the left edge on phones; T3/T4 must be checked together at 667×375 and 812×375.
- **Opponent gauges** must show only data already public in `PlayerView`.
- **No real-phone check yet.** Emulated viewports only; a real-device pass remains a separate item from the handoff.
- **Subagent base drift.** Sonnet subagents may branch from an old base; the merge-base check is mandatory.
- Measurements in `18` are eyeballed estimates; T0's `measure.json` becomes the baseline and may shift the "now" numbers.
