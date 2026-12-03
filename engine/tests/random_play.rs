//! Random play: whole games with uniformly random legal actions.

use engine::action::Action;
use engine::event::Event;
use engine::game::Game;
use engine::rules::{GameLength, Rules, consts};
use engine::tile::Seat;
use proptest::prelude::*;

const MAX_ACTIONS: usize = 20_000;

/// splitmix64: a tiny deterministic generator for the action choices.
struct Choices(u64);

impl Choices {
    fn next(&mut self, n: usize) -> usize {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((z ^ (z >> 31)) % n as u64) as usize
    }
}

/// Play a whole game; returns the full event log. Panics on any broken invariant.
fn play(game_seed: u64, choice_seed: u64, length: GameLength) -> Vec<Event> {
    let rules = Rules {
        length,
        ..Rules::default()
    };
    let mut game = Game::new(rules, game_seed.into());
    let mut log: Vec<Event> = game.opening_events().to_vec();
    let mut choices = Choices(choice_seed);
    for _ in 0..MAX_ACTIONS {
        if game.result().is_some() {
            break;
        }
        let options: Vec<(Seat, Action)> = (0..4u8)
            .flat_map(|s| {
                game.legal_actions(Seat(s))
                    .into_iter()
                    .map(move |a| (Seat(s), a))
            })
            .collect();
        assert!(!options.is_empty(), "stuck: no seat has a legal action");
        let (seat, action) = options[choices.next(options.len())];
        let events = game
            .apply(seat, action)
            .unwrap_or_else(|e| panic!("legal action {action:?} of {seat:?} refused: {e:?}"));
        assert_eq!(
            game.scores().iter().sum::<i128>() + game.deposits(),
            consts::TOTAL_POINTS,
            "points not conserved after {action:?} by {seat:?}"
        );
        for e in &events {
            if let Event::Drew { seat: s, tile } = e {
                for other in (0..4u8).map(Seat).filter(|o| o != s) {
                    let seen = Game::events_for(other, std::slice::from_ref(e));
                    assert_eq!(seen, vec![Event::DrewHidden { seat: *s }]);
                    assert!(!game.view(other).my_hand.contains(tile));
                }
            }
        }
        log.extend(events);
        log.extend(game.start_next_round());
    }
    let result = game
        .result()
        .expect("the game ends within the action limit");
    assert_eq!(
        result.final_scores.iter().sum::<i128>(),
        consts::TOTAL_POINTS
    );
    assert_eq!(game.deposits(), 0);
    let ended = log
        .iter()
        .filter(|e| matches!(e, Event::Win { .. } | Event::Draw { .. }))
        .count();
    assert!(ended >= 4, "a game has at least four rounds");
    log
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(200))]

    #[test]
    fn random_games_finish_and_conserve_points(seed in any::<u64>(), choice in any::<u64>()) {
        let length = if seed % 2 == 0 { GameLength::Hanchan } else { GameLength::Tonpuu };
        play(seed, choice, length);
    }
}

#[test]
fn same_seed_same_choices_same_log() {
    for seed in [1u64, 2, 3] {
        let a = play(seed, seed * 7, GameLength::Hanchan);
        let b = play(seed, seed * 7, GameLength::Hanchan);
        assert_eq!(a, b);
        let c = play(seed, seed * 7 + 1, GameLength::Hanchan);
        assert_ne!(a, c, "different choices should differ");
    }
}
