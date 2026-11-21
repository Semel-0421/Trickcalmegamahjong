# Public-test fix 13 — character lines on the home screen

Requested: per-character lines; clicking the lobby character changes the speech bubble.

- `client/src/lines.ts`: original fan-written lines (nothing quoted from the game): two lines built from the apostle's own name and ability name, two per personality (순수/냉정/광기/활발/우울/공명), then a common pool. `nextLine` cycles.
- `client/src/ui/lobby.ts`: the home character is a button (`[data-hero]`, Enter/Space too); each click shows the next line with a short pop (none with reduced motion), announced politely. With a home apostle chosen, the home character shows that apostle (first pose of its pose sheet, enlarged) so the speaker matches the lines; without one it stays 다야 with the common lines. The bubble now also shows on portrait phones.
- Test `lobby.test.ts clicking the home character…`. Screenshots `shots/t13-lines-*`.
- Asset note: the enlarged pose is soft; proper LD illustrations per apostle (user-provided) would replace it, same as the waiting room.
