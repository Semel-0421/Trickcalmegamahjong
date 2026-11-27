# Orca worker: Plan 17 Task 3 — fan pose / profile integration

You are the Builder (Codex). AGENTS.md applies.

## Scope (only Task 3)

Implement **Task 3** from `docs/plans/17_epid-response-compliance.md`. Do **not** do tasks 1, 2, 4–5.

**May touch:** `client/src/ui/` (profile, table, lobby portrait wiring), `client/public/apostles/`, `.superpowers/sdd/17_epid-response-compliance/`, related tests.

**Must not touch:** `client/public/tiles/`, `client/src/audio/`, `tools/tiles/`, `data/abilities.csv`, `engine/**`, `server/**`, `client/vite.config.ts`.

## Git

- Branch: `epid-p17-profiles` from `handoff-private-tile-sync`
- If `Semel-0421/apostle-profile-icons` or local commits have the feature, cherry-pick/merge logic without ripped icons.
- One commit; report: `.superpowers/sdd/17_epid-response-compliance/task-3-report.md`

## Work

1. Pilot 21 apostles use fan pose assets in profile plate / portraits (per Epid Q6).
2. Non-pilot apostles: placeholders only.
3. Run `cd client && npm test`; optionally `node tools/phone-smoke/smoke.mjs` if dev server available.

## Done when

Tests pass; report notes merge source. `worker_done`.

Placement: this machine (local), parallel worker 3/4.