// Task 4 legality regressions use the same action path as the server.
#[test]
fn bundle4_prickle_disallows_calls_until_the_targets_third_draw() {
    let (mut round, _) = fresh([TENPAI, "147m147p147s1155z", IDLE, IDLE], "5z9s8s7s", 0);
    round.test_arm([Some("프리클"), None, None, None], 100);
    let ability = Action::UseAbility { target: Some(Seat(1)), choice: None };
    assert!(has(&round, 0, ability));
    assert!(!has(&round, 0, Action::UseAbility { target: Some(Seat(0)), choice: None }));
    let pon = [round.hands[1][11], round.hands[1][12]];
    let discard = drawn(&round);
    assert!(round.call_options(Seat(1), Seat(0), discard).pon.contains(&pon));
    let mut game = crate::game::Game::new(round.rules, GameSeed::from(4));
    game.round = round;
    game.apply(Seat(0), ability).unwrap();
    game.apply(Seat(0), Action::Discard(discard)).unwrap();
    assert!(!game.legal_actions(Seat(1)).contains(&Action::Pon(pon)));
    assert!(game.apply(Seat(1), Action::Pon(pon)).is_err());
    let mut round = game.round;
    round.draws[1] = 2;
    assert!(round.call_options(Seat(1), Seat(0), discard).pon.is_empty());
    round.draws[1] = 3;
    assert!(round.call_options(Seat(1), Seat(0), discard).pon.contains(&pon));
}

#[test]
fn bundle4_tig_can_chi_from_other_seats_only_after_the_second_call() {
    let (mut round, _) = fresh([IDLE, IDLE, "147m12p147s12345z", IDLE], "3p9s8s7s", 0);
    round.test_arm([None, None, Some("티그"), None], 100);
    let tile = drawn(&round);
    assert!(round.call_options(Seat(2), Seat(0), tile).chi.is_empty());
    round.pending_call = Some((CallKind::Pon, Some(Seat(1))));
    let filler = Meld::Pon { tiles: [TileId(120), TileId(121), TileId(122)], called: TileId(120), from: Seat(1) };
    round.melds[2].push(filler);
    assert!(round.try_fire(Seat(2), Hook::Call).is_empty());
    round.melds[2].push(filler);
    assert!(ability_fired(&round.try_fire(Seat(2), Hook::Call), Seat(2), "티그"));
    assert_eq!(round.call_options(Seat(2), Seat(0), tile).chi.len(), 1);
}

#[test]
fn bundle4_rim_ignores_every_furiten_only_for_the_leader() {
    let (mut round, _) = fresh([HAKU, IDLE, IDLE, IDLE], "8s9s7s6s", 0);
    round.test_arm([Some("림(혼돈)"), None, None, None], 100);
    round.scores[1] += 1_000;
    round.furiten_temp[0] = true;
    round.furiten_riichi[0] = true;
    let tile = TileId(kind("9s").0 * 4);
    let ability = Action::UseAbility { target: None, choice: None };
    assert!(round.furiten_blocks(Seat(0), Seat(1), tile));
    act(&mut round, 0, ability);
    assert!(!round.furiten_blocks(Seat(0), Seat(1), tile));
    assert!(round.furiten_blocks(Seat(0), Seat(2), tile));
}

#[test]
fn bundle4_celine_bait_only_ignores_furiten_for_the_same_tile_kind() {
    let (mut round, mut alloc) = fresh([HAKU, IDLE, IDLE, IDLE], "8s9s7s6s", 0);
    round.test_arm([Some("셀리네"), None, None, None], 100);
    round.furiten_riichi[0] = true;
    let bait = alloc.take(kind("9s"));
    round.rivers[0].push(RiverTile { tile: bait, tsumogiri: false, riichi_declare: false, called_by: None, face_down: None });
    let ability = Action::UseAbility { target: None, choice: Some(0) };
    assert!(!has(&round, 0, ability));
    round.riichi[1] = true;
    act(&mut round, 0, ability);
    assert!(!round.furiten_blocks(Seat(0), Seat(2), alloc.take(kind("9s"))));
    assert!(round.furiten_blocks(Seat(0), Seat(2), alloc.take(kind("8s"))));
}

#[test]
fn bundle4_momo_counts_a_pon_for_concealed_triplet_yaku_without_changing_fu() {
    let (mut round, mut alloc) = fresh(["111m123s555z7z", IDLE, IDLE, IDLE], "9s8s7s", 0);
    let set = alloc.tiles("333m");
    round.melds[0].push(Meld::Pon { tiles: [set[0], set[1], set[2]], called: set[2], from: Seat(1) });
    round.hands[0].retain(|tile| tile.kind() != kind("9s"));
    round.test_arm([Some("모모"), None, None, None], 100);
    round.any_call = true;
    let winning = alloc.take(kind("7z"));
    let normal = round.ron_result(Seat(0), winning, false).unwrap();
    assert!(!normal.yaku.iter().any(|(yaku, _)| *yaku == Yaku::Sanankou));
    round.pending_call = Some((CallKind::Pon, Some(Seat(1))));
    round.trigger.tile = Some(set[2]);
    assert!(ability_fired(&round.try_fire(Seat(0), Hook::Call), Seat(0), "모모"));
    let powered = round.ron_result(Seat(0), winning, false).unwrap();
    assert_eq!(powered.fu, normal.fu);
    assert!(powered.yaku.iter().any(|(yaku, _)| *yaku == Yaku::Sanankou));
}

#[test]
fn bundle4_espie_discard_cannot_be_claimed_and_flips_on_the_next_turn() {
    let (mut round, _) = fresh([IDLE9, HAKU, IDLE, IDLE], SHORT, 0);
    round.test_arm([Some("에스피"), None, None, None], 100);
    let discard = tile(&round, 0, "9s");
    assert!(round.ron_result(Seat(1), discard, false).is_some());
    let events = act(&mut round, 0, Action::Discard(discard));
    assert!(ability_fired(&events, Seat(0), "에스피"));
    assert!(!has(&round, 1, Action::Ron));
    assert!(!round.furiten_temp[1]);
    assert_eq!(round.river_for(Seat(1), Seat(0))[0].tile, FACE_DOWN_TILE);
    round.start_draw(Seat(0));
    assert_eq!(round.river_for(Seat(1), Seat(0))[0].tile, discard);
    assert!(!has(&round, 1, Action::Ron));
}

#[test]
fn bundle4_aya_forces_only_the_frozen_draw_to_be_discarded() {
    let (mut round, mut alloc) = fresh([HAKU, "123m456m789m666z9s", IDLE, IDLE], "8s9s7s6s", 0);
    round.test_arm([Some("아야"), None, None, None], 100);
    let riichi = drawn(&round);
    assert!(ability_fired(&act(&mut round, 0, Action::Riichi(riichi)), Seat(0), "아야"));
    assert_eq!(round.legal_actions(Seat(1)), vec![Action::Discard(drawn(&round))]);
    round.draws[0] += 5;
    round.complete_draw(Seat(1), alloc.take(kind("8s")), false);
    assert!(round.legal_actions(Seat(1)).len() > 1);
}

#[test]
fn bundle4_spiky_maid_releases_river_furiten_and_keeps_called_history() {
    let (mut round, mut alloc) = fresh([HAKU, IDLE, IDLE, IDLE], "8s9s7s6s", 0);
    round.test_arm([Some("스피키(메이드)"), None, None, None], 100);
    let ability = Action::UseAbility { target: None, choice: None };
    assert!(!has(&round, 0, ability));
    let wait = alloc.take(kind("9s"));
    round.rivers[0].push(RiverTile { tile: wait, tsumogiri: false, riichi_declare: false, called_by: None, face_down: None });
    act(&mut round, 0, ability);
    round.hands[0].retain(|tile| tile.kind() != kind("8s"));
    assert!(!round.is_furiten(Seat(0)));
    assert_eq!(round.rivers[0][0].tile, wait);
    round.furiten_riichi[0] = true;
    assert!(round.is_furiten(Seat(0)));
}

#[test]
fn bundle4_uros_protects_discards_until_the_third_later_own_draw() {
    let (mut round, _) = fresh([IDLE9, HAKU, IDLE, IDLE], SHORT, 0);
    round.test_arm([Some("우로스"), None, None, None], 100);
    let ability = Action::UseAbility { target: None, choice: None };
    assert!(!has(&round, 0, ability));
    round.ability[0].stacks = 3;
    act(&mut round, 0, ability);
    let discard = tile(&round, 0, "9s");
    assert!(round.ron_result(Seat(1), discard, false).is_some());
    assert!(round.ron_blocked(Seat(1), Seat(0)));
    round.draws[1] += 4;
    round.draws[0] += 2;
    assert!(round.ron_blocked(Seat(1), Seat(0)));
    round.draws[0] += 1;
    assert!(!round.ron_blocked(Seat(1), Seat(0)));
}

#[test]
fn bundle4_gwyn_chooses_from_legal_interceptions_after_ron_passes() {
    let (mut round, _) = fresh([IDLE, "147m1245p147s123z", "147m33p147s12345z", TENPAI], "3p9s8s7s", 0);
    round.test_arm([None, Some("그윈"), None, None], 100);
    let discard = drawn(&round);
    act(&mut round, 0, Action::Discard(discard));
    let original_call = round.legal_actions(Seat(2)).into_iter().find(|a| matches!(a, Action::Pon(_))).unwrap();
    assert!(has(&round, 3, Action::Ron));
    act(&mut round, 1, Action::Pass);
    act(&mut round, 2, original_call);
    let mut ron_round = round.clone();
    act(&mut ron_round, 3, Action::Ron);
    assert_eq!(ron_round.ability[1].sp, 100);
    act(&mut round, 3, Action::Pass);
    let choices = round.legal_actions(Seat(1));
    assert_eq!(choices.len(), 3);
    assert!(choices.iter().all(|action| matches!(action, Action::Chi(_))));
    assert!(round.legal_actions(Seat(2)).is_empty());
    assert!(round.apply(Seat(1), Action::Daiminkan).is_err());
    act(&mut round, 1, choices[2]);
    assert_eq!(round.rivers[0][0].called_by, Some(Seat(1)));
    assert!(round.melds[2].is_empty());
}

#[test]
fn bundle4_rinyua_blocks_calls_on_the_declaration_tile() {
    let (mut round, _) = fresh([TENPAI, "147m147p147s1155z", IDLE, IDLE], "5z9s8s7s", 0);
    round.test_arm([Some("리뉴아"), None, None, None], 100);
    let tile = drawn(&round);
    assert!(!round.call_options(Seat(1), Seat(0), tile).pon.is_empty());
    assert!(ability_fired(&act(&mut round, 0, Action::Riichi(tile)), Seat(0), "리뉴아"));
    assert!(round.call_options(Seat(1), Seat(0), tile).pon.is_empty());
    round.start_draw(Seat(0));
    assert!(!round.call_options(Seat(1), Seat(0), tile).pon.is_empty());
}

#[test]
fn bundle4_beni_needs_three_paid_uses_against_the_same_discarder() {
    let (mut round, _) = fresh([IDLE, "147m147p147s1155z", IDLE, IDLE], "5z9s8s7s", 0);
    round.test_arm([Some("베니(베니)"), None, None, None], 100);
    let tile = drawn(&round);
    round.pending_call = Some((CallKind::Pon, Some(Seat(1))));
    for _ in 0..2 {
        assert!(ability_fired(&round.try_fire(Seat(0), Hook::Call), Seat(0), "베니(베니)"));
        assert!(round.try_fire(Seat(0), Hook::Call).is_empty());
        assert!(!round.call_options(Seat(1), Seat(0), tile).pon.is_empty());
        round.ability[0].sp = 100;
    }
    assert!(ability_fired(&round.try_fire(Seat(0), Hook::Call), Seat(0), "베니(베니)"));
    assert!(round.call_options(Seat(1), Seat(0), tile).pon.is_empty());
    assert_eq!(round.ability[0].uses_left, Some(0));
}

#[test]
fn bundle4_diana_applies_five_han_but_swaps_only_four_dead_wall_tiles() {
    let (mut round, _) = fresh([IDLE; 4], "5z9s8s7s6s5s", 0);
    round.test_arm([Some("디아나(왕년)"), None, None, None], 100);
    let action = Action::UseAbility { target: None, choice: None };
    assert!(!has(&round, 0, action));
    round.ability[0].stacks = 5;
    let old_front = round.wall.peek_front(5);
    let indicators = round.wall.dora_indicators().to_vec();
    let ura = round.wall.ura_indicators().to_vec();
    let remaining = round.wall.remaining();
    assert!(ability_fired(&act(&mut round, 0, action), Seat(0), "디아나(왕년)"));
    assert_eq!(round.mods.bonus_han[0], 5);
    assert_eq!(round.ability[0].stacks, 0);
    assert_eq!(round.wall.remaining(), remaining);
    assert_eq!(round.wall.peek_front(5)[4], old_front[4]);
    assert_eq!(round.wall.dora_indicators(), indicators);
    assert_eq!(round.wall.ura_indicators(), ura);
    assert_eq!(round.wall.draw_rinshan(), old_front[0]);
    assert_eq!(round.wall.draw_rinshan(), old_front[1]);
    assert_eq!(round.wall.draw_rinshan(), old_front[2]);
    assert_eq!(round.wall.draw_rinshan(), old_front[3]);
}

#[test]
fn bundle4_gwyn_intercepts_daiminkan_and_prioritizes_a_pon_capable_gwyn() {
    let (mut round, _) = fresh(
        [IDLE, "147m1245p147s123z", "147m333p147s1234z", IDLE],
        "3p9s8s7s",
        0,
    );
    round.test_arm([None, Some("그윈"), None, None], 100);
    let discard = drawn(&round);
    act(&mut round, 0, Action::Discard(discard));
    act(&mut round, 1, Action::Pass);
    act(&mut round, 2, Action::Daiminkan);
    assert_eq!(round.turn_seat(), Some(Seat(1)));
    assert!(round.melds[2].is_empty());
    assert!(round.legal_actions(Seat(1)).iter().all(|a| matches!(a, Action::Chi(_))));

    let (mut round, _) = fresh(
        [IDLE, "147m12p147s12345z", "147m45p147s12345z", "147m33p147s12345z"],
        "3p9s8s7s",
        0,
    );
    round.test_arm([None, None, Some("그윈"), Some("그윈")], 100);
    round.mods.chi_from_any[2] = true;
    let tile = drawn(&round);
    act(&mut round, 0, Action::Discard(tile));
    let action = round.legal_actions(Seat(1)).into_iter().find(|a| matches!(a, Action::Chi(_))).unwrap();
    act(&mut round, 1, action);
    act(&mut round, 2, Action::Pass);
    act(&mut round, 3, Action::Pass);
    assert_eq!(round.rivers[0][0].called_by, Some(Seat(3)));
    assert_eq!(round.ability[2].sp, 100);
}


#[test]
fn bundle4_diana_blocks_own_calls_after_use_and_rejects_them() {
    let (mut round, mut alloc) = fresh([IDLE; 4], "9s3p8s7s6s5s", 0);
    round.test_arm([Some("디아나(왕년)"), None, None, None], 100);
    round.ability[0].stacks = 5;
    act(&mut round, 0, Action::UseAbility { target: None, choice: None });
    let discard = drawn(&round);
    act(&mut round, 0, Action::Discard(discard));
    let tile = drawn(&round);
    // The swap reorders the live wall, so give seat 0 a pair of whatever seat 1 drew.
    let pair = [alloc.take(tile.kind()), alloc.take(tile.kind())];
    round.hands[0].truncate(11);
    round.hands[0].extend(pair);
    act(&mut round, 1, Action::Discard(tile));
    assert!(round.call_options(Seat(0), Seat(1), tile).pon.is_empty());
    assert!(!has(&round, 0, Action::Pon(pair)));
    assert!(round.apply(Seat(0), Action::Pon(pair)).is_err());
    round.mods.diana_call_lock[0] = false;
    assert!(round.call_options(Seat(0), Seat(1), tile).pon.contains(&pair));
}

#[test]
fn bundle4_rinyua_rejects_the_blocked_call() {
    let (mut round, _) = fresh([TENPAI, "147m147p147s1155z", IDLE, IDLE], "5z9s8s7s", 0);
    round.test_arm([Some("리뉴아"), None, None, None], 100);
    let tile = drawn(&round);
    let pon = [round.hands[1][11], round.hands[1][12]];
    act(&mut round, 0, Action::Riichi(tile));
    assert!(!has(&round, 1, Action::Pon(pon)));
    assert!(round.apply(Seat(1), Action::Pon(pon)).is_err());
}

#[test]
fn bundle4_uros_removes_ron_from_legal_actions_and_rejects_it() {
    let (mut round, _) = fresh([IDLE9, HAKU, IDLE, IDLE], SHORT, 0);
    let mut control = round.clone();
    let discard = tile(&control, 0, "9s");
    act(&mut control, 0, Action::Discard(discard));
    assert!(has(&control, 1, Action::Ron));
    round.test_arm([Some("우로스"), None, None, None], 100);
    round.ability[0].stacks = 3;
    act(&mut round, 0, Action::UseAbility { target: None, choice: None });
    let discard = tile(&round, 0, "9s");
    act(&mut round, 0, Action::Discard(discard));
    assert!(!has(&round, 1, Action::Ron));
    assert!(round.apply(Seat(1), Action::Ron).is_err());
}

#[test]
fn bundle4_aya_rejects_discarding_any_other_tile() {
    let (mut round, _) = fresh([HAKU, "123m456m789m666z9s", IDLE, IDLE], "8s9s7s6s", 0);
    round.test_arm([Some("아야"), None, None, None], 100);
    let riichi = drawn(&round);
    act(&mut round, 0, Action::Riichi(riichi));
    let other = *round.hands[1].iter().find(|t| **t != drawn(&round)).unwrap();
    assert!(!has(&round, 1, Action::Discard(other)));
    assert!(round.apply(Seat(1), Action::Discard(other)).is_err());
}

#[test]
fn bundle4_espie_rejects_ron_on_the_face_down_discard() {
    let (mut round, _) = fresh([IDLE9, HAKU, IDLE, IDLE], SHORT, 0);
    round.test_arm([Some("에스피"), None, None, None], 100);
    let discard = tile(&round, 0, "9s");
    act(&mut round, 0, Action::Discard(discard));
    assert!(round.apply(Seat(1), Action::Ron).is_err());
}

#[test]
fn bundle4_beni_honey_removes_and_rejects_the_pon() {
    let (mut round, _) = fresh([IDLE, "147m147p147s1155z", IDLE, IDLE], "5z9s8s7s", 0);
    round.test_arm([Some("베니(베니)"), None, None, None], 100);
    let pon = [round.hands[1][11], round.hands[1][12]];
    let mut control = round.clone();
    let tile = drawn(&control);
    act(&mut control, 0, Action::Discard(tile));
    assert!(has(&control, 1, Action::Pon(pon)));
    round.mods.honey[1] = 3;
    act(&mut round, 0, Action::Discard(tile));
    assert!(!has(&round, 1, Action::Pon(pon)));
    assert!(round.apply(Seat(1), Action::Pon(pon)).is_err());
}

#[test]
fn bundle4_gwyn_does_not_intercept_without_spirit_points() {
    let (mut round, _) = fresh([IDLE, "147m1245p147s123z", "147m33p147s12345z", IDLE], "3p9s8s7s", 0);
    round.test_arm([None, Some("그윈"), None, None], 0);
    let discard = drawn(&round);
    act(&mut round, 0, Action::Discard(discard));
    let pon = round.legal_actions(Seat(2)).into_iter().find(|a| matches!(a, Action::Pon(_))).unwrap();
    act(&mut round, 1, Action::Pass);
    act(&mut round, 2, pon);
    assert_eq!(round.rivers[0][0].called_by, Some(Seat(2)));
}

#[test]
fn bundle4_roulette_hidden_riichi_forbids_calls_and_other_discards() {
    let (mut round, _) = fresh([IDLE; 4], SHORT, 0);
    round.test_arm([Some("롤렛"), None, None, None], 100);
    let other = *round.hands[0].iter().find(|t| **t != drawn(&round)).unwrap();
    assert!(has(&round, 0, Action::Discard(other)));
    round.apply_effect(Seat(0), Effect::HiddenRiichi);
    assert!(!has(&round, 0, Action::Discard(other)));
    assert!(round.apply(Seat(0), Action::Discard(other)).is_err());
    let tile = drawn(&round);
    assert!(round.call_options(Seat(0), Seat(1), tile).pon.is_empty());
    assert!(round.call_options(Seat(0), Seat(1), tile).chi.is_empty());
}

#[test]
fn bundle4_gwyn_kan_capable_seat_outranks_chi_only_seat() {
    let (mut round, _) = fresh(
        [IDLE, "147m12p147s12345z", "147m45p147s12345z", "147m333p147s1234z"],
        "3p9s8s7s",
        0,
    );
    round.test_arm([None, None, Some("그윈"), Some("그윈")], 100);
    round.mods.chi_from_any[2] = true;
    let tile = drawn(&round);
    act(&mut round, 0, Action::Discard(tile));
    let action = round.legal_actions(Seat(1)).into_iter().find(|a| matches!(a, Action::Chi(_))).unwrap();
    act(&mut round, 1, action);
    act(&mut round, 2, Action::Pass);
    act(&mut round, 3, Action::Pass);
    assert_eq!(round.rivers[0][0].called_by, Some(Seat(3)));
    assert_eq!(round.ability[2].sp, 100);
}

#[test]
fn bundle4_gwyn_tie_goes_to_the_seat_nearest_after_the_discarder() {
    let (mut round, _) = fresh(
        ["147m45p147s12345z", IDLE, "147m45p147s12345z", "147m45p147s12345z"],
        "3p9s8s7s",
        1,
    );
    round.test_arm([Some("그윈"), None, None, Some("그윈")], 100);
    round.mods.chi_from_any[0] = true;
    round.mods.chi_from_any[3] = true;
    let tile = drawn(&round);
    act(&mut round, 1, Action::Discard(tile));
    let chi = round.legal_actions(Seat(2)).into_iter().find(|a| matches!(a, Action::Chi(_))).unwrap();
    act(&mut round, 2, chi);
    act(&mut round, 3, Action::Pass);
    act(&mut round, 0, Action::Pass);
    assert_eq!(round.rivers[1][0].called_by, Some(Seat(3)));
}

