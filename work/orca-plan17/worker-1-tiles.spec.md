# Orca worker: Plan 17 Task 1 — public Hungeul tile atlas

You are the Builder (Codex). AGENTS.md applies: Korean reports to user via coordinator; commits in English; `git commit -- <paths>` only; no secrets, no font files in git.

## Scope (only Task 1)

Implement **Task 1** from `docs/plans/17_epid-response-compliance.md`. Do **not** do tasks 2–5.

**May touch:** `client/public/tiles/`, `tools/tiles/`, `client/vite.config.ts` (tunnel tests only if needed), `README.md` (one paragraph on public tiles), `client/src/scene/tileMesh.test.ts` if needed.

**Must not touch:** `client/src/audio/`, `client/src/ui/` (except tests if unavoidable), `data/abilities.csv`, `engine/**`, `server/**`, `client/src/style.css`.

## Git

- Branch: `epid-p17-tiles` from `handoff-private-tile-sync`
- One commit for this task; report: `.superpowers/sdd/17_epid-response-compliance/task-1-report.md`

## Work

1. Regenerate `client/public/tiles/atlas.png` with `tools/tiles/build_faces.py` (Hungeul font on this PC; font stays gitignored).
2. Ensure production `npm run build` ships atlas, not `.otf` or private-atlas.
3. Tunnel mode still blocks private paths (do not weaken `TUNNEL=1` guards).
4. Run: `python tools/check.py`, `cd client && npm test`, `npm run build`.

## Done when

All checks pass and report written. End with `worker_done` summarizing commit hash and test output.

Placement: this machine (local), parallel worker 1/4.