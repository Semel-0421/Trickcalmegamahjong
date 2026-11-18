# SDD ledger — plan: docs/plans/04_m3-server.md

Scope: Tasks 1–4 only. Base: 476df2a. Existing linked worktree verified.
User instructions override skill defaults: stop on open design questions; one local commit per task; preserve task reports; no push.

Pre-flight interfaces:
- 1 -> 2/3/4: serde messages and engine types; generate engine dependencies via optional TS derives without changing engine JSON.
- 2 -> 3: AppState gains the shared Rooms registry; WebSocket handler forwards messages through a session.
- 3 -> 4: room actor owns seat membership, routes commands serially, then owns Play/Game.
- 4 -> 5/6/7: timer fields are initial values only; disconnect/reconnect and WebSocket full-game e2e remain out of scope.

Task 1: in progress. Tests first against untagged message scaffolding and missing exporter.
Task 1: complete — all 3 RED -> GREEN; python tools/check.py -> OK (11 steps).
Task 2: complete — config and both endpoint tests RED -> GREEN; python tools/check.py -> OK.
Task 3: complete — 9 new tests RED -> GREEN; idle scheduling regression fixed; python tools/check.py -> OK. Collision test replays cloneable SmallRng with the real alphabet (10,000 codes).
