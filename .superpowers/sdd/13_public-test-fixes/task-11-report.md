# Public-test fix 11 — home with 3 buttons, room settings in the waiting room

Requested: only three buttons on the right of the home: 빠른시작 (random public room), 방만들기 (create, then a bottom-right button in the room opens the settings popup), 공개방 (scrollable list with n/4).

- `protocol`: `ClientMsg::UpdateRoom { length, public, settings }`.
- `server/src/room.rs`: host-only, before start/lock; validates the settings, updates `RoomInfo` and the room `TimerConfig`, resets the clocks, refreshes the public board and broadcasts the room. Every room now gets the lobby board handle, and `Lobby::update` removes a room that turned private. Test `lobby.rs host_updates_room_options_before_start` (guest gets `NotHost`).
- `client/src/ui/lobby.ts`: the right column is three cards: 빠른 시작 (`[data-practice]`: joins a random public room with a free seat; with none open it starts a bot game as before), 방 만들기 (creates with defaults: 반장전, public, 30+10, local yakuman on, home apostle), 공개 방 (`[data-public-rooms]` "공개 방 N개": a dialog with the scrollable room list "code · host · length · n/4", 방 코드 join and 닫기). The old create-form options moved to the room.
- `client/src/ui/room.ts`: host sees "방 설정" (`[data-room-settings]`) fixed at the bottom right (top right on phones, where the apostle sheet uses the bottom). The popup has 대국 길이, 기본 시간, 턴당 추가 시간, 공개 방, 로컬 역만 11종 (with a one-line explanation), 확인/닫기; 확인 sends `update_room`.
- Tests updated for the new home (quick start join, public list dialog, room settings popup); browser check at 1920×1080, 1366×768, 390×844: create → 방 설정 → 60초 → room info shows "기본 60초". Screenshots `shots/t11-*`.
- Note: the bot quick game now always uses 반장전 (the length choice moved into rooms).
