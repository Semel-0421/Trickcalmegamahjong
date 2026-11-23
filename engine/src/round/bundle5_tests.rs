// Task 5: wall, odds and reservation abilities.

fn win_han(ev: &[Event]) -> u32 {
    expect_win(ev).1.han
}

/// Seat 1 (dealer) draws the first live tile and discards it; seat 0 rons.
fn ron5(hand0: &str, live: &str, setup: impl Fn(&mut Round)) -> Vec<Event> {
    let (mut r, _) = prepared([hand0, IDLE, IDLE, IDLE], live, 1);
    no_dora(&mut r);
    setup(&mut r);
    r.start_draw(Seat(1));
    let discard = drawn(&r);
    act(&mut r, 1, Action::Discard(discard));
    take_ron(&mut r, 0)
}

/// Han difference only: the winner here is not the dealer, so the point split differs.
#[allow(clippy::too_many_arguments)]
fn assert_delta5(label: &str, ev: &[Event], plain: &[Event], delta: i32, _w: u8, _f: u8, _d: i64, _t: bool) {
    assert_eq!(win_han(ev) as i32, win_han(plain) as i32 + delta, "{label}");
}

const ITTSU5: &str = "123456789m12p55s";

fn river_tile(tile: TileId) -> RiverTile {
    RiverTile {
        tile,
        tsumogiri: false,
        riichi_declare: false,
        called_by: None,
        face_down: None,
    }
}

fn arm_score(r: &mut Round, name: &str, mark: Option<Seat>) {
    r.test_arm([Some(name), None, None, None], 0);
    r.mods.score_arm[0] = true;
    r.mods.mark[0] = mark;
}

fn use_plain() -> Action {
    Action::UseAbility {
        target: None,
        choice: None,
    }
}

// ---- odds goals ----

fn hand_ids(notation: &str) -> Vec<TileId> {
    let mut a = Alloc { used: [0; 34] };
    a.tiles(notation)
}

#[test]
fn odds_goals_pick_the_expected_kinds() {
    let kinds = |goal, hand: &str| {
        let mut out: Vec<u8> = odds::goal_kinds(goal, &hand_ids(hand), &[])
            .into_iter()
            .map(|k| k.0)
            .collect();
        out.sort();
        out
    };
    assert_eq!(kinds(OddsGoal::Pairs, "11m22p3s5z"), vec![0, 10]);
    assert_eq!(kinds(OddsGoal::Pairs, "1m2p3s"), Vec::<u8>::new());
    assert_eq!(kinds(OddsGoal::MissingIttsu, "123456m1p"), vec![6, 7, 8]);
    assert_eq!(kinds(OddsGoal::MissingIttsu, "12345m1p"), Vec::<u8>::new());
    assert_eq!(kinds(OddsGoal::Honors, "1m").len(), 7);
    assert_eq!(kinds(OddsGoal::Suit(crate::tile::Suit::Pin), "1m").len(), 9);
    // 1m2m wants 3m (completes a body only with a pair, so it falls back to neighbours).
    let cont = kinds(OddsGoal::Continue, "23m456p789s");
    assert!(cont.contains(&0) && cont.contains(&3));
    // A pair of 5p becomes a body with a third 5p.
    assert!(kinds(OddsGoal::Continue, "55p123m456m").contains(&13));
}

#[test]
fn boosted_target_draw_swaps_toward_the_sources_waits_and_the_window_counts_source_draws() {
    let mut swapped = 0;
    let mut kept = 0;
    for seed in 0..40u64 {
        let (mut r, _) = prepared([TENPAI, IDLE, IDLE, IDLE], "1z4z3p6z2z", 0);
        r.test_arm([Some("티그(영웅)"), None, None, None], 0);
        r.mods.odds[0] = vec![OddsEntry {
            goal: OddsGoal::Waits,
            left: 3,
            drawer: Seat(1),
        }];
        r.reseed_ability(seed.into(), 3);
        let ev = r.start_draw(Seat(1));
        let did = ev.iter().any(|e| matches!(e, Event::WallSwapped { seat: Seat(1), .. }));
        if did {
            assert_eq!(drawn(&r).kind(), kind("3p"), "swapped in the source's wait");
            swapped += 1;
        } else {
            assert_eq!(drawn(&r).kind(), kind("1z"));
            kept += 1;
        }
        assert_eq!(r.mods.odds[0][0].left, 3, "the target's draw does not use the window");
        r.start_draw(Seat(0));
        assert_eq!(r.mods.odds[0][0].left, 2, "the source's own draw does");
    }
    assert!(swapped > 0 && kept > 0, "{swapped} swapped, {kept} kept");
}

#[test]
fn untouched_base_wall_is_unchanged_without_a_firing_ability() {
    let rules = Rules {
        abilities: true,
        ..Rules::default()
    };
    let seed = GameSeed::from(9);
    let base = Wall::shuffled(&mut round_rng(&seed, STREAM_WALL, 0));
    let wall = Wall::shuffled(&mut round_rng(&seed, STREAM_WALL, 0));
    let apostle = || {
        Some(crate::ability::SeatApostle {
            apostle: "에피카".to_owned(),
            personality: crate::ability::Personality::Pure,
        })
    };
    let (r, _) = Round::new(
        rules,
        wall,
        Seat(0),
        TileKind(27),
        0,
        [consts::START_SCORE; 4],
        0,
        &[apostle(), apostle(), apostle(), apostle()],
        [AbilityState::default(); 4],
        &seed,
        0,
    );
    assert_eq!(r.wall.notation(), base.notation()[106..]);
}

// ---- 클로에 ----

#[test]
fn chloe_with_seven_stacks_boosts_seven_draws_and_keeps_the_stacks() {
    let (mut r, _) = fresh([IDLE, IDLE, IDLE, IDLE], "9s1z2z3z", 0);
    r.test_arm([Some("클로에"), None, None, None], 100);
    r.ability[0].stacks = 7;
    assert!(has(&r, 0, use_plain()));
    let ev = act(&mut r, 0, use_plain());
    assert!(ability_fired(&ev, Seat(0), "클로에"));
    assert_eq!(r.test_odds(Seat(0)), 7);
    assert_eq!(r.ability[0].sp, 0);
    assert_eq!(r.ability[0].stacks, 7);
}

#[test]
fn chloe_below_seven_stacks_cannot_use_and_spends_nothing() {
    let (mut r, _) = fresh([IDLE, IDLE, IDLE, IDLE], "9s1z2z3z", 0);
    r.test_arm([Some("클로에"), None, None, None], 100);
    r.ability[0].stacks = 6;
    assert!(!has(&r, 0, use_plain()));
    assert_eq!(r.ability[0].sp, 100);
    assert_eq!(r.test_odds(Seat(0)), 0);
}

// ---- 네르(빡침) ----

fn ner_angry_start(pending: Option<Seat>) -> (Round, Vec<Event>) {
    let (mut r, _) = prepared([IDLE, IDLE, IDLE, IDLE], "9s1z2z3z", 0);
    r.test_arm([Some("네르(빡침)"), None, None, None], 100);
    r.ability[0].pending_angry = pending;
    let ev = r.start_draw(Seat(0));
    (r, ev)
}

#[test]
fn ner_angry_first_draw_after_a_deal_in_boosts_five_pair_draws() {
    let (r, ev) = ner_angry_start(Some(Seat(2)));
    assert!(ability_fired(&ev, Seat(0), "네르(빡침)"));
    assert_eq!(r.test_odds(Seat(0)), 5);
    assert_eq!(r.mods.odds[0][0].goal, OddsGoal::Pairs);
    assert_eq!(r.mods.angry_from[0], Some(Seat(2)));
}

#[test]
fn ner_angry_without_a_previous_deal_in_does_nothing() {
    let (r, ev) = ner_angry_start(None);
    assert!(!ability_fired(&ev, Seat(0), "네르(빡침)"));
    assert_eq!(r.test_odds(Seat(0)), 0);
    assert_eq!(r.ability[0].sp, 100, "no SP was spent");
}

// ---- 에르핀(왕도) ----

fn erpin_royal_start(hand: &str) -> (Round, Vec<Event>) {
    let (mut r, _) = prepared([hand, IDLE, IDLE, IDLE], "1z2z3z4z", 0);
    r.test_arm([Some("에르핀(왕도)"), None, None, None], 100);
    let ev = r.start_draw(Seat(0));
    (r, ev)
}

#[test]
fn erpin_royal_six_kinds_of_a_suit_boosts_the_missing_ittsu_numbers() {
    let (r, ev) = erpin_royal_start("123456m147p1479s");
    assert!(ability_fired(&ev, Seat(0), "에르핀(왕도)"));
    assert_eq!(r.test_odds(Seat(0)), 3);
    assert_eq!(r.mods.odds[0][0].goal, OddsGoal::MissingIttsu);
    assert!(r.mods.score_arm[0]);
}

#[test]
fn erpin_royal_five_kinds_does_not_fire() {
    let (r, ev) = erpin_royal_start("12345m147p1479s1z");
    assert!(!ability_fired(&ev, Seat(0), "에르핀(왕도)"));
    assert_eq!(r.ability[0].sp, 100);
    assert_eq!(r.test_odds(Seat(0)), 0);
}

#[test]
fn erpin_royal_ittsu_win_gains_two_han_other_wins_do_not() {
    let plain = ron5(ITTSU5, "3p", |_| {});
    let armed = ron5(ITTSU5, "3p", |r| arm_score(r, "에르핀(왕도)", None));
    assert_delta5("에르핀(왕도)", &armed, &plain, 2, 0, 1, 0, false);
    let plain = ron5("234m567m234p78s55s", "6s", |_| {});
    let armed = ron5("234m567m234p78s55s", "6s", |r| arm_score(r, "에르핀(왕도)", None));
    assert_delta5("에르핀(왕도) no ittsu", &armed, &plain, 0, 0, 1, 0, false);
}

// ---- 티그(영웅) ----

fn pon_from(a: &mut Alloc, k: &str, from: u8) -> Meld {
    pon_meld(a, k, from)
}

#[test]
fn tig_hero_second_call_from_the_same_seat_boosts_that_seats_draws() {
    let (mut r, mut a) = fresh([IDLE, IDLE, IDLE, IDLE], "9s1z2z3z", 0);
    r.test_arm([None, None, Some("티그(영웅)"), None], 100);
    r.pending_call = Some((CallKind::Pon, Some(Seat(1))));
    r.melds[2].push(pon_from(&mut a, "8p", 1));
    assert!(!ability_fired(&r.try_fire(Seat(2), Hook::Call), Seat(2), "티그(영웅)"));
    r.melds[2].push(pon_from(&mut a, "9p", 1));
    let ev = r.try_fire(Seat(2), Hook::Call);
    assert!(ability_fired(&ev, Seat(2), "티그(영웅)"));
    assert_eq!(r.mods.odds[2][0].drawer, Seat(1));
    assert_eq!(r.test_odds(Seat(2)), 3);
    assert_eq!(r.mods.mark[2], Some(Seat(1)));
}

#[test]
fn tig_hero_calls_from_two_different_seats_do_not_fire() {
    let (mut r, mut a) = fresh([IDLE, IDLE, IDLE, IDLE], "9s1z2z3z", 0);
    r.test_arm([None, None, Some("티그(영웅)"), None], 100);
    r.pending_call = Some((CallKind::Pon, Some(Seat(1))));
    r.melds[2].push(pon_from(&mut a, "8p", 0));
    r.melds[2].push(pon_from(&mut a, "9p", 1));
    assert!(r.try_fire(Seat(2), Hook::Call).is_empty());
    assert_eq!(r.ability[2].sp, 100);
}

#[test]
fn tig_hero_ron_from_the_marked_seat_gains_two_or_four_han() {
    let plain = ron5(ITTSU5, "3p", |_| {});
    let armed = ron5(ITTSU5, "3p", |r| arm_score(r, "티그(영웅)", Some(Seat(1))));
    assert_delta5("티그(영웅)", &armed, &plain, 2, 0, 1, 0, false);
    let poor = ron5(ITTSU5, "3p", |r| {
        arm_score(r, "티그(영웅)", Some(Seat(1)));
        r.scores[1] = 5_000_000;
    });
    let poor_plain = ron5(ITTSU5, "3p", |r| r.scores[1] = 5_000_000);
    assert_delta5("티그(영웅) poor", &poor, &poor_plain, 4, 0, 1, 0, false);
    let other = ron5(ITTSU5, "3p", |r| arm_score(r, "티그(영웅)", Some(Seat(2))));
    assert_delta5("티그(영웅) other", &other, &plain, 0, 0, 1, 0, false);
}

// ---- 우이 ----

fn ui_start(hand: &str) -> (Round, Vec<Event>) {
    let (mut r, _) = prepared([hand, IDLE, IDLE, IDLE], "1z2z3z4z", 0);
    r.test_arm([Some("우이"), None, None, None], 100);
    let ev = r.start_draw(Seat(0));
    (r, ev)
}

#[test]
fn ui_nine_tiles_of_a_suit_boosts_the_suit_and_one_opponents_honors() {
    let (r, ev) = ui_start("1112345678999m");
    assert!(ability_fired(&ev, Seat(0), "우이"));
    assert_eq!(r.mods.odds[0].len(), 2);
    assert_eq!(r.mods.odds[0][0].goal, OddsGoal::Suit(crate::tile::Suit::Man));
    assert_eq!(r.mods.odds[0][1].goal, OddsGoal::Honors);
    assert_ne!(r.mods.odds[0][1].drawer, Seat(0));
}

#[test]
fn ui_with_fewer_than_nine_tiles_of_a_suit_does_nothing() {
    let (r, ev) = ui_start("12345678m147p14s");
    assert!(!ability_fired(&ev, Seat(0), "우이"));
    assert!(r.mods.odds[0].is_empty());
    assert_eq!(r.ability[0].sp, 100);
}

// ---- 우이(기억) ----

fn ui_memory_round(live: &str, rinshan: &[&str]) -> Round {
    let (mut r, mut a) = fresh(["11123m147p147s12z", IDLE, IDLE, IDLE], live, 0);
    r.test_arm([Some("우이(기억)"), None, None, None], 100);
    r.ability[0].stacks = 1;
    let dead: Vec<TileId> = rinshan.iter().map(|k| a.take(kind(k))).collect();
    r.wall.set_rinshan(dead);
    r
}

#[test]
fn ui_memory_swaps_the_next_draw_for_a_dead_wall_tile_of_her_suit() {
    let mut r = ui_memory_round("9s1z2z3z4z", &["7p", "6m", "8p", "9p"]);
    let front: Vec<TileId> = r.wall.peek_front(4);
    assert!(has(&r, 0, use_plain()));
    let ev = act(&mut r, 0, use_plain());
    assert!(ability_fired(&ev, Seat(0), "우이(기억)"));
    let new_draw = r.wall.peek_front(4)[3];
    assert_eq!(new_draw.kind(), kind("6m"));
    assert_eq!(r.wall.rinshan_tiles()[1], front[3], "the old tile went to the dead wall");
    assert_eq!(r.ability[0].stacks, 0);
    assert_eq!(r.mods.pond[0], 1);
    assert_eq!(r.ability[0].sp, 0);
    assert_eq!(r.dead_tiles(), 14, "sizes unchanged");
    r.start_draw(Seat(0));
    assert_eq!(drawn(&r), new_draw, "she draws the swapped tile");
}

#[test]
fn ui_memory_without_a_candidate_cannot_be_used_and_spends_nothing() {
    // No rinshan tile of her suit.
    let r = ui_memory_round("9s1z2z3z4z", &["7p", "8p", "9p", "9s"]);
    assert!(!has(&r, 0, use_plain()));
    // The draw is already her suit.
    let r = ui_memory_round("9s1z2z4z3m", &["7p", "6m", "8p", "9p"]);
    assert!(!has(&r, 0, use_plain()));
    assert_eq!(r.ability[0].sp, 100);
    assert_eq!(r.ability[0].stacks, 1);
    // No leaf.
    let mut r = ui_memory_round("9s1z2z3z4z", &["7p", "6m", "8p", "9p"]);
    r.ability[0].stacks = 0;
    assert!(!has(&r, 0, use_plain()));
}

#[test]
fn ui_memory_pond_adds_han_on_a_one_suit_win_only() {
    let one = "1112345678999m";
    let plain = ron5(one, "5m", |_| {});
    let pond = ron5(one, "5m", |r| {
        r.test_arm([Some("우이(기억)"), None, None, None], 0);
        r.mods.pond[0] = 2;
    });
    assert_delta5("우이(기억)", &pond, &plain, 2, 0, 1, 0, false);
    let plain = ron5(TENPAI, "3p", |_| {});
    let pond = ron5(TENPAI, "3p", |r| {
        r.test_arm([Some("우이(기억)"), None, None, None], 0);
        r.mods.pond[0] = 2;
    });
    assert_delta5("우이(기억) mixed", &pond, &plain, 0, 0, 1, 0, false);
}

// ---- 시온 더 다크불릿 ----

fn sion_round(stacks: u8, river: usize) -> (Round, Vec<TileId>) {
    let (mut r, mut a) = fresh([IDLE, IDLE, IDLE, IDLE], "9s1z2z3z4z", 0);
    r.test_arm([Some("시온 더 다크불릿"), None, None, None], 100);
    r.ability[0].stacks = stacks;
    let tiles: Vec<TileId> = ["2p", "5p", "8p"][..river].iter().map(|k| a.take(kind(k))).collect();
    r.rivers[0] = tiles.iter().copied().map(river_tile).collect();
    (r, tiles)
}

#[test]
fn sion_loads_a_chosen_river_tile_as_her_next_draw() {
    let (mut r, tiles) = sion_round(1, 3);
    let before = r.wall_remaining();
    let pick = Action::UseAbility { target: None, choice: Some(1) };
    assert!(has(&r, 0, pick));
    let ev = act(&mut r, 0, pick);
    assert!(ability_fired(&ev, Seat(0), "시온 더 다크불릿"));
    assert_eq!(r.rivers[0].len(), 2);
    assert!(r.rivers[0].iter().all(|t| t.tile != tiles[1]));
    assert_eq!(r.wall.peek_front(4)[3], tiles[1], "after the other three draws");
    assert_eq!(r.wall_remaining(), before + 1);
    assert_eq!(r.ability[0].stacks, 0);
    assert_eq!(r.ability[0].sp, 0);
    r.start_draw(Seat(0));
    assert_eq!(drawn(&r), tiles[1]);
}

#[test]
fn sion_without_a_bullet_or_a_river_tile_cannot_use_and_spends_nothing() {
    let (r, _) = sion_round(0, 3);
    assert!(!r.legal_actions(Seat(0)).iter().any(|a| matches!(a, Action::UseAbility { .. })));
    let (r, _) = sion_round(2, 0);
    assert!(!r.legal_actions(Seat(0)).iter().any(|a| matches!(a, Action::UseAbility { .. })));
    assert_eq!(r.ability[0].sp, 100);
    assert_eq!(r.ability[0].stacks, 2);
}

// ---- 우로스 (cycle) ----

fn uros_pon(stacks: u8) -> Round {
    let (mut r, _) = fresh(["147m147p147s5523z", IDLE, IDLE, IDLE], "5z9s8s7s6s", 1);
    r.test_arm([Some("우로스"), None, None, None], 0);
    r.ability[0].stacks = stacks;
    let discard = drawn(&r);
    act(&mut r, 1, Action::Discard(discard));
    let pair = r.call_options(Seat(0), Seat(1), discard).pon[0];
    act(&mut r, 0, Action::Pon(pair));
    r
}

const CYCLE5: Action = Action::UseAbility { target: None, choice: Some(CYCLE_CHOICE) };

#[test]
fn uros_stage_rise_offers_a_free_cycle_of_the_wall_front() {
    let mut r = uros_pon(0);
    assert_eq!(r.ability[0].stacks, 1);
    assert!(has(&r, 0, CYCLE5));
    let front = r.wall.peek_front(2);
    let ev = act(&mut r, 0, CYCLE5);
    assert!(ability_fired(&ev, Seat(0), "우로스"));
    assert_eq!(r.wall.peek_front(1)[0], front[1]);
    assert_eq!(r.wall.live_back(), Some(front[0]));
    assert!(!has(&r, 0, CYCLE5), "once per stage rise");
    assert_eq!(r.ability[0].sp, 0, "SP is not charged");
}

#[test]
fn uros_without_a_stage_rise_has_no_cycle() {
    let r = uros_pon(3);
    assert!(!has(&r, 0, CYCLE5));
    // A normal action withdraws the offer.
    let mut r = uros_pon(0);
    let discard = r.hands[0][0];
    act(&mut r, 0, Action::Discard(discard));
    assert!(!r.mods.cycle_ready[0]);
}

// ---- 죠안 ----

fn joan_start(live: &str) -> (Round, Vec<Event>) {
    let (mut r, _) = prepared(["777m777p147s1122z", IDLE, IDLE, IDLE], live, 0);
    r.test_arm([Some("죠안"), None, None, None], 100);
    let ev = r.start_draw(Seat(0));
    (r, ev)
}

#[test]
fn joan_pulls_the_third_suit_tile_from_the_next_three_to_her_next_draw() {
    let (mut r, ev) = joan_start("9s5z7s6z8s3z");
    assert!(ability_fired(&ev, Seat(0), "죠안"));
    let front = r.wall.peek_front(4);
    let kinds: Vec<TileKind> = front.iter().map(|t| t.kind()).collect();
    assert_eq!(kinds, vec![kind("5z"), kind("6z"), kind("8s"), kind("7s")]);
    assert_eq!(r.ability[0].sp, 0);
    // Even after the others draw, her draw is that tile.
    r.start_draw(Seat(0));
    assert_eq!(drawn(&r).kind(), kind("7s"));
}

#[test]
fn joan_does_not_fire_when_the_tile_is_not_in_the_next_three() {
    let (r, ev) = joan_start("9s5z6z8s7s3z");
    assert!(!ability_fired(&ev, Seat(0), "죠안"));
    assert_eq!(r.ability[0].sp, 100);
    let (r, ev) = {
        // Bodies in one suit only.
        let (mut r, _) = prepared(["777m147p147s11223z", IDLE, IDLE, IDLE], "9s7s5z6z8s", 0);
        r.test_arm([Some("죠안"), None, None, None], 100);
        let ev = r.start_draw(Seat(0));
        (r, ev)
    };
    assert!(!ability_fired(&ev, Seat(0), "죠안"));
    assert_eq!(r.ability[0].sp, 100);
}

// ---- 란 ----

fn ran_start(scores: [i64; 4]) -> (Round, Vec<Event>) {
    let (mut r, _) = prepared([IDLE, IDLE, IDLE, IDLE], "9s1z2z3z", 0);
    r.scores = scores;
    r.test_arm([Some("란"), None, None, None], 100);
    let ev = r.start_draw(Seat(0));
    (r, ev)
}

#[test]
fn ran_brands_the_lowest_ranked_opponent_and_a_call_from_them_offers_a_choice() {
    let (mut r, ev) = ran_start([25_000_000, 25_000_000, 30_000_000, 20_000_000]);
    assert!(ability_fired(&ev, Seat(0), "란"));
    assert_eq!(r.mods.mark[0], Some(Seat(3)));
    r.pending_call = Some((CallKind::Pon, Some(Seat(3))));
    r.accrue(Seat(0), Hook::Call);
    assert_eq!(r.mods.wall_choice[0], Some(2));
    // A call from another seat gives nothing.
    r.mods.wall_choice[0] = None;
    r.pending_call = Some((CallKind::Pon, Some(Seat(1))));
    r.accrue(Seat(0), Hook::Call);
    assert_eq!(r.mods.wall_choice[0], None);
}

#[test]
fn ran_ties_go_to_the_seat_further_from_the_first_dealer_and_never_the_owner() {
    let (r, _) = ran_start([25_000_000; 4]);
    assert_eq!(r.mods.mark[0], Some(Seat(3)));
    let (r, _) = ran_start([10_000_000, 25_000_000, 25_000_000, 40_000_000]);
    assert_eq!(r.mods.mark[0], Some(Seat(2)), "the owner is last but is not a target");
}

#[test]
fn ran_ron_from_the_mark_gains_one_han_per_open_call() {
    let run = |mark: Seat, armed: bool| {
        let (mut r, mut a) = prepared(["123m456m12p55s", IDLE, IDLE, IDLE], "3p", 1);
        no_dora(&mut r);
        r.melds[0].push(pon_meld(&mut a, "5z", 2));
        if armed {
            arm_score(&mut r, "란", Some(mark));
        }
        r.start_draw(Seat(1));
        let discard = drawn(&r);
        act(&mut r, 1, Action::Discard(discard));
        take_ron(&mut r, 0)
    };
    let plain = run(Seat(1), false);
    assert_delta5("란", &run(Seat(1), true), &plain, 1, 0, 1, 0, false);
    assert_delta5("란 other", &run(Seat(2), true), &plain, 0, 0, 1, 0, false);
}

// ---- 리뉴아 ----

fn rinyua_riichi(live: &str, riichi: bool) -> Round {
    let (mut r, _) = fresh([TENPAI, IDLE, IDLE, IDLE], live, 0);
    r.test_arm([Some("리뉴아"), None, None, None], 100);
    let nine = tile(&r, 0, "9s");
    act(
        &mut r,
        0,
        if riichi { Action::Riichi(nine) } else { Action::Discard(nine) },
    );
    // The designation is her choice now; the first winning tile is the bot default.
    if matches!(r.phase, Phase::Pick(_)) {
        act(&mut r, 0, Action::UseAbility { target: None, choice: Some(0) });
    }
    r
}

#[test]
fn rinyua_riichi_designates_the_ippatsu_draw_and_makes_ippatsu_four_han() {
    let r = rinyua_riichi("9s1z3p2z4z", true);
    // Seat 1 has already drawn 1z; 2z and 4z go to seats 2 and 3, then the wait is hers.
    let reserved = r.mods.reserved[0].expect("a reserved draw");
    assert_eq!(reserved.kind(), kind("3p"));
    assert_eq!(r.wall.position(reserved), Some(2), "her draw after the go-around");
    assert!(r.mods.yaku_han[0].contains(&(Yaku::Ippatsu, 4)));
    assert_eq!(r.ability[0].sp, 0);
}

#[test]
fn rinyua_without_a_winning_tile_ahead_reserves_nothing_and_without_riichi_does_not_fire() {
    let r = rinyua_riichi("9s1z2z4z6z", true);
    assert_eq!(r.mods.reserved[0], None);
    assert!(r.mods.yaku_han[0].contains(&(Yaku::Ippatsu, 4)));
    let r = rinyua_riichi("9s1z3p2z4z", false);
    assert_eq!(r.ability[0].sp, 100);
    assert!(r.mods.yaku_han[0].is_empty());
    assert_eq!(r.wall.peek_front(1)[0].kind(), kind("3p"), "left where it was");
}

// ---- 비비 ----

fn vivi_start(next: TileId) -> Round {
    let (mut r, _) = prepared(["333m147p147s1234z", IDLE, IDLE, IDLE], "9s1z2z3z", 0);
    r.wall.set_indicators(TileId(124), TileId(124));
    r.wall.set_indicator(1, next);
    r.test_arm([Some("비비"), None, None, None], 100);
    r.start_draw(Seat(0));
    r
}

#[test]
fn vivi_swaps_the_dora_indicator_when_the_hidden_slot_gives_more_dora() {
    // The next slot is 2m (dora 3m, three in hand); the shown indicator 5z (dora 6z) gives none.
    let mut r = vivi_start(TileId(4));
    assert_eq!(r.wall.dora_indicators()[0], TileId(124), "never swapped on its own");
    act(&mut r, 0, Action::UseAbility { target: None, choice: Some(SWAP_CHOICE) });
    assert_eq!(r.wall.dora_indicators()[0].kind(), kind("2m"));
    assert!(r.mods.disable_dora[2], "the toimen part still applies");
    assert_eq!(r.ability[0].sp, 0);
}

#[test]
fn vivi_keeps_the_indicator_when_the_hidden_slot_is_no_better() {
    let r = vivi_start(TileId(0));
    assert_eq!(r.wall.dora_indicators()[0], TileId(124));
}

// ---- 비비(신성) ----

fn vivi_holy_riichi(sp: u8) -> (Round, Vec<Event>) {
    let (mut r, _) = fresh([TENPAI, IDLE, IDLE, IDLE], "9s1z2z3z4z5z6z7z1p2p", 0);
    r.test_arm([Some("비비(신성)"), None, None, None], sp);
    r.trigger = Trigger::default();
    let ev = r.try_fire(Seat(0), Hook::Riichi);
    (r, ev)
}

#[test]
fn vivi_holy_riichi_gives_immunity_and_three_two_tile_choices() {
    let (mut r, ev) = vivi_holy_riichi(100);
    assert!(ability_fired(&ev, Seat(0), "비비(신성)"));
    assert!(r.mods.immune[0]);
    for round in 0..4 {
        r.start_draw(Seat(0));
        let offered = r.wall_choice_for(Seat(0));
        if round < 3 {
            let tiles = offered.expect("a two-tile choice");
            assert_eq!(tiles.len(), 2);
            act(&mut r, 0, Action::UseAbility { target: None, choice: Some(1) });
            assert_eq!(drawn(&r), tiles[1]);
        } else {
            assert!(offered.is_none(), "only the first three draws");
        }
    }
}

#[test]
fn vivi_holy_without_full_sp_does_nothing() {
    let (r, ev) = vivi_holy_riichi(10);
    assert!(!ability_fired(&ev, Seat(0), "비비(신성)"));
    assert!(!r.mods.immune[0]);
    assert_eq!(r.mods.choice_every[0], (0, 0));
}

// ---- 실비아 ----

fn sylvia_start(open_all: bool) -> (Round, Vec<Event>) {
    let (mut r, _) = prepared([IDLE, IDLE, IDLE, IDLE], "9s1z2z3z", 0);
    if open_all {
        for _ in 0..4 {
            r.wall.reveal_kan_dora();
        }
    }
    r.test_arm([Some("실비아"), None, None, None], 100);
    let ev = r.start_draw(Seat(0));
    (r, ev)
}

#[test]
fn sylvia_reveals_the_next_indicator_slot_for_everyone() {
    let (r, ev) = sylvia_start(false);
    assert!(ability_fired(&ev, Seat(0), "실비아"));
    assert_eq!(r.wall.dora_indicators().len(), 2);
    assert!(ev.iter().any(|e| matches!(e, Event::DoraRevealed(_))));
    assert_eq!(r.mods.silver, vec![(1, Seat(0))]);
    assert_eq!(r.wall.dead_len(), 14);
}

#[test]
fn sylvia_with_no_slot_left_does_nothing_and_spends_nothing() {
    let (r, ev) = sylvia_start(true);
    assert!(!ability_fired(&ev, Seat(0), "실비아"));
    assert_eq!(r.ability[0].sp, 100);
    assert!(r.mods.silver.is_empty());
}

#[test]
fn sylvia_counts_the_silver_dora_twice_for_herself_only() {
    // Indicator 4m makes 5m dora; the hand holds one.
    let base = |silver_owner: Option<Seat>| {
        ron5(TENPAI, "3p", |r| {
            r.wall.set_indicator(1, TileId(12));
            r.wall.reveal_extra_indicator();
            r.mods.silver = silver_owner.map(|s| (1, s)).into_iter().collect();
        })
    };
    let plain = base(None);
    assert_delta5("실비아", &base(Some(Seat(0))), &plain, 1, 0, 1, 0, false);
    assert_delta5("실비아 other", &base(Some(Seat(2))), &plain, 0, 0, 1, 0, false);
}

// ---- property: wall abilities never lose or duplicate a tile ----

fn assert_all_tiles_once(r: &Round, label: &str) {
    let mut all: Vec<TileId> = r.wall.all_tiles();
    for i in 0..4 {
        all.extend(r.hands[i].iter().copied());
        all.extend(r.melds[i].iter().flat_map(|m| m.tiles().iter().copied()));
        all.extend(r.rivers[i].iter().filter(|t| t.called_by.is_none()).map(|t| t.tile));
    }
    let set: std::collections::HashSet<_> = all.iter().copied().collect();
    assert_eq!(all.len(), 136, "{label}: tile count");
    assert_eq!(set.len(), 136, "{label}: duplicated tile");
    assert_eq!(r.wall.dead_len(), 14, "{label}: dead wall");
}

#[test]
fn random_play_with_wall_abilities_never_loses_or_duplicates_a_tile() {
    use rand::SeedableRng;
    let names = [
        "클로에", "네르(빡침)", "에르핀(왕도)", "티그(영웅)", "우이", "우이(기억)", "시온 더 다크불릿",
        "우로스", "죠안", "란", "리뉴아", "비비", "비비(신성)", "실비아", "벨라",
    ];
    let mut used = 0;
    for seed in 0..60u64 {
        let mut rng = ChaCha20Rng::seed_from_u64(seed);
        let rules = Rules {
            abilities: true,
            ..Rules::default()
        };
        let gs = GameSeed::from(seed);
        let wall = Wall::shuffled(&mut round_rng(&gs, STREAM_WALL, 0));
        let picks: [&str; 4] = std::array::from_fn(|_| names[rng.random_range(0..names.len())]);
        let apostles: [Option<crate::ability::SeatApostle>; 4] = std::array::from_fn(|i| {
            Some(crate::ability::SeatApostle {
                apostle: picks[i].to_owned(),
                personality: crate::ability::Personality::Pure,
            })
        });
        let mut states: [AbilityState; 4] =
            std::array::from_fn(|i| AbilityState::from_apostle(Some(picks[i])));
        for st in &mut states {
            st.sp = 100;
            st.stacks = rng.random_range(0..9);
        }
        let (mut r, _) = Round::new(
            rules, wall, Seat(0), TileKind(27), 0, [consts::START_SCORE; 4], 0, &apostles, states, &gs, 0,
        );
        assert_all_tiles_once(&r, "deal");
        for step in 0..800 {
            if r.outcome.is_some() {
                break;
            }
            let Some((seat, actions)) = (0..4u8)
                .map(|s| (s, r.legal_actions(Seat(s))))
                .find(|(_, a)| !a.is_empty())
            else {
                break;
            };
            let uses: Vec<_> = actions.iter().filter(|a| matches!(a, Action::UseAbility { .. } | Action::RiverExchange { .. })).collect();
            let pick = if !uses.is_empty() && rng.random_range(0..2u8) == 0 {
                *uses[rng.random_range(0..uses.len())]
            } else {
                actions[rng.random_range(0..actions.len())]
            };
            if matches!(pick, Action::UseAbility { .. } | Action::RiverExchange { .. }) {
                used += 1;
            }
            r.apply(Seat(seat), pick).expect("a legal action");
            assert_all_tiles_once(&r, &format!("seed {seed} step {step} {pick:?}"));
        }
    }
    assert!(used > 20, "abilities were exercised ({used} uses)");
}
