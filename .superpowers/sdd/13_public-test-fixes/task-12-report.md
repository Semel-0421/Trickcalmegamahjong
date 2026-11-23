# Public-test fix 12 — waiting room: four illustration slots

Requested: a nicer waiting room with four character slots left to right; "?" when no apostle is chosen.

- `client/src/ui/room.ts`: the seat list is four cards in one row (also on phones, smaller): an art box, the seat name (· 방장), the apostle with personality, and the ability in a collapsible line (the full ability card is inside). My own seat has a violet frame; empty seats are greyed.
- Art: no LD illustrations ship for most apostles (only 다야's home clip exists), so the card shows the first pose of the apostle's 4×4 pose sheet, enlarged. When real LD art is provided, swap `.room-seat-pose` for it. Unchosen → a large "?".
- Test `lobby.test.ts waiting room shows four slots…`. Screenshots `shots/t12-waiting-*`.
- Asset question: LD illustrations per apostle are needed for the intended look (user-provided; never ripped from the game).
