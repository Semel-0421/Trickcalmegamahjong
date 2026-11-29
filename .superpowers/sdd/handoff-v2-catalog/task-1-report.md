# Task 1: V2 ability catalog

- Root cause: server always sent V1 metadata while room rules select V2 for pilot apostles.
- Map the 21 pilot apostles to the same V2 CSV used by the engine. Preserve V1 entries for non-pilots and retain the existing protocol. V2 trigger keeps the client active-ability convention. Existing V1 ability names remain because V2 data has no names.
- Regression: new pilot catalog test failed for Chloe before the fix. `CARGO_TARGET_DIR=work/cargo-handoff cargo test -p server --lib`: 51 passed. The separate target avoids the running server.exe lock.
- No live restart or deployment was performed. Browser display of all 21 remains unverified. Task 2 is the no-scroll test flow, then mobile table clipping.
