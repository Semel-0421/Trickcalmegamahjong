# M7 Task 7 report: bots for every active ability

## Step A (commit "fix(engine): Task 6 follow-ups (user-confirmed)")
- 셰이디(역전) face-down discard stays hidden from other seats until a ron/call reveals it (round end = new round, new rivers). Test `reversal_face_down_discard_stays_hidden_until_the_round_ends` pins 12 turns of play.
- 스피키(메이드) cleared river is hidden from the other seats only; the river's owner still sees it (`river_for`). Test renamed `spiky_maid_cleared_river_is_hidden_from_other_seats_only`.
- 바롱 disguise: new dedicated id range `TileId::disguised_as(kind) = 136 + kind` (`DISGUISE_BASE`), never equal to a real tile id (0..136) or `FACE_DOWN_TILE` (255). `TileId::kind()` maps it back, so bots and client count it as the shown kind. New server-log event `Event::Disguised { seat, tile, kind }`; `Game::events_for` rewrites, for every seat but the owner, the earlier `Discarded` of that tile, the `Disguised` event and a `RiverExchanged.taken` to the disguise id (unless a call/ron already showed the real tile). Client `tileKind` understands 136..169. Protocol TS regenerated (`Event.ts`).
- Tests: `baron_disguise_never_reaches_other_seats_through_events_and_never_collides` (serializes filtered events and river views), `assert_events_leak_free` added to the 50-seed random-play property test.
- Decisions appended to `docs/design/05_결정기록.md` ("M7 Task 6 후속, 사용자 확정 2026-11-20").

## Step B (commit "feat(bot): bots for all active abilities (M7 Task 7)")
`bot/src/decide/ability.rs` rewritten around the rules of the plan:
- Context: `ability_context(view, meta)` (shanten, threat, draws/rounds left, uses left). `cannot_win_without` is now real furiten detection (tenpai on the 13 concealed tiles with a wait already in the own river) for 후리텐/완화/해제 kinds.
- Gate: `should_use` for every active ability; the bot only returns an action that is in `legal_actions` (final guard in `decide`), and uses nothing when the engine offers nothing (A8) or no opponent is on offer.
- Target: highest threat opponent (riichi, then open melds, then score, then seat nearer the first dealer); "1위" abilities (effect text) take the leader (A1 tie order).
- Tile choice: lowest shanten after adding the tile for 레테/셀리네/시온 더 다크불릿 (river-index choices) and for wall choices (`Phase::WallChoice`).
- Pick phase (always answered, not gated): 셰이디(역전) hide/seal -> threat target; dora -> kind held most; 리뉴아 -> first offered winning tile; 바롱 -> first offered disguise kind.
- 벨라 `RiverExchange`: gated by `should_use`, takes the exchange with the lowest shanten and only when it beats the hand after the best ordinary discard.
- CSS for the prompt panel: one block at the end of `client/src/style.css`, selectors under `.ability-prompt` only.

Tests (bot): one test over all 11 kinds that have an active ability (`bots_use_an_active_ability_of_every_kind_when_should_use_is_true`), spent ability, target/leader/A1, no-target = no use, pick-phase answers, Bella exchange (better / not better), and 100 seeded tonpuu games with a random apostle per seat (88 ability actions taken, 0 illegal answers, all games finish).

## Notes and open questions
1. Only 11 of 22 ability kinds contain an active ability; the other kinds are reactive (fire by themselves), so no bot decision exists for them.
2. Relax/Release abilities are used only when furiten is detected. "No yaku" cannot be read from a view, so cases where the hand lacks a yaku are never a reason to use them. Question for the planner: should the bot get a yaku estimate for this?
3. A client that already saw the real tile in an earlier `Discarded` event cannot un-see it; it must redraw from `PlayerView` (recorded in 05_결정기록). Same limitation exists for 셰이디(역전) hide, which turns a discard face down after the event was sent (events_for has no event for it). Question: add a `Hidden` event like `Disguised`?
4. 바롱 bot chooses the disguise kind as the first offered kind (no deception model); 아네트 nomination and 우로스 cycle use the generic path (first offered).
5. Bot copy abilities (CopyAbility) are decided with the copier's own apostle metadata.
tools/check.py: OK. Engine 487 tests, bot 46, client 170. Log: D:/cargo-target/b.log
