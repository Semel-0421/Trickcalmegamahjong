#[path = "uma_fixture/simulator.rs"]
mod sim_fixture;
use engine::rules::GameLength;
use sim_fixture::{ApostleMode, SimConfig, play};
use std::sync::{Mutex, atomic::{AtomicUsize, Ordering}};

#[test]
fn collect_fixed_apostle_results() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../.superpowers/sdd/lobby-art/scratch");
    let input = std::fs::read_to_string(root.join("uma-schedule.json")).unwrap();
    let schedule: Vec<(u64, bool, [usize; 4], [usize; 4])> = serde_json::from_str(&input).unwrap();
    let next = AtomicUsize::new(0);
    let rows = Mutex::new(vec![None; schedule.len()]);
    let workers = std::thread::available_parallelism().map_or(1, |n| n.get()).min(12);
    std::thread::scope(|scope| {
        for _ in 0..workers {
            scope.spawn(|| loop {
                let i = next.fetch_add(1, Ordering::Relaxed);
                let Some(&(seed, hanchan, _, lineup)) = schedule.get(i) else { break };
                let mut cfg = SimConfig::new(1, seed, if hanchan { GameLength::Hanchan } else { GameLength::Tonpuu });
                cfg.apostle_mode = ApostleMode::PilotV2;
                let (ranks, scores, win_amounts) = play(&cfg, seed, lineup).unwrap_or_else(|error| panic!("{seed}: {error:?}"));
                rows.lock().unwrap()[i] = Some((ranks, scores.map(|x| x.to_string()), win_amounts));
            });
        }
    });
    let output = serde_json::to_string(&rows.into_inner().unwrap()).unwrap();
    std::fs::write(root.join("uma-fixed-wins.json"), output).unwrap();
}
