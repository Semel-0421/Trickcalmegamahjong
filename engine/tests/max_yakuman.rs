use engine::action::Action;
use engine::event::Event;
use engine::round::Round;
use engine::rules::{Rules, consts::START_SCORE};
use engine::seed::{GameSeed, STREAM_WALL, round_rng};
use engine::tile::{Seat, TileKind};
use engine::wall::Wall;
use engine::yaku::Yaku::*;

#[test]
fn four_wind_ankan_after_double_riichi_win_on_last_discard() {
    // First 52 tiles are dealt round-robin. The dealer starts with all four
    // wind triplets and one white dragon. Each fourth wind is a later draw.
    let mut slots = [None; 136];
    for i in 0..12 {
        slots[i * 4] = Some(27 + (i / 3) as u8);
    }
    slots[48] = Some(31);
    for i in 0..4 {
        slots[56 + 4 * i] = Some(27 + i as u8);
    }
    slots[117] = Some(31); // Four rinshan draws shorten the live wall by four.
    slots[134] = Some(31);
    slots[135] = Some(31);
    let mut filler = (0..34)
        .filter(|k| !(27..=31).contains(k))
        .flat_map(|k| [k; 4]);
    let front = slots.map(|k| TileKind(k.unwrap_or_else(|| filler.next().unwrap())));
    let seed = GameSeed::from(1);
    let wall = Wall::with_front(&mut round_rng(&seed, STREAM_WALL, 0), &front);
    let (mut round, _) = Round::new(
        Rules::default(),
        wall,
        Seat(0),
        TileKind(27),
        0,
        [START_SCORE; 4],
        0,
        &Default::default(),
        Default::default(),
        &seed,
        0,
    );
    while !round.is_over() {
        if let Some(seat) = round.turn_seat() {
            let drawn = round.drawn(seat).unwrap();
            let action = if seat == Seat(0) && !round.in_riichi(seat) {
                Action::Riichi(drawn)
            } else if seat == Seat(0) && (27..=30).contains(&drawn.kind().0) {
                Action::Ankan(drawn.kind())
            } else {
                Action::Discard(drawn)
            };
            round.apply(seat, action).unwrap();
        } else {
            let seat = (0..4)
                .map(Seat)
                .find(|&s| round.legal_actions(s).contains(&Action::Pass))
                .unwrap();
            let action = if seat == Seat(0) && round.wall_remaining() == 0 {
                Action::Ron
            } else {
                Action::Pass
            };
            round.apply(seat, action).unwrap();
        }
    }
    let Some(Event::Win {
        result,
        scores_after,
        ..
    }) = round.outcome()
    else {
        panic!("expected ron")
    };
    let mut units = 0;
    for entry in [
        (Daisuushii, 26),
        (SuuankouTanki, 26),
        (Tsuuiisou, 13),
        (Suukantsu, 13),
        (SekijouSannen, 13),
    ] {
        assert!(result.yaku.contains(&entry));
        units += entry.1 / 13;
    }
    assert_eq!(units, 7);
    assert!(scores_after[0] > i128::from(i64::MAX));
    assert!(scores_after[0] < i128::MAX);
    assert_eq!(scores_after.iter().sum::<i128>(), 4 * START_SCORE);
    assert_eq!(result.yaku.iter().filter(|(_, han)| *han >= 13).count(), 5);
}
