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

Task 4: implementation and specified 5 tests RED -> GREEN; full gate passed before final review.
Final review: independent read-only reviewer (base 476df2a through Task 4 working tree); no Critical findings, two Important findings, one Minor.
Final: fixed outbound overflow silently detaching a live player ? overflow_closes_only_slow_session RED -> GREEN; cancellation encloses socket writes and dispatch, without Task 6 takeover.
Final: fixed entropy failure mutating the round without reveal/commitment ? entropy_failure_preserves_action_and_commitment RED -> GREEN; 16-byte candidate salt acquired before each attempted engine action.
Final: minor (deferred): concurrent-response integration test uses OS seed and searches for a shared window; a deterministic private actor fixture would remove rare random-fixture failure risk.
Final: Ruling: timer execution, disconnect/reconnect takeover, all-disconnected closure, and Task 7 full-game WebSocket e2e/run docs are excluded by the user's explicit Tasks 1?4 scope.

Task 4: complete ? 5 requested tests plus 2 review regressions RED -> GREEN; final python tools/check.py -> OK; server 19/19, workspace 197 passed / 1 existing ignored, client 2/2. Tasks 5?7 not started.

Follow-up assignment: deterministic response fixture first, then Tasks 5?7. Base 373c5b9; same linked branch, no push.
Pre-flight 5 -> 6 -> 7: per-seat clocks must retain a response decision deadline across unrelated responses; room owns disconnect/reconnect commands and connection identity; end-to-end driver must avoid duplicate actions from intermediate bot snapshots.
Seed fixture: RED initial views differed from GameSeed(1); GREEN seeded actor reproduced all four views and a shared response window.

Seed fixture: complete; python tools/check.py -> OK; server 19, workspace 197 passed / 1 existing ignored, client 2 passed.
Task 5: stopped before implementation on a reproduced conflict between rightmost-hand timeout discard and kuikae prohibition; see uncommitted task-5-report.md. Tasks 6?7 not started, per the user's stop-on-open-design instruction.

Follow-up complete: Task 5 d34aba1, Task 6 10ec8c7, Task 7 full WebSocket game and README. The no-draw timeout fallback uses the rightmost legal tile per the resumed assignment. Full check printed OK before each task commit.
