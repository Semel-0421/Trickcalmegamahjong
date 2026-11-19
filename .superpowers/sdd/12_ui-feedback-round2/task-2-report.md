# Task 2 — Seat winds and riichi

- `client/src/ui/hud3d.ts`: seat wind is a large 東南西北 glyph (`WIND_GLYPHS`); the dealer's glyph is red (`.seat-wind.is-dealer`), others dark with gold rim. Riichi is now a badge (`.seat-riichi`) placed outside the card, next to the declarer's profile (left of the right-hand card, right of the others).
- `client/src/scene/panel.ts`: a white riichi stick with a red dot is drawn on the declarer's edge of the center score panel, just inside that seat's score, like the per-seat stick slots on automatic tables.
- `client/src/ui/table.ts`: `?debug=riichi` shows all seats as riichi for visual checks (no rule effect, display only).
- Test: `hud3d.test.ts` `seat_cards_show_large_winds_and_riichi_badge`.
- Screenshots: `shots/t2-*` taken with `?debug=riichi`.
