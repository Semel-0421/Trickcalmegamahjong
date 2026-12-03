// Task 3: public actions and the round boundary around resource effects.
#[test]
fn bundle3_nullified_carrot_pays_and_does_not_change_sp() {
    let (mut round, _) = fresh(["123m456m147p258s3z", IDLE, IDLE, IDLE], SHORT, 0);
    round.test_arm([Some("캬롯"), Some("스키아"), None, None], 100);
    let action = Action::UseAbility {
        target: None,
        choice: None,
    };
    round.ability[0].knot = true;
    assert!(has(&round, 0, action));
    act(&mut round, 0, action);
    assert_eq!(round.ability[0].sp, 0);
    assert_eq!(round.ability[0].uses_left, Some(0));
    assert_eq!(round.ability[1].sp, 100);
    assert!(!round.ability[0].knot);
}

#[test]
fn bundle3_carrot_halves_sp_but_skips_immune_seats() {
    let (mut round, _) = fresh(["123m456m147p258s3z", IDLE, IDLE, IDLE], SHORT, 0);
    round.test_arm(
        [Some("캬롯"), Some("스키아"), Some("비비(신성)"), None],
        100,
    );
    round.mods.immune[2] = true;
    let action = Action::UseAbility {
        target: None,
        choice: None,
    };
    let events = act(&mut round, 0, action);
    assert!(ability_fired(&events, Seat(0), "캬롯"));
    assert_eq!(round.ability[1].sp, 50);
    assert_eq!(round.ability[2].sp, 100);
}

#[test]
fn bundle3_round_boundary_keeps_only_eligible_resources() {
    let (mut round, _) = fresh([IDLE; 4], SHORT, 0);
    round.apply_effect(
        Seat(0),
        Effect::GainStack {
            cap: 3,
            persist: false,
        },
    );
    round.apply_effect(
        Seat(1),
        Effect::GainStack {
            cap: 3,
            persist: true,
        },
    );
    round.apply_effect(Seat(1), Effect::GainMedal);
    round.apply_effect(Seat(1), Effect::Nominate { seat: Seat(2) });
    let next = round.carried_ability();
    assert_eq!(next[0].stacks, 0);
    assert_eq!(next[1].stacks, 1);
    assert_eq!(next[1].medals, 1);
    assert_eq!(next[1].prediction, None);
}

#[test]
fn bundle3_shuro_copy_has_an_independent_use() {
    let (mut round, _) = fresh(["123m456m147p258s3z", IDLE, IDLE, IDLE], SHORT, 0);
    round.test_arm([Some("슈로"), Some("캬롯"), Some("에피카"), None], 100);
    let select = |seat| Action::UseAbility {
        target: Some(Seat(seat)),
        choice: None,
    };
    assert!(!has(&round, 0, select(2)));
    act(&mut round, 0, select(1));
    assert_eq!(round.ability[0].uses_left, Some(1));
    assert_eq!(round.mods.copy_uses[0], 1);
    round.ability[0].sp = 100;
    let copy = Action::UseAbility {
        target: None,
        choice: None,
    };
    assert!(has(&round, 0, copy));
    act(&mut round, 0, copy);
    assert_eq!(round.ability[1].sp, 50);
    assert_eq!(round.ability[1].uses_left, Some(1));
    assert_eq!(round.mods.copy_uses[0], 0);
    assert!(!has(&round, 0, copy));
}

#[test]
fn bundle3_anette_cannot_pick_self_and_nomination_is_private() {
    let (mut round, _) = fresh([IDLE; 4], SHORT, 0);
    round.test_arm([Some("아네트"), None, None, None], 100);
    round.open_prediction(Seat(0));
    let select = |seat| Action::UseAbility {
        target: Some(Seat(seat)),
        choice: None,
    };
    assert!(!has(&round, 0, select(0)));
    assert!(!has(&round, 1, select(2)));
    let events = act(&mut round, 0, select(2));
    assert_eq!(round.ability[0].prediction, Some(Seat(2)));
    assert!(
        events
            .iter()
            .any(|event| matches!(event, Event::AbilityUsed { target: None, .. }))
    );
    assert!(!has(&round, 0, select(2)));
}

#[test]
fn bundle3_hidden_riichi_locks_the_hand_but_stays_private() {
    let (mut round, _) = fresh([IDLE; 4], SHORT, 0);
    round.test_arm([Some("롤렛"), None, None, None], 100);
    round.apply_effect(Seat(0), Effect::HiddenRiichi);
    let drawn = drawn(&round);
    assert!(!round.in_riichi(Seat(0)));
    assert!(has(&round, 0, Action::Discard(drawn)));
    assert!(
        round
            .legal_actions(Seat(0))
            .iter()
            .all(|action| !matches!(action, Action::Discard(tile) if *tile != drawn))
    );
    assert!(
        round
            .legal_actions(Seat(0))
            .iter()
            .all(|action| !matches!(action, Action::Riichi(_)))
    );
}

#[test]
fn bundle3_posher_riichi_pays_only_100k() {
    let (mut round, _) = fresh([IDLE; 4], SHORT, 0);
    round.test_arm([Some("포셔"), None, None, None], 100);
    let before = round.scores[0];
    round.accept_riichi(Seat(0), false);
    assert!(ability_fired(
        &round.try_fire(Seat(0), Hook::Riichi),
        Seat(0),
        "포셔"
    ));
    assert_eq!(round.scores[0], before - 100_000);
    assert_eq!(round.deposits, 100_000);
}

#[test]
fn bundle3_body_completion_accrues_only_the_increase() {
    for (apostle, hand, live) in [
        ("클로에", "12m147p147s1234z", "3m"),
        ("코페", "11m147p147s1234z", "1m"),
        ("쥬비", "12m147p147s1234z", "3m"),
    ] {
        let (mut round, _) = fresh([hand, IDLE, IDLE, IDLE], SHORT, 0);
        round.test_arm([Some(apostle), None, None, None], 0);
        let before = round.body_progress(Seat(0));
        round.accrue_body_progress(Seat(0), before);
        assert_eq!(round.ability[0].stacks, 0);
        let mut alloc = Alloc { used: [0; 34] };
        let draw = alloc.tiles(live)[0];
        round.complete_draw(Seat(0), draw, false);
        assert_eq!(round.ability[0].stacks, 1, "{apostle}");
    }
}

#[test]
fn bundle3_pira_kan_dora_recounts_earlier_draws() {
    let (mut round, _) = fresh([IDLE; 4], SHORT, 0);
    round.test_arm([Some("피라"), None, None, None], 0);
    let mut preview = round.wall.clone();
    preview.reveal_kan_dora();
    let future = preview.dora_indicators()[1].kind().dora_from_indicator();
    let first = if future == TileKind(27) {
        TileId(16 * 4 + 1)
    } else {
        TileId(30 * 4 + 1)
    };
    round.wall.set_indicators(first, TileId(121));
    round.pira_draws[0].push(TileId(future.0 * 4 + 1));
    assert_eq!(round.ability_ctx(Seat(0)).dora_drawn, 0);
    round.reveal_dora();
    assert_eq!(round.ability_ctx(Seat(0)).dora_drawn, 1);
    assert_eq!(round.carried_ability()[0].dora_drawn, 1);
}

#[test]
fn bundle3_ner_records_the_dealer_in_winner_until_the_next_first_draw() {
    let (mut round, _) = fresh([IDLE; 4], SHORT, 0);
    round.test_arm([None, Some("네르(빡침)"), None, None], 100);
    round.ability[1].pending_angry = Some(Seat(2));
    let events = round.complete_draw(Seat(1), TileId(1), false);
    assert!(ability_fired(&events, Seat(1), "네르(빡침)"));
    assert_eq!(round.angry_han(Seat(1), Some(Seat(2))), 2);
    assert_eq!(round.angry_han(Seat(1), Some(Seat(3))), 0);
    assert_eq!(round.ability[1].pending_angry, None);
}

#[test]
fn bundle3_sion_retains_awarded_bullets_without_repeating_a_threshold() {
    let (mut round, _) = fresh([IDLE; 4], SHORT, 0);
    round.test_arm([Some("시온 더 다크불릿"), None, None, None], 0);
    for id in 0..6 {
        round.rivers[0].push(ghost(TileId(id)));
    }
    round.accrue_river_bullet(Seat(0));
    round.rivers[0][0].called_by = Some(Seat(1));
    round.accrue_river_bullet(Seat(0));
    assert_eq!(round.ability[0].stacks, 1);
    round.rivers[0].push(ghost(TileId(6)));
    round.accrue_river_bullet(Seat(0));
    assert_eq!(round.ability[0].stacks, 1);
    for id in 7..13 {
        round.rivers[0].push(ghost(TileId(id)));
    }
    round.accrue_river_bullet(Seat(0));
    assert_eq!(round.ability[0].stacks, 2);
    assert_eq!(round.carried_ability()[0].stacks, 0);
}

#[test]
fn bundle3_ui_memory_picks_dominant_suit_including_called_melds() {
    let (mut round, _) = fresh(["12m123p3z", IDLE, IDLE, IDLE], SHORT, 0);
    round.test_arm([Some("우이(기억)"), None, None, None], 0);
    round.melds[0].push(Meld::Chi {
        tiles: [TileId(12), TileId(17), TileId(20)],
        called: TileId(12),
        from: Seat(3),
    });
    round.complete_draw(Seat(0), TileId(13), false);
    assert_eq!(round.ability[0].stacks, 1);
    round.complete_draw(Seat(0), TileId(53), false);
    assert_eq!(round.ability[0].stacks, 1);
}

#[test]
fn bundle3_caesar_transfers_only_an_eligible_opponents_sp() {
    let (mut round, _) = fresh(["123456789m1122z", IDLE, IDLE, IDLE], "1m", 0);
    round.test_arm([Some("시저"), Some("캬롯"), Some("스키아"), None], 100);
    round.ability[1].sp = 75;
    round.ability[2].sp = 1;
    let choose = |seat| Action::UseAbility {
        target: Some(Seat(seat)),
        choice: None,
    };
    assert!(!has(&round, 0, choose(2)));
    act(&mut round, 0, choose(1));
    assert_eq!([round.ability[0].sp, round.ability[1].sp], [37, 38]);
}

#[test]
fn bundle3_spiky_charges_by_honors_in_the_river() {
    let (mut round, _) = fresh([IDLE; 4], SHORT, 0);
    round.test_arm([Some("스피키"), None, None, None], 100);
    let action = Action::UseAbility {
        target: None,
        choice: None,
    };
    assert!(!has(&round, 0, action));
    round.rivers[0].extend([ghost(TileId(109)), ghost(TileId(113)), ghost(TileId(1))]);
    act(&mut round, 0, action);
    assert_eq!(round.ability[0].sp, 2);
}

#[test]
fn bundle3_jade_collects_green_draws_without_sp_and_resets_next_round() {
    let (mut round, _) = fresh([IDLE; 4], SHORT, 0);
    round.test_arm([Some("제이드"), None, None, None], 0);
    round.complete_draw(Seat(0), TileId(1), false);
    assert_eq!(round.ability[0].stacks, 0);
    round.complete_draw(Seat(0), TileId(19 * 4 + 1), false);
    assert_eq!(round.ability[0].stacks, 1);
    assert_eq!(round.carried_ability()[0].stacks, 0);
}

#[test]
fn bundle3_ameliar41_can_clear_han_reduction_but_not_when_sealed() {
    let (mut round, _) = fresh(["123m456m789m23m55s", IDLE, IDLE, IDLE], "1m", 0);
    round.test_arm([Some("아멜리아(R41)"), None, None, None], 100);
    round.mods.winner_reduce[0] = 2;
    let action = Action::UseAbility {
        target: None,
        choice: None,
    };
    round.ability[0].sealed_draws = 1;
    assert!(!has(&round, 0, action));
    round.ability[0].sealed_draws = 0;
    act(&mut round, 0, action);
    assert_eq!(round.mods.winner_reduce[0], 0);
}

#[test]
fn bundle3_vivi_holy_riichi_keeps_debuffs_that_landed_earlier() {
    let (mut round, _) = fresh([IDLE; 4], SHORT, 0);
    round.test_arm([Some("비비(신성)"), None, None, None], 100);
    round.mods.winner_reduce[0] = 2;
    assert!(!round.mods.immune[0]);
    round.accept_riichi(Seat(0), false);
    assert!(ability_fired(
        &round.try_fire(Seat(0), Hook::Riichi),
        Seat(0),
        "비비(신성)"
    ));
    assert!(round.mods.immune[0]);
    assert_eq!(round.mods.winner_reduce[0], 2);
}

#[test]
fn bundle3_skia_marks_an_eligible_opponent() {
    let (mut round, _) = fresh(["123m456m147p258s3z", IDLE, IDLE, IDLE], SHORT, 0);
    round.test_arm(
        [Some("스키아"), Some("비비(신성)"), Some("캬롯"), None],
        100,
    );
    round.mods.immune[1] = true;
    let choose = |seat| Action::UseAbility {
        target: Some(Seat(seat)),
        choice: None,
    };
    assert!(!has(&round, 0, choose(1)));
    act(&mut round, 0, choose(2));
    assert!(round.ability[2].knot);
    assert!(!round.ability[1].knot);
}

#[test]
fn bundle3_hailey_keeps_deal_in_medals_until_a_win_spends_them() {
    let (mut round, _) = fresh([IDLE; 4], SHORT, 0);
    round.test_arm([Some("헤일리(멀쩡)"), None, None, None], 0);
    round.accrue(Seat(0), Hook::DealIn);
    assert_eq!(round.ability[0].medals, 0);
    round.scoring_seat = Some(Seat(1));
    round.accrue(Seat(0), Hook::DealIn);
    assert_eq!(round.carried_ability()[0].medals, 1);
    round.ability[0].sp = 100;
    round.try_fire(Seat(0), Hook::Score);
    assert_eq!(round.mods.bonus_han[0], 1);
    assert_eq!(round.ability[0].medals, 0);
}

#[test]
fn bundle3_rebi_graduation_only_bonuses_the_first_win() {
    let run = |prior_wins| {
        let (mut round, _) = fresh(["123m456m789m23m55s", IDLE, IDLE, IDLE], "1m", 0);
        no_dora(&mut round);
        round.test_arm([Some("레비(졸업)"), None, None, None], 100);
        round.ability[0].own_wins = prior_wins;
        let events = act(&mut round, 0, Action::Tsumo);
        assert_eq!(round.carried_ability()[0].own_wins, prior_wins + 1);
        han_of(&events)
    };
    assert_eq!(run(0), run(1) + 2);
}

#[test]
fn bundle3_mayo_cool_collects_one_boast_per_other_ability_use() {
    let (mut round, _) = fresh(["123m456m147p258s3z", IDLE, IDLE, IDLE], SHORT, 0);
    round.test_arm([Some("캬롯"), Some("마요(멋짐)"), None, None], 100);
    act(
        &mut round,
        0,
        Action::UseAbility {
            target: None,
            choice: None,
        },
    );
    assert_eq!(round.ability[1].stacks, 1);
    assert_eq!(round.ability[0].stacks, 0);
    assert_eq!(round.carried_ability()[1].stacks, 1);
}

#[test]
fn bundle3_poison_does_not_apply_to_immune_opponents() {
    let (mut round, _) = fresh([IDLE; 4], SHORT, 0);
    round.mods.immune = [false, true, true, false];
    round.apply_poison(Seat(0));
    assert_eq!(round.mods.extra_han, [0, 0, 0, 1]);
}

#[test]
fn bundle3_aila_does_not_add_a_charge_to_an_immune_seat() {
    let (mut round, _) = fresh([IDLE; 4], SHORT, 0);
    round.mods.immune[2] = true;
    round.apply_effect(Seat(0), Effect::SpreadRon);
    let win = crate::win::WinResult {
        yaku: vec![(crate::yaku::Yaku::Riichi, 1)],
        dora: 0,
        ura: 0,
        red: 0,
        honba_han: 0,
        han: 1,
        fu: 30,
        base: 240,
        wait: None,
        kotsu: 0,
        shuntsu: 0,
        bodies: Vec::new(),
    };
    let delta = settle_win_adjusted(
        Seat(0),
        Some(Seat(1)),
        Seat(0),
        &win,
        0,
        &[],
        PersonalityCtx::off(),
        &round.payment_mods(Seat(0)),
    )
    .delta;
    assert_eq!(delta[2], 0);
    assert!(delta[3] < 0);
    assert_eq!(delta.iter().sum::<i128>(), 0);
}
