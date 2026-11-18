# M5 Task 3 report

Connected lobby subscriptions and catalog to the existing client state.
Public rooms show a join button and the create form defaults to public.
The picker filters by race and name, previews the ability, and requires
one of the five personalities for resonance apostles. The room shows each
chosen apostle's effective personality and ability. Only connected human
seats with missing choices disable start. The table shows all four
apostle names, portraits, and expandable ability cards.

A board refresh preserves the live lobby form and any open practice picker.
A room update preserves the picker until the server locks the room.
Quick play opens the picker before sending a private CreateRoom and waits
for Joined before sending StartGame. The client subscribes again when it
opens a lobby connection or an attempted reconnect is rejected.

All 11 new UI tests failed on the prior task's client. After implementation
all 11 passed, including quick play through the app with a fake WebSocket.
python tools/check.py printed OK (52 client tests).
