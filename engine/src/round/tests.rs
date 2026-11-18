use super::*;
use crate::hand::counts_from_notation;
use crate::yaku::Yaku;
use rand::SeedableRng;
use rand_chacha::ChaCha8Rng;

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
        TileId(kind.0 * 4 + COPY[n])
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
        Wall::shuffled(&mut ChaCha8Rng::seed_from_u64(7)),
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
    let (mut r, _) = fresh([IDLE, HAKU, IDLE, IDLE], "5z9s1z", 0);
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
    let (mut r, _) = fresh([IDLE, HAKU, IDLE, IDLE], "5z9s", 0);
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
        Some(Event::Draw { tenpai, hands }) => {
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
