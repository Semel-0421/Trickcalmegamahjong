# Plan 17 — Orca schedule (Cursor orchestrates)

**Updated:** 2026-11-26 01:57 KST  
**Coordinator:** Cursor (temporary). **Builder queue:** Codex (quota-aware).

## Codex usage limit (observed)

| Source | Event (UTC) | Reset (message) |
|--------|-------------|-----------------|
| `rollout-...01a213a3...` (epid-p17-bgm) | 2026-11-25 16:57 UTC | **Try again at 3:51 AM** (local, KST assumed) |
| `rollout-...01a2125d...` (PR review bot) | 2026-11-25 11:00 UTC | Try again at 10:50 PM (prior window) |

**Planner rule:** With limit hit at ~01:57 KST on 2026-11-26, treat **~03:51 KST** as the next Codex window for *this* account unless a new error quotes a different time. Do **not** run 4 Codex agents in parallel until one task completes after reset.

**Claude Code (reference only):** weekly reset documented as 2026-11-28 09:59 UTC (~18:59 KST) in `docs/handoff/2026-11-24-codex.md` — separate from Codex.

## Work split

| # | Task | Agent now | Worktree / branch | When |
|---|------|-----------|-------------------|------|
| 1 | Hungeul public atlas | Codex (paused) | `epid-p17-tiles` | After ~03:51 KST, **first** in queue |
| 2 | Ripped-icon checks | **Cursor** | `epid-p17-cursor-assets` or coordinator WT | **Now** (no Codex) |
| 3 | Fan poses / profiles | Codex (paused) | `epid-p17-profiles` | After task 1 done |
| 4 | Remix BGM public | Codex (paused) | `epid-p17-bgm` | After task 2–3 or parallel to 3 if quota OK |
| 5 | check.py integration | Cursor after merges | `handoff-private-tile-sync` | When tasks 1–4 landed |

## Codex queue (serial after reset)

1. `worker-1-tiles.spec.md`
2. `worker-2-assets.spec.md` (skip if Cursor finished task 2 — mark DONE in report)
3. `worker-3-profiles.spec.md`
4. `worker-4-bgm.spec.md`

## Cursor orchestrator duties

- Track branch heads and `.superpowers/sdd/17_epid-response-compliance/task-*-report.md`.
- Merge order: tiles → assets → profiles → bgm into `epid-response-compliance` or `handoff-private-tile-sync` (user approves).
- Message Codex workers via Orca only after reset; one active Codex session at a time.
- Update this file when a new `usage_limit` message gives a different reset time.

## Spec paths

`D:/Trickcalmegamahjong/work/orca-plan17/worker-*-*.spec.md`