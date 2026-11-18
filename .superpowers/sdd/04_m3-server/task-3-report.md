# Task 3 report: rooms and lobby

## Result
- Shared Arc<Mutex<HashMap>> registry; each room owns membership in one tokio actor with a bounded command queue.
- Session membership is assigned server-side. Create/join sends Joined with a private random 16-byte token (32 hex characters), then broadcasts Room on every membership/start change.
- Six-character codes use the exact specified alphabet. Generation and live-code collision checking happen under one registry lock.
- Nicknames are trimmed, 1?12 Unicode scalar values, and reject control characters (including controls at the edges). First empty seat, four-human capacity and host-only start enforced; starting fills empty seats with bots.
- WebSockets now route through the same Session/channel API as lobby tests.
- Idle rooms close after 30 minutes and remove their registry entry. The deadline starts at room creation, even if scheduling the actor is delayed.

## Evidence
- Both code tests failed against a fixed invalid code, then passed. 10,000 unique codes are generated with replayed RNG state forcing real collisions on every pair. This uses the real alphabet rather than an impossible 10,000 unique six-character binary codes.
- All 7 lobby tests failed against the missing lobby: join_fills_seats_in_order, fifth_join_room_full, non_host_cannot_start, start_fills_bots, bad_nickname_rejected, unknown_code_room_not_found, idle_room_closed.
- The first test harness used StdRng::clone (unavailable in rand 0.10); switched test RNG to cloneable SmallRng before observing the code tests' runtime failures.
- Idle deadline regression observed and corrected; all 12 server tests pass (3 unit, 7 lobby, 2 skeleton).
- python tools/check.py -> OK before commit.

## Notes
- rand 0.10 calls its OS random source SysRng (the plan's OsRng); production codes seed StdRng from SysRng, tokens draw directly from SysRng.
- Join after start returns AlreadyStarted; duplicate create/join on an attached socket returns BadMessage. Reconnect remains unavailable until Task 6.
- Outbound queues are bounded; a full/closed queue detaches the actor's sender, preventing an unread client from blocking the room. Disconnect takeover remains Task 6.
- No open game-design questions. No Tasks 5?7 implementation.
