#[path = "yakuman_fixture/simulator.rs"]
mod simulator;
use engine::rules::GameLength;
use simulator::{ApostleMode, SimConfig, play};
use std::sync::{Mutex, atomic::{AtomicUsize, Ordering}};

#[test]
fn sample_yakuman() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../.superpowers/sdd/lobby-art/scratch");
    let first: u64 = std::env::var("YAKUMAN_FIRST").ok().and_then(|s| s.parse().ok()).unwrap_or(2026120700);
    let batches: usize = std::env::var("YAKUMAN_BATCHES").ok().and_then(|s| s.parse().ok()).unwrap_or(10);
    let workers = std::thread::available_parallelism().map_or(1, |n| n.get()).min(14);
    for batch in 0..batches {
        let base = first + (batch as u64)*2000;
        let next = AtomicUsize::new(0);
        let rows = Mutex::new(vec![None; 2000]);
        std::thread::scope(|scope| {
            for _ in 0..workers {
                scope.spawn(|| loop {
                    let i = next.fetch_add(1, Ordering::Relaxed);
                    if i >= 2000 { break; }
                    let hanchan = i % 2 == 1;
                    let seed = base + i as u64;
                    let mut cfg = SimConfig::new(1, seed, if hanchan { GameLength::Hanchan } else { GameLength::Tonpuu });
                    cfg.apostle_mode = ApostleMode::PilotV2;
                    let row = match play(&cfg, seed, std::array::from_fn(|_| 0)) {
                        Ok((_, round_stats, wins)) => serde_json::json!([seed,hanchan,round_stats,wins]),
                        Err(e) => serde_json::json!([seed,hanchan,0,format!("{e:?}")]),
                    };
                    rows.lock().unwrap()[i] = Some(row);
                });
            }
        });
        let output = serde_json::to_string(&rows.into_inner().unwrap()).unwrap();
        std::fs::write(root.join(format!("yakuman-{base}.json")), output).unwrap();
        println!("completed batch {}/{} through {}",batch+1,batches,base+1999);
    }
}
