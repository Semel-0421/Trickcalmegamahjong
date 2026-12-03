use super::*;
use crate::hand::counts_from_notation;
use crate::seed::{GameSeed, STREAM_WALL, round_rng};
use crate::yaku::Yaku;

// Hands used throughout.
/// Idle: no pair, no neighbouring numbers, never tenpai, never callable.
const IDLE: &str = "147m147p147s1234z";
/// Idle variant holding a 9s to discard.
const IDLE9: &str = "147m147p14s9s1234z";
/// Tenpai on 3p (12p penchan, 55s pair).
const TENPAI: &str = "123m456m789m12p55s";
/// Haku koutsu, tanki wait on 9s: ron or tsumo on 9s has Haku.
const HAKU: &str = "123m456m789m555z9s";

/// Hands the tiles out with distinct ids (red fives only as the fourth copy).
struct Alloc {
    used: [u8; 34],
}

impl Alloc {
    fn take(&mut self, kind: TileKind) -> TileId {
        const COPY: [u8; 4] = [1, 2, 3, 0];
        let n = self.used[kind.0 as usize] as usize;
        self.used[kind.0 as usize] += 1;
        TileId(kind.0 * 4 + COPY[n % 4])
    }

    fn tiles(&mut self, notation: &str) -> Vec<TileId> {
        let c = counts_from_notation(notation);
        let mut out = Vec::new();
        for (k, &n) in c.iter().enumerate() {
            for _ in 0..n {
                out.push(self.take(TileKind(k as u8)));
            }
        }
        out
    }
}

fn kind(s: &str) -> TileKind {
    let c = counts_from_notation(s);
    TileKind(c.iter().position(|&n| n > 0).expect("one tile") as u8)
}

/// A round with chosen hands and live wall (two-character tiles in draw order);
/// the dealer has drawn the first live tile.
fn fresh(hands: [&str; 4], live: &str, dealer: u8) -> (Round, Alloc) {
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
    r.start_draw(Seat(dealer));
    (r, a)
}

fn tile(r: &Round, seat: u8, k: &str) -> TileId {
    *r.hands[seat as usize]
        .iter()
        .find(|t| t.kind() == kind(k))
        .expect("tile in hand")
}

fn act(r: &mut Round, seat: u8, a: Action) -> Vec<Event> {
    r.apply(Seat(seat), a).expect("legal action")
}

fn has(r: &Round, seat: u8, a: Action) -> bool {
    r.legal_actions(Seat(seat)).contains(&a)
}

fn drawn(r: &Round) -> TileId {
    match &r.phase {
        Phase::Turn(t) => t.drawn.expect("a drawn tile"),
        _ => panic!("not a turn"),
    }
}

fn win_yaku(events: &[Event]) -> Vec<Yaku> {
    events
        .iter()
        .find_map(|e| match e {
            Event::Win { result, .. } => Some(result.yaku.iter().map(|(y, _)| *y).collect()),
            _ => None,
        })
        .expect("a Win event")
}

#[test]
fn riichi_refused_on_last_tile() {
    let (r, _) = fresh([TENPAI, IDLE, IDLE, IDLE], "9s", 0);
    assert_eq!(r.wall_remaining(), 0);
    let nine = tile(&r, 0, "9s");
    assert!(has(&r, 0, Action::Discard(nine)));
    assert!(
        !r.legal_actions(Seat(0))
            .iter()
            .any(|a| matches!(a, Action::Riichi(_)))
    );
    let (r, _) = fresh([TENPAI, IDLE, IDLE, IDLE], "9s1z", 0);
    let nine = tile(&r, 0, "9s");
    assert!(has(&r, 0, Action::Riichi(nine)));
}

#[test]
fn riichi_deposit_paid_after_pass() {
    let (mut r, _) = fresh([TENPAI, HAKU, IDLE, IDLE], "9s2z", 0);
    let nine = tile(&r, 0, "9s");
    let ev = act(&mut r, 0, Action::Riichi(nine));
    // Seat 1 may ron the declaration tile, so nothing is paid yet.
    assert!(!ev.iter().any(|e| matches!(e, Event::RiichiAccepted { .. })));
    assert_eq!(r.deposits(), 0);
    assert!(has(&r, 1, Action::Ron) && has(&r, 1, Action::Pass));
    let ev = act(&mut r, 1, Action::Pass);
    assert!(ev.contains(&Event::RiichiAccepted { seat: Seat(0) }));
    assert_eq!(r.scores()[0], consts::START_SCORE - consts::RIICHI_DEPOSIT);
    assert_eq!(r.deposits(), consts::RIICHI_DEPOSIT);
    assert!(r.in_riichi(Seat(0)));
}

#[test]
fn riichi_void_if_declaration_ronned() {
    let (mut r, _) = fresh([TENPAI, HAKU, IDLE, IDLE], "9s2z", 0);
    let nine = tile(&r, 0, "9s");
    act(&mut r, 0, Action::Riichi(nine));
    let ev = act(&mut r, 1, Action::Ron);
    assert!(!ev.iter().any(|e| matches!(e, Event::RiichiAccepted { .. })));
    assert!(!r.in_riichi(Seat(0)));
    assert_eq!(r.scores(), [consts::START_SCORE; 4]);
    assert!(!win_yaku(&ev).contains(&Yaku::Riichi));
    match r.outcome() {
        Some(Event::Win {
            winner,
            from,
            deposits,
            ..
        }) => assert_eq!((*winner, *from, *deposits), (Seat(1), Some(Seat(0)), 0)),
        other => panic!("expected a win, got {other:?}"),
    }
}

#[test]
fn riichi_allowed_with_negative_score() {
    let (mut r, _) = fresh([TENPAI, IDLE, IDLE, IDLE], "9s2z", 0);
    r.scores[0] = -5_000_000;
    let nine = tile(&r, 0, "9s");
    assert!(has(&r, 0, Action::Riichi(nine)));
    act(&mut r, 0, Action::Riichi(nine));
    assert_eq!(r.scores()[0], -6_000_000);
    assert!(r.in_riichi(Seat(0)));
}

#[test]
fn discard_furiten_blocks_ron_allows_tsumo() {
    let (mut r, mut a) = fresh([IDLE9, HAKU, IDLE, IDLE], "6z9s", 0);
    let old = a.take(kind("9s"));
    r.rivers[1].push(RiverTile {
        tile: old,
        tsumogiri: false,
        riichi_declare: false,
        called_by: None,
        face_down: None,
    });
    let nine = tile(&r, 0, "9s");
    act(&mut r, 0, Action::Discard(nine));
    // Furiten: no ron is offered, so nothing to answer and play moves on.
    assert_eq!(r.turn_seat(), Some(Seat(1)));
    assert!(!has(&r, 1, Action::Ron));
    assert!(has(&r, 1, Action::Tsumo));
}

#[test]
fn temporary_furiten_clears_after_own_discard() {
    let (mut r, _) = fresh([IDLE9, HAKU, IDLE, IDLE], "6z2z3z", 0);
    let nine = tile(&r, 0, "9s");
    act(&mut r, 0, Action::Discard(nine));
    assert!(has(&r, 1, Action::Ron));
    act(&mut r, 1, Action::Pass);
    assert!(r.furiten_temp[1]);
    let d = drawn(&r);
    act(&mut r, 1, Action::Discard(d));
    assert!(!r.furiten_temp[1]);
    assert!(!r.is_furiten(Seat(1)));
}

#[test]
fn riichi_furiten_persists() {
    let (mut r, _) = fresh([IDLE9, HAKU, IDLE9, IDLE], "6z2z3z4z5z", 0);
    r.riichi[1] = true;
    let nine = tile(&r, 0, "9s");
    act(&mut r, 0, Action::Discard(nine));
    act(&mut r, 1, Action::Pass);
    assert!(r.furiten_riichi[1]);
    let d = drawn(&r);
    act(&mut r, 1, Action::Discard(d));
    assert!(r.is_furiten(Seat(1)));
    // Seat 2 discards a 9s: seat 1 is not offered a ron.
    let nine = tile(&r, 2, "9s");
    act(&mut r, 2, Action::Discard(nine));
    assert!(!has(&r, 1, Action::Ron));
    assert!(r.is_furiten(Seat(1)));
}

#[test]
fn ippatsu_lost_after_any_call() {
    let (mut r, _) = fresh([TENPAI, IDLE, IDLE, IDLE], "9s5z6z", 0);
    let nine = tile(&r, 0, "9s");
    act(&mut r, 0, Action::Riichi(nine));
    assert!(r.ippatsu[0]);
    let d = drawn(&r);
    act(&mut r, 1, Action::Discard(d));
    assert!(r.ippatsu[0]);
    r.note_call();
    assert!(!r.ippatsu[0]);
    assert!(r.any_call);
}

#[test]
fn double_riichi_only_first_discard_without_calls() {
    // First discard, no calls: double riichi.
    let (mut r, _) = fresh([TENPAI, IDLE, IDLE, IDLE], "9s5z", 0);
    let nine = tile(&r, 0, "9s");
    act(&mut r, 0, Action::Riichi(nine));
    assert!(r.in_riichi(Seat(0)) && r.double_riichi[0]);

    // A call happened first: plain riichi.
    let (mut r, _) = fresh([TENPAI, IDLE, IDLE, IDLE], "9s5z", 0);
    r.note_call();
    let nine = tile(&r, 0, "9s");
    act(&mut r, 0, Action::Riichi(nine));
    assert!(r.in_riichi(Seat(0)) && !r.double_riichi[0]);

    // Second discard: plain riichi.
    let (mut r, _) = fresh([TENPAI, IDLE, IDLE, IDLE], "5z6z7z5z9s1z", 0);
    let d = drawn(&r);
    act(&mut r, 0, Action::Discard(d));
    for s in 1..4u8 {
        let d = drawn(&r);
        act(&mut r, s, Action::Discard(d));
    }
    assert_eq!(r.turn_seat(), Some(Seat(0)));
    let nine = tile(&r, 0, "9s");
    act(&mut r, 0, Action::Riichi(nine));
    assert!(r.in_riichi(Seat(0)) && !r.double_riichi[0]);
}

#[test]
fn tenhou_chiihou_renhou_flags() {
    // Tenhou: the dealer wins on the first draw.
    let (mut r, _) = fresh([HAKU, IDLE, IDLE, IDLE], "9s1z", 0);
    let ev = act(&mut r, 0, Action::Tsumo);
    assert!(win_yaku(&ev).contains(&Yaku::Tenhou));

    // Chiihou: a child wins on the first draw.
    let (mut r, _) = fresh([IDLE, HAKU, IDLE, IDLE], "6z9s1z", 0);
    let d = drawn(&r);
    act(&mut r, 0, Action::Discard(d));
    let ev = act(&mut r, 1, Action::Tsumo);
    assert!(win_yaku(&ev).contains(&Yaku::Chiihou));

    // Renhou: a child rons before their first draw.
    let (mut r, _) = fresh([IDLE9, HAKU, IDLE, IDLE], "6z", 0);
    let nine = tile(&r, 0, "9s");
    act(&mut r, 0, Action::Discard(nine));
    let ev = act(&mut r, 1, Action::Ron);
    assert!(win_yaku(&ev).contains(&Yaku::Renhou));
}

#[test]
fn houtei_and_haitei_flags() {
    // The dealer's draw is the last tile; the discard is a houtei ron for seat 1.
    let (mut r, _) = fresh([IDLE9, HAKU, IDLE, IDLE], "6z", 0);
    assert_eq!(r.wall_remaining(), 0);
    let nine = tile(&r, 0, "9s");
    act(&mut r, 0, Action::Discard(nine));
    let ev = act(&mut r, 1, Action::Ron);
    assert!(win_yaku(&ev).contains(&Yaku::Houtei));

    // Seat 1 draws the last tile.
    let (mut r, _) = fresh([IDLE, HAKU, IDLE, IDLE], "6z9s", 0);
    let d = drawn(&r);
    act(&mut r, 0, Action::Discard(d));
    assert_eq!(r.wall_remaining(), 0);
    let ev = act(&mut r, 1, Action::Tsumo);
    assert!(win_yaku(&ev).contains(&Yaku::Haitei));
}

#[test]
fn exhaustive_draw_after_last_tile() {
    let (mut r, _) = fresh([TENPAI, IDLE, IDLE, IDLE], "9s", 0);
    let nine = tile(&r, 0, "9s");
    let ev = act(&mut r, 0, Action::Discard(nine));
    assert!(r.is_over());
    match ev.last() {
        Some(Event::Draw { tenpai, hands, .. }) => {
            assert_eq!(*tenpai, [true, false, false, false]);
            assert_eq!(hands[0].len(), 13);
            assert!(hands[1].is_empty());
        }
        other => panic!("expected a draw, got {other:?}"),
    }
    assert!(r.legal_actions(Seat(1)).is_empty());
    assert_eq!(
        r.apply(Seat(1), Action::Pass),
        Err(ActionError::NotYourTurn)
    );
}

#[test]
fn not_your_turn_and_illegal() {
    let (mut r, _) = fresh([IDLE9, IDLE, IDLE, IDLE], "6z", 0);
    let t = tile(&r, 1, "1z");
    assert_eq!(
        r.apply(Seat(1), Action::Discard(t)),
        Err(ActionError::NotYourTurn)
    );
    assert_eq!(r.apply(Seat(0), Action::Tsumo), Err(ActionError::Illegal));
    assert_eq!(
        r.apply(Seat(0), Action::Discard(t)),
        Err(ActionError::Illegal)
    );
}

// ---- Task 9: calls and kans ----

fn pass_all(r: &mut Round) {
    loop {
        let mut moved = false;
        for s in 0..4u8 {
            if matches!(r.phase, Phase::Pending(_)) && has(r, s, Action::Pass) {
                r.apply(Seat(s), Action::Pass).expect("pass");
                moved = true;
                break;
            }
        }
        if !moved {
            break;
        }
    }
}

fn pon_meld(a: &mut Alloc, k: &str, from: u8) -> Meld {
    let (d, suit) = k.split_at(1);
    let t = a.tiles(&format!("{d}{d}{d}{suit}"));
    Meld::Pon {
        tiles: [t[0], t[1], t[2]],
        called: t[0],
        from: Seat(from),
    }
}

fn of_kind(r: &Round, seat: u8, k: &str) -> Vec<TileId> {
    r.hands[seat as usize]
        .iter()
        .copied()
        .filter(|t| t.kind() == kind(k))
        .collect()
}

fn pon_pair(r: &Round, seat: u8, k: &str) -> [TileId; 2] {
    let t = of_kind(r, seat, k);
    [t[0], t[1]]
}

const D3: &str = "37m147p147s12345z";
const CHI45: &str = "45m147p147s12345z";

#[test]
fn pon_beats_chi() {
    let (mut r, _) = fresh([D3, CHI45, "339m147p147s1234z", IDLE], "6z7z1z", 0);
    let three = tile(&r, 0, "3m");
    act(&mut r, 0, Action::Discard(three));
    let four = of_kind(&r, 1, "4m")[0];
    let five = of_kind(&r, 1, "5m")[0];
    assert!(has(&r, 1, Action::Chi([four, five])));
    assert!(has(&r, 2, Action::Pon(pon_pair(&r, 2, "3m"))));
    act(&mut r, 1, Action::Chi([four, five]));
    // Seat 2 still has to answer; the pon wins over the chi.
    assert_eq!(r.turn_seat(), None);
    let pair = pon_pair(&r, 2, "3m");
    let ev = act(&mut r, 2, Action::Pon(pair));
    assert!(matches!(
        ev[0],
        Event::Called {
            seat: Seat(2),
            meld: Meld::Pon { .. }
        }
    ));
    assert_eq!(r.turn_seat(), Some(Seat(2)));
    assert_eq!(r.river(Seat(0))[0].called_by, Some(Seat(2)));
    assert_eq!(r.melds(Seat(2)).len(), 1);
    // After a pon there is no draw and no tsumo; only discards.
    assert!(
        r.legal_actions(Seat(2))
            .iter()
            .all(|a| matches!(a, Action::Discard(_)))
    );
}

#[test]
fn chi_only_from_kamicha() {
    let (mut r, _) = fresh([D3, CHI45, CHI45, CHI45], "6z7z1z", 0);
    let three = tile(&r, 0, "3m");
    act(&mut r, 0, Action::Discard(three));
    let chi_of = |r: &Round, s: u8| {
        r.legal_actions(Seat(s))
            .iter()
            .any(|a| matches!(a, Action::Chi(_)))
    };
    assert!(chi_of(&r, 1));
    assert!(!chi_of(&r, 2));
    assert!(!chi_of(&r, 3));
}

#[test]
fn kuikae_same_kind_refused() {
    let (mut r, _) = fresh([D3, IDLE, "333m147p147s1234z", IDLE], "6z7z1z", 0);
    let three = tile(&r, 0, "3m");
    act(&mut r, 0, Action::Discard(three));
    let pair = pon_pair(&r, 2, "3m");
    act(&mut r, 2, Action::Pon(pair));
    let left = of_kind(&r, 2, "3m")[0];
    assert!(!has(&r, 2, Action::Discard(left)));
    assert_eq!(
        r.apply(Seat(2), Action::Discard(left)),
        Err(ActionError::Illegal)
    );
    let other = tile(&r, 2, "1p");
    assert!(has(&r, 2, Action::Discard(other)));
}

#[test]
fn kuikae_suji_refused() {
    let (mut r, _) = fresh([D3, "3456m147p147s123z", IDLE, IDLE], "6z7z1z", 0);
    let three = tile(&r, 0, "3m");
    act(&mut r, 0, Action::Discard(three));
    let four = of_kind(&r, 1, "4m")[0];
    let five = of_kind(&r, 1, "5m")[0];
    act(&mut r, 1, Action::Chi([four, five]));
    let three_left = of_kind(&r, 1, "3m")[0];
    let six = of_kind(&r, 1, "6m")[0];
    let other = tile(&r, 1, "1p");
    assert!(!has(&r, 1, Action::Discard(three_left)));
    assert!(!has(&r, 1, Action::Discard(six)));
    assert!(has(&r, 1, Action::Discard(other)));
}

#[test]
fn call_without_legal_discard_not_offered() {
    let (mut r, mut a) = fresh([D3, "3456m", IDLE, IDLE], "6z7z", 0);
    r.melds[1] = vec![
        pon_meld(&mut a, "9p", 2),
        pon_meld(&mut a, "9s", 2),
        pon_meld(&mut a, "4z", 2),
    ];
    r.any_call = true;
    let three = tile(&r, 0, "3m");
    act(&mut r, 0, Action::Discard(three));
    // Chi 3 with 45 would leave only 3 and 6, both forbidden: nothing is asked and
    // seat 1 simply draws.
    assert_eq!(r.turn_seat(), Some(Seat(1)));
    assert!(
        !r.legal_actions(Seat(1))
            .iter()
            .any(|x| matches!(x, Action::Chi(_)))
    );
    assert_eq!(r.river(Seat(0))[0].called_by, None);

    // Control: with another tile left the same chi is offered.
    let (mut r, mut a) = fresh([D3, "3459m", IDLE, IDLE], "6z7z", 0);
    r.melds[1] = vec![
        pon_meld(&mut a, "9p", 2),
        pon_meld(&mut a, "9s", 2),
        pon_meld(&mut a, "4z", 2),
    ];
    r.any_call = true;
    let three = tile(&r, 0, "3m");
    act(&mut r, 0, Action::Discard(three));
    assert!(
        r.legal_actions(Seat(1))
            .iter()
            .any(|x| matches!(x, Action::Chi(_)))
    );
}

#[test]
fn kan_reveals_dora_immediately() {
    // Ankan.
    let (mut r, _) = fresh(["222m147p147s1234z", IDLE, IDLE, IDLE], "2m6z7z", 0);
    assert_eq!(r.dora_indicators().len(), 1);
    let ev = act(&mut r, 0, Action::Ankan(kind("2m")));
    assert!(ev.iter().any(|e| matches!(e, Event::DoraRevealed(_))));
    assert_eq!(r.dora_indicators().len(), 2);
    assert!(matches!(
        ev[0],
        Event::Called {
            meld: Meld::Ankan { .. },
            ..
        }
    ));
    assert!(matches!(ev.last(), Some(Event::Drew { seat: Seat(0), .. })));

    // Daiminkan.
    let (mut r, _) = fresh(
        ["2m4m7m147p147s1234z", "222m147p147s1234z", IDLE, IDLE],
        "6z7z",
        0,
    );
    let two = tile(&r, 0, "2m");
    act(&mut r, 0, Action::Discard(two));
    assert!(has(&r, 1, Action::Daiminkan));
    let ev = act(&mut r, 1, Action::Daiminkan);
    assert!(ev.iter().any(|e| matches!(e, Event::DoraRevealed(_))));
    assert_eq!(r.dora_indicators().len(), 2);
    assert_eq!(r.turn_seat(), Some(Seat(1)));
}

#[test]
fn rinshan_win_flag() {
    let (mut r, mut a) = fresh(["222m345p678p123s9s", IDLE, IDLE, IDLE], "2m6z7z", 0);
    let nine = a.take(kind("9s"));
    r.wall
        .set_rinshan(vec![nine, TileId(0), TileId(1), TileId(2)]);
    act(&mut r, 0, Action::Ankan(kind("2m")));
    assert!(has(&r, 0, Action::Tsumo));
    let ev = act(&mut r, 0, Action::Tsumo);
    let y = win_yaku(&ev);
    assert!(y.contains(&Yaku::Rinshan));
    assert!(!y.contains(&Yaku::Haitei));
    // The last live tile moved into the dead wall.
    assert_eq!(r.wall_remaining(), 1);

    // No kan on the last tile.
    let (r, _) = fresh(["222m147p147s1234z", IDLE, IDLE, IDLE], "2m", 0);
    assert!(!has(&r, 0, Action::Ankan(kind("2m"))));
}

#[test]
fn fifth_kan_refused() {
    let (mut r, _) = fresh(["2222m147p147s123z", IDLE, IDLE, IDLE], "5z6z", 0);
    r.kans = 3;
    assert!(has(&r, 0, Action::Ankan(kind("2m"))));
    r.kans = 4;
    assert!(!has(&r, 0, Action::Ankan(kind("2m"))));
}

#[test]
fn four_kans_by_two_players_continue() {
    let hands = ["222m555p258s1234z", "333m9m666p258s567z", IDLE, IDLE];
    let (mut r, _) = fresh(hands, "2m3m5z6z5p6p7z7z7z1z1z", 0);
    let turn = |r: &mut Round, s: u8, kan: Option<&str>| {
        if let Some(k) = kan {
            act(r, s, Action::Ankan(kind(k)));
        }
        let d = drawn(r);
        act(r, s, Action::Discard(d));
        pass_all(r);
    };
    turn(&mut r, 0, Some("2m"));
    turn(&mut r, 1, Some("3m"));
    turn(&mut r, 2, None);
    turn(&mut r, 3, None);
    turn(&mut r, 0, Some("5p"));
    assert_eq!(r.kans, 3);
    act(&mut r, 1, Action::Ankan(kind("6p")));
    assert_eq!(r.kans, 4);
    // Four kans by two players do not end the round.
    assert!(!r.is_over());
    assert_eq!(r.turn_seat(), Some(Seat(1)));
    assert!(
        r.legal_actions(Seat(1))
            .iter()
            .any(|a| matches!(a, Action::Discard(_)))
    );
}

#[test]
fn chankan_on_kakan() {
    let robber = "13m456p789p789s55z";
    // Robbed.
    let (mut r, mut a) = fresh(["147p147s1234z", robber, IDLE, IDLE], "2m6z", 0);
    r.melds[0] = vec![pon_meld(&mut a, "2m", 2)];
    let four = drawn(&r);
    assert_eq!(four.kind(), kind("2m"));
    act(&mut r, 0, Action::Kakan(four));
    assert!(has(&r, 1, Action::Ron));
    let ev = act(&mut r, 1, Action::Ron);
    assert!(win_yaku(&ev).contains(&Yaku::Chankan));
    match r.outcome() {
        Some(Event::Win { from, .. }) => assert_eq!(*from, Some(Seat(0))),
        other => panic!("expected a win, got {other:?}"),
    }
    assert_eq!(r.dora_indicators().len(), 1);

    // Everyone passes: the kan stands, dora shows, rinshan is drawn.
    let (mut r, mut a) = fresh(["147p147s1234z", robber, IDLE, IDLE], "2m6z", 0);
    r.melds[0] = vec![pon_meld(&mut a, "2m", 2)];
    let four = drawn(&r);
    act(&mut r, 0, Action::Kakan(four));
    let ev = act(&mut r, 1, Action::Pass);
    assert!(ev.iter().any(|e| matches!(e, Event::DoraRevealed(_))));
    assert_eq!(r.dora_indicators().len(), 2);
    assert!(matches!(r.melds(Seat(0))[0], Meld::Kakan { .. }));
    assert_eq!(r.turn_seat(), Some(Seat(0)));
    assert!(r.furiten_temp[1]);
}

#[test]
fn kokushi_cannot_rob_ankan() {
    let kokushi = "19m19p19s1234567z";
    let (mut r, mut a) = fresh(["111m147p147s1234z", kokushi, IDLE, IDLE], "1m6z", 0);
    act(&mut r, 0, Action::Ankan(kind("1m")));
    // No chankan window at all for an ankan.
    assert!(r.legal_actions(Seat(1)).is_empty());
    assert!(!r.is_over());
    assert_eq!(r.turn_seat(), Some(Seat(0)));

    // A kakan of the same tile can be robbed by kokushi.
    let (mut r, mut a2) = fresh(["147p147s1234z", kokushi, IDLE, IDLE], "1m6z", 0);
    r.melds[0] = vec![pon_meld(&mut a2, "1m", 2)];
    let fourth = drawn(&r);
    act(&mut r, 0, Action::Kakan(fourth));
    assert!(has(&r, 1, Action::Ron));
    let _ = &mut a;
}

#[test]
fn riichi_ankan_wait_change_refused() {
    // 1112m waits on 2m and 3m; an ankan of 111m would leave only a 2m tanki.
    let (mut r, _) = fresh(["1112m456p789p789s", IDLE, IDLE, IDLE], "1m6z", 0);
    r.riichi[0] = true;
    assert!(!has(&r, 0, Action::Ankan(kind("1m"))));

    // Unchanged wait: allowed.
    let (mut r, _) = fresh(["111m456p789p789s5z", IDLE, IDLE, IDLE], "1m6z", 0);
    r.riichi[0] = true;
    assert!(has(&r, 0, Action::Ankan(kind("1m"))));

    // Four in hand but the drawn tile is another: no okuri-kan.
    let (mut r, _) = fresh(["1111m456p789p789s", IDLE, IDLE, IDLE], "5z6z", 0);
    r.riichi[0] = true;
    assert!(!has(&r, 0, Action::Ankan(kind("1m"))));
}

#[test]
fn pao_recorded_on_third_dragon_call() {
    let (mut r, mut a) = fresh(
        ["7z47m147p147s1234z", "77z147m14p", IDLE, IDLE],
        "6z7z1z",
        0,
    );
    r.melds[1] = vec![pon_meld(&mut a, "5z", 2), pon_meld(&mut a, "6z", 3)];
    let seven = tile(&r, 0, "7z");
    act(&mut r, 0, Action::Discard(seven));
    let pair = pon_pair(&r, 1, "7z");
    act(&mut r, 1, Action::Pon(pair));
    assert_eq!(r.pao[1], vec![(PaoYaku::Daisangen, Seat(0))]);
}

#[test]
fn ippatsu_lost_after_pon() {
    let (mut r, _) = fresh([TENPAI, IDLE, "66z147m147p147s12z", IDLE], "9s6z7z", 0);
    let nine = tile(&r, 0, "9s");
    act(&mut r, 0, Action::Riichi(nine));
    assert!(r.ippatsu[0]);
    let d = drawn(&r);
    act(&mut r, 1, Action::Discard(d));
    assert!(r.ippatsu[0]);
    let pair = pon_pair(&r, 2, "6z");
    act(&mut r, 2, Action::Pon(pair));
    assert!(!r.ippatsu[0]);
    assert!(r.any_call);
}

#[test]
fn sp_fills_after_10_draws() {
    use crate::ability::{Personality, SeatApostle};
    use crate::game::Game;

    let rules = Rules {
        abilities: true,
        ..Rules::default()
    };
    let apostles = std::array::from_fn(|_| {
        Some(SeatApostle {
            apostle: "슈팡".to_string(),
            personality: Personality::Pure,
        })
    });
    let mut g = Game::new_with_apostles(rules, 1.into(), apostles);
    assert_eq!(g.view(Seat(0)).sp, [10, 0, 0, 0]);
    let mut seen = [0u8; 4];
    seen[0] = 1;
    let mut fired = false;
    while seen[0] < 10 {
        assert!(g.result().is_none(), "the game ended before 10 draws");
        let (seat, action) = (0..4u8)
            .map(Seat)
            .find_map(|s| {
                g.legal_actions(s)
                    .into_iter()
                    .find(|a| matches!(a, Action::Discard(_) | Action::Pass))
                    .map(|a| (s, a))
            })
            .expect("a discard or a pass");
        let ev = g.apply(seat, action).unwrap();
        for e in &ev {
            if let Event::Drew { seat, .. } = e {
                seen[seat.0 as usize] += 1;
            }
            if matches!(e, Event::AbilityUsed { .. }) {
                fired = true;
            }
        }
        if seen[0] < 10 {
            assert_eq!(g.view(Seat(0)).sp[0], seen[0] * 10);
        }
        g.start_next_round();
    }
    assert_eq!(g.view(Seat(0)).sp[0], 100);
    assert!(!fired, "an apostle without an implementation does not fire");

    // A rinshan draw is an own draw: +sp_per_draw, and it can fill the gauge.
    let (mut r, _) = fresh(["222m147p147s1234z", IDLE, IDLE, IDLE], "2m6z7z", 0);
    r.test_arm([Some("test-reactive"), None, None, None], 80);
    let ev = act(&mut r, 0, Action::Ankan(kind("2m")));
    assert!(!ev.iter().any(|e| matches!(e, Event::AbilityUsed { .. })));
    assert_eq!(r.ability[0].sp, 90);

    let (mut r, _) = fresh(["222m147p147s1234z", IDLE, IDLE, IDLE], "2m6z7z", 0);
    r.test_arm([Some("test-reactive"), None, None, None], 90);
    let ev = act(&mut r, 0, Action::Ankan(kind("2m")));
    assert!(
        ev.iter()
            .any(|e| matches!(e, Event::AbilityUsed { seat: Seat(0), .. }))
    );
    assert_eq!(r.ability[0].sp, 0);
}

fn ability_order(dealer: u8) -> Vec<Seat> {
    let (mut r, _) = fresh([D3, CHI45, "339m147p147s1234z", IDLE], "6z7z1z", 0);
    r.dealer = Seat(dealer);
    r.test_arm([None, Some("test-call"), None, Some("test-call")], 100);
    let three = tile(&r, 0, "3m");
    act(&mut r, 0, Action::Discard(three));
    act(&mut r, 1, Action::Pass);
    let pair = pon_pair(&r, 2, "3m");
    let ev = act(&mut r, 2, Action::Pon(pair));
    ev.iter()
        .filter_map(|e| match e {
            Event::AbilityUsed { seat, .. } => Some(*seat),
            _ => None,
        })
        .collect()
}

#[test]
fn simultaneous_dealer_first() {
    // Caller is seat 2. Reacting seats are 1 and 3.
    // Dealer 0 orders them 1 then 3; dealer 3 orders them 3 then 1.
    assert_eq!(ability_order(0), vec![Seat(1), Seat(3)]);
    assert_eq!(ability_order(3), vec![Seat(3), Seat(1)]);
}

/// North indicator: dora and ura are east. These winning hands contain no east.
fn no_dora(r: &mut Round) {
    r.wall.set_indicators(TileId(120), TileId(120));
}

fn expect_win(events: &[Event]) -> ([i128; 4], WinResult) {
    events
        .iter()
        .find_map(|e| match e {
            Event::Win { deltas, result, .. } => Some((*deltas, result.clone())),
            _ => None,
        })
        .expect("a win")
}

fn ability_fired(events: &[Event], seat: Seat, apostle: &str) -> bool {
    events.iter().any(|e| match e {
        Event::AbilityUsed {
            seat: s,
            apostle: name,
            ..
        } => *s == seat && name == apostle,
        _ => false,
    })
}

/// Like `fresh`, but the dealer has not drawn yet, so a first-draw ability can be armed.
fn prepared(hands: [&str; 4], live: &str, dealer: u8) -> (Round, Alloc) {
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
    (r, a)
}

fn shupang_ron(hand: &str, sp: u8) -> (Round, Vec<Event>) {
    // Winner is pinfu + tanyao on 2s. A prior draw is recorded so the ron is not renhou.
    let (mut r, _) = fresh([hand, "234m456p678s34s55p", IDLE, IDLE], "6z1z", 0);
    no_dora(&mut r);
    r.honba = 1;
    r.draws[1] = 1;
    r.test_arm([Some("슈팡"), None, None, None], sp);
    let two = tile(&r, 0, "2s");
    act(&mut r, 0, Action::Discard(two));
    let ev = act(&mut r, 1, Action::Ron);
    (r, ev)
}

#[test]
fn shupang_two_shuntsu_reduces_payment_with_honba() {
    // Closed pinfu + tanyao, 30 fu. Honba +1, then the deal-in seat's −2.
    // Payment han 1: base 240, child ron 1,000.
    let (r, ev) = shupang_ron("234m567m147p2s123z", 100);
    assert!(ability_fired(&ev, Seat(0), "슈팡"));
    assert_eq!(r.ability[0].sp, 0);
    assert_eq!(r.ability[0].uses_left, Some(0));
    let (deltas, result) = expect_win(&ev);
    assert!(result.yaku.contains(&(Yaku::Pinfu, 1)));
    assert!(result.yaku.contains(&(Yaku::Tanyao, 1)));
    assert_eq!(result.honba_han, 1);
    assert_eq!(result.dora, 0);
    assert_eq!((result.fu, result.han, result.base), (30, 1, 240));
    assert_eq!(deltas, [-1_000, 1_000, 0, 0]);
}

#[test]
fn shupang_fewer_than_two_shuntsu_no_reduction() {
    let (r, ev) = shupang_ron("147m269p369s2s123z", 100);
    assert!(!ability_fired(&ev, Seat(0), "슈팡"));
    assert_eq!(r.ability[0].sp, 100);
    let (deltas, result) = expect_win(&ev);
    assert_eq!((result.fu, result.han, result.base), (30, 3, 960));
    assert_eq!(deltas, [-3_900, 3_900, 0, 0]);
}

#[test]
fn shupang_sp_not_full_no_reduction() {
    let (r, ev) = shupang_ron("234m567m147p2s123z", 50);
    assert!(!ability_fired(&ev, Seat(0), "슈팡"));
    assert_eq!(r.ability[0].sp, 50);
    let (deltas, result) = expect_win(&ev);
    assert_eq!((result.han, result.base), (3, 960));
    assert_eq!(deltas, [-3_900, 3_900, 0, 0]);
}

fn open_tanyao(a: &mut Alloc) -> (Vec<TileId>, TileId, Meld) {
    let chi = a.tiles("234p");
    let mut tiles = [chi[0], chi[1], chi[2]];
    tiles.sort();
    let meld = Meld::Chi {
        tiles,
        called: chi[1],
        from: Seat(0),
    };
    let hand = a.tiles("567m222s678p44p");
    let win = *hand.iter().find(|t| t.kind() == kind("7p")).expect("7p");
    (hand, win, meld)
}

fn komi_then_tsumo(prior_calls: bool, sp: u8) -> (Round, Vec<Event>, Vec<Event>) {
    let (mut r, mut a) = fresh(
        [
            "37m258p369s12345z",
            CHI45,
            "246m369m147s1234z",
            "246m369m147s1234z",
        ],
        "6z7z",
        0,
    );
    if prior_calls {
        r.melds[2] = vec![pon_meld(&mut a, "9p", 0)];
        r.melds[3] = vec![pon_meld(&mut a, "9s", 0)];
    }
    no_dora(&mut r);
    r.honba = 1;
    r.test_arm([None, Some("코미"), None, None], sp);
    let three = tile(&r, 0, "3m");
    act(&mut r, 0, Action::Discard(three));
    let four = of_kind(&r, 1, "4m")[0];
    let five = of_kind(&r, 1, "5m")[0];
    let called = act(&mut r, 1, Action::Chi([four, five]));
    let (hand, win, meld) = open_tanyao(&mut a);
    r.hands[1] = hand;
    r.melds[1] = vec![meld];
    r.phase = Phase::Turn(Turn {
        seat: Seat(1),
        drawn: Some(win),
        rinshan: false,
        forbidden: Vec::new(),
        sealed: false,
    });
    let won = act(&mut r, 1, Action::Tsumo);
    (r, called, won)
}

#[test]
fn komi_third_call_adds_three_han_with_honba() {
    // Open tanyao 1 han 30 fu, ability +3, honba +1 → 5 han.
    // Child tsumo: dealer 7,700, children 3,900.
    let (r, called, won) = komi_then_tsumo(true, 100);
    assert!(ability_fired(&called, Seat(1), "코미"));
    assert_eq!(r.ability[1].sp, 0);
    assert_eq!(r.ability[1].uses_left, Some(0));
    let (deltas, result) = expect_win(&won);
    assert_eq!(result.yaku, vec![(Yaku::Tanyao, 1)]);
    assert_eq!(result.honba_han, 1);
    assert_eq!((result.fu, result.han, result.base), (30, 5, 3_840));
    assert_eq!(deltas, [-7_700, 15_500, -3_900, -3_900]);
}

#[test]
fn komi_not_third_call_no_bonus() {
    let (r, called, won) = komi_then_tsumo(false, 100);
    assert!(!ability_fired(&called, Seat(1), "코미"));
    assert_eq!(r.ability[1].sp, 100);
    let (deltas, result) = expect_win(&won);
    assert_eq!((result.fu, result.han, result.base), (30, 2, 480));
    assert_eq!(deltas, [-1_000, 2_000, -500, -500]);
}

#[test]
fn komi_sp_not_full_no_bonus() {
    let (r, called, won) = komi_then_tsumo(true, 40);
    assert!(!ability_fired(&called, Seat(1), "코미"));
    assert_eq!(r.ability[1].sp, 40);
    let (_, result) = expect_win(&won);
    assert_eq!((result.han, result.base), (2, 480));
}

fn kanna_ron(sp: u8, declare: bool) -> (Round, Vec<Event>, Vec<Event>) {
    let (mut r, _) = fresh([IDLE, TENPAI, IDLE, IDLE], "2z9s3p6z", 0);
    no_dora(&mut r);
    r.honba = 1;
    r.test_arm([None, Some("칸나"), None, None], sp);
    let first = drawn(&r);
    act(&mut r, 0, Action::Discard(first));
    let second = drawn(&r);
    let declared = if declare {
        act(&mut r, 1, Action::Riichi(second))
    } else {
        act(&mut r, 1, Action::Discard(second))
    };
    let three = tile(&r, 2, "3p");
    act(&mut r, 2, Action::Discard(three));
    let ev = act(&mut r, 1, Action::Ron);
    (r, declared, ev)
}

#[test]
fn kanna_riichi_counts_as_four_with_honba() {
    // First discard is a double riichi. Ittsu 2 + ippatsu 1 + honba 1 + riichi 4 = 8 han, 40 fu.
    // Child ron 163,840, plus the riichi stick.
    let (r, declared, ev) = kanna_ron(100, true);
    assert!(ability_fired(&declared, Seat(1), "칸나"));
    assert_eq!(r.ability[1].sp, 0);
    let (deltas, result) = expect_win(&ev);
    assert!(result.yaku.contains(&(Yaku::DoubleRiichi, 4)));
    assert!(!result.yaku.iter().any(|(y, _)| *y == Yaku::Riichi));
    assert!(result.yaku.contains(&(Yaku::Ippatsu, 1)));
    assert!(result.yaku.contains(&(Yaku::Ittsu, 2)));
    assert_eq!(result.honba_han, 1);
    assert_eq!((result.fu, result.han, result.base), (40, 8, 40_960));
    assert_eq!(deltas, [0, 163_900 + consts::RIICHI_DEPOSIT, -163_900, 0]);
}

#[test]
fn kanna_win_without_riichi_unchanged() {
    let (r, declared, ev) = kanna_ron(100, false);
    assert!(!ability_fired(&declared, Seat(1), "칸나"));
    assert!(!ability_fired(&ev, Seat(1), "칸나"));
    assert_eq!(r.ability[1].sp, 100);
    let (deltas, result) = expect_win(&ev);
    assert_eq!(result.yaku, vec![(Yaku::Ittsu, 2)]);
    assert_eq!((result.fu, result.han, result.base), (40, 3, 1_280));
    assert_eq!(deltas, [0, 5_200, -5_200, 0]);
}

#[test]
fn kanna_sp_not_full_riichi_stays_two() {
    // The draw that reaches her adds 10, which does not fill a gauge that started at 0.
    let (r, declared, ev) = kanna_ron(0, true);
    assert!(!ability_fired(&declared, Seat(1), "칸나"));
    assert_eq!(r.ability[1].sp, 10);
    let (deltas, result) = expect_win(&ev);
    assert!(result.yaku.contains(&(Yaku::DoubleRiichi, 2)));
    assert_eq!((result.han, result.base), (6, 10_240));
    assert_eq!(deltas[2], -41_000);
}

fn daya_ron(sp: u8) -> (Round, Vec<Event>, Vec<Event>) {
    let (mut r, _) = prepared(
        ["123m456p789s555z9s", "147m147p147s9s123z", IDLE, IDLE],
        "2z6z1z",
        0,
    );
    no_dora(&mut r);
    r.honba = 1;
    r.test_arm([Some("다야(퓨어샤인)"), None, None, None], sp);
    let opening = r.start_draw(Seat(0));
    let drawn = drawn(&r);
    act(&mut r, 0, Action::Discard(drawn));
    let nine = tile(&r, 1, "9s");
    act(&mut r, 1, Action::Discard(nine));
    let ev = act(&mut r, 0, Action::Ron);
    (r, opening, ev)
}

#[test]
fn daya_first_draw_haku_is_dora_with_honba() {
    // Haku triplet is a 1-han yaku and 3 ability dora. Honba +1 → 5 han, 40 fu.
    // Dealer ron ×6 = 30,720.
    let (r, opening, ev) = daya_ron(100);
    assert!(ability_fired(&opening, Seat(0), "다야(퓨어샤인)"));
    assert_eq!(r.ability[0].sp, 0);
    assert_eq!(r.ability[0].uses_left, Some(1));
    let (deltas, result) = expect_win(&ev);
    assert!(result.yaku.contains(&(Yaku::Haku, 1)));
    assert_eq!(result.dora, 3);
    assert_eq!(result.honba_han, 1);
    assert_eq!((result.fu, result.han, result.base), (40, 5, 5_120));
    assert_eq!(deltas, [30_800, -30_800, 0, 0]);
}

#[test]
fn daya_other_seat_haku_is_not_her_dora() {
    let (mut r, _) = prepared(
        ["147m147p147s9s123z", "123m456p789s555z9s", IDLE, IDLE],
        "2z6z1z",
        0,
    );
    no_dora(&mut r);
    r.honba = 1;
    r.draws[1] = 1;
    r.test_arm([Some("다야(퓨어샤인)"), None, None, None], 100);
    let opening = r.start_draw(Seat(0));
    assert!(ability_fired(&opening, Seat(0), "다야(퓨어샤인)"));
    let nine = tile(&r, 0, "9s");
    act(&mut r, 0, Action::Discard(nine));
    let ev = act(&mut r, 1, Action::Ron);
    let (deltas, result) = expect_win(&ev);
    assert_eq!(result.dora, 0);
    assert_eq!((result.han, result.base), (2, 640));
    assert_eq!(deltas, [-2_600, 2_600, 0, 0]);
}

#[test]
fn daya_sp_not_full_no_extra_dora() {
    let (r, opening, ev) = daya_ron(0);
    assert!(!ability_fired(&opening, Seat(0), "다야(퓨어샤인)"));
    assert_eq!(r.ability[0].sp, 10);
    let (deltas, result) = expect_win(&ev);
    assert_eq!(result.dora, 0);
    assert_eq!((result.han, result.base), (2, 640));
    assert_eq!(deltas, [3_900, -3_900, 0, 0]);
}

fn belita_ron(sp: u8, first: bool) -> (Round, Vec<Event>) {
    let (mut r, _) = fresh(
        ["147m147p147s9s123z", "123m456p789s555z9s", IDLE, IDLE],
        "2z6z",
        0,
    );
    no_dora(&mut r);
    r.honba = 1;
    r.draws[1] = 1;
    if first {
        r.scores[1] = consts::START_SCORE + 1_000;
    }
    r.test_arm([None, Some("벨리타"), None, None], sp);
    let nine = tile(&r, 0, "9s");
    act(&mut r, 0, Action::Discard(nine));
    let ev = act(&mut r, 1, Action::Ron);
    (r, ev)
}

#[test]
fn belita_first_place_menzen_adds_three_with_honba() {
    // Haku 1 + ability 3 + honba 1 = 5 han, 40 fu. Child ron 20,480.
    let (r, ev) = belita_ron(100, true);
    assert!(ability_fired(&ev, Seat(1), "벨리타"));
    assert_eq!(r.ability[1].sp, 0);
    let (deltas, result) = expect_win(&ev);
    assert!(result.yaku.contains(&(Yaku::Haku, 1)));
    assert_eq!(result.honba_han, 1);
    assert_eq!((result.fu, result.han, result.base), (40, 5, 5_120));
    assert_eq!(deltas, [-20_500, 20_500, 0, 0]);
}

#[test]
fn belita_not_first_menzen_adds_two_with_honba() {
    // Equal scores: seat 0 wins the tie, so seat 1 is not first. +2, han 4, child ron 10,240.
    let (r, ev) = belita_ron(100, false);
    assert!(ability_fired(&ev, Seat(1), "벨리타"));
    assert_eq!(r.rank_of(Seat(1)), 2);
    let (deltas, result) = expect_win(&ev);
    assert_eq!((result.han, result.base), (4, 2_560));
    assert_eq!(deltas, [-10_300, 10_300, 0, 0]);
}

#[test]
fn belita_open_hand_no_bonus() {
    let (mut r, mut a) = fresh(
        [
            "147m258p369s7p123z",
            "567m222s68p44p",
            "246m369m147s1234z",
            "246m369m147s1234z",
        ],
        "2z6z",
        0,
    );
    let chi = a.tiles("234p");
    let mut tiles = [chi[0], chi[1], chi[2]];
    tiles.sort();
    r.melds[1] = vec![Meld::Chi {
        tiles,
        called: chi[1],
        from: Seat(0),
    }];
    no_dora(&mut r);
    r.honba = 1;
    r.draws[1] = 1;
    r.test_arm([None, Some("벨리타"), None, None], 100);
    let seven = tile(&r, 0, "7p");
    act(&mut r, 0, Action::Discard(seven));
    let ev = act(&mut r, 1, Action::Ron);
    assert!(!ability_fired(&ev, Seat(1), "벨리타"));
    assert_eq!(r.ability[1].sp, 100);
    let (deltas, result) = expect_win(&ev);
    assert_eq!(result.yaku, vec![(Yaku::Tanyao, 1)]);
    assert_eq!((result.fu, result.han, result.base), (30, 2, 480));
    assert_eq!(deltas, [-2_000, 2_000, 0, 0]);
}

#[test]
fn belita_sp_not_full_no_bonus() {
    let (r, ev) = belita_ron(0, true);
    assert!(!ability_fired(&ev, Seat(1), "벨리타"));
    assert_eq!(r.ability[1].sp, 0);
    let (deltas, result) = expect_win(&ev);
    assert_eq!((result.han, result.base), (2, 640));
    assert_eq!(deltas, [-2_600, 2_600, 0, 0]);
}

fn discard_drawn(r: &mut Round) -> Vec<Event> {
    let seat = r.turn_seat().expect("someone is to act").0;
    let tile = drawn(r);
    let ev = act(r, seat, Action::Discard(tile));
    pass_all(r);
    ev
}

#[test]
fn raika_seals_target_for_three_draws() {
    let (mut r, _) = fresh(
        ["123456789m1234z", IDLE, IDLE, IDLE],
        "5z6z7z5z6z7z5z6z7z5z6z7z8m9m",
        0,
    );
    r.test_arm([Some("라이카"), Some("test-reactive"), None, None], 100);
    assert!(has(
        &r,
        0,
        Action::UseAbility {
            target: Some(Seat(1)),
            choice: None,
        }
    ));
    let mut ev = act(
        &mut r,
        0,
        Action::UseAbility {
            target: Some(Seat(1)),
            choice: None,
        },
    );
    assert!(ability_fired(&ev, Seat(0), "라이카"));
    assert_eq!(r.ability[0].sp, 0);
    assert_eq!(r.ability[0].uses_left, Some(0));
    assert!(r.visible_effects().iter().any(|e| matches!(
        e,
        crate::ability::VisibleEffect::Sealed {
            seat: Seat(1),
            draws: 3
        }
    )));
    while r.draws[1] < 3 {
        ev.extend(discard_drawn(&mut r));
    }
    assert!(!ability_fired(&ev, Seat(1), "test-reactive"));
    while r.draws[1] < 4 {
        ev.extend(discard_drawn(&mut r));
    }
    assert!(ability_fired(&ev, Seat(1), "test-reactive"));
}

#[test]
fn raika_mixed_suits_not_offered() {
    let (mut r, _) = fresh([IDLE, IDLE, IDLE, IDLE], "5z6z", 0);
    r.test_arm([Some("라이카"), None, None, None], 100);
    assert!(
        !r.legal_actions(Seat(0))
            .iter()
            .any(|a| matches!(a, Action::UseAbility { .. }))
    );
}

#[test]
fn raika_sp_not_full_not_offered() {
    let (mut r, _) = fresh(["123456789m1234z", IDLE, IDLE, IDLE], "5z6z", 0);
    r.test_arm([Some("라이카"), None, None, None], 0);
    assert!(
        !r.legal_actions(Seat(0))
            .iter()
            .any(|a| matches!(a, Action::UseAbility { .. }))
    );
}

fn rete_ready() -> (Round, TileId, TileId) {
    let (mut r, mut a) = fresh([IDLE, HAKU, IDLE9, IDLE], "6z7z2z3z9s", 0);
    let nine = a.take(kind("9s"));
    let east = a.take(kind("1z"));
    for tile in [nine, east] {
        r.rivers[1].push(RiverTile {
            tile,
            tsumogiri: false,
            riichi_declare: false,
            called_by: None,
            face_down: None,
        });
    }
    r.test_arm([None, Some("레테"), None, None], 100);
    discard_drawn(&mut r);
    (r, nine, east)
}

#[test]
fn rete_erases_only_the_chosen_tile() {
    let (mut r, nine, east) = rete_ready();
    act(
        &mut r,
        1,
        Action::UseAbility {
            target: None,
            choice: Some(0),
        },
    );
    assert_eq!(r.ability[1].uses_left, Some(1));
    assert!(r.river(Seat(1)).iter().any(|t| t.tile == east));
    assert!(r.river(Seat(1)).iter().all(|t| t.tile != nine));
    discard_drawn(&mut r);
    assert!(!r.is_furiten(Seat(1)));
    let nine = tile(&r, 2, "9s");
    act(&mut r, 2, Action::Discard(nine));
    assert!(has(&r, 1, Action::Ron));
}

#[test]
fn rete_other_tile_keeps_furiten() {
    let (mut r, _, _) = rete_ready();
    act(
        &mut r,
        1,
        Action::UseAbility {
            target: None,
            choice: Some(1),
        },
    );
    discard_drawn(&mut r);
    assert!(r.is_furiten(Seat(1)));
    let nine = tile(&r, 2, "9s");
    act(&mut r, 2, Action::Discard(nine));
    assert!(!has(&r, 1, Action::Ron));
}

#[test]
fn rete_sp_not_full_or_empty_river_not_offered() {
    let (mut r, mut a) = fresh([IDLE, HAKU, IDLE, IDLE], "6z7z", 0);
    r.test_arm([None, Some("레테"), None, None], 100);
    discard_drawn(&mut r);
    assert!(
        !r.legal_actions(Seat(1))
            .iter()
            .any(|act| matches!(act, Action::UseAbility { .. }))
    );
    let nine = a.take(kind("9s"));
    r.rivers[1].push(RiverTile {
        tile: nine,
        tsumogiri: false,
        riichi_declare: false,
        called_by: None,
        face_down: None,
    });
    r.ability[1].sp = 0;
    assert!(
        !r.legal_actions(Seat(1))
            .iter()
            .any(|act| matches!(act, Action::UseAbility { .. }))
    );
}

fn yomi_to_choice(sp: u8) -> Round {
    let (mut r, _) = fresh(
        [IDLE, TENPAI, "123p456p789p55s22m", IDLE],
        "6z7z6z7z6z2m6z7z",
        0,
    );
    r.test_arm([None, Some("요미"), None, None], sp);
    discard_drawn(&mut r);
    let tile = drawn(&r);
    act(&mut r, 1, Action::Riichi(tile));
    pass_all(&mut r);
    for _ in 0..3 {
        discard_drawn(&mut r);
    }
    r
}

#[test]
fn yomi_picks_one_of_three_and_hides_the_discard_until_ron() {
    let mut r = yomi_to_choice(100);
    let tiles = r.wall_choice_for(Seat(1)).expect("요미 chooses her draw");
    assert_eq!(tiles.len(), 3);
    assert!(r.wall_choice_for(Seat(0)).is_none());
    let chosen = tiles[0];
    let kept = [tiles[1], tiles[2]];
    act(
        &mut r,
        1,
        Action::UseAbility {
            target: None,
            choice: Some(0),
        },
    );
    assert_eq!(drawn(&r), chosen);
    assert_eq!(r.wall.peek_front(2), kept);
    let ev = act(&mut r, 1, Action::Discard(chosen));
    assert_eq!(
        r.river(Seat(1)).last().map(|t| t.face_down),
        Some(Some(true))
    );
    assert!(
        !r.river_for(Seat(0), Seat(1))
            .iter()
            .any(|t| t.tile == chosen)
    );
    assert_eq!(
        r.river_for(Seat(0), Seat(1)).last().map(|t| t.tile),
        Some(FACE_DOWN_TILE)
    );
    assert!(
        r.river_for(Seat(1), Seat(1))
            .iter()
            .any(|t| t.tile == chosen)
    );
    let hidden = crate::game::Game::events_for(Seat(0), &ev);
    assert!(
        !hidden
            .iter()
            .any(|e| matches!(e, Event::Discarded { tile, .. } if *tile == chosen))
    );
    assert!(has(&r, 2, Action::Ron));
    let won = act(&mut r, 2, Action::Ron);
    assert_eq!(
        r.river_for(Seat(0), Seat(1)).last().map(|t| t.tile),
        Some(chosen)
    );
    let revealed = crate::game::Game::events_for(Seat(0), &won);
    assert!(
        revealed
            .iter()
            .any(|e| matches!(e, Event::Win { win_tile, .. } if *win_tile == chosen))
    );
}

#[test]
fn yomi_middle_choice_keeps_the_other_two_in_order() {
    let mut r = yomi_to_choice(100);
    let tiles = r.wall_choice_for(Seat(1)).expect("three tiles");
    act(
        &mut r,
        1,
        Action::UseAbility {
            target: None,
            choice: Some(1),
        },
    );
    assert_eq!(drawn(&r), tiles[1]);
    assert_eq!(r.wall.peek_front(2), vec![tiles[0], tiles[2]]);
}

#[test]
fn yomi_sp_not_full_no_choice_and_discards_stay_visible() {
    let mut r = yomi_to_choice(0);
    assert!(r.wall_choice_for(Seat(1)).is_none());
    assert_eq!(r.turn_seat(), Some(Seat(1)));
    let tile = drawn(&r);
    discard_drawn(&mut r);
    assert_eq!(r.river(Seat(1)).last().map(|t| t.face_down), Some(None));
    assert_eq!(
        r.river_for(Seat(0), Seat(1)).last().map(|t| t.tile),
        Some(tile)
    );
}

#[test]
fn ide_makes_haitei_her_draw_at_four_han() {
    let (mut r, _) = prepared(["123m456p789s555z9s", IDLE, IDLE, IDLE], "9s6z", 0);
    no_dora(&mut r);
    r.honba = 1;
    r.draws[0] = 1;
    r.test_arm([Some("이드"), None, None, None], 100);
    let ev = r.start_draw(Seat(0));
    assert!(ability_fired(&ev, Seat(0), "이드"));
    assert_eq!(r.dead_tiles(), 15);
    assert_eq!(r.wall_remaining(), 0);
    assert_eq!(drawn(&r).kind(), kind("9s"));
    let won = act(&mut r, 0, Action::Tsumo);
    let (deltas, result) = expect_win(&won);
    assert!(result.yaku.contains(&(Yaku::Haitei, 4)));
    assert!(result.yaku.contains(&(Yaku::Haku, 1)));
    assert!(result.yaku.contains(&(Yaku::MenzenTsumo, 1)));
    assert_eq!(result.honba_han, 1);
    assert_eq!(result.dora, 0);
    // 40 fu, 7 han: base 20,480. Dealer tsumo is 40,960 rounded up to 41,000 each.
    assert_eq!((result.fu, result.han, result.base), (40, 7, 20_480));
    assert_eq!(deltas, [123_000, -41_000, -41_000, -41_000]);
}

#[test]
fn ide_too_many_tiles_or_sp_short_does_not_move() {
    let (mut r, _) = prepared(
        ["123m456p789s555z9s", IDLE, IDLE, IDLE],
        "9s6z1z2z3z4z5z6z7z",
        0,
    );
    r.test_arm([Some("이드"), None, None, None], 100);
    let ev = r.start_draw(Seat(0));
    assert!(!ability_fired(&ev, Seat(0), "이드"));
    assert_eq!(r.dead_tiles(), 14);
    assert_eq!(r.wall_remaining(), 8);

    let (mut r, _) = prepared(["123m456p789s555z9s", IDLE, IDLE, IDLE], "9s6z", 0);
    r.test_arm([Some("이드"), None, None, None], 0);
    let ev = r.start_draw(Seat(0));
    assert!(!ability_fired(&ev, Seat(0), "이드"));
    assert_eq!(r.dead_tiles(), 14);
    assert_eq!(r.wall_remaining(), 1);
    assert_eq!(r.ability[0].sp, 10);
}

fn epica_chi(prior_calls: bool, sp: u8) -> (Round, Vec<Event>) {
    let (mut r, mut a) = fresh(
        [
            "37m258p369s12345z",
            CHI45,
            "246m369m147s1234z",
            "246m369m147s1234z",
        ],
        "6z7z",
        0,
    );
    if prior_calls {
        r.melds[2] = vec![pon_meld(&mut a, "9p", 0)];
        r.melds[3] = vec![pon_meld(&mut a, "9s", 0)];
    }
    r.test_arm([None, Some("에피카"), None, None], sp);
    let three = tile(&r, 0, "3m");
    act(&mut r, 0, Action::Discard(three));
    let four = of_kind(&r, 1, "4m")[0];
    let five = of_kind(&r, 1, "5m")[0];
    let called = act(&mut r, 1, Action::Chi([four, five]));
    (r, called)
}

fn boosted_draw_amount(seed: u64, boost: u8) -> (TileId, Vec<Event>) {
    let (mut r, _) = prepared([TENPAI, IDLE, IDLE, IDLE], "1z3p6z", 0);
    r.test_arm([Some("에피카"), None, None, None], 100);
    r.test_boost(Seat(0), boost);
    r.reseed_ability(seed.into(), 3);
    let ev = r.start_draw(Seat(0));
    (drawn(&r), ev)
}

#[test]
fn epica_third_call_boosts_four_draws_from_the_ability_stream() {
    let (r, called) = epica_chi(true, 100);
    assert!(ability_fired(&called, Seat(1), "에피카"));
    assert_eq!(r.test_odds(Seat(1)), 4);
    let (r, called) = epica_chi(false, 100);
    assert!(!ability_fired(&called, Seat(1), "에피카"));
    assert_eq!(r.test_odds(Seat(1)), 0);
    let (r, called) = epica_chi(true, 0);
    assert!(!ability_fired(&called, Seat(1), "에피카"));
    assert_eq!(r.test_odds(Seat(1)), 0);

    let mut swapped = None;
    let mut skipped = None;
    for seed in 0..40u64 {
        let (tile, ev) = boosted_draw_amount(seed, 3);
        let did = ev.iter().any(|e| matches!(e, Event::WallSwapped { .. }));
        if did && swapped.is_none() {
            swapped = Some((seed, tile));
        }
        if !did && skipped.is_none() {
            skipped = Some(seed);
        }
    }
    let (seed, tile) = swapped.expect("some ability-stream seed swaps");
    let skipped = skipped.expect("some ability-stream seed does not swap");
    let (again, ev) = boosted_draw_amount(seed, 3);
    assert_eq!(again, tile);
    assert!(
        ev.iter()
            .any(|e| matches!(e, Event::WallSwapped { tile: got, .. } if *got == tile))
    );
    let (natural, quiet) = boosted_draw_amount(seed, 0);
    assert_ne!(natural, tile);
    assert!(
        quiet
            .iter()
            .all(|e| !matches!(e, Event::WallSwapped { .. }))
    );
    let (same, _) = boosted_draw_amount(skipped, 3);
    let (plain, _) = boosted_draw_amount(skipped, 0);
    assert_eq!(same, plain);
    let filtered = crate::game::Game::events_for(Seat(0), &boosted_draw_amount(seed, 3).1);
    assert!(
        filtered
            .iter()
            .all(|e| !matches!(e, Event::WallSwapped { .. }))
    );
}

#[test]
fn pre_win_zero_han_blocks_tsumo() {
    let (mut r, mut a) = fresh([IDLE, "123m456p234s9s", IDLE, IDLE], "1z9s2z", 0);
    no_dora(&mut r);
    r.melds[1].push(pon_meld(&mut a, "5z", 0));
    r.any_call = true;
    r.mods.winner_reduce[1] = 1;
    let d = drawn(&r);
    act(&mut r, 0, Action::Discard(d));
    assert_eq!(r.turn_seat(), Some(Seat(1)));
    assert!(!has(&r, 1, Action::Tsumo));
    assert_eq!(r.apply(Seat(1), Action::Tsumo), Err(ActionError::Illegal));
}

#[test]
fn pre_win_zero_han_blocks_ron() {
    let (mut r, mut a) = fresh([IDLE9, "123m456p234s9s", IDLE, IDLE], "1z2z3z", 0);
    no_dora(&mut r);
    r.melds[1].push(pon_meld(&mut a, "5z", 2));
    r.any_call = true;
    r.draws[1] = 1;
    r.mods.reduce_han[0] = 1;
    let nine = tile(&r, 0, "9s");
    act(&mut r, 0, Action::Discard(nine));
    assert_eq!(r.turn_seat(), Some(Seat(1)));
    assert!(!has(&r, 1, Action::Ron));
    assert!(!r.furiten_temp[1]);
}

#[test]
fn post_win_zero_han_reduction_draws_and_rotates_for_non_dealer() {
    let (mut r, mut a) = fresh([IDLE9, "123m456p234s9s", IDLE, IDLE], "1z2z3z", 0);
    no_dora(&mut r);
    r.melds[1].push(pon_meld(&mut a, "5z", 2));
    r.any_call = true;
    r.draws[1] = 1;
    r.test_arm([Some("알레트"), None, None, None], 100);
    let nine = tile(&r, 0, "9s");
    act(&mut r, 0, Action::Discard(nine));
    assert!(has(&r, 1, Action::Ron));
    let ev = act(&mut r, 1, Action::Ron);
    assert!(ability_fired(&ev, Seat(0), "알레트"));
    assert!(!ev.iter().any(|e| matches!(e, Event::Win { .. })));
    let draw = ev
        .iter()
        .find_map(|e| match e {
            Event::Draw {
                tenpai,
                deltas,
                scores_after,
                ..
            } => Some((*tenpai, *deltas, *scores_after)),
            _ => None,
        })
        .expect("a Draw event");
    assert!(!draw.0[0], "dealer must not be tenpai so dealer rotates");
    assert_eq!(draw.1, [0; 4]);
    assert_eq!(draw.2, [consts::START_SCORE; 4]);
    assert!(matches!(r.outcome(), Some(Event::Draw { .. })));
}

#[test]
fn post_win_zero_han_reduction_draws_and_extends_for_dealer() {
    let (mut r, mut a) = fresh(["123m456p234s9s", IDLE9, IDLE, IDLE], "1z2z3z", 0);
    no_dora(&mut r);
    r.melds[0].push(pon_meld(&mut a, "5z", 2));
    r.any_call = true;
    r.test_arm([None, Some("알레트"), None, None], 100);
    let d = drawn(&r);
    act(&mut r, 0, Action::Discard(d));
    let nine = tile(&r, 1, "9s");
    act(&mut r, 1, Action::Discard(nine));
    assert!(has(&r, 0, Action::Ron));
    let ev = act(&mut r, 0, Action::Ron);
    assert!(ability_fired(&ev, Seat(1), "알레트"));
    assert!(!ev.iter().any(|e| matches!(e, Event::Win { .. })));
    let draw = ev
        .iter()
        .find_map(|e| match e {
            Event::Draw {
                tenpai,
                deltas,
                scores_after,
                ..
            } => Some((*tenpai, *deltas, *scores_after)),
            _ => None,
        })
        .expect("a Draw event");
    assert!(
        draw.0[0],
        "dealer declarer must be tenpai so dealer extends"
    );
    assert_eq!(draw.1, [0; 4]);
    assert_eq!(draw.2, [consts::START_SCORE; 4]);
    assert!(matches!(r.outcome(), Some(Event::Draw { .. })));
}

#[test]
fn yakuman_is_immune_to_zero_han_block_and_draw() {
    let (mut r, _) = fresh(["19m19p19s1234567z", IDLE, IDLE, IDLE], "7z", 0);
    no_dora(&mut r);
    r.mods.winner_reduce[0] = 20;
    assert!(has(&r, 0, Action::Tsumo));
    let ev = act(&mut r, 0, Action::Tsumo);
    let (deltas, result) = expect_win(&ev);
    assert!(result.yaku.iter().any(|&(_, h)| h >= 13));
    assert!(deltas[0] > 0);
}

include!("bundle1_tests.rs");
include!("bundle2_tests.rs");
include!("bundle3_tests.rs");

include!("bundle4_tests.rs");
include!("bundle5_tests.rs");
include!("bundle6_tests.rs");
include!("task6_tests.rs");
include!("v2_tests.rs");
include!("v2_passive_tests_a.rs");
include!("v2_passive_tests_b.rs");
include!("v2_active_tests.rs");
