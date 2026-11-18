# Task 1 report
Tiles, wall, dora. Files: engine/src/tile.rs, wall.rs, lib.rs, Cargo.toml (+Cargo.lock).
Tests: dora_wraps, red_ids, same_seed_same_wall, rinshan_shortens_live_wall, max_five_indicators (plan) + kind_helpers, seat_math, wall_holds_all_136_tiles_once. 8 new tests.
Deviations / notes:
- rand with default-features=false, features=["alloc"] and rand_chacha default-features=false, so no getrandom (keeps wasm build working).
- Wall layout: dead wall = 4 rinshan + 5 dora indicators + 5 ura indicators. draw_rinshan moves the last live tile into the rinshan group. Added Wall::dead_len() (needed for the plan's "dead wall still 14" test).
- reveal_kan_dora is a no-op after the 5th indicator (the round caps kans at 4).
- Seat::relative(from) = (self - from) mod 4: 1 = shimocha, 3 = kamicha.
