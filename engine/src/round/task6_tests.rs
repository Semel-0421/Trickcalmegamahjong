// Task 6: views, choices and random branches.

use crate::ability::branch::Branch;
use crate::game::Game;

fn river_of(r: &mut Round, a: &mut Alloc, seat: usize, kinds: &[&str]) -> Vec<TileId> {
    let tiles: Vec<TileId> = kinds.iter().map(|k| a.take(kind(k))).collect();
    r.rivers[seat].extend(tiles.iter().copied().map(river_tile));
    tiles
}

fn target_action(seat: u8) -> Action {
    Action::UseAbility {
        target: Some(Seat(seat)),
        choice: None,
    }
}

fn pick_action(choice: u8) -> Action {
    Action::UseAbility {
        target: None,
        choice: Some(choice),
    }
}

fn uses(r: &Round, seat: u8) -> Vec<Action> {
    r.legal_actions(Seat(seat))
        .into_iter()
        .filter(|a| matches!(a, Action::UseAbility { .. }))
        .collect()
}

fn prompt_kind(r: &Round, seat: u8) -> Option<crate::view::PromptKind> {
    r.prompt_for(Seat(seat)).map(|p| p.kind)
}

/// Tile ids a seat is shown (rivers, prompt, notes, actions), for the leak checks.
fn shown_tiles(r: &Round, viewer: Seat) -> Vec<TileId> {
    let mut out: Vec<TileId> = Vec::new();
    for owner in 0..4u8 {
        out.extend(r.river_for(viewer, Seat(owner)).iter().map(|t| t.tile));
    }
    if let Some(prompt) = r.prompt_for(viewer) {
        out.extend(prompt.tiles);
    }
    for note in r.private_notes_for(viewer) {
        if let crate::ability::PrivateNote::NextIndicator { tile } = note {
            out.push(tile);
        }
    }
    out.extend(r.wall_choice_for(viewer).into_iter().flatten());
    for action in r.legal_actions(viewer) {
        match action {
            Action::Discard(t) | Action::Riichi(t) | Action::Kakan(t) => out.push(t),
            Action::Chi(p) | Action::Pon(p) => out.extend(p),
            Action::RiverExchange { take, give, .. } => out.extend([take, give]),
            _ => {}
        }
    }
    out
}

/// No other seat's hand tile is shown, and a face-down or disguised discard shows no real id.
fn assert_views_leak_free(r: &Round, label: &str) {
    for v in 0..4u8 {
        let viewer = Seat(v);
        let shown = shown_tiles(r, viewer);
        let disguises: Vec<TileId> = r
            .mods
            .disguise
            .iter()
            .flatten()
            .map(|(_, k)| TileId::disguised_as(*k))
            .collect();
        for o in (0..4u8).filter(|&o| o != v) {
            let allowed: Vec<TileId> = r.rivers[o as usize]
                .iter()
                .map(|t| t.tile)
                .chain([FACE_DOWN_TILE])
                .chain(disguises.iter().copied())
                .collect();
            for t in r.river_for(viewer, Seat(o)) {
                assert!(
                    allowed.contains(&t.tile),
                    "{label}: seat {v} sees a foreign tile in river {o}"
                );
            }
            for t in &r.hands[o as usize] {
                if disguises.contains(t) {
                    continue;
                }
                assert!(
                    !shown.contains(t),
                    "{label}: seat {v} sees tile {} of seat {o}'s hand",
                    t.0
                );
            }
            for (tile, _) in &r.mods.disguise[o as usize] {
                assert!(
                    !r.river_for(viewer, Seat(o)).iter().any(|t| t.tile == *tile),
                    "{label}: the real disguised tile is shown to seat {v}"
                );
            }
            for river in r.rivers[o as usize]
                .iter()
                .filter(|t| t.face_down == Some(true) && t.called_by.is_none())
            {
                assert!(
                    !r.river_for(viewer, Seat(o)).iter().any(|t| t.tile == river.tile),
                    "{label}: a face-down tile is shown to seat {v}"
                );
            }
        }
        if !r.mods.hidden_riichi[v as usize] {
            assert!(
                !r.private_notes_for(viewer)
                    .iter()
                    .any(|n| matches!(n, crate::ability::PrivateNote::HiddenRiichi)),
                "{label}: a hidden riichi note reached seat {v}"
            );
        }
    }
}

// ---- 오팔 ----

fn opal_round(sp: u8) -> Round {
    let (mut r, _) = fresh([IDLE, "333m147p147s1234z", IDLE, IDLE], "9s1z2z3z4z5z", 0);
    r.wall.set_indicators(TileId(4), TileId(4));
    r.test_arm([Some("오팔"), None, None, None], sp);
    r
}

#[test]
fn opal_shows_everyone_the_targets_dora_count() {
    let mut r = opal_round(100);
    // Dora is 3m (indicator 2m): three in seat 1's hand. Every opponent is a legal target.
    assert_eq!(uses(&r, 0).len(), 3);
    let ev = act(&mut r, 0, target_action(1));
    assert!(ability_fired(&ev, Seat(0), "오팔"));
    assert!(ev.iter().any(|e| matches!(
        e,
        Event::AbilityUsed {
            target: Some(Seat(1)),
            ..
        }
    )));
    assert_eq!(
        r.visible_effects(),
        vec![crate::ability::VisibleEffect::DoraCount {
            owner: Seat(0),
            target: Seat(1),
            count: 3
        }]
    );
    // A target without dora reads zero; the effects are public (one list for every seat).
    let mut r = opal_round(100);
    act(&mut r, 0, target_action(2));
    assert!(matches!(
        r.visible_effects()[0],
        crate::ability::VisibleEffect::DoraCount { count: 0, .. }
    ));
}

#[test]
fn opal_condition_not_met_with_a_short_gauge() {
    let r = opal_round(50);
    assert!(uses(&r, 0).is_empty());
    assert!(r.visible_effects().is_empty());
}

// ---- 리스티 ----

fn listi_round(hand1: &str, sp: u8) -> Round {
    let (mut r, _) = fresh([IDLE, hand1, IDLE, IDLE], "9s1z2z3z4z5z", 0);
    r.test_arm([Some("리스티"), None, None, None], sp);
    r
}

#[test]
fn listi_learns_the_suit_groups_of_a_tenpai_target_and_nobody_else_does() {
    let mut r = listi_round(TENPAI, 100);
    let ev = act(&mut r, 0, target_action(1));
    assert!(ev.iter().any(|e| matches!(
        e,
        Event::AbilityUsed {
            target: Some(Seat(1)),
            ..
        }
    )));
    assert_eq!(
        r.private_notes_for(Seat(0)),
        vec![crate::ability::PrivateNote::WaitSuits {
            seat: Seat(1),
            suits: vec![crate::ability::WaitSuit::Pin]
        }]
    );
    for s in 1..4u8 {
        assert!(r.private_notes_for(Seat(s)).is_empty(), "seat {s}");
    }
    assert!(
        r.visible_effects().is_empty(),
        "nothing public beyond the target"
    );
    // A target that is not tenpai answers with an empty list.
    let mut r = listi_round(TENPAI, 100);
    act(&mut r, 0, target_action(2));
    assert_eq!(
        r.private_notes_for(Seat(0)),
        vec![crate::ability::PrivateNote::WaitSuits {
            seat: Seat(2),
            suits: Vec::new()
        }]
    );
}

#[test]
fn listi_offers_every_opponent_whatever_their_hands() {
    let tenpai = listi_round(TENPAI, 100);
    let idle = listi_round(IDLE, 100);
    assert_eq!(
        uses(&tenpai, 0),
        uses(&idle, 0),
        "the target list must not hint at tenpai"
    );
    assert_eq!(uses(&tenpai, 0).len(), 3);
    let short = listi_round(TENPAI, 50);
    assert!(uses(&short, 0).is_empty());
}

// ---- 셰이디 ----

fn shady_round(sp: u8) -> (Round, Alloc) {
    let (mut r, a) = fresh([IDLE, TENPAI, IDLE, IDLE], "9s1z2z3z4z5z", 0);
    r.test_arm([Some("셰이디"), None, None, None], sp);
    (r, a)
}

#[test]
fn shady_shuffles_what_everyone_sees_but_not_the_real_rivers() {
    let mut differs = 0;
    for seed in 0..20u64 {
        let (mut r, mut a) = shady_round(100);
        river_of(&mut r, &mut a, 1, &["2m", "5m", "8m", "2p", "5p", "8p"]);
        for t in &mut r.rivers[1] {
            t.tsumogiri = true;
        }
        r.reseed_ability(seed.into(), 0);
        let real: Vec<TileId> = r.rivers[1].iter().map(|t| t.tile).collect();
        let ev = act(&mut r, 0, use_plain());
        assert!(ability_fired(&ev, Seat(0), "셰이디"));
        assert_eq!(
            r.rivers[1].iter().map(|t| t.tile).collect::<Vec<_>>(),
            real,
            "judgement uses the real order"
        );
        for v in 0..4u8 {
            let shown = r.river_for(Seat(v), Seat(1));
            let mut ids: Vec<TileId> = shown.iter().map(|t| t.tile).collect();
            if ids != real {
                differs += 1;
            }
            ids.sort();
            let mut sorted = real.clone();
            sorted.sort();
            assert_eq!(ids, sorted, "same tiles, owner unchanged");
            assert!(shown.iter().all(|t| !t.tsumogiri), "hints are hidden (B27)");
        }
        // A tile discarded later is simply last.
        let d = drawn(&r);
        act(&mut r, 0, Action::Discard(d));
        assert_eq!(
            r.river_for(Seat(2), Seat(0)).last().map(|t| t.tile),
            Some(d)
        );
    }
    assert!(differs > 0, "some shuffle changes the displayed order");
}

#[test]
fn shady_keeps_furiten_on_the_real_discards_and_needs_two_river_tiles() {
    let (mut r, mut a) = shady_round(100);
    river_of(&mut r, &mut a, 1, &["3p"]);
    river_of(&mut r, &mut a, 2, &["2m"]);
    assert!(r.is_furiten(Seat(1)), "seat 1 waits on 3p and discarded one");
    act(&mut r, 0, use_plain());
    assert!(r.is_furiten(Seat(1)));
    // One river tile only: nothing to shuffle, nothing offered, nothing spent.
    let (mut r, mut a) = shady_round(100);
    river_of(&mut r, &mut a, 2, &["2m"]);
    assert!(uses(&r, 0).is_empty());
    assert_eq!(r.ability[0].sp, 100);
    let (mut r, mut a) = shady_round(50);
    river_of(&mut r, &mut a, 2, &["2m", "5m", "8m"]);
    assert!(uses(&r, 0).is_empty());
}

// ---- 셰이디(역전) ----

fn reversal_round(sp: u8) -> (Round, Alloc) {
    let (mut r, a) = fresh([IDLE, IDLE, IDLE, IDLE], "9s1z2z3z4z5z", 0);
    r.test_arm([Some("셰이디(역전)"), None, None, None], sp);
    (r, a)
}

#[test]
fn reversal_dora_branch_names_one_of_my_river_tiles_as_my_dora() {
    let (mut r, mut a) = reversal_round(100);
    let tiles = river_of(&mut r, &mut a, 0, &["2m", "5m"]);
    for s in 1..4 {
        r.mods.immune[s] = true;
    }
    let ev = act(&mut r, 0, use_plain());
    assert!(ev.contains(&Event::BranchDrawn {
        seat: Seat(0),
        branch: Branch::ShadyDora
    }));
    assert!(
        r.mods.extra_dora[0].is_empty(),
        "the branch comes first, the pick after"
    );
    assert_eq!(prompt_kind(&r, 0), Some(crate::view::PromptKind::ShadyDora));
    assert_eq!(r.legal_actions(Seat(0)), vec![pick_action(0), pick_action(1)]);
    assert!(r.legal_actions(Seat(1)).is_empty(), "everyone waits for the pick");
    act(&mut r, 0, pick_action(1));
    assert_eq!(r.mods.extra_dora[0], vec![tiles[1].kind()]);
    assert_eq!(r.turn_seat(), Some(Seat(0)), "her turn goes on");
    assert!(r.drawn(Seat(0)).is_some());
    assert_eq!((r.ability[0].sp, r.ability[0].uses_left), (0, Some(1)));
}

#[test]
fn reversal_seal_branch_seals_the_picked_opponent_for_three_draws() {
    let (mut r, _) = reversal_round(100);
    let ev = act(&mut r, 0, use_plain());
    assert!(ev.contains(&Event::BranchDrawn {
        seat: Seat(0),
        branch: Branch::ShadySeal
    }));
    assert_eq!(r.ability[2].sealed_draws, 0, "not sealed before the pick");
    assert_eq!(
        r.legal_actions(Seat(0)),
        vec![target_action(1), target_action(2), target_action(3)]
    );
    assert_eq!(prompt_kind(&r, 0), Some(crate::view::PromptKind::ShadySeal));
    act(&mut r, 0, target_action(2));
    assert_eq!(r.ability[2].sealed_draws, 3);
    assert!(
        r.visible_effects()
            .contains(&crate::ability::VisibleEffect::Sealed {
                seat: Seat(2),
                draws: 3
            })
    );
    assert_eq!(r.turn_seat(), Some(Seat(0)));
}

#[test]
fn reversal_hide_branch_turns_the_latest_discard_face_down() {
    let mut hide = 0;
    let mut seal = 0;
    for seed in 0..40u64 {
        let (mut r, mut a) = reversal_round(100);
        let tiles = river_of(&mut r, &mut a, 1, &["2m", "5m"]);
        r.reseed_ability(seed.into(), 0);
        let ev = act(&mut r, 0, use_plain());
        let branch = ev.iter().find_map(|e| match e {
            Event::BranchDrawn { branch, .. } => Some(*branch),
            _ => None,
        });
        match branch {
            Some(Branch::ShadyHide) => {
                hide += 1;
                assert_eq!(
                    r.legal_actions(Seat(0)),
                    vec![target_action(1)],
                    "only a hideable discard"
                );
                act(&mut r, 0, target_action(1));
                assert_eq!(r.rivers[1][1].face_down, Some(true));
                assert_eq!(r.rivers[1][0].face_down, None, "only the latest");
                assert_eq!(r.river_for(Seat(2), Seat(1))[1].tile, FACE_DOWN_TILE);
                assert_eq!(
                    r.river_for(Seat(1), Seat(1))[1].tile,
                    tiles[1],
                    "the owner still sees it"
                );
                assert_views_leak_free(&r, "hide");
            }
            Some(Branch::ShadySeal) => {
                seal += 1;
                act(&mut r, 0, target_action(3));
                assert_eq!(r.ability[3].sealed_draws, 3);
            }
            other => panic!("unexpected branch {other:?}"),
        }
    }
    assert!(hide > 0 && seal > 0, "{hide} hide, {seal} seal");
}

#[test]
fn reversal_without_a_possible_branch_is_not_offered_and_costs_nothing() {
    let (mut r, _) = reversal_round(100);
    for s in 1..4 {
        r.mods.immune[s] = true;
    }
    assert!(uses(&r, 0).is_empty(), "no own river tile, nobody exposed");
    assert_eq!(r.ability[0].sp, 100);
    let (r, _) = reversal_round(50);
    assert!(uses(&r, 0).is_empty());
}

/// Filtered logs never show another seat the real id of a disguised river tile, and the
/// disguise id never equals a real tile id.
fn assert_events_leak_free(r: &Round, log: &[Event], label: &str) {
    for owner in 0..4u8 {
        for (tile, _) in &r.mods.disguise[owner as usize] {
            let in_river = r.rivers[owner as usize]
                .iter()
                .any(|t| t.tile == *tile && t.called_by.is_none());
            if !in_river {
                continue;
            }
            for v in (0..4u8).filter(|&v| v != owner) {
                for e in Game::events_for(Seat(v), log) {
                    let shown = match &e {
                        Event::Discarded { seat, tile, .. } if seat.0 == owner => Some(*tile),
                        Event::Disguised { seat, tile, .. } if seat.0 == owner => Some(*tile),
                        _ => None,
                    };
                    assert_ne!(shown, Some(*tile), "{label}: seat {v} reads {e:?}");
                    if let Some(id) = shown.filter(|id| id.0 >= crate::tile::DISGUISE_BASE) {
                        assert!(id.0 < 255, "{label}: disguise id in range");
                    }
                }
                let json = serde_json::to_string(&Game::events_for(Seat(v), log)).unwrap();
                assert!(!json.is_empty());
            }
        }
    }
}

// ---- 바롱 ----

#[test]
fn baron_disguise_never_reaches_other_seats_through_events_and_never_collides() {
    let (mut r, tiles) = baron_round(100);
    let real = tiles[0];
    let mut log = vec![Event::Discarded {
        seat: Seat(0),
        tile: real,
        tsumogiri: false,
        riichi: false,
        face_down: None,
    }];
    log.extend(act(&mut r, 0, pick_action(0)));
    let seven = kind("7z");
    log.extend(act(&mut r, 0, pick_action(seven.0)));
    let fake = TileId::disguised_as(seven);
    assert!(fake.0 >= 136 && fake.0 != FACE_DOWN_TILE.0, "dedicated id");
    assert_eq!(fake.kind(), seven);
    assert!(
        (0..136u8).all(|id| TileId(id) != fake),
        "no collision with a real tile"
    );
    assert!(log.iter().any(|e| matches!(e, Event::Disguised { .. })));
    for v in 1..4u8 {
        let filtered = Game::events_for(Seat(v), &log);
        assert!(matches!(
            filtered[0],
            Event::Discarded { tile, .. } if tile == fake
        ));
        assert!(filtered.iter().any(|e| matches!(
            e,
            Event::Disguised { tile, .. } if tile == &fake
        )));
        let json = serde_json::to_string(&filtered).unwrap();
        let view = serde_json::to_string(&r.river_for(Seat(v), Seat(0))).unwrap();
        for text in [json, view] {
            assert!(
                !text.contains(&format!("\"tile\":{}", real.0))
                    && !text.contains(&format!("\"tile\":{},", real.0)),
                "seat {v} sees the real id in {text}"
            );
        }
    }
    let own = Game::events_for(Seat(0), &log);
    assert!(matches!(own[0], Event::Discarded { tile, .. } if tile == real));
    assert_events_leak_free(&r, &log, "baron events");
}

fn baron_round(sp: u8) -> (Round, Vec<TileId>) {
    let (mut r, mut a) = fresh(["147m147p1347s1234z", IDLE, IDLE, IDLE], "9s1z2z3z4z5z", 0);
    r.test_arm([Some("바롱"), None, None, None], sp);
    let tiles = river_of(&mut r, &mut a, 0, &["3p", "5s"]);
    (r, tiles)
}

#[test]
fn baron_shows_every_opponent_the_same_other_tile_but_judges_the_real_one() {
    let (mut r, tiles) = baron_round(100);
    let ev = act(&mut r, 0, pick_action(0));
    assert!(ability_fired(&ev, Seat(0), "바롱"));
    assert_eq!(
        prompt_kind(&r, 0),
        Some(crate::view::PromptKind::BaronDisguise)
    );
    let options = r.legal_actions(Seat(0));
    assert_eq!(options.len(), 33, "every kind but the real one");
    assert!(!options.contains(&pick_action(tiles[0].kind().0)));
    let seven = kind("7z").0;
    act(&mut r, 0, pick_action(seven));
    assert_eq!(r.turn_seat(), Some(Seat(0)));
    let fake = TileId::disguised_as(TileKind(seven));
    for v in 1..4u8 {
        assert_eq!(
            r.river_for(Seat(v), Seat(0))[0].tile,
            fake,
            "the same disguise for everyone (B26)"
        );
        assert_eq!(r.river_for(Seat(v), Seat(0))[1].tile, tiles[1]);
    }
    assert_eq!(
        r.river_for(Seat(0), Seat(0))[0].tile,
        tiles[0],
        "she sees her own tile"
    );
    assert_eq!(r.rivers[0][0].tile, tiles[0], "judgement uses the real tile");
    assert_views_leak_free(&r, "baron");
}

#[test]
fn baron_condition_not_met_without_a_river_tile_or_a_full_gauge() {
    let (mut r, _) = baron_round(100);
    r.rivers[0].clear();
    assert!(uses(&r, 0).is_empty());
    let (r, _) = baron_round(50);
    assert!(uses(&r, 0).is_empty());
    assert!(r.mods.disguise[0].is_empty());
}

// ---- 리뉴아, 비비: choices ----

#[test]
fn rinyua_asks_which_winning_tile_becomes_the_ippatsu_draw() {
    let (mut r, _) = fresh([TENPAI, IDLE, IDLE, IDLE], "9s3p1z3p2z", 0);
    r.test_arm([Some("리뉴아"), None, None, None], 100);
    let nine = tile(&r, 0, "9s");
    act(&mut r, 0, Action::Riichi(nine));
    assert!(
        matches!(r.phase, Phase::Pick(_)),
        "she is asked before the next seat draws"
    );
    assert_eq!(
        prompt_kind(&r, 0),
        Some(crate::view::PromptKind::RinyuaDesignate)
    );
    let tiles = r.prompt_for(Seat(0)).expect("a prompt").tiles;
    assert_eq!(tiles.len(), 2, "both 3p are winning tiles");
    assert_eq!(r.legal_actions(Seat(0)), vec![pick_action(0), pick_action(1)]);
    assert!(r.legal_actions(Seat(1)).is_empty());
    act(&mut r, 0, pick_action(1));
    assert_eq!(
        r.mods.reserved[0],
        Some(tiles[1]),
        "the second one, not the bot default"
    );
    assert_eq!(r.turn_seat(), Some(Seat(1)), "play goes on");
    assert!(r.mods.yaku_han[0].contains(&(Yaku::Ippatsu, 4)));
}

#[test]
fn vivi_swap_is_offered_with_a_private_look_and_withdrawn_by_playing_on() {
    let mut r = vivi_start(TileId(4));
    let swap = pick_action(SWAP_CHOICE);
    assert!(has(&r, 0, swap));
    assert_eq!(prompt_kind(&r, 0), Some(crate::view::PromptKind::ViviSwap));
    assert_eq!(
        r.prompt_for(Seat(0)).unwrap().tiles,
        vec![TileId(124), TileId(4)]
    );
    assert_eq!(
        r.private_notes_for(Seat(0)),
        vec![crate::ability::PrivateNote::NextIndicator { tile: TileId(4) }]
    );
    for s in 1..4u8 {
        assert!(r.private_notes_for(Seat(s)).is_empty());
        assert!(r.prompt_for(Seat(s)).is_none());
        assert!(
            !shown_tiles(&r, Seat(s)).contains(&TileId(4)),
            "the hidden slot stays hidden"
        );
    }
    let before = r.wall.dora_indicators()[0];
    let d = drawn(&r);
    act(&mut r, 0, Action::Discard(d));
    assert_eq!(r.wall.dora_indicators()[0], before, "declined by playing on");
    assert!(!r.mods.vivi_open[0]);
}

// ---- 란, 스패럿, 아네트, 롤렛: public marks and private facts (B28) ----

#[test]
fn ran_and_sparat_marks_are_public() {
    let (r, _) = ran_start([25_000_000, 30_000_000, 20_000_000, 24_000_000]);
    assert_eq!(
        r.visible_effects(),
        vec![crate::ability::VisibleEffect::Mark {
            owner: Seat(0),
            target: Seat(2),
            kind: crate::ability::MarkKind::Wolf
        }]
    );
    let (mut r, _) = prepared([IDLE; 4], "9s1z2z3z", 0);
    r.test_arm([Some("스패럿"), None, None, None], 100);
    r.scores = [25_000_000, 30_000_000, 20_000_000, 24_000_000];
    r.start_draw(Seat(0));
    assert_eq!(
        r.visible_effects(),
        vec![crate::ability::VisibleEffect::Mark {
            owner: Seat(0),
            target: Seat(1),
            kind: crate::ability::MarkKind::Pirate
        }]
    );
}

#[test]
fn anette_prediction_is_private_and_not_in_the_public_event() {
    let (mut r, _) = fresh([IDLE; 4], SHORT, 0);
    r.test_arm([Some("아네트"), None, None, None], 100);
    r.open_prediction(Seat(0));
    let ev = act(&mut r, 0, target_action(2));
    assert!(
        ev.iter()
            .all(|e| !matches!(e, Event::AbilityUsed { target: Some(_), .. }))
    );
    assert_eq!(
        r.private_notes_for(Seat(0)),
        vec![crate::ability::PrivateNote::Prediction { seat: Seat(2) }]
    );
    for s in 1..4u8 {
        assert!(r.private_notes_for(Seat(s)).is_empty(), "seat {s}");
    }
    assert!(r.visible_effects().is_empty());
    assert!(
        !format!("{ev:?}").contains("Seat(2)"),
        "the log never names the pick"
    );
}

#[test]
fn roulette_hidden_riichi_shows_nothing_to_other_seats() {
    let (mut r, _) = fresh([IDLE; 4], SHORT, 0);
    r.test_arm([Some("롤렛"), None, None, None], 100);
    r.apply_effect(Seat(0), Effect::HiddenRiichi);
    assert_eq!(
        r.private_notes_for(Seat(0)),
        vec![crate::ability::PrivateNote::HiddenRiichi]
    );
    for s in 1..4u8 {
        assert!(r.private_notes_for(Seat(s)).is_empty());
    }
    assert!(!r.in_riichi(Seat(0)), "the public riichi flag stays off");
    assert!(r.visible_effects().is_empty());
}

/// Decision (user-confirmed 2026-11-20): a face-down discard from 셰이디(역전) stays hidden from
/// the other seats for the rest of the round, however many turns pass; the owner sees it.
#[test]
fn reversal_face_down_discard_stays_hidden_until_the_round_ends() {
    let (mut r, _) = fresh([IDLE, IDLE9, IDLE, IDLE], SHORT, 0);
    let discard = tile(&r, 1, "9s");
    r.rivers[1].push(river_tile(discard));
    r.rivers[1][0].face_down = Some(true);
    r.test_arm([Some("셰이디(역전)"), None, None, None], 0);
    for step in 0..12 {
        if r.outcome.is_some() {
            break;
        }
        let Some((seat, actions)) = (0..4u8)
            .map(|s| (s, r.legal_actions(Seat(s))))
            .find(|(_, a)| !a.is_empty())
        else {
            break;
        };
        let pick = actions
            .iter()
            .copied()
            .find(|a| matches!(a, Action::Discard(_) | Action::Pass))
            .unwrap_or(actions[0]);
        r.apply(Seat(seat), pick).expect("legal");
        for v in [0u8, 2, 3] {
            assert_eq!(
                r.river_for(Seat(v), Seat(1))[0].tile,
                FACE_DOWN_TILE,
                "step {step}: seat {v} still sees it face down"
            );
        }
        assert_eq!(r.river_for(Seat(1), Seat(1))[0].tile, discard);
    }
}

#[test]
fn espie_face_down_discard_shows_no_real_id_to_others() {
    let (mut r, _) = fresh([IDLE9, HAKU, IDLE, IDLE], SHORT, 0);
    r.test_arm([Some("에스피"), None, None, None], 100);
    let discard = tile(&r, 0, "9s");
    act(&mut r, 0, Action::Discard(discard));
    for v in 1..4u8 {
        assert!(!shown_tiles(&r, Seat(v)).contains(&discard), "seat {v}");
    }
    assert!(shown_tiles(&r, Seat(0)).contains(&discard), "the owner knows");
    assert_views_leak_free(&r, "espie");
}

#[test]
fn spiky_maid_cleared_river_is_hidden_from_other_seats_only() {
    let (mut r, mut a) = fresh([HAKU, IDLE, IDLE, IDLE], "8s9s7s6s", 0);
    r.test_arm([Some("스피키(메이드)"), None, None, None], 100);
    let kept = river_of(&mut r, &mut a, 0, &["9s"]);
    r.rivers[0][0].called_by = Some(Seat(2));
    let gone = river_of(&mut r, &mut a, 0, &["2m"]);
    act(&mut r, 0, use_plain());
    for v in 0..4u8 {
        let shown: Vec<TileId> = r
            .river_for(Seat(v), Seat(0))
            .iter()
            .map(|t| t.tile)
            .collect();
        if v == 0 {
            assert!(shown.contains(&gone[0]), "the owner still sees their river");
        } else {
            assert!(!shown.contains(&gone[0]), "seat {v}");
        }
        assert!(shown.contains(&kept[0]), "the called history stays");
    }
}

// ---- 페스타, 앨리스: branches are public (B22) ----

#[test]
fn festa_and_alice_branches_are_announced_and_match_their_effects() {
    let mut seen = [false; 6];
    for seed in 0..60u64 {
        let (mut r, _) = fresh([IDLE; 4], SHORT, 0);
        r.test_arm([Some("페스타"), None, None, None], 100);
        r.reseed_ability(seed.into(), 0);
        r.apply_effect(Seat(0), Effect::Spotlight);
        let ev = std::mem::take(&mut r.queued);
        match ev.as_slice() {
            [
                Event::BranchDrawn {
                    seat: Seat(0),
                    branch: Branch::SpotlightRed,
                },
            ] => {
                assert_eq!(r.mods.reduce_han[0], 2);
                seen[0] = true;
            }
            [
                Event::BranchDrawn {
                    seat: Seat(0),
                    branch: Branch::SpotlightGreen,
                },
            ] => {
                assert_eq!(r.mods.bonus_han[0], 2);
                seen[1] = true;
            }
            [
                Event::BranchDrawn {
                    seat: Seat(0),
                    branch: Branch::SpotlightBlue,
                },
            ] => {
                assert_eq!(r.ippatsu_grace[0], 1);
                seen[2] = true;
            }
            other => panic!("unexpected {other:?}"),
        }
        let (mut r, _) = fresh([IDLE; 4], SHORT, 0);
        r.test_arm([Some("앨리스"), None, None, None], 100);
        r.reseed_ability(seed.into(), 0);
        r.apply_effect(Seat(0), Effect::Fortune);
        let ev = std::mem::take(&mut r.queued);
        match ev.as_slice() {
            [
                Event::BranchDrawn {
                    branch: Branch::FortuneUmbrella,
                    ..
                },
            ] => {
                assert_eq!(r.mods.reduce_han[0], 1);
                seen[3] = true;
            }
            [
                Event::BranchDrawn {
                    branch: Branch::FortuneEmbers,
                    ..
                },
            ] => {
                assert_eq!(r.mods.bonus_han[0], 1);
                seen[4] = true;
            }
            [
                Event::BranchDrawn {
                    branch: Branch::FortuneScratch,
                    ..
                },
            ] => {
                assert!(r.mods.extra_ron_han.contains(&1));
                seen[5] = true;
            }
            other => panic!("unexpected {other:?}"),
        }
    }
    assert!(seen.iter().all(|s| *s), "{seen:?}");
}

// ---- prompts ----

#[test]
fn prompts_name_the_choice_for_wall_picks_and_exchanges() {
    let (r, _) = bella_round(6);
    assert_eq!(
        prompt_kind(&r, 0),
        Some(crate::view::PromptKind::RiverExchange)
    );
    assert!(prompt_kind(&r, 1).is_none());
    let (mut r, _) = fresh([IDLE; 4], "9s1z2z3z4z5z", 0);
    r.test_arm([Some("비비(신성)"), None, None, None], 0);
    r.mods.choice_every[0] = (2, 1);
    let d = drawn(&r);
    act(&mut r, 0, Action::Discard(d));
    for s in 1..4u8 {
        let d = drawn(&r);
        act(&mut r, s, Action::Discard(d));
    }
    assert_eq!(
        prompt_kind(&r, 0),
        Some(crate::view::PromptKind::WallChoice)
    );
    assert_eq!(r.prompt_for(Seat(0)).unwrap().tiles.len(), 2);
    assert!(prompt_kind(&r, 1).is_none());
}

// ---- property: views never leak and tiles are conserved ----

#[test]
fn random_play_with_view_abilities_keeps_views_leak_free() {
    use rand::SeedableRng;
    let names = [
        "리스티",
        "오팔",
        "셰이디",
        "셰이디(역전)",
        "바롱",
        "에스피",
        "스피키(메이드)",
        "롤렛",
        "아네트",
        "란",
        "스패럿",
        "벨라",
        "비비",
        "리뉴아",
        "페스타",
        "앨리스",
    ];
    let mut used = 0;
    for seed in 0..50u64 {
        let mut rng = ChaCha20Rng::seed_from_u64(1000 + seed);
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
        }
        let (mut r, _) = Round::new(
            rules,
            wall,
            Seat(0),
            TileKind(27),
            0,
            [consts::START_SCORE; 4],
            0,
            &apostles,
            states,
            &gs,
            0,
        );
        let mut log: Vec<Event> = Vec::new();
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
            let special: Vec<_> = actions
                .iter()
                .filter(|a| matches!(a, Action::UseAbility { .. } | Action::RiverExchange { .. }))
                .collect();
            let pick = if !special.is_empty() && rng.random_range(0..2u8) == 0 {
                *special[rng.random_range(0..special.len())]
            } else {
                actions[rng.random_range(0..actions.len())]
            };
            if matches!(pick, Action::UseAbility { .. } | Action::RiverExchange { .. }) {
                used += 1;
            }
            log.extend(r.apply(Seat(seat), pick).expect("a legal action"));
            let label = format!("seed {seed} step {step} {pick:?}");
            assert_all_tiles_once(&r, &label);
            assert_views_leak_free(&r, &label);
            assert_events_leak_free(&r, &log, &label);
        }
    }
    assert!(used > 50, "abilities were exercised ({used} uses)");
}
