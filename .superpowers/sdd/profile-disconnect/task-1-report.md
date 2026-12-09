# Profile disconnect settlement

- Match settlement uses the room's connected recipients. A retained reconnect token does not make the seat connected. Bot classification remains as before.
- The seeded room tests complete a match with a logged-in player disconnected at GameOver, and a match with that player reconnected before GameOver. Both exercise database persistence and profile aggregation. The stay-disconnected test failed on the original left_early check.
- Updated apostle validation coverage to accept registered Gabia and reject an unknown name. No production apostle-selection logic changed.
- Verification: cargo test --locked -p server passed 155 tests. Scoped spelling and formatting checks and git diff --check passed.
