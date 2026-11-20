// v2 actives: usable, then not usable (A8: nothing offered, nothing spent).

const TENP: &str = "123m456m789m12p55s";

fn untouched(r: &Round) {
    assert_eq!((r.ability[0].sp, r.ability[0].uses_left.map(|u| u > 0)), (100, Some(true)));
}

fn riichi_turn(name: &str, riichi: bool) -> (Round, Alloc) {
    v2_round(
        [TENP, IDLE, IDLE, IDLE],
        "7z2z3z4z5z6z",
        0,
        [Some(name), None, None, None],
        100,
        move |r, _| r.riichi[0] = riichi,
    )
}

fn spent(r: &Round, left: u8) {
    assert_eq!((r.ability[0].sp, r.ability[0].uses_left), (0, Some(left)));
}

#[test]
fn joan_active_usable_and_not() {
    let hand = "123m123p456s789s1z";
    let (mut r, _) = v2_turn(hand, "5z9m1s2z3z", "죠안");
    assert!(has(&r, 0, USE));
    let want = r.wall.peek_front(4)[1];
    let ev = act(&mut r, 0, USE);
    assert!(ability_fired(&ev, Seat(0), "죠안"));
    assert_eq!(r.mods.reserved[0], Some(want));
    spent(&r, 1);
    // The wanted tile is not in the next three: still offered, spends, changes nothing.
    let (mut r, _) = v2_turn(hand, "5z9m4s2z3z", "죠안");
    assert!(has(&r, 0, USE));
    let ev = act(&mut r, 0, USE);
    assert!(ability_fired(&ev, Seat(0), "죠안"));
    assert_eq!(r.mods.reserved[0], None);
    spent(&r, 1);
    // Hand condition missing (no two same-number bodies): not offered.
    let (r, _) = v2_turn(IDLE, "5z9m1s2z3z", "죠안");
    assert!(!has(&r, 0, USE));
    untouched(&r);
}

#[test]
fn ner_active_usable_and_not() {
    let (mut r, _) = v2_turn("11m47m147p147s123z", "2m3m4m5m6m7m", "네르(빡침)");
    assert!(has(&r, 0, USE));
    act(&mut r, 0, USE);
    assert_eq!(r.mods.odds[0][0].left, 5);
    spent(&r, 1);
    let (r, _) = v2_turn(IDLE, "2m3m4m5m6m7m", "네르(빡침)");
    assert!(!has(&r, 0, USE));
    untouched(&r);
}

#[test]
fn erpin_active_usable_and_not() {
    let (mut r, _) = v2_turn("123456m147p1234z", "7z2z3z4z5z6z", "에르핀(왕도)");
    assert!(has(&r, 0, USE));
    act(&mut r, 0, USE);
    assert_eq!(r.mods.odds[0][0].left, 3);
    spent(&r, 0);
    let (r, _) = v2_turn(IDLE, "7z2z3z4z5z6z", "에르핀(왕도)");
    assert!(!has(&r, 0, USE));
    untouched(&r);
}

#[test]
fn epica_active_usable_and_not() {
    let (mut r, _) = v2_turn(TENP, "7z2z3z4z5z6z", "에피카");
    assert!(has(&r, 0, USE));
    act(&mut r, 0, USE);
    assert_eq!(r.mods.odds[0][0].left, 3);
    spent(&r, 0);
    let (r, _) = v2_turn(IDLE, "7z2z3z4z5z6z", "에피카");
    assert!(!has(&r, 0, USE));
    untouched(&r);
}

#[test]
fn ran_active_usable_and_not() {
    let (mut r, _) = v2_turn(IDLE, "1m2m3m4m5m6m", "란");
    assert!(has(&r, 0, USE));
    act(&mut r, 0, USE);
    assert_eq!(r.mods.wall_choice[0], Some(2));
    spent(&r, 1);
    let (r, _) = v2_turn(IDLE, "1m2m3m4m", "란");
    assert!(!has(&r, 0, USE));
    untouched(&r);
}

#[test]
fn diana_old_active_usable_and_not() {
    let melds = |r: &mut Round, a: &mut Alloc| r.melds[0].push(pon_meld(a, "1z", 1));
    let (mut r, _) = v2_round(
        ["147m147p147s2z", IDLE, IDLE, IDLE],
        "7z2z3z4z5z6z",
        0,
        [Some("디아나(왕년)"), None, None, None],
        100,
        melds,
    );
    assert!(has(&r, 0, USE));
    act(&mut r, 0, USE);
    assert!(r.mods.diana_call_lock[0]);
    spent(&r, 0);
    assert_eq!(r.mods.bonus_han[0], 0, "the active adds no han");
    let (r, _) = v2_turn(IDLE, "7z2z3z4z5z6z", "디아나(왕년)");
    assert!(!has(&r, 0, USE));
    untouched(&r);
}

#[test]
fn tig_hero_active_usable_and_not() {
    let two = |r: &mut Round, a: &mut Alloc| {
        r.melds[0].push(pon_meld(a, "1z", 1));
        r.melds[0].push(pon_meld(a, "2z", 1));
    };
    let hand = "147m147p1s";
    let (mut r, _) = v2_round([hand, IDLE, IDLE, IDLE], "7z2z3z4z5z6z", 0, [Some("티그(영웅)"), None, None, None], 100, two);
    let target = Action::UseAbility { target: Some(Seat(1)), choice: None };
    assert!(has(&r, 0, target));
    act(&mut r, 0, target);
    assert_eq!(r.mods.odds[0][0].drawer, Seat(1));
    spent(&r, 0);
    let one = |r: &mut Round, a: &mut Alloc| r.melds[0].push(pon_meld(a, "1z", 1));
    let (r, _) = v2_round(["147m147p147s2z", IDLE, IDLE, IDLE], "7z2z3z4z5z6z", 0, [Some("티그(영웅)"), None, None, None], 100, one);
    assert!(use_actions_of(&r, 0).is_empty());
    untouched(&r);
}

#[test]
fn uros_active_usable_and_not() {
    let (mut r, _) = v2_turn(IDLE, "7z2z3z4z", "우로스");
    assert!(has(&r, 0, USE));
    act(&mut r, 0, USE);
    assert!(r.mods.protected_targets[0][1]);
    spent(&r, 0);
    let (r, _) = v2_round([IDLE, IDLE, IDLE, IDLE], "7z2z3z4z", 0, [Some("우로스"), None, None, None], 100, |r, _| {
        r.mods.immune = [false, true, true, true];
    });
    assert!(!has(&r, 0, USE));
    untouched(&r);
}

#[test]
fn ide_active_moves_as_many_tiles_as_needed() {
    // remaining after her draw: 5 -> 1 tile, 6 -> 2 tiles, 7 -> 3 tiles; each leaves a multiple of 4.
    for (live, moved) in [("1m2m3m4m5m6m", 1usize), ("1m2m3m4m5m6m7m", 2), ("1m2m3m4m5m6m7m8m", 3)] {
        let (mut r, _) = v2_turn(IDLE, live, "이드");
        let before = r.wall.remaining();
        assert!(has(&r, 0, USE), "{live}");
        act(&mut r, 0, USE);
        assert_eq!(r.wall.remaining(), before - moved);
        assert_eq!(r.wall.remaining() % 4, 0, "the haitei tile is hers");
        spent(&r, 0);
    }
    // 8 left: already hers, nothing to move. 9 left: more than 8, not offered.
    for live in ["1m2m3m4m5m6m7m8m9m", "1m2m3m4m5m6m7m8m9m1p"] {
        let (r, _) = v2_turn(IDLE, live, "이드");
        assert!(!has(&r, 0, USE), "{live}");
        untouched(&r);
    }
}

#[test]
fn rinyua_active_comes_with_the_riichi_declaration() {
    let (mut r, _) = riichi_turn("리뉴아", false);
    let d = drawn(&r);
    assert!(has(&r, 0, Action::Riichi(d)));
    assert!(has(&r, 0, Action::RiichiAbility(d)));
    assert!(!has(&r, 0, USE), "not a stand-alone button");
    let ev = act(&mut r, 0, Action::RiichiAbility(d));
    assert!(ability_fired(&ev, Seat(0), "리뉴아"));
    assert!(r.riichi[0] || matches!(r.phase, Phase::Pending(_)));
    spent(&r, 0);
    assert!(r.mods.rinyua_targets[0][1], "opponents cannot call for a go-around");
    let (r, _) = v2_round([TENP, IDLE, IDLE, IDLE], "7z2z", 0, [Some("리뉴아"), None, None, None], 50, |_, _| {});
    let d = drawn(&r);
    assert!(has(&r, 0, Action::Riichi(d)) && !has(&r, 0, Action::RiichiAbility(d)));
}

#[test]
fn ui_active_usable_and_not() {
    let (mut r, _) = v2_turn("123456m147p1234z", "7z2z3z4z5z6z", "우이");
    assert!(has(&r, 0, USE));
    act(&mut r, 0, USE);
    assert!(r.mods.odds[0].iter().any(|e| e.goal == OddsGoal::Suit(crate::tile::Suit::Man)));
    spent(&r, 1);
    let (r, _) = v2_turn(IDLE, "7z2z3z4z5z6z", "우이");
    assert!(!has(&r, 0, USE));
    untouched(&r);
}

#[test]
fn ui_memory_active_usable_and_not() {
    let hand = "123456m147p1234z";
    let (mut r, _) = v2_turn(hand, "1p2p3p4p5p", "우이(기억)");
    r.wall.set_rinshan(vec![TileId(0), TileId(40), TileId(80), TileId(84)]);
    assert!(has(&r, 0, USE));
    act(&mut r, 0, USE);
    assert_eq!(r.wall.peek_front(4)[3].kind().suit(), Some(crate::tile::Suit::Man));
    spent(&r, 2);
    // No man tile in the open dead wall: still offered, spends, nothing changes.
    let (mut r, _) = v2_turn(hand, "1p2p3p4p5p", "우이(기억)");
    r.wall.set_rinshan(vec![TileId(40), TileId(80), TileId(84), TileId(88)]);
    let next = r.wall.peek_front(4)[3];
    assert!(has(&r, 0, USE));
    act(&mut r, 0, USE);
    assert_eq!(r.wall.peek_front(4)[3], next);
    spent(&r, 2);
    let (r, _) = v2_turn(IDLE, "1p2p3p4p5p", "우이(기억)");
    assert!(!has(&r, 0, USE));
    untouched(&r);
}

#[test]
fn legal_actions_do_not_depend_on_hidden_wall_contents() {
    // Same hand, different hidden walls (and dead wall): the offered actions are identical.
    let cases = [("죠안", "123m123p456s789s1z"), ("우이(기억)", "123456m147p1234z")];
    for (name, hand) in cases {
        let offers = |live: &str, rinshan: Vec<TileId>| {
            let (mut r, _) = v2_turn(hand, live, name);
            r.wall.set_rinshan(rinshan);
            r.legal_actions(Seat(0))
        };
        let a = offers("5z9m1s2z3z", vec![TileId(0), TileId(40), TileId(80), TileId(84)]);
        let b = offers("5z9m4s2z3z", vec![TileId(40), TileId(80), TileId(84), TileId(88)]);
        assert!(a.contains(&USE), "{name}");
        assert_eq!(a, b, "{name}: actions leak the wall");
    }
}

#[test]
fn sion_active_usable_and_not_and_erased_tile_still_counts_for_furiten() {
    let rivered = |n: usize| {
        move |r: &mut Round, a: &mut Alloc| {
            for k in ["3p", "2m", "5m", "8m"].iter().take(n) {
                let t = a.take(kind(k));
                r.rivers[0].push(river_tile(t));
            }
        }
    };
    let (mut r, _) = v2_round([TENP, IDLE, IDLE, IDLE], "7z2z3z4z5z6z", 0, [Some("시온 더 다크불릿"), None, None, None], 100, rivered(4));
    let tile = r.rivers[0][0].tile;
    let load = Action::UseAbility { target: None, choice: Some(0) };
    assert!(has(&r, 0, load));
    act(&mut r, 0, load);
    assert_eq!(r.rivers[0].len(), 3, "erased from the displayed river");
    assert_eq!(r.mods.fetched[0], Some(tile));
    spent(&r, 2);
    assert!(r.is_furiten(Seat(0)), "R5: 3p (a wait of TENP) still counts");
    let (r, _) = v2_round([TENP, IDLE, IDLE, IDLE], "7z2z3z4z5z6z", 0, [Some("시온 더 다크불릿"), None, None, None], 100, rivered(3));
    assert!(use_actions_of(&r, 0).is_empty());
    untouched(&r);
}

#[test]
fn bella_active_usable_and_not() {
    let setup = |n: usize| {
        move |r: &mut Round, a: &mut Alloc| {
            for (i, k) in ["2m", "5m", "8m", "2p", "5p", "8p"].iter().take(n).enumerate() {
                let t = a.take(kind(k));
                r.rivers[1 + i % 3].push(river_tile(t));
            }
        }
    };
    let hand = "147m1347p14s1234z";
    let (r, _) = v2_round([hand, IDLE, IDLE, IDLE], "9s5z6z7z1z2z", 0, [Some("벨라"), None, None, None], 100, setup(6));
    assert!(!exchanges(&r, 0).is_empty());
    let (r, _) = v2_round([hand, IDLE, IDLE, IDLE], "9s5z6z7z1z2z", 0, [Some("벨라"), None, None, None], 100, setup(5));
    assert!(exchanges(&r, 0).is_empty());
    untouched(&r);
}

#[test]
fn vivi_active_usable_and_not_and_the_view_is_private() {
    let (mut r, _) = v2_turn(IDLE, "7z2z3z4z", "비비");
    assert!(has(&r, 0, USE));
    act(&mut r, 0, USE);
    assert!(r.mods.disable_dora[2], "the seat across scores no dora");
    assert!(r.mods.vivi_open[0]);
    spent(&r, 0);
    assert!(
        r.private_notes_for(Seat(0))
            .iter()
            .any(|n| matches!(n, PrivateNote::NextIndicator { .. }))
    );
    for s in 1..4 {
        assert!(r.private_notes_for(Seat(s)).is_empty(), "the dead-wall slot leaks to seat {s}");
    }
    let (r, _) = v2_round([IDLE, IDLE, IDLE, IDLE], "7z2z3z4z", 0, [Some("비비"), None, None, None], 100, |r, _| {
        for _ in 0..4 {
            r.wall.reveal_kan_dora();
        }
    });
    assert!(!has(&r, 0, USE));
    untouched(&r);
}

#[test]
fn sylvia_active_usable_and_not() {
    let (mut r, _) = v2_turn(IDLE, "7z2z3z4z", "실비아");
    assert!(has(&r, 0, USE));
    let shown = r.wall.dora_indicators().len();
    act(&mut r, 0, USE);
    assert_eq!(r.wall.dora_indicators().len(), shown + 1);
    assert_eq!(r.mods.silver.len(), 1);
    spent(&r, 1);
    // The second use adds its own slot.
    r.ability[0].sp = 100;
    assert!(has(&r, 0, USE));
    act(&mut r, 0, USE);
    assert_eq!(r.wall.dora_indicators().len(), shown + 2);
    assert_eq!(r.mods.silver.len(), 2);
    assert_ne!(r.mods.silver[0].0, r.mods.silver[1].0);
    spent(&r, 0);
    let (r, _) = v2_round([IDLE, IDLE, IDLE, IDLE], "7z2z3z4z", 0, [Some("실비아"), None, None, None], 100, |r, _| {
        for _ in 0..4 {
            r.wall.reveal_kan_dora();
        }
    });
    assert!(!has(&r, 0, USE));
    untouched(&r);
}

#[test]
fn aya_active_usable_and_not() {
    let (mut r, _) = riichi_turn("아야", true);
    assert!(has(&r, 0, USE));
    act(&mut r, 0, USE);
    assert_eq!(r.mods.freeze_until[0], r.draws[0] + 5);
    assert!(r.mods.frozen_waits[0].contains(&kind("3p")), "the waits of the 13 tiles, not of 14");
    spent(&r, 1);
    let (r, _) = riichi_turn("아야", false);
    assert!(!has(&r, 0, USE));
    untouched(&r);
}

#[test]
fn aya_frozen_tile_still_allows_tsumo() {
    // R6: seat 1 (Aya) froze 3p for seat 0. Seat 0 draws 3p: only that discard, but tsumo stays.
    let freeze = |r: &mut Round, _: &mut Alloc| {
        r.mods.frozen_waits[1] = vec![kind("3p")];
        r.mods.freeze_until[1] = 10;
        r.mods.freeze_targets[1][0] = true;
    };
    let (r, _) = v2_round([TENP, IDLE, IDLE, IDLE], "3p2z", 0, [None, Some("아야"), None, None], 0, freeze);
    let d = drawn(&r);
    let acts = r.legal_actions(Seat(0));
    assert!(acts.contains(&Action::Tsumo));
    assert!(acts.contains(&Action::Discard(d)));
    assert_eq!(acts.len(), 2);
    // A v1 Aya keeps the old rule: no tsumo on the frozen tile.
    let (mut r, _) = v2_round([TENP, IDLE, IDLE, IDLE], "3p2z", 0, [None, Some("아야"), None, None], 0, |r, a| freeze(r, a));
    r.v2[1] = false;
    assert!(!r.legal_actions(Seat(0)).contains(&Action::Tsumo));
}

#[test]
fn yomi_active_usable_and_not_and_face_down_discard_does_not_leak() {
    let (mut r, _) = riichi_turn("요미", true);
    assert!(has(&r, 0, USE));
    act(&mut r, 0, USE);
    assert_eq!(r.mods.wall_choice[0], Some(3));
    assert!(r.mods.hide_discards[0]);
    spent(&r, 1);
    let d = drawn(&r);
    act(&mut r, 0, Action::Discard(d));
    let seen = r.river_for(Seat(1), Seat(0));
    assert_eq!(seen.last().map(|t| t.tile), Some(FACE_DOWN_TILE), "others see a face-down tile");
    assert_eq!(r.river_for(Seat(0), Seat(0)).last().map(|t| t.tile), Some(d));
    let (r, _) = riichi_turn("요미", false);
    assert!(!has(&r, 0, USE));
    untouched(&r);
}

#[test]
fn vivi_holy_active_usable_and_not() {
    let (mut r, _) = riichi_turn("비비(신성)", true);
    assert!(has(&r, 0, USE));
    let d = r.draws[0];
    act(&mut r, 0, USE);
    assert!(r.mods.immune[0]);
    assert_eq!(r.mods.immune_until[0], Some(d + 3));
    assert_eq!(r.mods.choice_every[0], (2, 3));
    spent(&r, 0);
    let (r, _) = riichi_turn("비비(신성)", false);
    assert!(!has(&r, 0, USE));
    untouched(&r);
}

#[test]
fn daya_pureshine_active_usable_and_not() {
    let (mut r, _) = v2_turn(IDLE, "7z2z3z4z", "다야(퓨어샤인)");
    assert!(has(&r, 0, USE));
    act(&mut r, 0, USE);
    assert!(r.mods.odds[0].iter().any(|e| e.goal == OddsGoal::Kind(kind("5z")) && e.left == 3));
    spent(&r, 1);
    let (r, _) = v2_turn("5555z147m147p123z", "7z2z3z4z", "다야(퓨어샤인)");
    assert!(!has(&r, 0, USE));
    untouched(&r);
}
