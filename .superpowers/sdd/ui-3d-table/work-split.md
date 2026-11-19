# ui-3d-table: work split between Codex and Cursor (2026-11-19)

Why: the Planner (Claude Code) is out of tokens, so two Builders share the rest of `docs/plans/ui-3d-table.md`. `AGENTS.md` rules apply to both: English code and commits, Korean UI text, own Orca worktree branch, never commit to master, commit by path, one commit per task, no push, report in `.superpowers/sdd/ui-3d-table/task-N-report.md`. A design question the docs do not answer goes into the report (it reaches the user through the Planner or directly); never guess in code.

## State of master (b4db448 + one fix)
- Done: Tasks 0-5 and the extras (Blender assets, tighter camera and center panel, seat cards and hint line, quick settings, bot pacing). M6 (ability core) is merged: `PlayerView` now has `sp`, `uses_left`, `effects`, events include `AbilityUsed`, the HUD shows SP and a text cut-in "능력 발동!" (`client/src/ui/table.ts`, tested in `table.test.ts`).
- Task 8a is WIP on branch `Semel-0421/ui3d-tile-faces` (worktree exists): atlas script and textures are committed; the 3D loader switch, 48 px readability check, in-game screenshot and verification are open. See `task-8a-report.md`.
- The first commit after this note fixes a typecheck error in `layout.test.ts` (`readonly []` river). Master now passes `npm test` (119), `npm run typecheck` and `npm run build`. Both Builders start from it: `git merge master`.
- Do not touch: `asset-work/`, `client/public/models/apostles/`, `client/assets-private/`, the untracked `Trickcalmegamahjong/` folder, `.serena/`. They belong to the user's apostle cut-in track and local tooling.

## Assignment

| Builder | Branch / worktree | Tasks, in order | Brief |
|---|---|---|---|
| **Codex** | `Semel-0421/ui3d-presentation` (create the branch from master and an Orca worktree if it does not exist) | Task 6 (cut-ins, popups, placeholder art) then Task 7 (win and draw presentations, `next_round` handshake) | `task-6-codex-brief.md`, `task-7-codex-brief.md` |
| **Cursor** | `Semel-0421/ui3d-tile-faces` (worktree exists) | Task 8a (finish the Trickcal tile faces), then Task 9 (low-spec mode and performance) **after Task 7 is merged to master** | `task-8a-report.md`, plan Task 8a and Task 9 |

Why this split: Task 7 needs Task 6 (same overlay files, same `OverlaySink`), so one agent does both in order. Task 8a only touches tiles and tools, so it runs in parallel without conflicts. Task 9 edits `table3d.ts` and `ui/table.ts`, which Task 7 also edits, so it waits.

## File ownership (parallel work must not edit the same files)

| Area | Owner |
|---|---|
| `client/src/overlay/**`, `client/src/ui/overlay.ts`, `client/src/ui/render.ts`, `client/src/state.ts`, `client/src/main.ts`, `client/src/scene/director.ts`, `scene/winTier.ts`, `scene/sfx.ts`, `tools/gen_placeholder_art.py`, `client/public/art/**` | Codex |
| `client/src/scene/table3d.ts` (win/draw effects), `client/src/ui/table.ts`, `client/src/style.css` | Codex while Tasks 6-7 run; Cursor only after Task 7 is merged (Task 9) |
| `tools/tiles/**`, `client/public/tiles/**`, `client/src/scene/tileMesh.ts` and its tests | Cursor |
| `tools/blender/build_assets.py`, `client/public/models/*.glb` | nobody now; ask the Planner before changing |

If one of you must touch a file you do not own, keep the edit tiny, mention it in the report, and expect to resolve the merge yourself.

## Rules for syncing
- Start of every task: `git merge master` into your branch (resolve, run `npm test`, `npm run typecheck`, `npm run build`). Before the report: merge master again.
- Report states the branch and the commit hash. The user (or the Planner) merges into master; nobody pushes. Expected merge order: `ui3d-tile-faces` (8a), then `ui3d-presentation` (Task 6, then Task 7), then Task 9.
- If a task grows beyond its brief, stop at the first sensible commit and put what is left in the report.
- Cheapest model and lowest effort that do the task well (AGENTS.md). Suggested: Codex medium effort for 6 and 7; Cursor a small model for 8a art tuning, medium for Task 9.

## Pointers
- Briefs with all context: `task-6-codex-brief.md`, `task-7-codex-brief.md` (both have an "Updates" section at the end that overrides older lines).
- Earlier reports for background: `task-5-report.md`, `bot-delay-report.md`, `quick-settings-report.md`, `hud-report.md`, `assets-report.md`, `reference-table-design.md`, `docs/design/11_이능마작분석.md`.
- Windows tips: start the server and vite with PowerShell `Start-Process` (a bash `&` does not keep them alive); `TRICKCAL_BOT_MS=0` makes bots instant; the in-app browser pane may be hidden and slow, so rely on fake-clock tests for timing.

## Start prompts (paste into each tool)

**Codex**
> Read `AGENTS.md`, `.superpowers/sdd/ui-3d-table/work-split.md`, then `task-6-codex-brief.md` and do Task 6 on branch `Semel-0421/ui3d-presentation` (merge master first). When it is committed and reported, continue with `task-7-codex-brief.md`. One commit and one report per task, no push, no merge to master.

**Cursor**
> Read `AGENTS.md`, `.superpowers/sdd/ui-3d-table/work-split.md` and `.superpowers/sdd/ui-3d-table/task-8a-report.md`, then finish Task 8a of `docs/plans/ui-3d-table.md` on branch `Semel-0421/ui3d-tile-faces` (merge master first): 3D loader switch, 48 px readability check, in-game screenshot, `npm test`, `npm run typecheck`, `npm run build`, commit, report. Do not start Task 9 until the Planner or user says Task 7 is merged. No push, no merge to master.

## Update (2026-11-19, apostle clips)
Task 6 and Task 7 now build on the user's real cut-in clips (Daya Pure Shine sample, `asset-work/daya-pureshine/motion/`: 13 animated WebP clips, 352x352, plus `manifest.json`). The briefs and `docs/plans/ui-3d-table.md` (and `.ko.md`) were amended: Codex copies the clips to `client/public/art/apostles/daya/`, plays them through `clipFor(apostle, action)` and keeps generated 352x352 stills as the fallback for other apostles. `asset-work/` itself stays the user's folder: read and copy from it, never edit or commit it. `client/public/models/apostles/daya_pureshine.glb` is a leftover 3D mesh that the 2026-11-19 decision says not to use; leave it alone and mention it in your report.

## Update (2026-11-19, UI critique and the Cursor patch)
- A test-play critique and a check of Cursor's patch produced `ui-fixes-brief.md`. Order: **Part 0** (Cursor makes `8b58a65`/`a2d60a7` mergeable: those branches predate Task 5, bot pacing and the score fix, and conflict in `ui/table.ts`, `scene/table3d.ts`, `scene/panel.ts`, `scene/table3d.test.ts`, `server/src/room.rs`), then **Part 1** (Cursor: lobby, apostle picker, room), then **Part 2** (Cursor: in-game ability UI, phone layout, result overlay, accessibility) only after Codex's Task 7 and Part 0 are merged.
- Cursor's order is now: Part 0 -> finish Task 8a -> Part 1 -> (after Task 7 merge) Task 9 and Part 2. Codex is unchanged: Task 6 -> Task 7.

## Update (2026-11-19, after merging the playtest fixes)
Master is now `d0d670a` (playtest UI fixes merged; Part 0 of `ui-fixes-brief.md` done). Both Builders merge master first.
- **Codex** (`ui3d-presentation`): Task 6, then Task 7 (briefs unchanged).
- **Cursor** (`ui3d-tile-faces`): revert `8b58a65` on the branch, merge master, finish Task 8a, then Part 1 of `ui-fixes-brief.md` (lobby, apostle picker, room). Then wait: Task 9 and Part 2 start only after Task 7 is merged. On `m6-ability-core`, `a2d60a7` (300 ms bot pause) is superseded by master's 500 ms pacing; revert it there too.
