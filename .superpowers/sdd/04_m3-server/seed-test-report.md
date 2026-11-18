# Deterministic simultaneous-response test

- Moved simultaneous_responses_serialized to a cfg(test)-only channel test fixture.
- Rooms::with_seed, the optional stored seed and its room argument exist only under cfg(test). Production still obtains GameSeed directly from SysRng, with no environment/config/protocol override.
- The test uses GameSeed::from(1), first asserts all four initial views equal the engine's known seeded views, then follows the deterministic bot decisions to the verified shared response window and submits both passes concurrently.
- RED: with_seed initially ignored its argument; the explicit initial-view assertion failed. GREEN: the injected seed reached the actor; the test passed.
- Full gate: python tools/check.py must print OK before this commit.

Final gate: python tools/check.py -> OK; server 19 passed, workspace Rust 197 passed / 1 existing ignored, client 2 passed.
