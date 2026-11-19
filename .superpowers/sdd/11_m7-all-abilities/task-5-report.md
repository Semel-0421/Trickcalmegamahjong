# M7 Task 5 report: wall, odds and reservation abilities

## Mechanisms
- `wall.rs`: `pull_to_front`, `cycle_front`, `reserve_draw`, `insert_at`, `swap_live_with_dead_suit` (rinshan slots only), `swap_indicator_with_next`, `reveal_extra_indicator`, `position`, `rinshan_tiles`, `next_indicator`. Dora and ura slots are never exchanged.
- `ability/odds.rs`: `OddsGoal` (Waits, Continue, Pairs, MissingIttsu, Suit, Honors) and `OddsEntry`. `Effect::Odds{goal, draws, drawer}` replaces `OddsBoost`; 에피카 now emits `Odds{Waits, 3, None}` and its tests are unchanged (same RNG order: one roll per boosted draw, from the `ability` stream).
- Window rule (A2): a boost counts its source's own draws. A boost aimed at another seat (티그(영웅), 우이) rolls on that seat's draws while the source's window is open.
- Reservation: `Effect::ReserveDraw{draw_index, tile}` / `LoadDraw(tile)` place the tile at live index 3 (behind the three other seats' draws) and store `mods.reserved`. At the owner's draw the tile is pulled to the front (later tiles slide back one, B8), so a call that skips seats does not lose it. A reserved draw suppresses odds rolls for that draw.
- `Effect::WallChoiceEvery{n, draws}` (비비(신성)), `AddSilverIndicator`, `SwapIndicator`, `ExchangeNextWithDead`, `ScorePond`, `CycleFront`. `Effect::WallChoice` and `ScorePond` are accrual effects (no SP) so 란 and 우이(기억) follow-ups are free.
- 우로스 cycle: when a call raises her stage, `UseAbility{target: None, choice: Some(CYCLE_CHOICE)}` is offered after the call, free, until her next non-ability action.
- Silver dora (실비아): the extra indicator is revealed for everyone (`Event::DoraRevealed` queued); in `apply_score_mods` her own tiles of that dora kind count once more.

## Apostles done (met and not-met tests in `engine/src/round/bundle5_tests.rs`)
클로에 (active, >=7 stacks, stacks kept), 네르(빡침), 에르핀(왕도) (+2 ittsu), 티그(영웅) (+2, +4 when payer <= 5,000,000), 우이, 우이(기억) (swap + pond han), 시온 더 다크불릿, 우로스 (cycle), 죠안, 란, 리뉴아 (ippatsu draw + ippatsu 4 han), 비비 (indicator swap), 비비(신성) (3 two-tile choices), 실비아. 아야 needs nothing more (Task 4 freeze is complete).

Property tests: `wall::random_wall_effects_keep_the_wall_consistent` (136 tiles, dead 14, haitei = last live tile, no duplicate or loss after every op), `random_play_with_wall_abilities_never_loses_or_duplicates_a_tile` (60 seeded random rounds with the Task 5 apostles, tiles counted over hands, melds, rivers and wall after every action), `untouched_base_wall_is_unchanged_without_a_firing_ability`.

## Not done: 벨라 (rule question)
"상대 강의 패 1장을 내 다음 쯔모로 가져오고 그 자리에 내 손패 1장을 놓음" does not fit the turn structure. At the start of her turn she holds 14 tiles; placing one hand tile into an opponent's river leaves 13, and her next draw gives 13 again, so she can never discard. Decide one of: (a) the placed tile replaces this turn's discard (the turn ends with no discard of her own, calls/ron on the placed tile as a normal discard); (b) she uses it right after her discard and the taken tile becomes her next draw with the placed hand tile coming from the 14th tile she draws; (c) other. Also needed: the choice prompts (Task 6).

## Interpretations to confirm (defaults used)
1. 클로에 "몸통·타쯔에 이어지는 패": tiles that raise the body count; if none, tiles that pair with or sit within two of a hand tile.
2. 네르(빡침) "대자" read as pair (対子): tiles matching a pair in the closed hand.
3. 에르핀(왕도) "6장 이상": six or more distinct numbers of one suit (melds included); boosted numbers are the missing ones of the best suit.
4. 죠안 "같은 숫자 몸통": kotsu/kan by number, shuntsu by first number (then any of its three numbers in the third suit). Candidates are the next three tiles (they are the other seats' draws), moved to live index 3.
5. 우이(기억) / 시온 / 죠안 / 리뉴아 "내 다음 쯔모" is her own next draw (live index 3), not the wall front.
6. 비비 swap is automatic (swap when the hidden slot gives her more dora), 비비 view is private (Task 6); the swap does not emit an event, clients read indicators from state.
7. 리뉴아 auto-designates the first winning tile among the next four.
8. 우로스 cycle is offered as a free `UseAbility` choice; 란 mark is the lowest-ranked opponent (A1 tie: farther from the first dealer is lower).
9. 우이(기억) pond stage is per round; leaves are consumed 1 per use (A7).
10. Existing 이드 `MoveTileToDeadWall` makes the dead wall 15 tiles (pre-existing); the property tests exclude it.

## Other changes
- Gwyn tie-break nearest to the discarder, kan-capable test and two decision lines in `05_결정기록.md` (separate commit).
- `bundle2_tests::vivi_another_seat_keeps_dora` pins the hidden indicator slot so the new swap policy does not fire.
- `assert_delta5` in bundle5 compares han only (winner there is not the dealer).

## Verification
See the result lines appended below by the last step.
tools/check.py: OK (all 11 steps). Engine unit tests: 454 passed (was 412 at Task 4 end). Log: D:/cargo-target/m7-all-abilities/task5-check.log.
