# Task 4 — Timer options

- `protocol`: new `RoomSettings { base_s, bonus_s }` (valid 30/60/300 and 5/10/15, default 30+10). `CreateRoom.settings` and `RoomInfo.settings` are `Option<RoomSettings>` with `#[serde(default)]`, so old clients and tests keep working (None = server `TimerConfig`).
- `server`: `Rooms::create` rejects invalid settings (`BadMessage`) and builds the room's `TimerConfig` from them (`reserve_ms = base`, `turn_ms = bonus`). Practice (bot) games go through the same path, so they follow the setting too.
- Animation gap: `TimerConfig.gap_ms` (1,500 in `Config::default`, 0 in `TimerConfig::default` for tests). `Clocks::sync` starts a turn `gap_ms` in the future and all elapsed math uses `saturating_duration_since`, so the gap consumes neither turn time nor bank. Test `gap_does_not_consume_time`.
- `client`: room creation has 30/60/300 초 and +5/+10/+15초 segments (defaults 30, +10); both 방 만들기 and 봇 대국 send them. The waiting room shows "기본 30초 + 턴당 10초".
- Tests: `lobby.rs room_settings_shown_and_validated`, `lobby.test.ts create_sends_chosen_timer`; existing tests updated for the new field.
- Screenshots: `shots/t4-*`.
- Note: the bank resets each round as before (`Clocks::new` on every wall commit). Plan does not say whether the 30/60/300 s bank is per round or per game; kept per round. Question for the Planner.
