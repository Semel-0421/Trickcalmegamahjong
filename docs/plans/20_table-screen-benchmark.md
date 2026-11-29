# Table screen fixes from the 2026-11-28 benchmark
- Builder: Claude subagent (Sonnet, low effort; Codex weekly usage is used up). One subagent per task, each in its own worktree branch cut from master.
- Model / effort: Sonnet, low (Task 2 camera tuning and Task 9a yakuman framework may step up to Sonnet medium if two low-effort attempts miss the numbers)
- Branch: `screen-benchmark/task-N-<slug>` per task, merged by the Planner into master after review and the user's yes
- May touch: `client/src/scene/layout.ts`, `client/src/scene/table3d.ts`, `client/src/scene/winTier.ts`, `client/src/scene/*.test.ts`, `client/src/ui/actions.ts`, `client/src/ui/table.ts`, `client/src/ui/hud3d.ts`, `client/src/ui/profile.ts`, `client/src/ui/lobby.ts`, `client/src/ui/result.ts`, `client/src/overlay/winScreen.ts`, `client/src/overlay/cutin.ts`, `client/src/overlay/clips.ts`, `client/src/overlay/yakumanFx.ts` (new), `client/public/fx/yakuman/` (new, Task 9b clips only), `client/src/ui/*.test.ts`, `client/src/overlay/*.test.ts`, `client/src/styles/*.css`, `client/src/table-sidebar.css`, `client/src/table-layout-fix.css`, `tools/screen-capture/` (new), `.superpowers/sdd/20-table-screen-benchmark/`
- Must not touch: engine, server, bot, `data/abilities.csv`, `docs/design/` (Planner only), `client/public/` assets other than `client/public/fx/yakuman/`, the `--clay-*` token block in `client/src/style.css`, admin daemon and always-on scripts
- Design refs: [`docs/design/18_테이블화면_벤치마크.md`](../design/18_테이블화면_벤치마크.md) (measurements, 9 proposals, 10-step comparison, 8 implementation items), [`docs/design/17_후로패_배치.md`](../design/17_후로패_배치.md), [`docs/design/01_대국규칙.md`](../design/01_대국규칙.md) §3 (yakuman: 13 han each, double 26, no counted yakuman), [`docs/design/05_결정기록.md`](../design/05_결정기록.md) 2026-11-28 (landscape only) and 2026-11-29 (yakuman presentation), [`docs/design/19_역만연출_분석.md`](../design/19_역만연출_분석.md) (Mahjong Ichibangai analysis), [`docs/design/20_역만테마_배정표.md`](../design/20_역만테마_배정표.md) (themes, casts, scene drafts), [`docs/design/21_사도_관계도.md`](../design/21_사도_관계도.md) (relationship map), `DESIGN.md` (44 px targets, palette), [`reports/온라인 마작 화면 디자인 메타분석.md`](../../reports/온라인%20마작%20화면%20디자인%20메타분석.md), [`reports/온라인 마작 게임 디자인 메타분석.md`](../../reports/온라인%20마작%20게임%20디자인%20메타분석.md)

**Status:** Planned. Not started. Revised 2026-11-29 after composite mockups and a side-by-side with Touhou Genso Mahjong (see "Mockup check" below), and again for the per-yakuman presentation decisions (Task 9a/9b).

## Goal

Close the gaps found when our table screen was measured against Mahjong Soul, Tenhou, SEGA MJ and Touhou Genso Mahjong: a cut-off result table on phones, a PC hand that is too short, no dedicated ability button, small portraits, a small lobby start button, a plain result layout, and an unmarked default call. Add per-yakuman presentations (a theme clip per yakuman theme, then a title card with the real winning hand). Then re-capture the steps the first study missed.

## Scope

- In: the eight implementation items in `18_테이블화면_벤치마크.md`, in that priority order, plus per-yakuman presentations (Tasks 9a and 9b, **lowest priority, done last**), on PC (1920×1080) and phone landscape (812×375, plus the existing phone-smoke devices).
- Out: portrait (vertical) layouts. The 2026-11-28 decision stands: every screen is landscape and a touch device held upright shows the rotate notice. Do not add portrait rules.
- Out: new art. Portraits, cut-in art, result characters and the generic yakuman presentation use the existing `client/public/apostles/` fan art or placeholders. No assets from the original game (`07_2차창작가이드라인.md`, Epid reply item 7).
- Out: making the yakuman theme clips. The user will generate them with AI (Antigravity) outside this plan, after everything else (user decision 2026-11-29); several casts in `20_역만테마_배정표.md` have no fan art yet (에다, 겨우살이, 디아나 base form, 셰이디(역전), 실라, 엘레나, 벨리타, 다야 base form, 아멜리아). This plan only encodes and plays the clips the user delivers.
- Out: cut-in length and skip settings for riichi and ability cut-ins (proposal 5) and the dora/riichi-stick HUD move (proposal 6, already matches). Cut-in length needs gameplay video we do not have; it stays an open item below. Task 9a/9b set only the yakuman length.
- Out: tile face index digits (proposal 8). Already on by default (2026-11-20 decision).

## Mockup check (2026-11-29)

Composite mockups (current captures with the planned sizes pasted in) and a side-by-side with Touhou Genso Mahjong (`touhou-1.jpg`, `touhou-4.jpg` in `work/screen-study-20261128/ability-games/`, not in git) changed three things from the first draft:

1. The "14–16 %" hand height in `18` was Touhou's hand **panel** (y84–100 %). Touhou's tiles themselves are about 11 % of the height and the hand spans 67 % of the width. With our tile aspect, 15 % tile height gives an 83 % wide hand that covers my own river and leaves no room for the ability button. The PC target is now **tile height 11–12 %, hand width 60–67 %**.
2. The visible PC hand is the DOM row `.is3d .own-hand`, not the 3D hand. Its tile width is capped by `clamp(36px, …, 3rem)` in `client/src/styles/table.css:47-48`. Task 2 changes that CSS first; `layout.ts` is for the camera only.
3. Touhou puts the result's "next" button bottom-right under the character and uses large yaku text. Task 6 now does the same.

Mockups: `.superpowers/sdd/20-table-screen-benchmark/scratch/mockups/` (git-ignored).

## Pass criteria

Numbers are fractions of the viewport, measured from a screenshot with element bounding boxes (`getBoundingClientRect` for DOM, projected tile corners for 3D).

| # | Item | PC 1920×1080 | Phone 812×375 |
|---|---|---|---|
| P1 | Round result table | — | Every row of the score table and the "다음" button are fully visible without overlap; if the table is taller than the space, it scrolls inside its own region and the button stays outside that region |
| P2 | My hand tile height (one tile face, top to bottom) | 11–12 % of viewport height (now 5.5 %) | ≥ 14 % (now 14 %) |
| P2 | My hand width (14 tiles incl. draw) | 60–67 % (now 31 %) | ≥ 70 % (measured 68.2 % by T0), no tile outside the stage |
| P2 | Camera tilt | 50–60° from the table plane (now about 56° from `TABLE_CAMERA` position `[0,40,29]` → lookAt `[0,0,2]`); record the final value | same |
| P2 | Rivers | all 4 rivers and the centre panel fully in view; **my own river is not covered by the hand row** | same |
| P3 | Ability button | dedicated button at the bottom-left, **left of the hand row** (same row), width 10–12 % of viewport, ≥ 44×44 CSS px, opposite side from the call buttons | bottom-left, ≥ 44×44 px; no longer only inside "메뉴" |
| P4 | Portraits | each seat portrait width ≥ 5 % of viewport width (now 3.6 %) | ≥ 7 % (measured 5.4 % by T0, so raise it), no overlap with hand, rivers or ability button |
| P4 | Ability gauge | an SP/uses gauge is attached to each seated apostle's portrait | same |
| P5 | Lobby "빠른 시작" | button width ≥ 15 % of viewport width (now 6.5 %), height ≥ 6 % | keep ≥ 15×14 %, no scroll (`npm run check:no-scroll`) |
| P6 | Round result layout | table strip visible at the top (30–40 % height), yaku and points on the left (≈ 65–70 % width), the winner's character on the right with the "다음" button **under the character, bottom-right**; yaku text ≥ 3 % of viewport height (≈ 32 px) | same layout; yaku text ≥ 14 CSS px; P1 still holds |
| P7 | Call buttons | when a call is offered, one button is visually marked as default (the non-pass call; "취소"/Pass stays present) and has keyboard focus | same, buttons ≥ 44×44 px |
| P8 | Re-capture | screenshots for steps 07 (cut-in at its peak), 09 (final ranking), 10 (back in lobby) at both sizes (the yakuman capture belongs to T9a) | same |
| P9 | Yakuman presentation | see Task 9a/9b: every presented yakuman (the 12 standard yakuman and 대칠성) resolves to a theme (its own clip, else the generic one); 국사무쌍 plays its theme clip; every presentation ends with the 3 s title card that shows the real winning hand; yakuman name ≥ 10 % of viewport height; theme clip ≤ 10 s; skip from 3 s jumps to the title card; distinct from tier 4 | same, name ≥ 10 % height, skip by tap, clip ≤ 5 MB |

Always: `python tools/check.py` passes (use `CARGO_TARGET_DIR=D:/trickcal-cargo-target/check` because the play server locks the default target), `cd client && npx vitest run` passes, `cd client && npm run check:no-scroll` passes, `node tools/phone-smoke/smoke.mjs <baseUrl>` passes (44 px targets, hand tile size, overlaps, rotate gate). Never use ports 8787, 5173, 8790 or 3001; run the preview on 5199 (`npx vite --port 5199 --strictPort`) and stop it when done.

## Order and dependencies

```
T0 capture script ──┬─> T1 result table bug ──> T6 result layout ─┐
                    ├─> T2 hand + camera ──┬─> T3 ability button ──> T4 portraits + gauge
                    │                      └─> T7 default call highlight
                    ├─> T5 lobby button (independent)               │
                    └─> T8 re-capture (after T1–T7 merge) ──────────┴─> T9a yakuman framework ──> T9b theme clips (lowest priority, AI-generated)
```

- T0 first: every later task proves its numbers with it.
- T1 before T6: T6 rewrites the same result panel; fix the bug first so it ships alone.
- **T9a and T9b are the lowest priority (user decision 2026-11-29)** and start only after T0–T8 are merged. T9a also needs T6 (both edit `overlay/winScreen.ts`; the yakuman layer plays before the T6 result panel).
- T9a before T9b: T9b only adds clips and registry entries. The clips are AI-generated by the user at the end; T9b starts when they arrive.
- T2 before T3, T4 and T7: the hand size decides how much room is left bottom-left (ability), at the corners (portraits) and on the right (calls).
- T3 before T4: the gauge moves next to the portrait and the ability button must not duplicate it.
- T5 touches only the lobby and can run in parallel with T1–T4 (different files).
- T7 touches `ui/actions.ts` like T3; run it after T3 merges, not in parallel.
- T8 runs on master after T1–T7 merge; it no longer waits for any yakuman work.

## Tasks

### Task 0: Capture and measure script

Add `tools/screen-capture/capture.py` (Python Playwright, already used by `tools/_shot.py`; the project skill `webapp-testing` describes the pattern).

- Inputs: `--base-url` (default `http://127.0.0.1:5199`), `--out` (default `.superpowers/sdd/20-table-screen-benchmark/scratch/`), `--steps` list.
- For each viewport (1920×1080, 812×375 with `isMobile`, `hasTouch`): open the client, start a bot game ("빠른 시작"), and save PNGs for steps 02 lobby, 05 in game, 06 call offered, 08 round result.
- Also write `measure.json`: viewport-relative boxes for one `.own-hand .hand-tile` and the whole `.own-hand` row, `.seat-card` per slot, the ability button, call buttons, `.hand-result` table and its "다음" button, lobby `[data-practice]`.
- Add `tools/screen-capture/README.md` (how to run, the port rule).
- Done when the script runs twice in a row against a 5199 preview and writes the same set of files. No test is required for the script itself.

### Task 1: Phone round result table is cut off (bug)

Where: `client/src/overlay/winScreen.ts` (builds the round result), `client/src/styles/room.css` (`.hand-result`, `.hand-result-content`, `.hand-result > button`), `client/src/styles/hud.css` (`.hand-result` max-height and the short-landscape block around lines 264 and 341).

- Make `.hand-result-content` the only scrolling region (`min-height: 0; overflow: auto`) inside a column flex `.hand-result` limited to the stage height, with the "다음" button `flex: none` outside it, never overlaid.
- Add a vitest in `client/src/ui/result.test.ts` or `overlay/winScreen.test.ts` that asserts the button is not inside the scroll region and is not absolutely positioned over it.
- Pass: P1 by screenshot at 812×375 and 667×375 with a long yaku list (fixture with many yaku).

### Task 2: Bigger hand and camera check

Where, in this order:
1. `client/src/styles/table.css` lines 38–57: `.is3d .own-hand` and `.is3d .hand-tile > .tile-face` (`width: calc(.85 * clamp(36px, (100cqi - 13 * var(--hand-gap) - .42rem) / 14, 3rem))`). The `3rem` cap is why the PC hand stops at 5.5 %. Raise the cap on wide screens so a tile is 11–12 % of the viewport height; keep the phone rule.
2. `client/src/scene/layout.ts` (`TABLE_CAMERA` position/lookAt/`fovWide` 33/`fovNarrow` 50/`narrowBelow` 1.5) and `client/src/scene/table3d.ts` (camera setup and resize): shift the view so my river sits above the taller hand row. Move the camera only within 50–60° tilt. `MY_HAND_SCALE` / `MY_HAND_Z` (the 3D hand) change only if the 3D hand is visible behind the DOM row.
3. Tests: `client/src/scene/layout.test.ts`, `client/src/scene/tableFit.test.ts`, `client/src/scene/table3d.test.ts`. Update `tableFit.test.ts` expectations instead of deleting them.

- On phones widen the hand to ≥ 70 %; keep it inside the stage.
- Keep the meld placement rule (`17_후로패_배치.md`).
- The project skill `threejs-fundamentals` covers FOV and resize.
- Pass: P2 rows on both sizes, numbers from `measure.json`.

### Task 3: Dedicated ability button

Where: `client/src/ui/actions.ts` (the `UseAbility` button and `abilityMeter` are appended into `.action-bar` around lines 340–363), `client/src/ui/table.ts` (`stage-menu` "메뉴" around line 649 holds the toggle row on phones), `client/src/styles/table.css`, `client/src/table-sidebar.css`.

- Move the active-ability button out of `.action-bar` into its own element at the bottom-left of `.table-stage` (safe-area aware), **in the hand row, to the left of the first tile** (Touhou layout). Width 10–12 % of the viewport, min 44×44 px. Keep the disabled state and its `title` reason.
- On phones it is visible on the table, not only in "메뉴". The menu may keep the codex and toggles. If the phone hand (≥ 70 % wide) leaves less than 44 px on the left, shift the hand right rather than shrinking the button below 44 px.
- It must not overlap the hand, the quick sidebar or the bottom-left portrait; if it meets the portrait, move the portrait (T4), not the button.
- Update `ui/abilityPrompt.test.ts`, `ui/table.test.ts`, `client/src/touchTargets.test.ts` where they look for the button inside `.action-bar`.
- Pass: P3 on both sizes; phone-smoke 44 px targets pass.

### Task 4: Larger portraits and ability gauge

Where: `client/src/styles/table.css` (`--portrait: clamp(44px, 7vh, 4.4rem)` for `.table-screen.is3d`, phone override `clamp(44px, 9vh, 3.6rem)` around line 223), `client/src/ui/hud3d.ts` (seat cards), `client/src/ui/profile.ts`, `client/src/ui/actions.ts` (`abilityMeter`).

- Raise the PC portrait so its width is ≥ 5 % of the viewport (≈ 96 px at 1920). Raise phones to ≥ 7 % (T0 measured 5.4 %).
- My portrait sits above the hand row on the left, next to the ability button (Touhou puts the name strip and POW gauge there).
- Show an SP/uses gauge on each seat card for seats with an apostle. My own gauge moves from the action bar to my portrait. Opponents' gauges show only public information (SP and uses already in `PlayerView`); do not expose hidden state.
- Pass: P4; no overlap in phone-smoke; `hud3d.test.ts` covers the gauge for all four seats.

### Task 5: Lobby start button

Where: `client/src/ui/lobby.ts` (`.home-practice` card, `button[data-practice]` around line 59), `client/src/styles/lobby.css` (`.home-practice`, `.home-practice button` around lines 83–96), `client/src/ui/lobby.test.ts`.

- Make the "빠른 시작" button the largest control on the lobby: width ≥ 15 % of the viewport on PC, height ≥ 6 %. Keep the existing colours.
- Put the "방 만들기" and "공개 방" cards side by side in one row under "빠른 시작" (user request 2026-11-29), on PC and phone; buttons stay ≥ 44×44 px and the lobby does not scroll.
- Pass: P5 on PC; phone stays ≥ 15×14 % with no scroll.

### Task 6: Round result layout

Where: same files as Task 1, plus `client/src/ui/result.ts` only if the final-ranking screen shares the styles.

- Layout (Touhou `touhou-4.jpg`): a strip of the table and the winning hand stays visible across the top (do not cover the whole stage); yaku/han/fu/points on the left, one yaku per line; the winner's apostle art on the right (from `client/public/apostles/`; placeholder when missing) with the name plate and the "다음" button under it, bottom-right. Exhaustive draw: no character, tenpai list on the left, "다음" stays bottom-right.
- Keep P1 inside the left column: only the yaku/score list scrolls.
- Yaku text: ≥ 3 % of viewport height on PC, ≥ 14 CSS px on phones.
- Pass: P6 and P1 on both sizes; `winScreen.test.ts` covers win and exhaustive draw.

### Task 7: Default call highlight

Where: `client/src/ui/actions.ts` (the call loop around lines 364–382: Tsumo, Ron, Riichi, Pon/Chi/Kan, then Pass "취소"), `client/src/styles/table.css` (action bar).

- Check first: the 2026-11-28 phone capture already shows "치" in yellow and "취소" in grey. If that is a default marker, write it in the report and only add the test and the focus.
- Otherwise mark one button as default with a class (e.g. `is-default`) and move focus to it when the bar appears: Ron/Tsumo when offered, else the first call. Pass is never the default and always stays in the bar.
- Pass: P7; a vitest in `ui/table.test.ts` or a new `ui/actions.test.ts` asserts the class and focus.

### Task 9a / 9b: Per-yakuman special presentations

Split: **9a** = framework, generic presentation, title card, skip, fallback, tests (no clip needed; 국사무쌍 plays the generic presentation until 9b). **9b** = encode the user's 국사무쌍 sample and add its registry entry, after the file arrives.

The user wants each yakuman to have its own special presentation, as Mahjong Soul and Mahjong Ichibangai do (Tenhou shows only a result box). The user made a 10-second sample with Antigravity: **국사무쌍**, **디아나(왕년)** against **우로스** in an evil form, a battle scene. Reference analysis: [`docs/design/19_역만연출_분석.md`](../design/19_역만연출_분석.md) (Mahjong Ichibangai: about 20 s per yakuman, of which about 10 s — transition, themed clip, title card — differs per yakuman; 15 yakuman share 10 clips; the clip cast is fixed per yakuman while the winner appears in the call cut-in and the result). 9a builds the framework and the generic yakuman presentation; 9b adds the first theme clip (국사무쌍) from that sample. Special presentations for the other yakuman are content work for a later plan; they plug into the same registry.

Today: `client/src/scene/winTier.ts` gives tier 5 when any yaku is 13 han or more (`PRESENTATION_MS[5]` = 8000 ms). `client/src/overlay/cutin.ts` plays the win clip and then an extra `"victory"` clip for tier 5, and `client/src/styles/table.css` around line 406 adds a `.round-presentation[data-tier="5"]::before` layer (reduced-motion fallback around line 449). There is no yakuman-specific screen: the name of the yakuman is not shown large, and double yakuman looks the same as single.

Where: `client/src/overlay/winScreen.ts`, `client/src/overlay/cutin.ts`, `client/src/overlay/clips.ts`, `client/src/scene/winTier.ts`, `client/src/styles/table.css` (tier-5 block), tests `client/src/overlay/winScreen.test.ts`, `client/src/scene/winTier.test.ts`.

Also new: `client/src/overlay/yakumanFx.ts` (registry and player), a test next to it, and the clip under `client/public/fx/yakuman/` (the only `client/public/` path this plan may add to).

Framework:
- Two tables. Themes: id, fixed cast, clip file (webm, mp4 fallback) or none, poster, clip length, colour. Yakuman: name as the engine reports it in `WinResult.yaku` (the 12 standard yakuman from `01_대국규칙.md` §3, plus 대칠성) → theme id + title text. **No yakuman presentation** (user decisions 2026-11-29) for the other local yakuman (인화, 석상삼년, 대차륜, 대죽림, 대수린, 홍공작, 백만석, 금문교, 사연각, 흑일색) and the Trickcal original yakuman (일곱 자매, 세계수 엘드르, 볼따구): they are not in the table, play no yakuman layer and no title card, and keep today's win presentation. 대칠성 is the one local exception. Variants (국사무쌍 13면, 사암각 단기, 순정구련보등, 대사희, 대칠성) point at their base theme and change only the title (user decision 2026-11-29). The theme and cast table is [`docs/design/20_역만테마_배정표.md`](../design/20_역만테마_배정표.md) (10 themes; casts confirmed by the user on 2026-11-29, scene drafts by the Planner, relationship map [`21_사도_관계도.md`](../design/21_사도_관계도.md)).
- Lookup: a win whose only yakuman are excluded ones (local except 대칠성, or Trickcal original) skips the yakuman layer. Otherwise the winning hand's yakuman with a theme clip plays it; any other yakuman plays the generic presentation. With two or more yakuman, play the theme of the highest-listed one, then show all names on the title card.
- Sequence (user decision 2026-11-29): the existing win cut-in → theme clip → **title card, the last 3 s** → the T6 result panel. The title card is rendered by the client, not baked into the clip: the yakuman name, the "역만" stamp, and **the actual winning hand tiles** (the hand scene is mandatory in every yakuman presentation, generic included).
- Skip (user decision 2026-11-29): tap/click or Enter from 3 s into the theme clip. Skipping jumps to the title card, never past it, so the hand scene is always seen. Open (ask the user later): whether the title card may be dismissed after 1 s or always runs its full 3 s; implement the full 3 s until answered. With `prefers-reduced-motion`, show the poster still for 2 s instead of the clip, then the title card without motion.
- Loading: preload the clip only when a yakuman win event arrives (not at page load); if it is not ready within 1 s, play the generic presentation. Never block the result on the clip.
- Sound: the clip's own audio is muted; the game's existing SFX/BGM rules apply.

Generic presentation (Planner defaults):
- Winner's apostle art large (existing fan art) with a gold band for up to 4 s, then the same 3 s title card (name ≥ 10 % of viewport height, "역만" stamp, real winning hand). Double yakuman (26 han or two yakuman) shows "더블 역만" and both names. ≤ 8 s (keep `PRESENTATION_MS[5]`).

First theme clip: 국사무쌍 (Task 9b)
- Source: the user's 10-second Antigravity sample (디아나(왕년) vs 우로스 in an evil form, battle). Encode to webm (VP9) and mp4 (H.264), 1280×720, no audio track, each file ≤ 5 MB (repo rule), plus a poster PNG. If the sample has its own title at the end, trim it: the client title card replaces it.
- Theme clip ≤ 10 s, then the 3 s title card (≤ 13 s for the whole yakuman layer). `PRESENTATION_MS[5]` becomes the generic value and each theme carries its own clip length.

Rules kept:
- Tier 4 (baiman/sanbaiman, 11+ han) keeps today's presentation; it must look clearly different from tier 5.
- Yakuman reached only with ability han (no 13-han yaku) stays tier 4: there is no counted yakuman (`01_대국규칙.md` §3). Add a `winTier.test.ts` case for this.
- A bot's or opponent's yakuman plays the same layer for everyone at the table.

Pass (9a): P9 on both sizes using yakuman fixtures (`client/src/scene/fixtures.ts`) for 국사무쌍, one yakuman without a special entry, and a double yakuman; tests cover lookup, an excluded yakuman (e.g. 대차륜, 볼따구) plays no yakuman layer, 대칠성 plays the T05 theme with its own title, an excluded plus a standard yakuman plays the standard one, variant → base theme with its own title, fallback when the clip is slow, no skip before 3 s, skip lands on the title card with the hand, and reduced motion. T9a also captures its yakuman layer at the peak at both sizes with `capture.py` (moved here from T8). Pass (9b): the 국사무쌍 fixture plays the encoded clip at both sizes, each file ≤ 5 MB, and the 1 s fallback still works with the network throttled.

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

- **Cut-in length (seconds) is unknown** for riichi and ability cut-ins. Store stills cannot show it. Proposal 5 (length cap, skip/shorten option) waits for gameplay video or the user's choice; this plan does not change those timings.
- **Yakuman presentation decided (2026-11-29, `05_결정기록.md`):** fixed cast per theme; variants change only the title; skip from 3 s; the last 3 s are the title card; the winning-hand scene is mandatory. Still Planner defaults: generic ≤ 8 s, ability-only 13 han stays tier 4, everyone at the table sees it.
- **Theme casts are confirmed** (user, 2026-11-29) in [`20_역만테마_배정표.md`](../design/20_역만테마_배정표.md). Only 국사무쌍 has a sample clip; every other theme plays the generic presentation until its clip arrives.
- **Questions saved for later** (the user asked to defer them): (a) may the title card be dismissed after 1 s, or must it always run 3 s; (b) how 대칠성 (26 han) is labelled: the T05 theme with the title "대칠성" plus a "더블 역만" stamp, or the title only. Until answered: full 3 s, and title plus "더블 역만" stamp.
- **The sample video's file and source are not in the repo yet.** The Planner reviews it before T9b: length, resolution, size after encoding, and whether it was generated from original game art. Epid reply items 6–7 allow reinterpreted 2D fan art and forbid cropped original art; an AI clip traced from original illustrations or using the original BGM is not allowed in the public build.
- **Clip weight on phones and the tunnel.** A 5 MB clip downloaded at the moment of the win may stall on mobile data; the 1 s fallback to the generic presentation covers that.
- **Theme clips for the other themes** are out of this plan.
- **Steps 01 and 04 have no competitor material.** Judgement stays pending; T8 captures ours only.
- **Hand size vs. my river on PC.** An 11–12 % tile row still takes the bottom ~15 % with its padding; the camera must lift the table so my river stays visible. If 50–60° tilt cannot keep all four rivers in view with that row, the Builder stops and reports the best numbers so the Planner can ask the user.
- **Ability button, bottom-left portrait and quick sidebar on phones.** All three want the left edge; T3/T4 must be checked together at 667×375 and 812×375.
- **Opponent gauges** must show only data already public in `PlayerView`.
- **No real-phone check yet.** Emulated viewports only; a real-device pass remains a separate item from the handoff.
- **Subagent base drift.** Sonnet subagents may branch from an old base; the merge-base check is mandatory.
- Measurements in `18` are eyeballed estimates; T0's `measure.json` becomes the baseline and may shift the "now" numbers.
