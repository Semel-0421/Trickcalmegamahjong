# Task 0 report
- `server/src/config.rs`: `result_ms` 10_000 -> 30_000; added test `result_wait_cap_is_30s` (failed first, then passed).
- Deviation: existing test `testkit::next_round_after_10s` hard-coded the 10s cap; renamed to `next_round_after_30s` and advance values 9_999 -> 29_999 (`server/src/testkit.rs`). `docs/plans/05_m4-web-client.md` still mentions the old test name (historical doc, untouched).
- `cargo test -p server`: all pass (20 lib + integration).
