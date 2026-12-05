# Early-rank point tuning report

- Owner: Codex. Branch: `codex/leader-dan`. Parent: `851dee9`. Scope: stage-specific placement points in economy configuration and settlement, account rank rules, tests, and Korean decision records.
- Apply smaller losses and higher wins at the first three ranks. Use existing match eligibility, stage reset points, and default placement deltas for all later ranks. No stored balances were migrated.
- Replayed the same 3,000 completed engine games with 200 entrants treated as human ranked seats. The baseline-to-candidate median first arrival was 9→5 games for second-rank apostle, 26.5→11 for third-rank apostle, and 43→25 for priest. Baseline medians were conditional on reaching the rank; candidate counts were 200, 200 and 193. After 60 games each, the reference pool ended at 23 third-rank apostles, 137 priests, 39 high priests and 1 leader. Alternate seat pairings gave mean ordinal 4.08–4.09 and 0–1 leaders. Raw data and replay scripts remain in the prior scratch directory.
- Verification: server library suite and client build/unit suite. Human player timing and production rollout are pending.
