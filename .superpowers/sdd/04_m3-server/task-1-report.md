# Task 1 report: protocol crate

## Scope
- Added the specified client/server messages, room/seat/timer information and error codes.
- Message tags, seat kinds and errors use snake_case. Existing engine JSON remains unchanged.
- Optional `engine/typescript` derives let ts-rs export all transitive types into committed `client/src/protocol/*.ts`.
- `tools/check.py` exports before client checks, rejects generated type drift and explicitly builds protocol for wasm32.

## Test-first evidence
- `cargo test -p protocol` against untagged message scaffolding and a missing exporter: all 3 tests failed (`client_msg_round_trip`, `server_msg_json_shape`, `export_ts`).
- After implementation: all 3 pass. The round-trip table covers every ClientMsg variant; server checks cover the internally tagged newtype Room and snake_case errors/kinds.
- Full gate: `python tools/check.py` -> OK (required before commit).

## Notes
- TS large integers are exported as `number`, matching serde_json's existing numeric representation. Values above JavaScript's exact integer range remain an engine/client numeric limitation; no wire-format design change made.
- No game rules changed. No open design questions. Tasks 5?7 untouched.
