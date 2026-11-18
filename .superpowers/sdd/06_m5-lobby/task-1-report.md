# M5 Task 1 report

## Done

- `bot::AbilityMeta` stores CSV `성격` and `효과`; helpers `is_resonance_apostle`, `limit_display`, `find_apostle`, `AbilityKind::label_ko`.
- `protocol`: `Personality`, `ApostleInfo`, `ApostleChoice`, `SeatApostle`, `Catalog`, `ChooseApostle`, `CreateRoom { public, apostle }`, room/seat fields, error codes; TS types regenerated (plus hand-written `SeatApostle.ts` when export was file-locked).
- `server/src/catalog.rs`: catalog build, validation, random bot assignment, lock on start.
- `Play.apostles` stored at game start (M6 hook).
- Server tests: catalog 137, apostle missing, resonance personality, create with apostle; existing suites updated for choose-before-start.
- Client: `create_room` sends `public: false`, `catalog` ignored in reducer, new error toasts.

## Plan gap (Planner @ 02:50)

Not every named test in `06_m5-lobby.md` Task 1 is implemented yet (e.g. `duplicate_apostles_allowed`, `locks_on_start`, full `reconnect_gets_catalog_and_choices`). Formal plan review and remaining tests delegated per user.

## Verification

- `cargo test -p server`, `cargo test -p protocol -p bot`, `client` vitest: green after `play.rs` Catalog drain + apostle-before-start fix and clippy touch-ups.
- `python tools/check.py`: run after this commit (step 5 requires committed `client/src/protocol`); Planner still owns plan-gap tests and formal review @ 02:50.