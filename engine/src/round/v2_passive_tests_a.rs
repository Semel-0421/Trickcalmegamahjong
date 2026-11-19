// v2 passive tests, part A: 죠안, 네르(빡침), 에르핀(왕도), 에피카, 란, 디아나(왕년), 티그(영웅), 우로스.
// Included from `tests.rs`, so the helpers of `v2_tests.rs` and `tests.rs` are in scope.

/// Han of a ron by seat 0 after the dealer (seat 0) discards its first draw `first` and seat 1
/// discards its draw `second`, which is the winning tile.
fn passive_ron_han(
    hand: &str,
    first: &str,
    second: &str,
    name: Option<&str>,
    setup: impl FnOnce(&mut Round, &mut Alloc),
) -> u32 {
    let live = format!("{first}{second}");
    let (mut r, _) = v2_round([hand, IDLE, IDLE, IDLE], &live, 0, [name, None, None, None], 0, setup);
    let d = drawn(&r);
    act(&mut r, 0, Action::Discard(d));
    let d = drawn(&r);
    act(&mut r, 1, Action::Discard(d));
    let ev = act(&mut r, 0, Action::Ron);
    expect_win(&ev).1.han
}

/// Two open pons of dragons (Haku, Hatsu), both called from seat `from`.
fn two_pons(r: &mut Round, a: &mut Alloc, from: u8) {
    r.melds[0].push(pon_meld(a, "5z", from));
    r.melds[0].push(pon_meld(a, "6z", from));
}

/// Two open pons: Haku from seat 1, Hatsu from seat 2 (no seat called twice).
fn two_pons_split(r: &mut Round, a: &mut Alloc) {
    r.melds[0].push(pon_meld(a, "5z", 1));
    r.melds[0].push(pon_meld(a, "6z", 2));
}

/// Two open pons, both called from seat 1.
fn two_pons_from_1(r: &mut Round, a: &mut Alloc) {
    two_pons(r, a, 1);
}

/// Three open pons (Haku, Hatsu, East), called from seats 1, 2, 3.
fn three_pons(r: &mut Round, a: &mut Alloc) {
    r.melds[0].push(pon_meld(a, "5z", 1));
    r.melds[0].push(pon_meld(a, "6z", 2));
    r.melds[0].push(pon_meld(a, "1z", 3));
}

// ---- 죠안 ----

#[test]
fn joan_passive_met() {
    // 123m 123p 123s 456m 55m: sanshoku doujun on a tsumo, plus tsumo.
    let hand = "123m123p123s456m5m";
    let met = |n| tsumo_han(hand, "5m", n, |_, _| {});
    assert_eq!(met(Some("죠안")) - met(None), 2);
}

#[test]
fn joan_passive_not_met() {
    // 123m 456m 789m 123p 55s: no sanshoku.
    let hand = "123m456m789m12p55s";
    let not = |n| tsumo_han(hand, "3p", n, |_, _| {});
    assert_eq!(not(Some("죠안")) - not(None), 0);
}

// ---- 네르(빡침) ----

#[test]
fn ner_passive_met() {
    // Seat 0 is dealer and draws 1z first (arms the angry mark from seat 1), discards it,
    // seat 1 discards 9s, seat 0 rons: 123m 456m 789m 555z 99s.
    let hand = "123m456m789m555z9s";
    let armed = |r: &mut Round, _: &mut Alloc| {
        r.ability[0].pending_angry = Some(Seat(1));
        r.draws[0] = 0;
    };
    let met = |n| passive_ron_han(hand, "1z", "9s", n, armed);
    assert_eq!(met(Some("네르(빡침)")) - met(None), 2);
}

#[test]
fn ner_passive_not_met() {
    let hand = "123m456m789m555z9s";
    // Armed against seat 2, but the ron comes from seat 1.
    let other_seat = |r: &mut Round, _: &mut Alloc| {
        r.ability[0].pending_angry = Some(Seat(2));
        r.draws[0] = 0;
    };
    let wrong = |n| passive_ron_han(hand, "1z", "9s", n, other_seat);
    assert_eq!(wrong(Some("네르(빡침)")) - wrong(None), 0);
    // Nothing armed.
    let none = |r: &mut Round, _: &mut Alloc| {
        r.draws[0] = 0;
    };
    let unarmed = |n| passive_ron_han(hand, "1z", "9s", n, none);
    assert_eq!(unarmed(Some("네르(빡침)")) - unarmed(None), 0);
}

// ---- 에르핀(왕도) ----

#[test]
fn erpin_passive_met() {
    // 123m 456m 789m (ittsu in manzu) + 12p waiting on 3p, 55s.
    let hand = "123m456m789m12p55s";
    let met = |n| tsumo_han(hand, "3p", n, |_, _| {});
    assert_eq!(met(Some("에르핀(왕도)")) - met(None), 2);
}

#[test]
fn erpin_passive_not_met() {
    // 123m 456p 789s 123p 55s: no ittsu.
    let hand = "123m456p789s12p55s";
    let not = |n| tsumo_han(hand, "3p", n, |_, _| {});
    assert_eq!(not(Some("에르핀(왕도)")) - not(None), 0);
}

// ---- 에피카 ----

#[test]
fn epica_passive_met() {
    // Three open pons, closed 123m + tanki 9s: tsumo on 9s.
    let met = |n| tsumo_han("123m9s", "9s", n, three_pons);
    assert_eq!(met(Some("에피카")) - met(None), 2);
}

#[test]
fn epica_passive_not_met() {
    // Two open pons, closed 123m 456m + pair wait 9s.
    let not = |n| tsumo_han("123m456m9s", "9s", n, two_pons_split);
    assert_eq!(not(Some("에피카")) - not(None), 0);
}

// ---- 란 ----

#[test]
fn ran_passive_met() {
    // Mark on seat 1; ron from seat 1 with two open pons: +2 (one per open meld).
    let marked = |r: &mut Round, a: &mut Alloc| {
        two_pons_from_1(r, a);
        r.mods.mark[0] = Some(Seat(1));
    };
    let met = |n| passive_ron_han("123m456m9s", "1p", "9s", n, marked);
    assert_eq!(met(Some("란")) - met(None), 2);
}

#[test]
fn ran_passive_not_met() {
    // Mark on seat 2 while the ron comes from seat 1.
    let other = |r: &mut Round, a: &mut Alloc| {
        two_pons_from_1(r, a);
        r.mods.mark[0] = Some(Seat(2));
    };
    let wrong_seat = |n| passive_ron_han("123m456m9s", "1p", "9s", n, other);
    assert_eq!(wrong_seat(Some("란")) - wrong_seat(None), 0);
    // Mark on seat 1, but a tsumo rather than a ron.
    let marked = |r: &mut Round, a: &mut Alloc| {
        two_pons_from_1(r, a);
        r.mods.mark[0] = Some(Seat(1));
    };
    let tsumo = |n| tsumo_han("123m456m9s", "9s", n, marked);
    assert_eq!(tsumo(Some("란")) - tsumo(None), 0);
}

// ---- 디아나(왕년) ----

#[test]
fn diana_old_passive_met() {
    let met = |n| tsumo_han("123m9s", "9s", n, three_pons);
    assert_eq!(met(Some("디아나(왕년)")) - met(None), 2);
}

#[test]
fn diana_old_passive_not_met() {
    let not = |n| tsumo_han("123m456m9s", "9s", n, two_pons_split);
    assert_eq!(not(Some("디아나(왕년)")) - not(None), 0);
}

// ---- 티그(영웅) ----

#[test]
fn tig_hero_passive_met() {
    // Two pons called from seat 1, ron from seat 1: +2, or +4 when her score is at most 5,000,000.
    let hand = "123m456m9s";
    let met = |n| passive_ron_han(hand, "1p", "9s", n, two_pons_from_1);
    assert_eq!(met(Some("티그(영웅)")) - met(None), 2);
    let low_score = |r: &mut Round, a: &mut Alloc| {
        two_pons_from_1(r, a);
        r.scores[0] = 5_000_000;
    };
    let low = |n| passive_ron_han(hand, "1p", "9s", n, low_score);
    assert_eq!(low(Some("티그(영웅)")) - low(None), 4);
}

#[test]
fn tig_hero_passive_not_met() {
    // Only one pon called from seat 1 (the other from seat 2).
    let hand = "123m456m9s";
    let not = |n| passive_ron_han(hand, "1p", "9s", n, two_pons_split);
    assert_eq!(not(Some("티그(영웅)")) - not(None), 0);
}

// ---- 우로스 ----

#[test]
fn uros_passive_met() {
    // Three open pons and a tsumo: +2.
    let met = |n| tsumo_han("123m9s", "9s", n, three_pons);
    assert_eq!(met(Some("우로스")) - met(None), 2);
}

#[test]
fn uros_passive_not_met() {
    // Three open pons but a ron: 0.
    let not = |n| passive_ron_han("123m9s", "1p", "9s", n, three_pons);
    assert_eq!(not(Some("우로스")) - not(None), 0);
}
