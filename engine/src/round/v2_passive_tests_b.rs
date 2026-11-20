// v2 passive abilities, part B: 이드, 리뉴아, 우이, 우이(기억), 시온 더 다크불릿, 벨라, 비비,
// 실비아, 아야, 요미, 비비(신성), 다야(퓨어샤인). Each passive adds exactly its own han on top of
// the same win played without the apostle (`None`).

// Hands: TENPAI "123m456m789m12p55s" waits on 3p (live "3p" wins by tsumo or ron).

// ---- 이드: haitei adds 3 ----

#[test]
fn ide_passive_met() {
    // Tsumo on the last live tile: haitei.
    let met = |n| tsumo_han(TENPAI, "3p", n, |_, _| {});
    assert_eq!(met(Some("이드")) - met(None), 3);
}

#[test]
fn ide_passive_not_met() {
    // An ordinary tsumo (a tile is still left) is not haitei.
    let tsumo = |n| tsumo_han(TENPAI, "3p2z", n, |_, _| {});
    assert_eq!(tsumo(Some("이드")) - tsumo(None), 0);
    // A ron on the last tile is houtei, not haitei.
    let ron = |n| ron_han(TENPAI, "3p", n, |_, _| {});
    assert_eq!(ron(Some("이드")) - ron(None), 0);
}

// ---- 리뉴아: ippatsu adds 3 ----

#[test]
fn rinyua_passive_met() {
    let met = |n| tsumo_han(TENPAI, "3p", n, |r, _| {
        r.riichi[0] = true;
        r.ippatsu[0] = true;
    });
    assert_eq!(met(Some("리뉴아")) - met(None), 3);
}

#[test]
fn rinyua_passive_not_met() {
    // Riichi without ippatsu.
    let not = |n| tsumo_han(TENPAI, "3p", n, |r, _| {
        r.riichi[0] = true;
        r.ippatsu[0] = false;
    });
    assert_eq!(not(Some("리뉴아")) - not(None), 0);
}

// ---- 우이: honitsu or chinitsu adds 1 ----

#[test]
fn ui_passive_met() {
    // Honitsu: 123m 456m 789m 222z 55m, tsumo on 5m.
    let honitsu = |n| tsumo_han("123m456m789m222z5m", "5m", n, |_, _| {});
    assert_eq!(honitsu(Some("우이")) - honitsu(None), 1);
    // Chinitsu: 123m 456m 789m 222m 55m, tsumo on 5m.
    let chinitsu = |n| tsumo_han("123m456m789m222m5m", "5m", n, |_, _| {});
    assert_eq!(chinitsu(Some("우이")) - chinitsu(None), 1);
}

#[test]
fn ui_passive_not_met() {
    // Non-flush win: no honitsu, no chinitsu.
    let not = |n| tsumo_han(TENPAI, "3p", n, |_, _| {});
    assert_eq!(not(Some("우이")) - not(None), 0);
}

// ---- 우이(기억): chinitsu adds 2 ----

#[test]
fn ui_memory_passive_met() {
    let chinitsu = |n| tsumo_han("123m456m789m222m5m", "5m", n, |_, _| {});
    assert_eq!(chinitsu(Some("우이(기억)")) - chinitsu(None), 2);
}

#[test]
fn ui_memory_passive_not_met() {
    // Honitsu (honors present) is not chinitsu.
    let honitsu = |n| tsumo_han("123m456m789m222z5m", "5m", n, |_, _| {});
    assert_eq!(honitsu(Some("우이(기억)")) - honitsu(None), 0);
}

// ---- 시온 더 다크불릿 / 벨라: the tile loaded as the draw is the winning tile adds 2 ----

#[test]
fn sion_passive_met() {
    let met = |n| tsumo_han(TENPAI, "3p", n, |r, _| {
        let win = r.wall.peek_front(1)[0];
        r.mods.fetched[0] = Some(win);
    });
    assert_eq!(met(Some("시온 더 다크불릿")) - met(None), 2);
}

#[test]
fn sion_passive_not_met() {
    // Nothing fetched.
    let none = |n| tsumo_han(TENPAI, "3p", n, |_, _| {});
    assert_eq!(none(Some("시온 더 다크불릿")) - none(None), 0);
    // A different tile fetched.
    let other = |n| tsumo_han(TENPAI, "3p", n, |r, a| {
        r.mods.fetched[0] = Some(a.take(kind("9s")));
    });
    assert_eq!(other(Some("시온 더 다크불릿")) - other(None), 0);
}

#[test]
fn bella_passive_met() {
    let met = |n| tsumo_han(TENPAI, "3p", n, |r, _| {
        let win = r.wall.peek_front(1)[0];
        r.mods.fetched[0] = Some(win);
    });
    assert_eq!(met(Some("벨라")) - met(None), 2);
}

#[test]
fn bella_passive_not_met() {
    let none = |n| tsumo_han(TENPAI, "3p", n, |_, _| {});
    assert_eq!(none(Some("벨라")) - none(None), 0);
    let other = |n| tsumo_han(TENPAI, "3p", n, |r, a| {
        r.mods.fetched[0] = Some(a.take(kind("9s")));
    });
    assert_eq!(other(Some("벨라")) - other(None), 0);
}

// ---- 비비: three or more dora in the winning hand adds 1 ----

#[test]
fn vivi_passive_met() {
    // Indicator 1m makes 2m dora. The hand holds three 2m (222m).
    let met = |n| tsumo_han("345p456s789s222m1z", "1z", n, |r, _| {
        r.wall.set_indicators(TileId(0), TileId(120));
    });
    assert_eq!(met(Some("비비")) - met(None), 1);
}

#[test]
fn vivi_passive_not_met() {
    // Two 2m only (345p 456s 789s 111z 22m).
    let not = |n| tsumo_han("345p456s789s111z2m", "2m", n, |r, _| {
        r.wall.set_indicators(TileId(0), TileId(120));
    });
    assert_eq!(not(Some("비비")) - not(None), 0);
}

// ---- 실비아: each tile of the silver dora kind adds 1 ----

/// Reveals a second indicator slot showing 1m (dora 2m) and marks it silver for seat 0.
fn sylvia_silver(r: &mut Round, owner: Option<Seat>) {
    r.wall.set_indicator(1, TileId(0));
    r.wall.reveal_extra_indicator();
    r.mods.silver = owner.map(|s| (1, s)).into_iter().collect();
}

#[test]
fn sylvia_passive_met() {
    // Hand 345p 456s 789s 123m 22m: three 2m, all silver dora for seat 0.
    let met = |n| tsumo_han("345p456s789s123m2m", "2m", n, |r, _| sylvia_silver(r, Some(Seat(0))));
    assert_eq!(met(Some("실비아")) - met(None), 3);
}

#[test]
fn sylvia_passive_not_met() {
    // No silver indicator opened by her.
    let not = |n| tsumo_han("345p456s789s123m2m", "2m", n, |_, _| {});
    assert_eq!(not(Some("실비아")) - not(None), 0);
}

// ---- 아야: menzen riichi adds 1 ----

#[test]
fn aya_passive_met() {
    let met = |n| tsumo_han(TENPAI, "3p", n, |r, _| r.riichi[0] = true);
    assert_eq!(met(Some("아야")) - met(None), 1);
}

#[test]
fn aya_passive_not_met() {
    // Menzen without riichi.
    let not = |n| tsumo_han(TENPAI, "3p", n, |_, _| {});
    assert_eq!(not(Some("아야")) - not(None), 0);
}

// ---- 요미: riichi then tsumo adds 1; riichi ron adds 0 ----

#[test]
fn yomi_passive_met() {
    let met = |n| tsumo_han(TENPAI, "3p", n, |r, _| r.riichi[0] = true);
    assert_eq!(met(Some("요미")) - met(None), 1);
}

#[test]
fn yomi_passive_not_met() {
    // Riichi, but the win is a ron.
    let ron = |n| ron_han(TENPAI, "3p", n, |r, _| r.riichi[0] = true);
    assert_eq!(ron(Some("요미")) - ron(None), 0);
}

// ---- 비비(신성): riichi win adds 1 ----

#[test]
fn vivi_holy_passive_met() {
    let met = |n| tsumo_han(TENPAI, "3p", n, |r, _| r.riichi[0] = true);
    assert_eq!(met(Some("비비(신성)")) - met(None), 1);
}

#[test]
fn vivi_holy_passive_not_met() {
    let not = |n| tsumo_han(TENPAI, "3p", n, |_, _| {});
    assert_eq!(not(Some("비비(신성)")) - not(None), 0);
}

// ---- 다야(퓨어샤인): each white dragon (5z) adds 1 ----

#[test]
fn daya_pureshine_passive_met() {
    // 555z triplet (white dragon), tanki on 9s. Haku yaku is in both runs.
    let met = |n| tsumo_han("123m456m789m555z9s", "9s", n, |_, _| {});
    assert_eq!(met(Some("다야(퓨어샤인)")) - met(None), 3);
}

#[test]
fn daya_pureshine_passive_not_met() {
    // No white dragon in the winning hand.
    let not = |n| tsumo_han(TENPAI, "3p", n, |_, _| {});
    assert_eq!(not(Some("다야(퓨어샤인)")) - not(None), 0);
}

#[test]
fn sylvia_passive_counts_every_silver_slot() {
    // Slot 1 shows 1m (dora 2m: three tiles), slot 2 shows 2m (dora 3m: one tile): 3 + 1.
    let both = |n| {
        tsumo_han("345p456s789s123m2m", "2m", n, |r, _| {
            sylvia_silver(r, Some(Seat(0)));
            r.wall.set_indicator(2, TileId(4));
            r.wall.reveal_extra_indicator();
            r.mods.silver.push((2, Seat(0)));
        })
    };
    assert_eq!(both(Some("실비아")) - both(None), 4);
}
