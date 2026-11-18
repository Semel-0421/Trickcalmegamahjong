//! Bot-vs-bot simulator: plays many games, catches panics, aggregates statistics.
#![forbid(unsafe_code)]

mod stats;

pub use stats::{ErrorKind, GameError, SimReport, wall_uniformity};

use bot::BotProfile;
use engine::game::{Game, GameResult};
use engine::rules::{GameLength, Rules, consts};
use engine::tile::Seat;
use stats::{Accumulator, GameStats};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

/// Test hook: make one game misbehave on purpose.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FaultKind {
    Panic,
    BreakConservation,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Fault {
    pub seed: u64,
    pub kind: FaultKind,
}

#[derive(Clone, Debug)]
pub struct SimConfig {
    pub games: u32,
    pub first_seed: u64,
    pub length: GameLength,
    pub threads: usize,
    /// A game that needs more actions than this is recorded as stuck.
    pub max_actions: u32,
    pub profile: [BotProfile; 4],
    pub fault: Option<Fault>,
}

impl SimConfig {
    pub fn new(games: u32, first_seed: u64, length: GameLength) -> SimConfig {
        SimConfig {
            games,
            first_seed,
            length,
            threads: 1,
            max_actions: 50_000,
            profile: std::array::from_fn(|_| BotProfile::standard()),
            fault: None,
        }
    }
}

type Outcome = Result<(GameStats, GameResult), ErrorKind>;

/// Play one game to the end.
fn play(config: &SimConfig, seed: u64) -> Outcome {
    let fault = config.fault.filter(|f| f.seed == seed).map(|f| f.kind);
    let rules = Rules {
        length: config.length,
        ..Rules::default()
    };
    let mut game = Game::new(rules, seed.into());
    let mut stats = GameStats::default();
    stats.record(game.opening_events());
    let mut actions = 0u32;
    while game.result().is_none() {
        let Some(view) = (0..4u8)
            .map(|s| game.view(Seat(s)))
            .find(|v| !v.legal_actions.is_empty())
        else {
            return Err(ErrorKind::NoResult);
        };
        if actions >= config.max_actions {
            return Err(ErrorKind::Stuck);
        }
        actions += 1;
        if fault == Some(FaultKind::Panic) && actions == 5 {
            panic!("injected fault");
        }
        let seat = view.seat;
        let action = bot::choose(&view, &config.profile[seat.0 as usize]);
        let events = game
            .apply(seat, action)
            .unwrap_or_else(|e| panic!("bot action {action:?} of {seat:?} refused: {e:?}"));
        stats.record(&events);
        stats.record(&game.start_next_round());
        let mut total = game.scores().iter().sum::<i64>() + game.deposits();
        if fault == Some(FaultKind::BreakConservation) && actions == 7 {
            total += 1;
        }
        if total != consts::TOTAL_POINTS {
            return Err(ErrorKind::Conservation);
        }
    }
    match game.result() {
        Some(result) => Ok((stats, result)),
        None => Err(ErrorKind::NoResult),
    }
}

fn panic_text(payload: Box<dyn std::any::Any + Send>) -> String {
    if let Some(s) = payload.downcast_ref::<&str>() {
        (*s).to_string()
    } else if let Some(s) = payload.downcast_ref::<String>() {
        s.clone()
    } else {
        "non-string panic".to_string()
    }
}

/// Run `games` games with seeds `first_seed..`. Games are spread over `threads`, but the
/// results are merged in seed order, so the report does not depend on the thread count.
pub fn run(config: &SimConfig) -> SimReport {
    let total = config.games as usize;
    let slots: Mutex<Vec<Option<Outcome>>> = Mutex::new((0..total).map(|_| None).collect());
    let next = AtomicUsize::new(0);
    let worker = || {
        loop {
            let i = next.fetch_add(1, Ordering::Relaxed);
            if i >= total {
                break;
            }
            let seed = config.first_seed + i as u64;
            let outcome = catch_unwind(AssertUnwindSafe(|| play(config, seed)))
                .unwrap_or_else(|p| Err(ErrorKind::Panic(panic_text(p))));
            slots.lock().expect("slots lock")[i] = Some(outcome);
        }
    };
    let threads = config.threads.max(1);
    if threads == 1 {
        worker();
    } else {
        std::thread::scope(|s| {
            for _ in 0..threads {
                s.spawn(worker);
            }
        });
    }
    let mut acc = Accumulator::default();
    for (i, outcome) in slots.into_inner().expect("slots").into_iter().enumerate() {
        let seed = config.first_seed + i as u64;
        match outcome.expect("every game ran") {
            Ok((stats, result)) => acc.add_ok(seed, stats, result),
            Err(kind) => acc.add_error(GameError { seed, kind }),
        }
    }
    acc.finish()
}
