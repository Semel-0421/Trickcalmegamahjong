//! Core behaviour of SP, limits, seals and dummy abilities.
//! Dummy apostles exist only in test builds (`registry`).

use super::*;
use crate::ability::state::FLAG_ADD_HAN;
use crate::action::{Action, ActionError};
use crate::event::Event;
use crate::game::Game;
use crate::rules::{GameLength, Rules, consts};
use crate::seed::{STREAM_WALL, round_rng};
use crate::tile::{Seat, TileKind};
use crate::wall::Wall;
use proptest::prelude::*;

fn rules_on() -> Rules {
    Rules {
        abilities: true,
        length: GameLength::Hanchan,
        ..Rules::default()
    }
}

fn seat_apostle(name: &str) -> SeatApostle {
    SeatApostle {
        apostle: name.to_string(),
        personality: Personality::Pure,
    }
}

fn game_with(names: [Option<&str>; 4]) -> Game {
    let apostles = std::array::from_fn(|i| names[i].map(seat_apostle));
    Game::new_with_apostles(rules_on(), 7.into(), apostles)
}

fn discard_or_pass(g: &Game) -> (Seat, Action) {
    (0..4u8)
        .map(Seat)
        .find_map(|s| {
            g.legal_actions(s)
                .into_iter()
                .find(|a| matches!(a, Action::Discard(_) | Action::Pass))
                .map(|a| (s, a))
        })
        .expect("a discard or a pass")
}

fn drive_until<F: FnMut(&Game) -> bool>(g: &mut Game, mut done: F) {
    for _ in 0..20_000 {
        if g.result().is_some() {
            break;
        }
        if done(g) {
            return;
        }
        let (seat, action) = discard_or_pass(g);
        g.apply(seat, action).expect("discard or pass");
        g.start_next_round();
    }
}

fn use_action(g: &Game, seat: Seat) -> Option<Action> {
    g.legal_actions(seat)
        .into_iter()
        .find(|a| matches!(a, Action::UseAbility { .. }))
}

#[test]
fn use_spends_sp_and_limit() {
    let mut g = game_with([Some("test-active"), None, None, None]);
    let before = g.view(Seat(0)).sp[0];
    assert!(before < 100);
    let refused = g.apply(
        Seat(0),
        Action::UseAbility {
            target: None,
            choice: None,
        },
    );
    assert_eq!(refused, Err(ActionError::Illegal));
    assert_eq!(
        g.view(Seat(0)).sp[0],
        before,
        "a refused ability spends nothing"
    );

    drive_until(&mut g, |g| use_action(g, Seat(0)).is_some());
    assert_eq!(g.view(Seat(0)).sp[0], 100);
    assert_eq!(g.view(Seat(0)).uses_left[0], Some(1));
    let ev = g
        .apply(
            Seat(0),
            Action::UseAbility {
                target: None,
                choice: None,
            },
        )
        .expect("the offered ability is legal");
    assert!(ev.iter().any(|e| matches!(
        e,
        Event::AbilityUsed {
            seat: Seat(0),
            target: None,
            ..
        }
    )));
    match ev.iter().find(|e| matches!(e, Event::AbilityUsed { .. })) {
        Some(Event::AbilityUsed {
            apostle, ability, ..
        }) => {
            assert_eq!(apostle, "test-active");
            assert_eq!(ability, "test-active");
        }
        _ => panic!("missing AbilityUsed"),
    }
    assert_eq!(g.view(Seat(0)).sp[0], 0);
    assert_eq!(g.view(Seat(0)).uses_left[0], Some(0));
}

#[test]
fn limit_reached_not_offered() {
    let mut g = game_with([Some("test-active"), None, None, None]);
    drive_until(&mut g, |g| use_action(g, Seat(0)).is_some());
    g.apply(
        Seat(0),
        Action::UseAbility {
            target: None,
            choice: None,
        },
    )
    .unwrap();
    drive_until(&mut g, |g| g.view(Seat(0)).sp[0] >= 100);
    assert_eq!(g.view(Seat(0)).sp[0], 100);
    assert_eq!(g.view(Seat(0)).uses_left[0], Some(0));
    assert!(
        use_action(&g, Seat(0)).is_none(),
        "a spent limit is not offered even at full SP"
    );
}

#[test]
fn sealed_seat_no_fire_no_offer() {
    let mut g = game_with([
        Some("test-seal"),
        Some("test-active"),
        Some("test-reactive"),
        None,
    ]);
    drive_until(&mut g, |g| use_action(g, Seat(0)).is_some());
    let ev = g
        .apply(
            Seat(0),
            Action::UseAbility {
                target: None,
                choice: None,
            },
        )
        .unwrap();
    assert!(
        ev.iter()
            .any(|e| matches!(e, Event::AbilityUsed { seat: Seat(0), .. }))
    );
    let effects = g.view(Seat(0)).effects;
    assert!(effects.iter().any(|e| matches!(
        e,
        VisibleEffect::Sealed {
            seat: Seat(1),
            draws: 12
        }
    )));
    assert!(effects.iter().any(|e| matches!(
        e,
        VisibleEffect::Sealed {
            seat: Seat(2),
            draws: 12
        }
    )));

    let mut guarded = 0u8;
    for _ in 0..20_000 {
        if guarded >= 10 || g.result().is_some() {
            break;
        }
        if g.round.turn_seat() == Some(Seat(1)) && g.view(Seat(1)).sp[1] >= 100 {
            assert!(
                use_action(&g, Seat(1)).is_none(),
                "a sealed seat is not offered UseAbility"
            );
        }
        let (seat, action) = discard_or_pass(&g);
        let ev = g.apply(seat, action).unwrap();
        if ev
            .iter()
            .any(|e| matches!(e, Event::Drew { seat: Seat(2), .. }))
        {
            guarded += 1;
        }
        assert!(
            !ev.iter()
                .any(|e| matches!(e, Event::AbilityUsed { seat: Seat(2), .. })),
            "a sealed seat's reactive ability fired"
        );
        g.start_next_round();
    }
    assert!(guarded >= 10, "the sealed seat did not draw 10 times");
    assert_eq!(
        g.view(Seat(2)).sp[2],
        100,
        "sealed draws still fill SP and do not spend it"
    );
}

#[test]
fn sp_uses_and_seal_carry() {
    let rules = rules_on();
    let apostles = std::array::from_fn(|_| None);
    let mut ability = [AbilityState::default(); 4];
    ability[1].sp = 40;
    ability[1].uses_left = Some(2);
    ability[1].sealed_draws = 3;
    ability[1].round_flags = FLAG_ADD_HAN;
    let wall = Wall::shuffled(&mut round_rng(&7.into(), STREAM_WALL, 0));
    let (round, _) = crate::round::Round::new(
        rules,
        wall,
        Seat(0),
        TileKind(27),
        0,
        [consts::START_SCORE; 4],
        0,
        &apostles,
        ability,
        &7.into(),
        0,
    );
    assert_eq!(round.ability_sp()[1], 40);
    assert_eq!(round.ability_uses()[1], Some(2));
    assert_eq!(round.carried_ability()[1].sealed_draws, 3);
    assert_eq!(round.carried_ability()[1].round_flags, 0);
    assert_eq!(round.carried_ability()[1].sp, 40);
}

fn play_dummy(game_seed: u64, choice_seed: u64, length: GameLength) {
    let rules = Rules {
        abilities: true,
        length,
        ..Rules::default()
    };
    let apostles = std::array::from_fn(|_| Some(seat_apostle("test-reactive")));
    let mut game = Game::new_with_apostles(rules, game_seed.into(), apostles);
    let mut choices = choice_seed;
    for _ in 0..20_000 {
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
        assert!(!options.is_empty(), "stuck with no legal action");
        choices = choices.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = choices;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        let pick = ((z ^ (z >> 31)) % options.len() as u64) as usize;
        let (seat, action) = options[pick];
        game.apply(seat, action)
            .unwrap_or_else(|e| panic!("{action:?} by {seat:?} refused: {e:?}"));
        assert_eq!(
            game.scores().iter().sum::<i64>() + game.deposits(),
            consts::TOTAL_POINTS
        );
        for sp in game.view(Seat(0)).sp {
            assert!(sp <= rules.ability.sp_max);
        }
        game.start_next_round();
    }
    let result = game
        .result()
        .expect("dummy abilities still finish the game");
    assert_eq!(
        result.final_scores.iter().sum::<i64>(),
        consts::TOTAL_POINTS
    );
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(40))]

    #[test]
    fn random_play_with_dummy_abilities(seed in any::<u64>(), choice in any::<u64>()) {
        let length = if seed % 2 == 0 { GameLength::Hanchan } else { GameLength::Tonpuu };
        play_dummy(seed, choice, length);
    }
}
