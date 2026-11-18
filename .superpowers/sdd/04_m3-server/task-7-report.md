# Task 7 report: WebSocket end-to-end game and run instructions

- Two real WebSocket clients connect to a loopback server on an ephemeral port, create/join a Tonpuu room, start with two bots, and use the standard bot policy for their own decisions until GameOver.
- Each client verifies every round's salt/notation against its published hash, checks final scores sum to 100,000,000, and checks that dealt events redact other hands and that only its own draws carry a tile. The existing channel replay test also checks complete per-seat views against the engine.
- This test exercises already implemented functionality. It passed on its first runnable execution after correcting the test's digest formatting type.
- README documents cargo run -p server --release, the default loopback address, health/WebSocket routes, and TRICKCAL_BIND.

Separate manual smoke run against target/debug/server.exe with TRICKCAL_BIND set to 127.0.0.1:18787:

```text
GET /health -> 200; two /ws connections opened
create_room -> joined seat 0; join_room -> joined seat 1
start_game -> filtered update seats 0 and 1
```

Full gate: python tools/check.py printed OK before commit.
