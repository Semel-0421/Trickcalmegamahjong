# Gameplay view delta report

- Owner: Codex. Branch: `codex/leader-dan`. Parent: `19912fc`, already pushed as the preceding server load patch.
- Scope: opted-in WebSocket clients request `view_delta=1`. The server compares consecutive views after per-seat filtering. First views, reconnects, and new deals carry complete views. Changes to events or timers are still delivered through the existing update flow. The browser reconstructs the full view before the application reducer receives it. Legacy connections receive complete views.
- Evidence: a mixed legacy/delta WebSocket East-only match finished successfully with score conservation and seat privacy assertions. The opted-in seat received 983,525 JSON update payload bytes versus 1,344,164 bytes for equivalent complete updates, 479 deltas, about 26.8% less. This is one match, counting update payloads only.
- Verification: Rust server suite, full client suite (483 tests), focused client state/reconnect tests after strengthening the fixture, TypeScript, and Vite production build passed. Production deployment and peak CPU/latency measurement are pending.
