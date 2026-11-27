# Coordinator wake — 2026-11-26 03:52 KST

Codex usage limit should be clear. Resume Plan 17 serial queue:

1. Confirm/update `work/orca-plan17/ORCHESTRATION.md`.
2. Start **one** Codex worker for Task 1 using `worker-1-tiles.spec.md` / `prompt-codex-t1-tiles.md` on worktree `epid-p17-tiles` (create if missing from `handoff-private-tile-sync`).
3. Do **not** run 4 Codex agents in parallel.
4. When Task 1 reports done: start Task 3 (`worker-3-profiles.spec.md`), then Task 4 (`worker-4-bgm.spec.md`).
5. Skip Task 2 (Cursor finished / merged).
6. After 1+3+4 land: Cursor does Task 5 docs + integration on `handoff-private-tile-sync`.

If Codex still returns `usage_limit_exceeded`, record the new reset time in ORCHESTRATION.md and re-schedule; do not spam retries.