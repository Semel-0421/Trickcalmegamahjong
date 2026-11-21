# Public-test fix 8 — riichi confirm and furiten warnings

Requested: a popup naming the riichi tile (as a setting), a furiten-risk warning at riichi, and furiten status near the hand.

- `client/src/ui/settings.ts`: new quick setting `riichiConfirm` (default on), toggled from the menu as "리치 확인".
- `client/src/ui/actions.ts`: with it on, choosing the riichi tile opens a confirm panel in the action bar: the tile, "버리고 리치", the waits after that discard, and, when furiten, "후리텐 주의: 대기패를 이미 버렸습니다…". 리치 sends, 취소 returns.
- `client/src/ui/hints.ts`: `riichiCheck` (waits after the discard; furiten when a wait is in my own river or is the discarded tile) and `furitenBadge`, a red "후리텐" badge above the hand's left end when a current wait is in my river (title lists the tiles).
- Scope: discard furiten only. Temporary (same-turn) and riichi-missed-ron furiten need server state and are not shown.
- Tests: `hints.test.ts` riichi check and badge; `table.test.ts` riichi flow now passes through the confirm panel; settings round trip.
