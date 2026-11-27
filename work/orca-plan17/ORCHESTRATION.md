# Plan 17 — Orca schedule (Cursor orchestrates)

**Updated:** 2026-11-26 02:30 KST  
**Coordinator:** Cursor (this chat). **Builder queue:** Codex serial after reset.

## Codex usage limit

| Source | Reset |
|--------|--------|
| User confirmed | **2026-11-26 03:52 KST** |

Do **not** run 4 Codex agents in parallel. One active Codex session at a time.

## Work split

| # | Task | Agent | Branch / worktree | Status |
|---|------|-------|-------------------|--------|
| 0 | Archive full reply | User | `asset-work/epid-reply/` | Pending (user) |
| 1 | Hungeul public atlas | Codex | `epid-p17-tiles` | **Queued 03:52 KST** |
| 2 | Ripped-icon checks | Cursor | merged → `handoff-private-tile-sync` `89affe5` | **DONE** |
| 3 | Fan poses / profiles | Codex | `epid-p17-profiles` | After task 1 |
| 4 | Remix BGM public | Codex | `epid-p17-bgm` | After task 3 (or after 1 if quota OK and paths disjoint — prefer after 3) |
| 5 | Docs + final gate | Cursor | `handoff-private-tile-sync` | After 1+3+4; `15_ui-tooling` epid line already updated |

## Codex queue (serial after 03:52)

1. `worker-1-tiles.spec.md` / `prompt-codex-t1-tiles.md`
2. ~~`worker-2-assets.spec.md`~~ — **skip**
3. `worker-3-profiles.spec.md`
4. `worker-4-bgm.spec.md`

## Wake mechanisms

1. **This Cursor chat:** monitored sleep until 03:52 → follow `prompt-cursor-wake-0352.md`.
2. **Orca automation** `plan17-codex-t1-0352`: cron `52 3 * * *` `Asia/Seoul`, Codex on `epid-p17-tiles`, precheck only 2026-11-26 and until `.codex-t1-started` exists. Remove or disable after first success.

## Spec paths

`D:/Trickcalmegamahjong/work/orca-plan17/worker-*-*.spec.md`
