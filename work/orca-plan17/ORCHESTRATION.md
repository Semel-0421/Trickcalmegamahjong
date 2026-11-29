# Plan 17 — Orca schedule

**Updated:** 2026-11-27 (user cleared all Epid holds)  
**Coordinator:** Cursor. **Remaining implementation:** none (master `.ogg` publish is ops on the test PC).

## Work split

| # | Task | Agent | Status |
|---|------|-------|--------|
| 0 | Archive full reply | User | Docs done; full archive optional / non-blocking |
| 1 | Hungeul public atlas | Codex → main | **DONE** |
| 2 | Ripped-icon checks | Cursor → main | **DONE** |
| 3 | Fan poses / profiles | Cursor | **DONE** |
| 4 | Remix BGM public | Cursor | **DONE** (code + credits; publish `.ogg` via `publish_public_bgm.py`) |
| 5 | Docs + final gate | Cursor | **DONE** — M9 asset gate cleared |

## Ops follow-up (test PC)

```bash
python tools/audio/publish_public_bgm.py --src client/dev-assets/bgm
```

Then commit the published `.ogg` files if they should ship in git, or keep them deploy-only under the private client dir mirrored into `public/audio/bgm/` before build.
