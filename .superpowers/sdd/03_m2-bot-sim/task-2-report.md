# Task 2 report: bot crate and shanten

- New crate `bot` (workspace member; depends on `engine`, dev-dep `proptest`). `bot/src/shanten.rs`: `shanten(counts, meld_count)` (standard DFS, chiitoi and kokushi only without melds) and `ukeire(counts, meld_count, visible)` for 13-tile-form hands (kinds whose addition lowers shanten, copies left = 4 - own - visible, kinds with 0 left omitted).
- Tests: `known_shanten` (all plan vectors), `melds_disable_chiitoi_and_kokushi`, `ukeire_counts_unseen_copies` (fixture `23m456p789p123s44z`, visible `111m` -> `[(1m,1),(4m,4)]`), proptest `tenpai_iff_has_waits` (meld counts 0..2, small-pool hands, vs `engine::hand::waits`).
- Test-first: all four tests were run against `todo!()` stubs and seen failing, then passing after implementation.
- Deviations: ukeire is defined for the 13-tile form (callers evaluate each discard's remaining hand). Open questions: none.
