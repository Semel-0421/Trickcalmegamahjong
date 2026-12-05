//! Dev-only rigged first hands for checking the win effect by eye.
//!
//! Compiled only with `--features dev-deal` (or in tests); a normal or release build has no
//! hook at all. Start the server with
//! `TRICKCAL_DEV_DEAL=ron cargo run -p server --features dev-deal` (add `TRICKCAL_BOT_MS=300`
//! for readable pacing) and press 빠른 시작 in the client.
//!
//! - `ron`: seat 1 (a bot) is dealer and discards 9m on the very first turn; seat 2 (a bot)
//!   rons it with a closed chinitsu (6 han, haneman). The discard lands in seat 1's river.
//! - `tenhou_kokushi13`: seat 0 is dealer and draws 9s on a thirteen-sided kokushi wait.
//! - `ron_self`: you (seat 0) are dealer; discard the 9m you draw first (your 14th tile) and
//!   seat 1 (a bot) rons it.
//!
//! Apostle abilities still run, so an ability may occasionally disturb the rigged tiles.

use engine::{
    dice::DiceRoll,
    seed::{GameSeed, STREAM_WALL, round_rng},
    tile::{Seat, TileKind},
    wall::Wall,
};

pub(crate) struct DevDeal {
    pub dice: DiceRoll,
    pub wall: Wall,
}

/// `TRICKCAL_DEV_DEAL`, read each time a game starts. Unknown values are ignored.
#[cfg(feature = "dev-deal")]
pub(crate) fn from_env(seed: &GameSeed) -> Option<DevDeal> {
    build(&std::env::var("TRICKCAL_DEV_DEAL").ok()?, seed)
}

/// Kinds of a notation like `"123p45s"`, in order.
fn kinds(notation: &str) -> Vec<TileKind> {
    let mut digits = Vec::new();
    let mut out = Vec::new();
    for c in notation.chars() {
        if let Some(d) = c.to_digit(10) {
            digits.push(d as u8);
            continue;
        }
        let base = match c {
            'm' => 0,
            'p' => 9,
            's' => 18,
            'z' => 27,
            _ => panic!("bad notation {notation}"),
        };
        out.extend(digits.drain(..).map(|d| TileKind(base + d - 1)));
    }
    out
}

pub(crate) fn build(name: &str, seed: &GameSeed) -> Option<DevDeal> {
    // The first roll makes seat 1 the roller; the second picks the dealer counted from it.
    let dealer = match name {
        "ron" => Seat(1),
        "ron_self" | "tenhou_kokushi13" => Seat(0),
        _ => return None,
    };
    let dice = DiceRoll::from_rolls([[1, 1], [2, if dealer == Seat(1) { 3 } else { 2 }]]);
    assert_eq!(dice.dealer, dealer);
    let winner = Seat((dealer.0 + 1) % 4);
    let mut spare = [kinds("1357p2468s12345z"), kinds("2468p1357s34567z")].into_iter();
    let mut hands: [Vec<TileKind>; 4] = Default::default();
    for seat in 0..4u8 {
        hands[seat as usize] = if Seat(seat) == dealer && name == "tenhou_kokushi13" {
            kinds("19m19p19s1234567z")
        } else if Seat(seat) == dealer {
            kinds("123p456p789p12s55s")
        } else if Seat(seat) == winner {
            kinds("234m567m789m11m99m")
        } else {
            spare.next().expect("two spare hands")
        };
    }
    let mut front: Vec<TileKind> = (0..52).map(|k| hands[k % 4][k / 4]).collect();
    // The dealer completes kokushi or draws the tile to discard for ron.
    front.push(
        kinds(if name == "tenhou_kokushi13" {
            "9s"
        } else {
            "9m"
        })[0],
    );
    let wall = Wall::with_front(&mut round_rng(seed, STREAM_WALL, 0), &front);
    Some(DevDeal { dice, wall })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::apostle::SeatApostle;
    use crate::play::Play;
    use bot::{BotProfile, choose_with};
    use engine::{event::Event, rules::GameLength};

    fn apostles() -> [SeatApostle; 4] {
        std::array::from_fn(|_| SeatApostle {
            name: "test".into(),
            personality: protocol::Personality::Pure,
        })
    }

    /// Plays every seat with the bot until the round ends in a ron.
    fn run(name: &str) -> (usize, Seat, Seat, engine::win::WinResult) {
        let seed = GameSeed::from(7);
        let deal = build(name, &seed).unwrap();
        let mut play = Play::new_rigged(
            GameLength::Tonpuu,
            seed,
            apostles(),
            true,
            deal.dice,
            deal.wall,
        )
        .unwrap();
        let mut discards = 0;
        for _ in 0..50 {
            let Some(seat) = (0..4)
                .map(Seat)
                .find(|s| !play.game.legal_actions(*s).is_empty())
            else {
                break;
            };
            let view = play.game.view(seat);
            let action = choose_with(&view, &BotProfile::standard(), Some("test"));
            let mut probe = play.game.clone();
            let events = probe.apply(seat, action).unwrap();
            if let Some(Event::Win {
                winner,
                from,
                result,
                ..
            }) = events.iter().find(|e| matches!(e, Event::Win { .. }))
            {
                return (discards, *winner, from.unwrap(), result.clone());
            }
            if events.iter().any(|e| matches!(e, Event::Discarded { .. })) {
                discards += 1;
            }
            play.apply(seat, action, [true; 4]).unwrap();
        }
        panic!("no win");
    }

    fn assert_mangan_plus(result: &engine::win::WinResult) {
        let han = result.han - result.honba_han;
        assert!(
            han >= 5 || result.fu * 2u32.pow(han + 2) >= 2000,
            "han {han}"
        );
    }

    #[test]
    fn ron_deal_has_a_bot_ron_a_bot_on_the_first_discard() {
        let (discards, winner, from, result) = run("ron");
        assert_eq!((discards, winner, from), (1, Seat(2), Seat(1)));
        assert_mangan_plus(&result);
    }

    #[test]
    fn ron_self_deal_has_the_local_seat_discard_into_a_bot_ron() {
        let (discards, winner, from, result) = run("ron_self");
        assert_eq!((discards, winner, from), (1, Seat(1), Seat(0)));
        assert_mangan_plus(&result);
    }

    #[test]
    fn tenhou_kokushi13_then_dealer_continues() {
        use engine::{action::Action, yaku::Yaku};
        use protocol::ServerMsg;

        let seed = GameSeed::from(7);
        let deal = build("tenhou_kokushi13", &seed).unwrap();
        let mut play = Play::new_rigged(
            GameLength::Tonpuu,
            seed,
            apostles(),
            true,
            deal.dice,
            deal.wall,
        )
        .unwrap();
        let messages = play.apply(Seat(0), Action::Tsumo, [true; 4]).unwrap();
        let result = messages
            .iter()
            .find_map(|(_, msg)| {
                let ServerMsg::Update { events, .. } = msg else {
                    return None;
                };
                events.iter().find_map(|event| match event {
                    Event::Win {
                        winner: Seat(0),
                        from: None,
                        result,
                        ..
                    } => Some(result),
                    _ => None,
                })
            })
            .unwrap();
        assert!(result.yaku.contains(&(Yaku::Tenhou, 13)));
        assert!(result.yaku.contains(&(Yaku::Kokushi13, 26)));
        assert_eq!(
            result
                .yaku
                .iter()
                .filter(|(_, h)| *h >= 13)
                .map(|(_, h)| h)
                .sum::<u32>(),
            39
        );
        let scores = play.game.scores();
        assert!(play.game.is_between_rounds());
        assert!(
            !play
                .start_next_round(|| Ok([1; 16]), [true; 4])
                .unwrap()
                .is_empty()
        );
        assert_eq!(play.game.round_label(), (TileKind(27), 1));
        assert_eq!(play.game.honba(), 1);
        assert_eq!(play.game.scores(), scores);
        let discard = play
            .game
            .legal_actions(Seat(0))
            .into_iter()
            .find(|a| matches!(a, Action::Discard(_)))
            .unwrap();
        play.apply(Seat(0), discard, [true; 4]).unwrap();
    }

    #[test]
    fn unknown_names_are_ignored() {
        assert!(build("nope", &GameSeed::from(1)).is_none());
    }
}
