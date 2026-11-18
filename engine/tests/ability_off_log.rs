//! Abilities off must reproduce the pre-M6 event log for fixed seeds.
//!
//! Fixtures were recorded from the engine before ability hooks existed
//! (`cargo test -p engine --test ability_off_log -- --ignored write_ability_off_fixtures`).

use engine::action::Action;
use engine::event::Event;
use engine::game::Game;
use engine::rules::{GameLength, Rules};
use engine::tile::Seat;
use std::fs;
use std::path::PathBuf;

const MAX_ACTIONS: usize = 20_000;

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

fn play(game_seed: u64, choice_seed: u64, length: GameLength) -> Vec<Event> {
    let rules = Rules {
        length,
        ..Rules::default()
    };
    assert!(!rules.abilities);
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
        log.extend(events);
        log.extend(game.start_next_round());
    }
    assert!(
        game.result().is_some(),
        "the game ends within the action limit"
    );
    log
}

fn fixture_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures")
}

fn cases() -> Vec<(u64, u64, GameLength, &'static str)> {
    vec![
        (1, 7, GameLength::Tonpuu, "off-1-7-tonpuu.json"),
        (2, 14, GameLength::Tonpuu, "off-2-14-tonpuu.json"),
        (42, 99, GameLength::Hanchan, "off-42-99-hanchan.json"),
    ]
}

#[test]
#[ignore]
fn write_ability_off_fixtures() {
    let dir = fixture_dir();
    fs::create_dir_all(&dir).unwrap();
    for (game_seed, choice_seed, length, name) in cases() {
        let log = play(game_seed, choice_seed, length);
        let path = dir.join(name);
        let json = serde_json::to_string(&log).unwrap();
        fs::write(&path, json).unwrap();
        eprintln!("wrote {} ({} events)", path.display(), log.len());
    }
}

#[test]
fn abilities_off_identical_log() {
    for (game_seed, choice_seed, length, name) in cases() {
        let path = fixture_dir().join(name);
        let raw = fs::read_to_string(&path)
            .unwrap_or_else(|e| panic!("missing fixture {}: {e}", path.display()));
        let expected: Vec<Event> = serde_json::from_str(&raw).unwrap();
        let got = play(game_seed, choice_seed, length);
        assert_eq!(
            got, expected,
            "abilities off changed the event log for seed {game_seed}/{choice_seed} ({name})"
        );
    }
}
