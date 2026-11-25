# Orca worker: Plan 17 Task 4 — remix BGM public bundle

You are the Builder (Codex). AGENTS.md applies.

## Scope (only Task 4)

Implement **Task 4** from `docs/plans/17_epid-response-compliance.md` and Epid Q5 (remix only, no original OGG/FLAC in dist).

**May touch:** `client/src/audio/`, `client/public/audio/` (new), `client/vite.config.ts` (static paths only), `docs/` (credits line), tests under `client/src/audio/`.

**Must not touch:** `client/public/tiles/`, profile UI files, `data/abilities.csv`, `engine/**`, `server/**`. Do not commit original soundtrack files.

## Git

- Branch: `epid-p17-bgm` from `handoff-private-tile-sync`
- Build on `docs/plans/12_bgm-riichi-remix.ko.md` if remix oggs exist in `client/dev-assets/bgm/`; copy approved remix only to `public/`.
- One commit; report: `.superpowers/sdd/17_epid-response-compliance/task-4-report.md`

## Work

1. Production bundle plays remix manifest only; no original Warak FLAC slugs in `dist/`.
2. Credits in options/about: unofficial fan remix, not official BGM.
3. If remix files missing, implement code + manifest + tests with placeholder oggs or document blocker in report (do not ship originals).

## Done when

`npm run build` and tests pass; dist audit in report. `worker_done`.

Placement: this machine (local), parallel worker 4/4.