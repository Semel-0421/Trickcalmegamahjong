# Task 4 report: authoritative room game loop

## Result
- Room actor owns Play/Game. Start draws a 256-bit seed and 16-byte salt from SysRng, uses the selected game length, and sends Room, Started, WallCommit, then seat-filtered Update messages.
- Every human/bot action passes through Game::apply. IllegalAction and NotYourTurn go only to the sender; refused actions emit no shared updates. Socket sessions supply the seat, never client JSON.
- Bots in empty seats use choose/BotProfile::standard instantly, in seat order, until only human decisions remain or the game ends.
- Each successful action delivers per-seat Game::view and Game::events_for, including empty-event response decisions. Every completed round reveals its prior notation/salt; the next round gets a fresh commitment; GameOver publishes the seed and final result.
- A completed room closes and leaves the registry after an absolute five-minute deadline, unaffected by subsequent commands.
- TimerInfo contains initial configured values only; Task 5 owns running clocks. No disconnect/reconnect or Task 7 full-game WebSocket e2e/run docs added.

## Test-first evidence
- All five requested Task 4 tests failed at runtime before implementing the game loop (missing game updates/timeouts).
- An initial test called the engine wall_commitment helper with notation, but that API requires Wall. Corrected the test before its runtime RED run; server/test use SHA-256(salt || the engine-provided as-dealt notation), without recreating a wall or changing the engine API.
- one_human_three_bots_progress: drives the human via the Session/channel API to GameOver, checks conservation, all round commitment/reveal pairs and fresh salts, then checks five-minute cleanup with paused time.
- illegal_action_only_errors_sender: invalid tile/kind IDs and calls are refused; off-turn actions are refused; other players receive no errors/updates; the next valid discard still succeeds.
- other_rooms_unaffected_by_bad_message: two real WebSockets create separate rooms; malformed JSON, missing type and out-of-range wire tile values get BadMessage; both rooms can subsequently start and receive Update.
- simultaneous_responses_serialized: finds a real engine response window with at least two asked seats, submits their Pass actions concurrently and verifies both serialized updates. Initial fixture incorrectly assumed every opponent is asked after every discard; corrected to the engine's existing legal-action contract, without changing rules.
- views_never_leak: all four human channels play a full game; after public seed disclosure, replay every action and compare every emitted JSON view/event batch to Game::view and Game::events_for at that exact state. Explicitly asserts other dealt hands are empty and other draws never appear as Drew. Win/draw disclosures remain public as specified.
- cargo test -p server: all 19 tests pass (5 unit, 7 lobby, 5 play, 2 skeleton).
- python tools/check.py -> OK required before the local task commit.

## Review and remaining scope
- Independent read-only review completed for Tasks 1?4. Two Important findings were reproduced with failing tests, then fixed in this task:
  - Outbound overflow: Outbox now signals a per-session shutdown; the WebSocket loop is cancellable even while a write is blocked, and closed sessions stop accepting further messages. `overflow_closes_only_slow_session` failed on its cancellation deadline before the fix, then passed; the other peer still receives Update/Pong.
  - Entropy failure at round transition: obtain a fresh candidate salt before Game::apply, using it only when the round changes. `entropy_failure_preserves_action_and_commitment` failed because the round/view/commitment changed after the forced error, then passed; the same action can be retried successfully.
- One Minor finding deferred: simultaneous_responses_serialized discovers a shared response window in an OS-seeded full game. The engine does not mathematically guarantee such a window in every seed; a deterministic private actor fixture would eliminate this rare CI reliability risk. No production seed override or additional test-only actor API added.
- This is independent implementation review, not Planner sign-off.
- Tasks 5?7 are not started. No design-rule changes or open design questions.

Final gate after both review fixes: `python tools/check.py` printed OK (11 steps); workspace Rust 197 passed / 0 failed / 1 existing ignored; server 19 passed; client 2 passed. Type drift, protocol wasm, engine wasm, clippy, fmt, client typecheck and build passed.
