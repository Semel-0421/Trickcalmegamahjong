#[path = "../../.superpowers/sdd/lobby-art/balance-review/kan_trial_simulator.rs"]
mod simulator;
#[path = "../../.superpowers/sdd/lobby-art/balance-review/kan_trial_policy.rs"]
mod policy;
use engine::rules::GameLength;
use simulator::{ApostleMode, SimConfig, play};
use std::sync::{Mutex, atomic::{AtomicUsize, Ordering}};

#[test]
fn compare_kan_policies() {
    let count = std::env::var("KAN_GAMES").ok().and_then(|v| v.parse().ok()).unwrap_or(10_000);
    let first = 2026120700u64;
    let next = AtomicUsize::new(0);
    let rows = Mutex::new(vec![None; count]);
    let workers = std::thread::available_parallelism().map_or(1, |n| n.get()).min(14);
    std::thread::scope(|scope| {
        for _ in 0..workers {
            scope.spawn(|| loop {
                let i = next.fetch_add(1, Ordering::Relaxed);
                if i >= count { break; }
                let mut config = SimConfig::new(1, first+i as u64,
                    if i % 2 == 1 { GameLength::Hanchan } else { GameLength::Tonpuu });
                config.apostle_mode = ApostleMode::PilotV2;
                let pair = [false, true].map(|trial| play(&config, first+i as u64, trial).unwrap());
                rows.lock().unwrap()[i] = Some(pair);
            });
        }
    });
    let rows = rows.into_inner().unwrap();
    assert!(rows.iter().all(Option::is_some));
    let output = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../.superpowers/sdd/lobby-art/balance-review");
    std::fs::write(output.join(format!("kan-trial-{count}.json")), serde_json::to_string(&rows).unwrap()).unwrap();
}
