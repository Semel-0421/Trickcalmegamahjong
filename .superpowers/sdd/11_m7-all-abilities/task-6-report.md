# M7 Task 6 report: views, choices and random branches

## Step A (commit "feat(engine): Bella river exchange")
- `Action::RiverExchange{from, take, give}`, `Effect::RiverExchange`, `Event::RiverExchanged`. The trade replaces her discard (no pending phase, so no ron or call on the placed tile) and ends her turn. The taken tile is reserved as her next draw (live index 3). Furiten for the opponent follows from the river.
- Rules chosen where the spec was silent: only tiles still in the river (not called, not face down, not cleared); a riichi hand may give only the drawn tile; at least 4 live tiles must remain; immune opponents are not targets; a nullified use (A9) spends and leaves the turn open. Bella is Active in `activation_kind` (like 셀리네).
- 이드: the parked dead-wall tile is recorded in `Wall.parked`; draws, indicators and exchanges never use it. Test pins it.
- 05_결정기록.md entry with decisions and Task 5 interpretations 1-8.
- Fixed `server/tests/play.rs` (host dedupe key ignored legal_actions, so Chloe's ability use stalled the test; it failed on 16c8116 too).

## Step B (Task 6)
Engine
- New apostles: 리스티 (private wait-suit note, every opponent offered so tenpai never leaks), 오팔 (public `DoraCount`), 셰이디 (river display shuffle, tsumogiri hints hidden, real rivers and furiten unchanged), 셰이디(역전) (B22: branch drawn among possible ones, `Event::BranchDrawn`, then `Phase::Pick` for the target), 바롱 (tile pick, then kind pick; same disguise for all, B26).
- `Phase::Pick` generic second choice. 리뉴아 designation is now a pick after the riichi discard stands (only winning tiles among the next four are offered; default = first). 비비 swap is a free `UseAbility` with `SWAP_CHOICE` on the first turn; playing on declines it.
- Views: `PlayerView.private_notes` (비비 next slot, 리스티, 아네트 prediction, 롤렛 hidden riichi) and `prompt` (`PromptKind` + tiles); `VisibleEffect::Mark` (란 wolf, 스패럿 pirate, B28) and `DoraCount`; `river_for` applies cleared river (스피키(메이드)), disguise, shuffle, face-down. 페스타/앨리스 now announce `BranchDrawn`.
- Tests: `engine/src/round/task6_tests.rs` (met / not met per apostle, branches, picks, prompts, marks, privacy), view reconnect/old-JSON test, a 50-seed random-play leak property test (`assert_views_leak_free` plus tile conservation), `branch.rs` unit test.
Bot
- 비비 swaps only when the hidden slot gives more dora; target picks stay inside the offered seats; 45 seeded games with the new apostles always answer legally.
Client
- `client/src/ui/abilityPrompt.ts` (+ test, written by a Haiku helper and reviewed) renders every `PromptKind` from `legal_actions` and sends exactly one `act`; wired in `table.ts` in one marked section (the plain ability buttons are hidden while a prompt shows).

## Notes and open questions
1. 셰이디(역전) hide: how long a hidden discard stays face down is not in the CSV; it stays hidden for the round (the owner sees it).
2. Cleared river (스피키(메이드)) is removed from every view, the owner's included.
3. Past `Discarded` events stay in the log (clients that watched saw them); only the view is rewritten by 셰이디 and 바롱.
4. Disguise uses tile id `kind*4+1`, which may equal an id held elsewhere; harmless but a client must not assume view ids are unique.
5. No CSS for the prompt panel yet.
6. Bella bot logic (Task 7): bots ignore `RiverExchange`.
tools/check.py: OK. Engine 485 tests (461 after Step A), bot 39, client 170. Log: D:/cargo-target/m7-all-abilities/step6-check.log
