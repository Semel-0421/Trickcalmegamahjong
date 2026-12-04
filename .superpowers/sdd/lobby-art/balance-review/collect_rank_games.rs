use engine::rules::GameLength;
use sim::{ApostleMode, SimConfig, run};
use std::sync::{Mutex, atomic::{AtomicUsize, Ordering}};

#[test]
fn collect_ranks() {
    let next = AtomicUsize::new(0);
    let rows = Mutex::new(vec![None; 3000]);
    let workers = std::thread::available_parallelism().map_or(1, |n| n.get()).min(12);
    std::thread::scope(|scope| {
        for _ in 0..workers {
            scope.spawn(|| loop {
                let i = next.fetch_add(1, Ordering::Relaxed);
                if i >= 3000 { break; }
                let hanchan = (i / 50) % 2 == 1;
                let seed = 2026120300 + i as u64;
                let mut cfg = SimConfig::new(1, seed, if hanchan { GameLength::Hanchan } else { GameLength::Tonpuu });
                cfg.apostle_mode = ApostleMode::PilotV2;
                let r = run(&cfg);
                assert_eq!(r.completed, 1, "seed {seed}: {:?}", r.errors);
                let ranks = r.rank_counts.map(|counts| counts.iter().position(|&v| v == 1).unwrap() + 1);
                rows.lock().unwrap()[i] = Some((seed, hanchan, ranks, r.hands));
            });
        }
    });
    let output = serde_json::to_string(&rows.into_inner().unwrap()).unwrap();
    std::fs::write(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../.superpowers/sdd/lobby-art/scratch/rank-games.json"),
        output
    ).unwrap();
}
