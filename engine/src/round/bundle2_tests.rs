// Bundle 2: payment adjustments and score context.
//
// Kotsu-family yaku are the A10 triplet yaku: 삼색동각·대대화·삼암각·삼깡쯔.
// Yakuman and the other honor yaku are not in that list; the spec chain does
// not name them, so they stay out.
//
// Within one payment step the order is extra han, spread, halve, fixed transfer.
// A stored amount is then split by those ordinary shares. The remainder goes to
// the lowest seat index so the total stays exact. Personality is not applied
// again: the stored number is the amount that seat already paid.

const TOITOI: &str = "111m222p333s444s5z";
const NER_HAND: &str = "147m147p147s5z123z";
const CLOSED_KOTSU: &str = "111m222m333m444m5z";
const SHASHA_HAND: &str = "111m456p789s123m2z";
const NO_KOTSU: &str = "123m456p789s124m2z";
const ITSU: &str = "123m456m789m222m9m";
const WAIT9M: &str = "147m147p147s9m123z";
const PIN_TENPAI: &str = "123p456p789p555z9p";
const WAIT1M: &str = "123m456m789m23m55s";
const WAIT4M: &str = "123m456m789m23m55p";
const WAIT2S: &str = "147m147p2s147s123z";
const PINFU_HAND: &str = "234m456p678s34s55p";

fn open_deal(hands: [&str; 4], live: &str, dealer: u8) -> Round {
    let mut a = Alloc { used: [0; 34] };
    let mut r = Round::blank(
        Rules::default(),
        Wall::shuffled(&mut round_rng(&GameSeed::from(7), STREAM_WALL, 0)),
        Seat(dealer),
        TileKind(27),
        0,
        [consts::START_SCORE; 4],
        0,
    );
    for (i, h) in hands.iter().enumerate() {
        r.hands[i] = a.tiles(h);
    }
    let chars: Vec<char> = live.chars().collect();
    let live_ids: Vec<TileId> = chars
        .chunks(2)
        .map(|c| a.tiles(&c.iter().collect::<String>())[0])
        .collect();
    r.wall.set_live(live_ids);
    r
}

fn arm(r: &mut Round, names: [Option<&str>; 4]) {
    r.test_arm(names, 100);
}

fn drop_drawn(r: &mut Round) {
    let s = r.turn_seat().expect("a seat is to play").0;
    act(r, s, Action::Discard(drawn(r)));
}

fn discard_kind(r: &mut Round, seat: u8, k: &str) {
    let t = tile(r, seat, k);
    act(r, seat, Action::Discard(t));
}

fn play_ron(r: &mut Round, winner: u8) -> Vec<Event> {
    take_ron(r, winner)
}

fn han_of(events: &[Event]) -> u32 {
    expect_win(events).1.han
}

fn deltas_of(events: &[Event]) -> [i128; 4] {
    expect_win(events).0
}

#[test]
fn ner_other_kotsu_win_gains_one() {
    let run = |on: bool| {
        let mut r = open_deal([NER_HAND, TOITOI, IDLE, IDLE], "1z", 0);
        no_dora(&mut r);
        if on {
            arm(&mut r, [Some("네르"), None, None, None]);
        }
        let opened = r.start_draw(Seat(0));
        if on {
            assert!(ability_fired(&opened, Seat(0), "네르"));
            assert_eq!(r.ability[0].sp, 0);
        }
        discard_kind(&mut r, 0, "5z");
        play_ron(&mut r, 1)
    };
    let with = run(true);
    let plain = run(false);
    assert_eq!(han_of(&with), han_of(&plain) + 1);
}

#[test]
fn ner_own_kotsu_win_gains_two() {
    let run = |on: bool| {
        let mut r = open_deal([CLOSED_KOTSU, IDLE, IDLE, IDLE], "1p2z3z4z5z", 0);
        no_dora(&mut r);
        if on {
            arm(&mut r, [Some("네르"), None, None, None]);
        }
        r.start_draw(Seat(0));
        discard_drawn(&mut r);
        discard_drawn(&mut r);
        discard_drawn(&mut r);
        discard_drawn(&mut r);
        act(&mut r, 0, Action::Tsumo)
    };
    let with = run(true);
    let plain = run(false);
    assert_eq!(han_of(&with), han_of(&plain) + 2);
}

#[test]
fn ner_non_kotsu_win_gains_nothing() {
    let run = |on: bool| {
        let mut r = open_deal([PINFU_HAND, IDLE, IDLE, IDLE], "1z2z3z4z2s", 0);
        no_dora(&mut r);
        if on {
            arm(&mut r, [Some("네르"), None, None, None]);
        }
        r.start_draw(Seat(0));
        discard_drawn(&mut r);
        discard_drawn(&mut r);
        discard_drawn(&mut r);
        discard_drawn(&mut r);
        act(&mut r, 0, Action::Tsumo)
    };
    let with = run(true);
    let plain = run(false);
    assert_eq!(han_of(&with), han_of(&plain));
    assert_eq!(deltas_of(&with), deltas_of(&plain));
}

#[test]
fn shasha_reduces_the_leaders_win() {
    let run = |on: bool| {
        let (mut r, _) = fresh([SHASHA_HAND, IDLE9, HAKU, IDLE], "1z9s", 0);
        no_dora(&mut r);
        r.scores[2] = consts::START_SCORE + 5_000_000;
        if on {
            arm(&mut r, [Some("샤샤"), None, None, None]);
            let used = act(
                &mut r,
                0,
                Action::UseAbility {
                    target: Some(Seat(2)),
                    choice: None,
                },
            );
            assert!(ability_fired(&used, Seat(0), "샤샤"));
        }
        discard_drawn(&mut r);
        discard_kind(&mut r, 1, "9s");
        let ev = play_ron(&mut r, 2);
        (r, ev)
    };
    let (r, with) = run(true);
    let (_, plain) = run(false);
    assert_eq!(han_of(&with), han_of(&plain) - 2);
    assert_eq!(r.ability[0].sp, 0);
    assert_eq!(r.ability[0].uses_left, Some(0));
}

#[test]
fn shasha_without_a_triplet_is_not_offered() {
    let (mut r, _) = fresh([NO_KOTSU, IDLE, IDLE, IDLE], "1z", 0);
    arm(&mut r, [Some("샤샤"), None, None, None]);
    assert!(
        !r.legal_actions(Seat(0))
            .iter()
            .any(|a| matches!(a, Action::UseAbility { .. }))
    );
    assert_eq!(r.ability[0].sp, 100);
}

#[test]
fn vivi_toimen_scores_no_dora() {
    let run = |on: bool| {
        let mut r = open_deal([IDLE, IDLE, HAKU, IDLE], "1z2z9s", 0);
        haku_dora(&mut r);
        if on {
            arm(&mut r, [Some("비비"), None, None, None]);
        }
        r.start_draw(Seat(0));
        discard_drawn(&mut r);
        discard_drawn(&mut r);
        act(&mut r, 2, Action::Tsumo)
    };
    let with = expect_win(&run(true)).1;
    let plain = expect_win(&run(false)).1;
    assert!(plain.dora >= 3);
    assert_eq!(with.dora, 0);
    assert_eq!(with.red, 0);
    assert_eq!(with.ura, 0);
    assert_eq!(with.han, plain.han - plain.dora - plain.red - plain.ura);
}

#[test]
fn vivi_another_seat_keeps_dora() {
    let run = |on: bool| {
        let mut r = open_deal([IDLE, HAKU, IDLE, IDLE], "1z9s", 0);
        haku_dora(&mut r);
        // Pin the hidden indicator slot so her swap policy (more dora for her) stays off.
        r.wall.set_indicator(1, TileId(0));
        if on {
            arm(&mut r, [Some("비비"), None, None, None]);
        }
        r.start_draw(Seat(0));
        discard_drawn(&mut r);
        act(&mut r, 1, Action::Tsumo)
    };
    let with = expect_win(&run(true)).1;
    let plain = expect_win(&run(false)).1;
    assert!(plain.dora >= 3);
    assert_eq!(with.dora, plain.dora);
    assert_eq!(with.han, plain.han);
}

fn festa_riichi(index: u32, hands: [&str; 4], live: &str) -> Round {
    let (mut r, _) = fresh(hands, live, 0);
    no_dora(&mut r);
    arm(&mut r, [Some("페스타"), None, None, None]);
    r.reseed_ability(GameSeed::from(1), index);
    let t = drawn(&r);
    act(&mut r, 0, Action::Riichi(t));
    pass_all(&mut r);
    r
}

fn festa_branch(index: u32) -> u8 {
    let r = festa_riichi(index, [TENPAI, IDLE, IDLE, IDLE], "2z1z2z3z4z");
    if r.mods.reduce_han[0] == 2 {
        0
    } else if r.mods.bonus_han[0] == 2 {
        1
    } else if r.ippatsu_grace[0] == 1 {
        2
    } else {
        255
    }
}

fn find_festa(want: u8) -> u32 {
    (0..48)
        .find(|&i| festa_branch(i) == want)
        .expect("a spotlight branch")
}

#[test]
fn festa_red_reduces_deal_in() {
    let index = find_festa(0);
    let run = |on: bool| {
        let (mut r, _) = fresh([TENPAI, WAIT4M, IDLE, IDLE], "2z1z2z3z4m", 0);
        no_dora(&mut r);
        if on {
            arm(&mut r, [Some("페스타"), None, None, None]);
            r.reseed_ability(GameSeed::from(1), index);
        }
        let t = drawn(&r);
        act(&mut r, 0, Action::Riichi(t));
        pass_all(&mut r);
        discard_drawn(&mut r);
        discard_drawn(&mut r);
        discard_drawn(&mut r);
        drop_drawn(&mut r);
        play_ron(&mut r, 1)
    };
    let with = run(true);
    let plain = run(false);
    assert_eq!(han_of(&with), han_of(&plain) - 2);
}

#[test]
fn festa_green_adds_two_han() {
    let index = find_festa(1);
    let run = |on: bool| {
        let (mut r, _) = fresh([TENPAI, IDLE, IDLE, IDLE], "2z3p", 0);
        no_dora(&mut r);
        if on {
            arm(&mut r, [Some("페스타"), None, None, None]);
            r.reseed_ability(GameSeed::from(1), index);
        }
        let t = drawn(&r);
        act(&mut r, 0, Action::Riichi(t));
        pass_all(&mut r);
        drop_drawn(&mut r);
        play_ron(&mut r, 0)
    };
    let with = run(true);
    let plain = run(false);
    assert_eq!(han_of(&with), han_of(&plain) + 2);
}

#[test]
fn festa_blue_extends_ippatsu_one_turn() {
    let index = find_festa(2);
    let mut r = festa_riichi(
        index,
        [TENPAI, IDLE, IDLE, IDLE],
        "2z1z2z3z4z5z6z7z1p2p3p4p",
    );
    assert!(r.ippatsu[0]);
    assert_eq!(r.ippatsu_grace[0], 1);
    assert_eq!(r.ability[0].uses_left, Some(1));
    for _ in 0..3 {
        discard_drawn(&mut r);
    }
    discard_drawn(&mut r);
    assert!(r.ippatsu[0]);
    assert_eq!(r.ippatsu_grace[0], 0);
    for _ in 0..3 {
        discard_drawn(&mut r);
    }
    discard_drawn(&mut r);
    assert!(!r.ippatsu[0]);
}

#[test]
fn festa_call_still_clears_ippatsu() {
    let index = find_festa(2);
    let mut r = festa_riichi(index, [TENPAI, IDLE, IDLE, IDLE], "2z1z");
    assert_eq!(r.ippatsu_grace[0], 1);
    r.note_call();
    assert!(!r.ippatsu[0]);
    assert_eq!(r.ippatsu_grace[0], 0);
}

#[test]
fn varie_menzen_rank_rise_adds_one() {
    let run = |on: bool, behind: i128| {
        let (mut r, _) = fresh([IDLE, HAKU, IDLE, IDLE], "1z9s", 0);
        no_dora(&mut r);
        r.scores[1] = consts::START_SCORE - behind;
        if on {
            arm(&mut r, [None, Some("바리에"), None, None]);
        }
        discard_drawn(&mut r);
        act(&mut r, 1, Action::Tsumo)
    };
    let probe = deltas_of(&run(false, 0));
    let gain = probe[1];
    let (mut scored, _) = fresh([IDLE, HAKU, IDLE, IDLE], "1z9s", 0);
    no_dora(&mut scored);
    arm(&mut scored, [None, Some("바리에"), None, None]);
    scored.scores[1] = consts::START_SCORE - gain / 2;
    discard_drawn(&mut scored);
    let ev = act(&mut scored, 1, Action::Tsumo);
    let plain = run(false, gain / 2);
    assert_eq!(han_of(&ev), han_of(&plain) + 1);
    assert!(ability_fired(&ev, Seat(1), "바리에"));
    assert_eq!(scored.ability[1].sp, 0);
    assert_eq!(scored.ability[1].uses_left, Some(1));
}

#[test]
fn varie_does_not_spend_when_rank_stays() {
    let (mut r, _) = fresh([IDLE, HAKU, IDLE, IDLE], "1z9s", 0);
    no_dora(&mut r);
    arm(&mut r, [None, Some("바리에"), None, None]);
    r.scores[1] = -1_000_000_000_000;
    discard_drawn(&mut r);
    let ev = act(&mut r, 1, Action::Tsumo);
    assert!(!ability_fired(&ev, Seat(1), "바리에"));
    assert_eq!(r.ability[1].sp, 100);
    assert_eq!(r.ability[1].uses_left, Some(2));
}

#[test]
fn varie_judges_rank_before_the_bonus_han() {
    let plain = {
        let (mut r, _) = fresh([IDLE, HAKU, IDLE, IDLE], "1z9s", 0);
        no_dora(&mut r);
        discard_drawn(&mut r);
        act(&mut r, 1, Action::Tsumo)
    };
    let gain = deltas_of(&plain)[1];
    let paid = deltas_of(&plain);
    let max_pay = [0, 2, 3].into_iter().map(|i| -paid[i]).max().unwrap();
    let (mut r, _) = fresh([IDLE, HAKU, IDLE, IDLE], "1z9s", 0);
    no_dora(&mut r);
    arm(&mut r, [None, Some("바리에"), None, None]);
    // Still short of every other seat without the extra han, including the seat
    // who paid the most. The extra han would clear that gap.
    r.scores[1] = consts::START_SCORE - gain - max_pay - 100;
    discard_drawn(&mut r);
    let ev = act(&mut r, 1, Action::Tsumo);
    assert_eq!(han_of(&ev), han_of(&plain));
    assert!(!ability_fired(&ev, Seat(1), "바리에"));
    assert_eq!(r.ability[1].sp, 100);
    assert_eq!(r.ability[1].uses_left, Some(2));
}

#[test]
fn varie_open_win_does_not_fire() {
    let (mut r, _) = fresh([IDLE, HAKU, IDLE, IDLE], "1z9s", 0);
    no_dora(&mut r);
    arm(&mut r, [None, Some("바리에"), None, None]);
    r.scores[1] = consts::START_SCORE - 1_000;
    let mut taken = Vec::new();
    for kind in 0..3u8 {
        let pos = r.hands[1]
            .iter()
            .position(|t| t.kind().0 == kind)
            .expect("123m");
        taken.push(r.hands[1].remove(pos));
    }
    taken.sort();
    r.melds[1] = vec![Meld::Chi {
        tiles: [taken[0], taken[1], taken[2]],
        called: taken[1],
        from: Seat(0),
    }];
    discard_drawn(&mut r);
    let ev = act(&mut r, 1, Action::Tsumo);
    assert!(!ability_fired(&ev, Seat(1), "바리에"));
    assert_eq!(r.ability[1].sp, 100);
}

#[test]
fn mayo_one_payer_pays_an_extra_han() {
    let run = |on: bool| {
        let (mut r, _) = fresh([HAKU, IDLE, IDLE, IDLE], "9s2z", 0);
        no_dora(&mut r);
        spoil(&mut r);
        if on {
            arm(&mut r, [Some("마요"), None, None, None]);
        }
        act(&mut r, 0, Action::Tsumo)
    };
    let with = deltas_of(&run(true));
    let plain = deltas_of(&run(false));
    let mut changed = 0;
    for seat in 1..4 {
        if with[seat] != plain[seat] {
            changed += 1;
            assert!(with[seat] < plain[seat]);
        }
    }
    assert_eq!(changed, 1);
    assert_eq!(with.iter().sum::<i128>(), 0);
    assert!(with[0] > plain[0]);
}

#[test]
fn mayo_fewer_than_three_sequences_does_not_fire() {
    let (mut r, _) = fresh([CLOSED_KOTSU, IDLE, IDLE, IDLE], "5z2z", 0);
    no_dora(&mut r);
    spoil(&mut r);
    arm(&mut r, [Some("마요"), None, None, None]);
    let ev = act(&mut r, 0, Action::Tsumo);
    assert!(!ability_fired(&ev, Seat(0), "마요"));
    assert_eq!(r.ability[0].sp, 100);
    assert_eq!(r.ability[0].uses_left, Some(2));
}

#[test]
fn karen_last_place_pays_half() {
    let run = |on: bool| {
        let (mut r, _) = fresh([HAKU, IDLE, IDLE, IDLE9], "1z2z", 3);
        no_dora(&mut r);
        if on {
            arm(&mut r, [None, None, None, Some("카렌")]);
        }
        discard_kind(&mut r, 3, "9s");
        play_ron(&mut r, 0)
    };
    let with = deltas_of(&run(true));
    let plain = deltas_of(&run(false));
    let full = -plain[3];
    assert_eq!(with[3], -round_up_100(full / 2));
    assert_eq!(with[0], -with[3]);
    assert!(ability_fired(&run(true), Seat(3), "카렌"));
}

#[test]
fn karen_not_last_pays_in_full() {
    let (mut r, _) = fresh([IDLE9, HAKU, IDLE, IDLE], "1z", 0);
    no_dora(&mut r);
    arm(&mut r, [Some("카렌"), None, None, None]);
    assert_eq!(r.rank_of(Seat(0)), 1);
    discard_kind(&mut r, 0, "9s");
    let ev = play_ron(&mut r, 1);
    assert!(!ability_fired(&ev, Seat(0), "카렌"));
    assert_eq!(r.ability[0].sp, 100);
}

#[test]
fn miro_one_suit_tenpai_pays_half() {
    let run = |on: bool| {
        let (mut r, _) = fresh([PIN_TENPAI, WAIT1M, IDLE, IDLE], "1m2z", 0);
        no_dora(&mut r);
        if on {
            arm(&mut r, [Some("미로"), None, None, None]);
        }
        discard_kind(&mut r, 0, "1m");
        play_ron(&mut r, 1)
    };
    let with = deltas_of(&run(true));
    let plain = deltas_of(&run(false));
    assert_eq!(with[0], -round_up_100((-plain[0]) / 2));
    assert!(ability_fired(&run(true), Seat(0), "미로"));
}

#[test]
fn miro_not_tenpai_pays_in_full() {
    let (mut r, _) = fresh([IDLE9, HAKU, IDLE, IDLE], "9s", 0);
    no_dora(&mut r);
    arm(&mut r, [Some("미로"), None, None, None]);
    discard_kind(&mut r, 0, "9s");
    let ev = play_ron(&mut r, 1);
    assert!(!ability_fired(&ev, Seat(0), "미로"));
    assert_eq!(r.ability[0].sp, 100);
}

#[test]
fn ide_stores_the_deal_in_and_collects_it_from_the_next_payer() {
    let (mut r, _) = fresh([IDLE9, HAKU, IDLE, IDLE], "1z", 0);
    no_dora(&mut r);
    arm(&mut r, [Some("이드(재활)"), None, None, None]);
    discard_kind(&mut r, 0, "9s");
    let ev = play_ron(&mut r, 1);
    let paid = -deltas_of(&ev)[0];
    assert!(paid > 0);
    assert!(ability_fired(&ev, Seat(0), "이드(재활)"));
    let carried = r.carried_ability();
    assert_eq!(carried[0].stored, paid);
    assert!(carried[0].collect_stored);
    assert_eq!(carried[0].round_flags, 0);

    let (mut next, _) = fresh([HAKU, IDLE9, IDLE, IDLE], "1z", 1);
    no_dora(&mut next);
    arm(&mut next, [Some("이드(재활)"), None, None, None]);
    next.ability[0].stored = carried[0].stored;
    next.ability[0].collect_stored = true;
    next.ability[0].sp = carried[0].sp;
    next.ability[0].uses_left = carried[0].uses_left;
    discard_kind(&mut next, 1, "9s");
    let got = play_ron(&mut next, 0);
    let (plain_r, _) = fresh([HAKU, IDLE9, IDLE, IDLE], "1z", 1);
    let mut plain_r = plain_r;
    no_dora(&mut plain_r);
    discard_kind(&mut plain_r, 1, "9s");
    let plain = play_ron(&mut plain_r, 0);
    let with_d = deltas_of(&got);
    let plain_d = deltas_of(&plain);
    assert_eq!(with_d[1], plain_d[1] - paid);
    assert_eq!(with_d[2], 0);
    assert_eq!(with_d[3], 0);
    assert_eq!(with_d[0], plain_d[0] + paid);
    assert_eq!(next.ability[0].stored, 0);
    assert!(!next.ability[0].collect_stored);
}

#[test]
fn ide_stored_tsumo_follows_the_payment_ratio() {
    let run = |stored: i128| {
        let (mut r, _) = fresh([HAKU, IDLE, IDLE, IDLE], "9s", 0);
        no_dora(&mut r);
        if stored > 0 {
            arm(&mut r, [Some("이드(재활)"), None, None, None]);
            r.ability[0].stored = stored;
            r.ability[0].collect_stored = true;
        }
        act(&mut r, 0, Action::Tsumo)
    };
    let with = deltas_of(&run(1_000));
    let plain = deltas_of(&run(0));
    assert_eq!(plain[1], plain[2]);
    assert_eq!(plain[2], plain[3]);
    assert_eq!(with[1], plain[1] - 334);
    assert_eq!(with[2], plain[2] - 333);
    assert_eq!(with[3], plain[3] - 333);
    assert_eq!(with[0], plain[0] + 1_000);
}

#[test]
fn aila_ron_spreads_half_to_the_other_two() {
    let run = |on: bool| {
        let mut r = open_deal([ITSU, WAIT9M, IDLE, IDLE], "1z2z", 0);
        no_dora(&mut r);
        if on {
            arm(&mut r, [Some("아일라"), None, None, None]);
        }
        r.start_draw(Seat(0));
        discard_drawn(&mut r);
        discard_kind(&mut r, 1, "9m");
        play_ron(&mut r, 0)
    };
    let ev = run(true);
    let (d, res) = expect_win(&ev);
    let full = round_up_100(res.base.saturating_mul(6));
    let half = round_up_100(full / 2);
    assert_eq!(d[1], -full);
    assert_eq!(d[2], -half);
    assert_eq!(d[3], -half);
    assert_eq!(d[0], full + half + half);
    assert!(ability_fired(&ev, Seat(0), "아일라"));
    let plain = deltas_of(&run(false));
    assert_eq!(plain[2], 0);
    assert_eq!(plain[3], 0);
}

#[test]
fn aila_non_itsu_ron_is_paid_by_the_discarder_only() {
    let mut r = open_deal([PINFU_HAND, WAIT2S, IDLE, IDLE], "1z3z", 0);
    no_dora(&mut r);
    arm(&mut r, [Some("아일라"), None, None, None]);
    let opened = r.start_draw(Seat(0));
    assert!(ability_fired(&opened, Seat(0), "아일라"));
    discard_drawn(&mut r);
    discard_kind(&mut r, 1, "2s");
    let ev = play_ron(&mut r, 0);
    let d = deltas_of(&ev);
    assert!(d[1] < 0);
    assert_eq!(d[2], 0);
    assert_eq!(d[3], 0);
    assert!(!ability_fired(&ev, Seat(0), "아일라"));
}

fn alice_open(index: u32, hand: &str, live: &str) -> (Round, Vec<Event>) {
    let mut r = open_deal([hand, IDLE, IDLE, IDLE], live, 0);
    no_dora(&mut r);
    arm(&mut r, [Some("앨리스"), None, None, None]);
    r.reseed_ability(GameSeed::from(3), index);
    let ev = r.start_draw(Seat(0));
    (r, ev)
}

fn alice_branch(index: u32) -> u8 {
    let (r, _) = alice_open(index, IDLE, "1z");
    if r.mods.reduce_han[0] == 1 {
        0
    } else if r.mods.bonus_han[0] == 1 {
        1
    } else if r.mods.extra_ron_han.contains(&1) {
        2
    } else {
        255
    }
}

fn find_alice(want: u8) -> u32 {
    (0..48)
        .find(|&i| alice_branch(i) == want)
        .expect("a fortune branch")
}

#[test]
fn alice_umbrella_reduces_deal_in() {
    let index = find_alice(0);
    let run = |on: bool| {
        let mut hands = [IDLE9, HAKU, IDLE, IDLE];
        hands[0] = IDLE9;
        let mut r = open_deal(hands, "1z", 0);
        no_dora(&mut r);
        if on {
            arm(&mut r, [Some("앨리스"), None, None, None]);
            r.reseed_ability(GameSeed::from(3), index);
        }
        r.start_draw(Seat(0));
        discard_kind(&mut r, 0, "9s");
        play_ron(&mut r, 1)
    };
    assert_eq!(han_of(&run(true)), han_of(&run(false)) - 1);
}

#[test]
fn alice_ember_adds_one_han() {
    let index = find_alice(1);
    let run = |on: bool| {
        let mut r = open_deal([HAKU, IDLE, IDLE, IDLE], "9s", 0);
        no_dora(&mut r);
        if on {
            arm(&mut r, [Some("앨리스"), None, None, None]);
            r.reseed_ability(GameSeed::from(3), index);
        }
        r.start_draw(Seat(0));
        act(&mut r, 0, Action::Tsumo)
    };
    assert_eq!(han_of(&run(true)), han_of(&run(false)) + 1);
}

#[test]
fn alice_scratch_does_not_raise_a_tsumo_share() {
    let index = find_alice(2);
    let run = |on: bool| {
        let mut r = open_deal([HAKU, IDLE, IDLE, IDLE], "9s", 0);
        no_dora(&mut r);
        if on {
            arm(&mut r, [Some("앨리스"), None, None, None]);
            r.reseed_ability(GameSeed::from(3), index);
        }
        r.start_draw(Seat(0));
        act(&mut r, 0, Action::Tsumo)
    };
    assert_eq!(deltas_of(&run(true)), deltas_of(&run(false)));
}

#[test]
fn alice_scratch_charges_the_marked_discarder() {
    let index = find_alice(2);
    let (marked_round, _) = alice_open(index, HAKU, "1z");
    let marked = marked_round
        .mods
        .extra_ron_han
        .iter()
        .position(|&n| n == 1)
        .expect("marked seat") as u8;
    let run = |on: bool| {
        let mut r = open_deal([HAKU, IDLE9, IDLE9, IDLE9], "1z2z3z4z", 0);
        no_dora(&mut r);
        if on {
            arm(&mut r, [Some("앨리스"), None, None, None]);
            r.reseed_ability(GameSeed::from(3), index);
        }
        r.start_draw(Seat(0));
        discard_drawn(&mut r);
        while r.turn_seat().map(|s| s.0) != Some(marked) {
            discard_drawn(&mut r);
        }
        discard_kind(&mut r, marked, "9s");
        play_ron(&mut r, 0)
    };
    let events = run(true);
    let with = deltas_of(&events);
    let plain = deltas_of(&run(false));
    let res = expect_win(&events).1;
    let higher = round_up_100(res.base.saturating_mul(2).saturating_mul(6));
    assert_eq!(with[marked as usize], -higher);
    assert!(with[marked as usize] < plain[marked as usize]);
    for seat in 1..4 {
        if seat != marked {
            assert_eq!(with[seat as usize], 0);
        }
    }
}

#[test]
fn syst_ron_makes_the_discarder_pay_up_to_three_more_han() {
    let run = |on: bool| {
        let (mut r, _) = fresh([IDLE9, HAKU, IDLE, IDLE], "1z", 0);
        haku_dora(&mut r);
        if on {
            arm(&mut r, [None, Some("시스트"), None, None]);
        }
        discard_kind(&mut r, 0, "9s");
        play_ron(&mut r, 1)
    };
    let with = deltas_of(&run(true));
    let plain = deltas_of(&run(false));
    // Three haku dora: the discarder pays three more han (8x), nobody else pays.
    assert!((with[0] - plain[0] * 8).abs() < 1_000, "{with:?} vs {plain:?}");
    assert_eq!(with[2], 0);
    assert_eq!(with[3], 0);
    assert_eq!(with[1], -with[0]);
    assert!(ability_fired(&run(true), Seat(1), "시스트"));
}

#[test]
fn syst_with_no_hand_dora_does_not_fire() {
    let (mut r, _) = fresh([IDLE9, HAKU, IDLE, IDLE], "1z", 0);
    no_dora(&mut r);
    arm(&mut r, [None, Some("시스트"), None, None]);
    discard_kind(&mut r, 0, "9s");
    let ev = play_ron(&mut r, 1);
    assert!(!ability_fired(&ev, Seat(1), "시스트"));
    assert_eq!(r.ability[1].sp, 100);
}

#[test]
fn syst_does_not_count_ura() {
    let (mut r, _) = fresh([IDLE9, HAKU, IDLE, IDLE], "1z", 0);
    r.wall.set_indicators(TileId(27 * 4), TileId(33 * 4));
    arm(&mut r, [None, Some("시스트"), None, None]);
    discard_kind(&mut r, 0, "9s");
    let ev = play_ron(&mut r, 1);
    assert!(!ability_fired(&ev, Seat(1), "시스트"));
    assert_eq!(deltas_of(&ev)[2], 0);
    assert_eq!(deltas_of(&ev)[3], 0);
}

#[test]
fn kotsu_family_is_the_triplet_yaku_only() {
    assert!(crate::ability::cond::is_kotsu_yaku(Yaku::Toitoi));
    assert!(crate::ability::cond::is_kotsu_yaku(Yaku::Sanankou));
    assert!(crate::ability::cond::is_kotsu_yaku(Yaku::SanshokuDoukou));
    assert!(crate::ability::cond::is_kotsu_yaku(Yaku::Sankantsu));
    assert!(!crate::ability::cond::is_kotsu_yaku(Yaku::Pinfu));
    assert!(!crate::ability::cond::is_kotsu_yaku(Yaku::Daisangen));
    assert!(!crate::ability::cond::is_kotsu_yaku(Yaku::Honroutou));
}
