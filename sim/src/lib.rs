//! Bot-vs-bot simulator: plays many games, catches panics, aggregates statistics.
#![forbid(unsafe_code)]

mod stats;

pub use stats::{
    ApostleStats, ErrorKind, GameError, QuestStat, SimReport, wall_uniformity, wilson95,
};

use bot::BotProfile;
use engine::ability::{Personality, SeatApostle};
use engine::game::{Game, GameResult};
use engine::rules::{AbilityConfig, GameLength, LocalYakumanSet, Rules, consts};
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ApostleMode {
    None,
    RandomRepresentatives,
    /// Each seat a uniformly random apostle of all rows of `data/abilities.csv`.
    RandomAll,
    /// Each seat a uniformly random one of the 21 pilot apostles, playing the v2 abilities.
    PilotV2,
}

const REPRESENTATIVES: [&str; 10] = [
    "슈팡",
    "코미",
    "칸나",
    "다야(퓨어샤인)",
    "벨리타",
    "라이카",
    "레테",
    "요미",
    "이드",
    "에피카",
];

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
    pub apostle_mode: ApostleMode,
    /// Collect the per-seat quest-condition statistics.
    pub quest: bool,
    /// Put this apostle in one seat of every game (seat = seed % 4), for balance runs.
    pub focus: Option<String>,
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
            apostle_mode: ApostleMode::None,
            quest: false,
            focus: None,
        }
    }
}

fn personality_at(seed: u64, seat: u8) -> Personality {
    let h = seed
        .wrapping_mul(0x517c_c1b7_2722_0a95)
        .wrapping_add(u64::from(seat));
    match h % 5 {
        0 => Personality::Pure,
        1 => Personality::Cool,
        2 => Personality::Mad,
        3 => Personality::Cheerful,
        _ => Personality::Gloomy,
    }
}

fn apostles_for(seed: u64, mode: ApostleMode) -> [Option<SeatApostle>; 4] {
    match mode {
        ApostleMode::None => std::array::from_fn(|_| None),
        ApostleMode::PilotV2 => std::array::from_fn(|s| {
            let mut x = seed
                .wrapping_mul(0x9e37_79b9_7f4a_7c15)
                .wrapping_add((s as u64 + 1).wrapping_mul(0xbf58_476d_1ce4_e5b9));
            x = (x ^ (x >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
            x = (x ^ (x >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
            x ^= x >> 31;
            let name = engine::ability::v2::PILOT[(x % 21) as usize];
            Some(SeatApostle {
                apostle: name.to_string(),
                personality: personality_at(seed, s as u8),
            })
        }),
        ApostleMode::RandomAll => {
            let rows = engine::ability::meta::all_abilities();
            std::array::from_fn(|s| {
                let mut x = seed
                    .wrapping_mul(0x9e37_79b9_7f4a_7c15)
                    .wrapping_add((s as u64 + 1).wrapping_mul(0xbf58_476d_1ce4_e5b9));
                let mut next = || {
                    x = x.wrapping_add(0x9e37_79b9_7f4a_7c15);
                    let mut z = x;
                    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
                    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
                    z ^ (z >> 31)
                };
                let row = &rows[(next() % rows.len() as u64) as usize];
                let personality = match row.personality.as_str() {
                    "순수" => Personality::Pure,
                    "냉정" => Personality::Cool,
                    "광기" => Personality::Mad,
                    "활발" => Personality::Cheerful,
                    "우울" => Personality::Gloomy,
                    _ => match next() % 5 {
                        0 => Personality::Pure,
                        1 => Personality::Cool,
                        2 => Personality::Mad,
                        3 => Personality::Cheerful,
                        _ => Personality::Gloomy,
                    },
                };
                Some(SeatApostle {
                    apostle: row.apostle.clone(),
                    personality,
                })
            })
        }
        ApostleMode::RandomRepresentatives => std::array::from_fn(|s| {
            let h = seed
                .wrapping_mul(0x9e37_79b9_7f4a_7c15)
                .wrapping_add(s as u64 * 31);
            let idx = (h as usize) % REPRESENTATIVES.len();
            Some(SeatApostle {
                apostle: REPRESENTATIVES[idx].to_string(),
                personality: personality_at(seed, s as u8),
            })
        }),
    }
}

type Outcome = Result<(GameStats, GameResult, [Option<String>; 4]), ErrorKind>;

/// Play one game to the end.
fn play(config: &SimConfig, seed: u64) -> Outcome {
    let fault = config.fault.filter(|f| f.seed == seed).map(|f| f.kind);
    let abilities = config.apostle_mode != ApostleMode::None;
    let rules = Rules {
        length: config.length,
        local_yakuman: LocalYakumanSet::default(),
        abilities,
        ability: AbilityConfig::default(),
        ability_version: if config.apostle_mode == ApostleMode::PilotV2 {
            engine::rules::AbilityVersion::V2
        } else {
            engine::rules::AbilityVersion::V1
        },
    };
    let mut apostles = apostles_for(seed, config.apostle_mode);
    if let Some(name) = &config.focus {
        let seat = (seed % 4) as usize;
        apostles[seat] = Some(SeatApostle {
            apostle: name.clone(),
            personality: personality_at(seed, seat as u8),
        });
    }
    let mut game = Game::new_with_apostles(rules, seed.into(), apostles);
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
        let apostle = game.apostles()[seat.0 as usize]
            .as_ref()
            .map(|a| a.apostle.as_str());
        let action = bot::choose_with(&view, &config.profile[seat.0 as usize], apostle);
        let events = game
            .apply(seat, action)
            .unwrap_or_else(|e| panic!("bot action {action:?} of {seat:?} refused: {e:?}"));
        stats.record(&events);
        stats.record(&game.start_next_round());
        let mut total = game.scores().iter().sum::<i128>() + game.deposits();
        if fault == Some(FaultKind::BreakConservation) && actions == 7 {
            total += 1;
        }
        if total != consts::TOTAL_POINTS {
            return Err(ErrorKind::Conservation);
        }
    }
    match game.result() {
        Some(result) => {
            let names =
                std::array::from_fn(|s| game.apostles()[s].as_ref().map(|a| a.apostle.clone()));
            Ok((stats, result, names))
        }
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
    let mut acc = Accumulator::new(config.quest);
    for (i, outcome) in slots.into_inner().expect("slots").into_iter().enumerate() {
        let seed = config.first_seed + i as u64;
        match outcome.expect("every game ran") {
            Ok((stats, result, names)) => acc.add_ok(seed, stats, result, names),
            Err(kind) => acc.add_error(GameError { seed, kind }),
        }
    }
    acc.finish()
}
