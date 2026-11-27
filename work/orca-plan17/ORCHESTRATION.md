# Plan 17 — Orca schedule

**Updated:** 2026-11-27  
**Coordinator:** Cursor. **Remaining for Codex:** Task 4 only.

## Work split

| # | Task | Agent | Status |
|---|------|-------|--------|
| 0 | Archive full reply | User | Docs done; full archive optional |
| 1 | Hungeul public atlas | Codex → main | **DONE** |
| 2 | Ripped-icon checks | Cursor → main | **DONE** |
| 3 | Fan poses / profiles | Cursor | **DONE** (`task-3-report.md`) |
| 4 | Remix BGM public | **Codex** | **OPEN** — only remaining plan-17 implementation |
| 5 | Docs + final gate | Cursor | Partial until task 4 lands |

## Codex handoff (task 4)

1. Spec: `docs/plans/17_epid-response-compliance.md` Task 4 / `worker-4-bgm.spec.md` if present.
2. Ship remix `.ogg` + `manifest.json` under `client/public/audio/bgm/` (no original FLAC/ogg).
3. Production `bgm.ts` loads manifest only; options/about show unofficial remix credits.
4. Report: `.superpowers/sdd/17_epid-response-compliance/task-4-report.md`.
5. Then refresh task 5 with `python tools/check.py` green.
