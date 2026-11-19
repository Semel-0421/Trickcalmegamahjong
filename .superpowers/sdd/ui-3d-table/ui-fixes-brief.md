# UI fixes brief (from the 2026-11-19 critique and the Cursor patch check)

Sources: the Impeccable critique of a test play (`.impeccable/critique/2026-11-18T23-24-43Z__client-index-html.md`, score 22/40) and a live check of the Cursor patch `8b58a65` (branch `Semel-0421/ui3d-tile-faces`) and `a2d60a7` (branch `Semel-0421/m6-ability-core`). User decisions: fix **lobby and apostle picker first**, scope **all P1 and P2 issues**. `AGENTS.md` and `work-split.md` rules apply (own worktree branch, commit by path, one commit per part, report per part in `.superpowers/sdd/ui-3d-table/ui-fix-N-report.md`, no push, no merge to master, Korean UI text). A design question the docs do not answer goes into the report, not into code.

## Order and owners

| Part | Owner | When | Files (may touch) |
|---|---|---|---|
| 0. Rebase the Cursor patch onto master | Cursor | now, before anything else on `ui3d-tile-faces` | the patch's own files |
| 1. Lobby, apostle picker, room screen | Cursor | after Part 0 (or in parallel on a new branch `Semel-0421/ui-lobby` from master) | `client/src/ui/lobby.ts`, `ui/apostle.ts`, `ui/room.ts`, their tests, `style.css` (lobby/room section only, append or edit inside it) |
| 2. In-game: ability UI, phone layout, result overlay, accessibility | Cursor | after Codex's Task 7 **and** Part 0 are merged to master | `ui/table.ts`, `ui/actions.ts`, `ui/hud3d.ts`, `ui/result.ts`, `ui/settings.ts`, `style.css`, `scene/layout.ts` (hand size only) |

Codex keeps Tasks 6 and 7 (`work-split.md`); it does not touch Parts 1-2 files except where its briefs say so. Part 2 waits because Task 7 rewrites the same table/result code.

## Part 0: make the Cursor patch mergeable (DONE 2026-11-19)
**Done:** the same improvements were re-applied on current master as `Semel-0421/ui-playtest-fixes` `80a7a09` and merged into master as `d0d670a` (119 client tests, typecheck, build and `cargo test -p server` pass; 500 ms bot pacing, raw scores and the Director flow kept). **Do not merge** the old commits `8b58a65` (`ui3d-tile-faces`) and `a2d60a7` (`m6-ability-core`): revert them on their branches (`git revert <hash>`) before merging master in. Point 4 (hint over the top seat card) and point 5 (one-tap discard toggle) below are still open and move to Part 2. The original notes are kept for reference:

`8b58a65` (readable hand, turn glow) and `a2d60a7` (300 ms bot pause) were built on an old master (before `b76b136` Task 5, `24a3063` bot pacing, `ced8c2f` score display). `git merge-tree` shows conflicts in `ui/table.ts`, `scene/table3d.ts`, `scene/table3d.test.ts`, `scene/panel.ts` and `server/src/room.rs`. Merge master into `ui3d-tile-faces` and resolve as follows:
1. **Server: drop `a2d60a7`'s mechanism.** Master already paces bots (`TimerConfig.bot_ms`, `step_bot`, `bot_deadline`, env `TRICKCAL_BOT_MS`, default 500 ms from env, 0 in tests, test `bots_wait_bot_ms_between_actions`). Keep master's code and master's value: **the user decided 500 ms** (2026-11-19). Remove the 300 ms pause from `a2d60a7` on both `ui3d-tile-faces` and `m6-ability-core` (revert that commit on the branch or resolve the conflict to master's version); do not change `Config::from_env`.
2. **Scores are not divided.** The branch shows "25,000"; the design uses 25,000,000 start points and 1,000,000-point riichi sticks (`01_대국규칙.md`). Master shows the raw value everywhere (`hud3d.ts`, `table.ts`, `panel.ts`); keep that. No `toPoints` division.
3. **Keep the Director flow.** Master feeds every update through `feedStage()` -> `Director` and does **not** call `gl.scene.snap(layout(view))` on each render (that would cancel every animation). Port the patch's additions (`highlightKind`, latest-discard marker, turn glow, fixed hand size, packed river, numeric hand clock, dealer badge, DOM hand row with `tileFace`) on top of that flow. `highlightKind` must not snap.
4. **Hint overlaps the top seat card**: with cards centered on each edge, the top card sits under the top hint line ("내 차례 — …" covers the top player's name). Move the hint (for example just above the hand row) or offset the top card.
5. **Two-step discard** (first click selects and highlights the same kind on the board, second click discards): this changes how play feels (desktop users need two clicks, touch users a double tap). Keep it, but add a quick-settings toggle "한 번 눌러 버리기" (default off = current two-step), mention it in the report as a decision for the user.
6. Re-run `npm test`, `npm run typecheck`, `npm run build`, `cargo test -p server`; update the 8a/patch report.

## Part 1: lobby, apostle picker, room (P1 + P2)
Observed (1280/1000 desktop, 390 x 844 phone):
- Apostle picker: 146 buttons in a small inner scroll box inside the page scroll (nested scrolling). After a pick, the ability card and the confirm button "<이름> 선택" are pushed below the box and off screen.
- Letter-only avatars; the ability is only visible after picking; "제한 2" has no unit.
- Lobby: "방 만들기" and "봇과 바로 대국" have equal weight; with an empty nickname all three buttons are disabled with no reason given; radios and checkbox are 13 px targets; the page is a bare form with only the title as branding.
- Room: no way to leave; no hint that empty seats become bots at start; the disabled "시작" only says "모든 참가자가 사도를 골라야 합니다."

Already done by `d0d670a`: nickname/practice helper text in the lobby, "로비로" button and "빈자리는 시작 시 봇이 채웁니다" in the room, bot names "봇 N". Still to do:

Fix:
1. Picker layout: a selection panel that stays visible (sticky on desktop beside or above the list; on phones a bottom sheet) with the chosen apostle, ability name, trigger, limit as "게임당 N회" (`02_능력시스템.md` wording) and the confirm button. The list itself scrolls with the page or is a single scroll region, never nested in a scrolling page.
2. List items show race color, a portrait slot (letter avatar now, image when art exists via `client/src/overlay/art.ts` from Task 6 if merged, otherwise keep the letter) and the ability name in a second line. Keep search and race tabs; add a result count.
3. Lobby: one primary action. Suggested: "봇과 바로 대국" primary (fastest path), "방 만들기" secondary, "참가" stays in its own section. Explain disabled state inline ("닉네임을 입력하면 시작할 수 있습니다"). Labels clickable with 44 px rows on phones.
4. Lobby identity without official assets: title treatment, a generated or placeholder key visual slot, a short one-line pitch, the fan notice stays.
5. Room: "방 나가기" (back to the lobby, with confirmation when you are the host; reuse the existing `back()` flow in `main.ts`, coordinate with Codex if `main.ts` must change), a line "빈자리는 시작할 때 봇이 채웁니다", seat list shows each seat's chosen apostle, and the start hint names who has not chosen yet.
Tests: picker confirm visible after a pick (DOM order/stickiness class), lobby disabled-reason text, room leave button calls back, empty-seat hint present. Keep `lobby.test.ts`, `m5.test.ts` green.

## Part 2: in-game (P1 + P2), after Task 7 and Part 0 are merged
Observed on master (desktop 1000 x 640; phone 812 x 375 and 390 x 844), playing 레테 (active ability):
- **Ability use is blind (P1).** No SP gauge or uses-left anywhere on the 3D HUD (`view.sp`, `view.uses_left` exist). The button reads only "능력". Choosing it lists "능력 · 패 1 … 패 7" with nothing on the board telling which tile is which. The choice list closes by itself when any server update re-renders the screen, while the reserve timer keeps running (it reached "3초 + 0초"). The "◯◯ 능력 발동!" text banner was drawn over the result dialog.
- **Phone (P1).** Portrait: the stage is about 210 px high, seat cards and the dora card overlap, tiles are about 10 px wide, large empty area below, no rotate hint. Landscape: improved by the Cursor patch (DOM hand tiles about 23 px wide), but the stage is 270 px of a 375 px screen and the quick toggles need scrolling.
- **Result overlay (P2).** Dense bullet list; yaku/han/score not grouped.
- **Accessibility (P2).** Canvas has no label; only legal tiles are buttons, other hand tiles are plain spans; seat-card text 11.5 px; meaning of the "효과음끔" pressed state is unclear.

Fix:
1. My seat card: SP bar (value/max from `view.sp` and the rules config), uses left ("남은 2회"), short ability effect on hover/focus. Other seats: thin SP bar only.
2. Ability button labelled with the ability name; disabled state explains why (SP, uses, condition). Target/choice picking: highlight the candidate tiles on the 3D board (reuse `highlightKind`/a per-tile highlight) and label the buttons with the tile names (use `tileLabel`), e.g. "3삭 지우기". The picker state survives re-renders (keep it outside the rebuilt DOM or restore it from a module-level state keyed by the view), and closes only on cancel, on use, or when the action is no longer legal.
3. Ability banner stays below the result overlay (z-order) and moves to the Task 6 cut-in once that is merged.
4. Phone: the table stage fills the viewport in landscape (`100dvh` minus safe areas), the hand row stays at the bottom with tiles at least 36 x 50 px, quick toggles move into a small menu button on the stage; portrait shows a rotate prompt over the table (the lobby stays usable in portrait). Seat cards collapse to one line on short screens.
5. Result overlay: group into header (who, how), hand, yaku list with han, total (han/fu/points) and the score changes table; keep `role=dialog` and focus handling.
6. Accessibility: `aria-label` on the canvas ("마작 탁"), the hand row as a list where every tile is announced (non-legal tiles `aria-disabled`), seat-card text at least 12 px, toggle labels that read the same in both states (e.g. "효과음" with pressed = on, inverted logic, or "효과음 켜짐/꺼짐").
Tests: SP/uses rendered from the view; ability choice buttons named by tile; picker survives a re-render; result overlay sections; canvas label; legal and non-legal hand tiles both present to assistive tech. Manual: desktop, 812 x 375 and 390 x 844 screenshots in the report.

## Out of scope
Tasks 6, 7, 8, 9 content (follow their briefs), new art, server or protocol changes beyond Part 0 point 1.
