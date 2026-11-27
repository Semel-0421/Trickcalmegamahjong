# Orca worker: Plan 17 Task 2 — ripped-icon ban and checks

You are the Builder (Codex). AGENTS.md applies.

## Scope (only Task 2)

Implement **Task 2** from `docs/plans/17_epid-response-compliance.md`. Do **not** do tasks 1, 3–5.

**May touch:** `tools/check_epid_assets.py` (new), `tools/check.py`, `client/public/` (remove forbidden ripped samples only), `client/src/` (only if a path still references ripped samples), `docs/patchnotes/template-upcoming.md`.

**Must not touch:** `client/public/tiles/atlas.png` (another worker owns tiles), `client/src/audio/`, `data/abilities.csv`, `engine/**`, `server/**`.

## Git

- Branch: `epid-p17-assets` from `handoff-private-tile-sync`
- One commit; report: `.superpowers/sdd/17_epid-response-compliance/task-2-report.md`

## Work

1. Ban cropped original face icons per `docs/design/08_에피드_회신_요약.md` Q7.
2. Audit tracked `client/public/` — no `epid-eldain-icon` rip samples in build paths.
3. Add automated check wired into `tools/check.py`.
4. Runtime uses fan `client/public/apostles/portraits/*.webp` or placeholders only.

## Done when

`python tools/check.py` passes; report lists files removed/verified. `worker_done` with commit hash.

Placement: this machine (local), parallel worker 2/4.