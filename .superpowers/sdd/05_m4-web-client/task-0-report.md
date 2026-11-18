# Task 0 — round boundaries and server data

## Preflight

Baseline `24057a1` was present. Fast-forwarded to Planner revision `59ea6ef`.

- Round outcomes and the next deal previously shared one update.
- Final score snapshots could fold the leftover deposit award into the last hand.
- Reconnect omitted wall commitments and reveals.
- Timer snapshots exposed only the receiving seat's main clock.

Task 0 authorizes the engine and protocol changes for these four gaps.

## Implementation and verification

- The engine settles the completed round before returning its events. The next deal is explicit and simulation and random-play drivers advance it immediately. Final standings record the leftover deposit award separately.
- The room opens the next round after all connected humans acknowledge or the configured 10-second deadline expires. Reconnect replays the wall records in order before the snapshot. The snapshot carries main and reserve time for the current acting seats.
- The first engine test build failed on the missing round-transition API and settlement fields. The first server test build failed on the missing `NextRound` and aggregate timer shape. Existing reserve and response-window tests were adapted to the new snapshot and transition contracts.
- Protocol TypeScript was regenerated through `cargo test -p protocol export_ts`. The Rust timer payload is boxed to satisfy Clippy's enum size check. Its serialized shape is unchanged by boxing.
- The first full test build filled the system drive. Cargo build artifacts were cleaned and the ignored `target` directory was linked to a dedicated directory on D: for the retry.
- `python tools/check.py` printed `OK`, including the random-play, simulation, paused-time server, and real WebSocket end-to-end tests and protocol drift check.
