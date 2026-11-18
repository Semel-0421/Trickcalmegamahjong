# Task 5 report: turn timer

- Room actor schedules per-human decision deadlines. A successful action charges only elapsed time beyond the normal turn budget. Unrelated responses keep their original deadlines. Round commitments reset reserves.
- Timeout discards the drawn tile or the rightmost legal hand tile when no draw exists. Response timeout passes. The approved kuikae fallback is recorded in the design decision log.
- Paused-time checks: auto_tsumogiri_after_25s, reserve_used_only_after_5s, response_window_auto_pass failed before implementation and passed after. reserve_resets_each_round and bots_have_no_timer passed as additional regression checks. Instant bot play already existed.
- Final verification: python tools/check.py printed OK before commit.
