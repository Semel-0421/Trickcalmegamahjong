# Task 1 report: engine seeding and wall commitment

- New `engine/src/seed.rs`: `GameSeed([u8;32])` (serde, `From<u64>` LE in first 8 bytes), `round_rng(seed, stream, round_index)` = ChaCha20Rng from SHA-256(seed || stream || index u32 LE), consts `STREAM_WALL`, `STREAM_ABILITY`.
- `Wall::shuffled` now takes `&mut ChaCha20Rng`; added `Wall::notation` (live, rinshan, indicators, ura; red five = `0`) and `wall::wall_commitment`.
- `Game::new(rules, GameSeed)`; Game keeps seed, `round_index` (+1 per round dealt, renchan/draws included) and the as-dealt wall notation (the wall mutates during play); `Game::wall_commitment_inputs()`.
- Deps: `sha2 0.11.1` (default-features off), `rand_chacha` ChaCha20 without std features; wasm build passes in `tools/check.py`.
- Tests added: `notation_is_272_chars`, `commitment_known_vector` (hash 782308cb...5306 for seed 1, round 0, zero salt), `different_round_index_different_wall` (wall.rs); `same_seed_same_walls_every_round`, `round_walls_independent_of_play`, `commitment_inputs_follow_round_index` (game.rs).
- Updated: wall.rs/round tests helper, view.rs, random_play.rs call sites use `.into()`. Random-play property test green.
- Test-first note: only `commitment_known_vector` was seen failing first (placeholder hex); the other tests were written alongside the implementation and passed on first run.
- Deviations: none. Open questions: none.
