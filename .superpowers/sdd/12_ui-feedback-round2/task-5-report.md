# Task 5 — Local yakuman toggle

- `protocol::RoomSettings.local_yakuman: bool` (serde default true).
- `server/src/play.rs`: `local_yakuman_set(on)` maps the switch to all 11 `LocalYakumanSet` fields; `Play::new` takes it, and `room.rs` passes the room setting (on when no settings were sent). Test `switch_turns_all_eleven_off`; `lobby.rs` test now creates a room with it off.
- `client`: 방 만들기 has a "로컬 역만 11종" switch, checked by default; it is sent for both room and practice creation. The waiting room shows "· 로컬 역만 켬/끔". Test `local_yakuman_switch_defaults_on_and_shows_in_room`.
- No rule change: the engine's local-yakuman detection is untouched; only the set passed to it changes.
- Screenshots: `shots/t5-*`.
