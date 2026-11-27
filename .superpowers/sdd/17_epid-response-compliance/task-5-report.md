# Plan 17 Task 5 — Compliance docs / gate (partial)

Builder: Cursor. Branch: `cursor/sync-completed-plan-status-4750`.

## Done here

- [x] `tools/check.py` already runs `tools.test_check_epid_assets` + `tools/check_epid_assets.py`.
- [x] `docs/plans/15_ui-tooling.ko.md` points asset rules at `docs/design/08_에피드_회신_요약.md`.
- [x] `CLAUDE.local.md` / `work/orca-plan17/ORCHESTRATION.md` updated: tasks 1–3 Cursor-side closed; **task 4 left for Codex**.
- [x] Plan 17 ko/en checkboxes for tasks 0 (Claude half), 1, 2, 3 marked; task 4 remains open.
- [x] `python3 tools/check_epid_assets.py` → OK (21 portraits, 21 poses, 0 ripped).

## Not done (Codex owns)

- Task 4: ship remix-only public BGM under `client/public/audio/bgm/` + in-game credits + production `bgm.ts` path.
- Full `python tools/check.py` green after task 4 (BGM bundle must exist for a final public audit).

## Gate

M9 public asset gate is **not** cleared until Codex finishes task 4 and this report is refreshed with a green full check.
