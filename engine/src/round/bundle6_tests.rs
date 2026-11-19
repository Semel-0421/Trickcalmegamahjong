// Task 5 follow-up (벨라 river exchange, 이드 dead wall) and Task 6 (views, choices).

fn exchanges(r: &Round, seat: u8) -> Vec<Action> {
    r.legal_actions(Seat(seat))
        .into_iter()
        .filter(|a| matches!(a, Action::RiverExchange { .. }))
        .collect()
}

/// Every tile held in hands, melds, rivers and the live wall, sorted.
fn play_tiles(r: &Round) -> Vec<TileId> {
    let mut all: Vec<TileId> = r.wall.peek_front(500);
    for i in 0..4 {
        all.extend(r.hands[i].iter().copied());
        all.extend(r.melds[i].iter().flat_map(|m| m.tiles().iter().copied()));
        all.extend(
            r.rivers[i]
                .iter()
                .filter(|t| t.called_by.is_none())
                .map(|t| t.tile),
        );
    }
    all.sort();
    all
}

/// Seat 0 (Bella, full gauge) holds 14 tiles. The opponents' rivers hold `river` tiles in
/// all: seat 1 gets the first, seat 2 the next, and so on in turn.
fn bella_round(river: usize) -> (Round, Alloc) {
    let (mut r, mut a) = fresh(
        ["147m1347p14s1234z", TENPAI, "147m147p147s1123z", IDLE],
        "9s5z6z7z1z2z",
        0,
    );
    no_dora(&mut r);
    r.test_arm([Some("벨라"), None, None, None], 100);
    let kinds = ["2m", "5m", "8m", "2p", "5p", "8p", "2s", "5s"];
    for (n, k) in kinds.iter().enumerate().take(river) {
        let seat = 1 + n % 3;
        let tile = a.take(kind(k));
        r.rivers[seat].push(river_tile(tile));
    }
    (r, a)
}

#[test]
fn bella_condition_met_trades_a_river_tile_and_ends_her_turn() {
    let (mut r, _) = bella_round(6);
    assert_eq!(r.hands[0].len(), 14);
    let take = r.rivers[1][1].tile;
    let give = tile(&r, 0, "1z");
    let action = Action::RiverExchange {
        from: Seat(1),
        take,
        give,
    };
    assert!(has(&r, 0, action));
    let before = play_tiles(&r);
    let ev = act(&mut r, 0, action);
    assert!(ability_fired(&ev, Seat(0), "벨라"));
    assert!(ev.contains(&Event::RiverExchanged {
        seat: Seat(0),
        from: Seat(1),
        index: 1,
        taken: take,
        placed: give,
    }));
    // Hand sizes: 13 now, 14 again after the trade tile arrives. Tiles are conserved.
    assert_eq!(r.hands[0].len(), 13);
    assert_eq!(play_tiles(&r), before);
    assert_eq!(
        r.rivers[1][1].tile, give,
        "placed at the taken tile's position"
    );
    assert!(r.rivers[1].iter().all(|t| t.tile != take));
    assert_eq!(r.rivers[1].len(), 2, "river length unchanged");
    // No discard of her own, no ron or call on the placed tile: seat 1 simply draws.
    assert_eq!(r.turn_seat(), Some(Seat(1)));
    for s in 0..4u8 {
        assert!(!has(&r, s, Action::Pass) && !has(&r, s, Action::Ron));
        assert!(!r.legal_actions(Seat(s)).iter().any(|a| matches!(
            a,
            Action::Pon(_) | Action::Chi(_) | Action::Daiminkan
        )));
    }
    assert_eq!((r.ability[0].sp, r.ability[0].uses_left), (0, Some(0)));
    assert!(exchanges(&r, 0).is_empty());
    // Her next draw is the taken tile, not the wall front.
    assert_eq!(r.mods.reserved[0], Some(take));
    for s in 1..4u8 {
        let d = drawn(&r);
        act(&mut r, s, Action::Discard(d));
    }
    assert_eq!(r.turn_seat(), Some(Seat(0)));
    assert_eq!(drawn(&r), take);
    assert_eq!(r.hands[0].len(), 14);
}

#[test]
fn bella_condition_not_met_offers_nothing_and_costs_nothing() {
    let (r, _) = bella_round(5);
    assert!(exchanges(&r, 0).is_empty());
    assert_eq!((r.ability[0].sp, r.ability[0].uses_left), (100, Some(1)));
    // Her own river does not count towards the six.
    let (mut r, mut a) = bella_round(5);
    r.rivers[0].push(river_tile(a.take(kind("8s"))));
    assert!(exchanges(&r, 0).is_empty());
    // Tiles an opponent's call took do not count either.
    let (mut r, _) = bella_round(6);
    r.rivers[1][0].called_by = Some(Seat(2));
    assert!(exchanges(&r, 0).is_empty());
    // A short gauge cannot use it.
    let (mut r, _) = bella_round(6);
    r.ability[0].sp = 50;
    assert!(exchanges(&r, 0).is_empty());
}

#[test]
fn bella_placed_tile_counts_for_the_opponents_furiten_only() {
    let (mut r, _) = bella_round(6);
    assert!(!r.is_furiten(Seat(1)));
    let take = r.rivers[1][0].tile;
    // Seat 1 waits on 3p; hand 0 holds 3p. Trade it in.
    let give = tile(&r, 0, "3p");
    act(
        &mut r,
        0,
        Action::RiverExchange {
            from: Seat(1),
            take,
            give,
        },
    );
    assert!(!has(&r, 1, Action::Ron) && !has(&r, 1, Action::Pass));
    // Back to 13 tiles after the draw is thrown away: the placed 3p makes seat 1 furiten.
    let d = drawn(&r);
    act(&mut r, 1, Action::Discard(d));
    assert!(r.is_furiten(Seat(1)), "the placed 3p is in seat 1's river");
    assert!(r.rivers[1].iter().all(|t| t.tile != take));
}

#[test]
fn bella_riichi_hand_can_only_give_the_drawn_tile() {
    let (mut r, _) = bella_round(6);
    r.riichi[0] = true;
    let drawn_tile = drawn(&r);
    let list = exchanges(&r, 0);
    assert!(!list.is_empty());
    assert!(
        list.iter()
            .all(|a| matches!(a, Action::RiverExchange { give, .. } if *give == drawn_tile))
    );
}

#[test]
fn bella_cannot_take_face_down_tiles_or_from_an_immune_seat() {
    let (mut r, _) = bella_round(6);
    let hidden = r.rivers[1][0].tile;
    r.rivers[1][0].face_down = Some(true);
    assert!(exchanges(&r, 0).iter().all(
        |a| !matches!(a, Action::RiverExchange { take, .. } if *take == hidden)
    ));
    assert!(!exchanges(&r, 0).is_empty());
    let (mut r, _) = bella_round(6);
    r.mods.immune[1] = true;
    assert!(
        exchanges(&r, 0)
            .iter()
            .all(|a| !matches!(a, Action::RiverExchange { from: Seat(1), .. }))
    );
}

#[test]
fn bella_nullified_use_spends_and_leaves_the_turn_open() {
    let (mut r, _) = bella_round(6);
    r.ability[0].knot = true;
    let take = r.rivers[1][0].tile;
    let give = tile(&r, 0, "1z");
    let before = play_tiles(&r);
    let ev = act(
        &mut r,
        0,
        Action::RiverExchange {
            from: Seat(1),
            take,
            give,
        },
    );
    assert!(ev.is_empty());
    assert_eq!((r.ability[0].sp, r.ability[0].uses_left), (0, Some(0)));
    assert_eq!(r.turn_seat(), Some(Seat(0)));
    assert_eq!(r.hands[0].len(), 14);
    assert_eq!(play_tiles(&r), before);
}

// ---- 이드: a tile moved to the dead wall leaves play ----

#[test]
fn ide_parked_tile_never_returns_to_play() {
    let mut rng = round_rng(&GameSeed::from(11), STREAM_WALL, 0);
    let mut wall = Wall::shuffled(&mut rng);
    let parked = wall.live_back().expect("a live tile");
    assert!(wall.move_to_dead(parked));
    assert_eq!(wall.dead_len(), 15, "the dead wall shows 15");
    assert_eq!(wall.all_tiles().len(), 136);
    assert!(
        !wall.rinshan_tiles().contains(&parked),
        "not offered for any exchange"
    );
    let indicators: Vec<TileId> = wall.dora_indicators().to_vec();
    // Every possible kan: four rinshan draws, none of them the parked tile.
    for _ in 0..4 {
        assert_ne!(wall.draw_rinshan(), parked);
    }
    // Neither exchange nor indicator swap reaches it.
    for suit in [
        crate::tile::Suit::Man,
        crate::tile::Suit::Pin,
        crate::tile::Suit::Sou,
    ] {
        if let Some(tile) = wall.swap_live_with_dead_suit(0, suit) {
            assert_ne!(tile, parked);
        }
    }
    wall.exchange_front_with_rinshan(4);
    assert!(wall.dora_indicators().iter().all(|t| *t != parked));
    assert!(indicators.iter().all(|t| *t != parked));
    let mut live = Vec::new();
    while let Some(t) = wall.draw() {
        live.push(t);
    }
    assert!(!live.contains(&parked), "the live wall never holds it again");
}
