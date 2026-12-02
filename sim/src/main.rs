//! Command line: `sim --games 10000 --seed 1 --length hanchan --threads 8 --profile standard
//! --json out.json`. Prints a Korean summary; exits with 1 when any game errored.

use bot::BotProfile;
use engine::rules::GameLength;
use sim::{ApostleMode, ErrorKind, SimConfig, SimReport, run, wall_uniformity};
use std::process::ExitCode;
use std::time::Instant;

struct Args {
    games: u32,
    seed: u64,
    length: GameLength,
    threads: usize,
    profile: String,
    json: Option<String>,
    walls: u32,
    waits: Option<u8>,
    fold: Option<f32>,
    defend: Option<bool>,
    apostles: ApostleMode,
    quest: bool,
    seconds: Option<f64>,
    focus: Option<String>,
}

fn parse() -> Result<Args, String> {
    let mut a = Args {
        games: 100,
        seed: 1,
        length: GameLength::Hanchan,
        threads: std::thread::available_parallelism().map_or(1, |n| n.get()),
        profile: "standard".into(),
        json: None,
        walls: 20_000,
        waits: None,
        fold: None,
        defend: None,
        apostles: ApostleMode::None,
        focus: None,
        quest: false,
        seconds: None,
    };
    let mut it = std::env::args().skip(1);
    while let Some(flag) = it.next() {
        let mut value = || it.next().ok_or(format!("{flag} needs a value"));
        match flag.as_str() {
            "--games" => a.games = value()?.parse().map_err(|e| format!("--games: {e}"))?,
            "--seed" => a.seed = value()?.parse().map_err(|e| format!("--seed: {e}"))?,
            "--threads" => a.threads = value()?.parse().map_err(|e| format!("--threads: {e}"))?,
            "--waits" => a.waits = Some(value()?.parse().map_err(|e| format!("--waits: {e}"))?),
            "--fold" => a.fold = Some(value()?.parse().map_err(|e| format!("--fold: {e}"))?),
            "--defend" => a.defend = Some(value()?.parse().map_err(|e| format!("--defend: {e}"))?),
            "--walls" => a.walls = value()?.parse().map_err(|e| format!("--walls: {e}"))?,
            "--length" => {
                a.length = match value()?.as_str() {
                    "hanchan" => GameLength::Hanchan,
                    "tonpuu" => GameLength::Tonpuu,
                    other => return Err(format!("--length: unknown value {other}")),
                }
            }
            "--profile" => {
                a.profile = value()?;
                if !["standard", "weak", "mixed", "human"].contains(&a.profile.as_str()) {
                    return Err(format!("--profile: unknown value {}", a.profile));
                }
            }
            "--quest-stats" => a.quest = true,
            "--seconds" => {
                let n: f64 = value()?.parse().map_err(|e| format!("--seconds: {e}"))?;
                if n <= 0.0 {
                    return Err("--seconds must be positive".into());
                }
                a.seconds = Some(n);
            }
            "--json" => a.json = Some(value()?),
            "--focus" => a.focus = Some(value()?),
            "--apostles" => {
                a.apostles = match value()?.as_str() {
                    "none" => ApostleMode::None,
                    "random-representatives" => ApostleMode::RandomRepresentatives,
                    "random-all" => ApostleMode::RandomAll,
                    "pilot-v2" => ApostleMode::PilotV2,
                    other => {
                        return Err(format!(
                            "--apostles: expected none, random-representatives, random-all or pilot-v2, got {other}"
                        ));
                    }
                }
            }
            other => return Err(format!("unknown flag {other}")),
        }
    }
    Ok(a)
}

fn pct(n: u64, d: u64) -> f64 {
    if d == 0 {
        0.0
    } else {
        100.0 * n as f64 / d as f64
    }
}

fn print_summary(r: &SimReport, secs: f64, p_value: f64) {
    println!("== 시뮬레이션 결과 ==");
    println!(
        "게임 {}판, 완료 {}판, 오류 {}건, 소요 {secs:.1}초",
        r.games,
        r.completed,
        r.errors.len()
    );
    println!("패산 균일성 카이제곱 p값: {p_value:.4}");
    println!("국 수 {} (화료 {}, 유국 {})", r.hands, r.wins, r.draws);
    println!(
        "화료율 {:.2}% (쯔모 {:.2}%, 론 {:.2}%), 유국률 {:.2}%",
        pct(r.wins, r.hands),
        pct(r.tsumo_wins, r.hands),
        pct(r.ron_wins, r.hands),
        pct(r.draws, r.hands)
    );
    println!(
        "리치율 {:.2}%, 후로율 {:.2}% (자리-국 기준)",
        100.0 * r.riichi_rate,
        100.0 * r.call_rate
    );
    println!(
        "역만 {}회, 최고 판수 {} (시드 {})",
        r.yakuman_count, r.max_han, r.max_han_seed
    );
    println!("자리  화료  방총  1위  2위  3위  4위  평균 순위점수");
    for s in 0..4 {
        println!(
            "{s:>4} {:>5} {:>5} {:>4} {:>4} {:>4} {:>4}  {:>10.3}",
            r.wins_by_seat[s],
            r.deal_ins_by_seat[s],
            r.rank_counts[s][0],
            r.rank_counts[s][1],
            r.rank_counts[s][2],
            r.rank_counts[s][3],
            r.avg_placement_points[s]
        );
    }
    let mut yaku: Vec<_> = r.yaku_counts.iter().collect();
    yaku.sort_by(|a, b| b.1.cmp(a.1).then(a.0.cmp(b.0)));
    println!("상위 역:");
    for (name, n) in yaku.iter().take(15) {
        println!("  {name:<20} {n}");
    }
    if !r.quest.is_empty() {
        println!(
            "퀘스트 조건 (자리-판 {}, 자리-국 {}): 조건, 달성 자리-판, p(판), 95% 구간, 국당, 기대 판수",
            r.quest_seat_games, r.quest_seat_hands
        );
        let mut rows: Vec<_> = r.quest.iter().collect();
        rows.sort_by(|a, b| b.1.p_game.total_cmp(&a.1.p_game).then(a.0.cmp(b.0)));
        for (name, q) in rows {
            println!(
                "  {name:<28} {:>9} {:>8.4}% [{:.4}%, {:.4}%] {:>9.5}% {}",
                q.seat_games_hit,
                100.0 * q.p_game,
                100.0 * q.ci95[0],
                100.0 * q.ci95[1],
                100.0 * q.per_hand,
                q.expected_games
                    .map_or("-".to_string(), |g| format!("{g:.1}")),
            );
        }
    }
    if !r.ability_uses.is_empty() {
        println!("능력 발동 횟수:");
        let mut uses: Vec<_> = r.ability_uses.iter().collect();
        uses.sort_by(|a, b| b.1.cmp(a.1).then(a.0.cmp(b.0)));
        for (name, n) in uses {
            println!("  {name:<16} {n}");
        }
    }
    if !r.apostle_stats.is_empty() {
        println!(
            "사도별 (자리-판 기준): 사도, 대국수, 순위점수 평균, 1위율, 화료율(국당), 평균 가산판(화료당), 능력 사용"
        );
        let mut rows: Vec<_> = r.apostle_stats.iter().collect();
        rows.sort_by(|a, b| {
            // Aotenjou: one huge win can swing the placement-point mean, so rank by average rank.
            let ra = a.1.rank_sum as f64 / a.1.games.max(1) as f64;
            let rb = b.1.rank_sum as f64 / b.1.games.max(1) as f64;
            ra.total_cmp(&rb)
        });
        for (name, a) in rows {
            println!(
                "  {name:<14} {:>5}판 {:>7.2} 평균순위 {:.2} 화료율 {:.1}% 가산판 {:.2} 사용 {}",
                a.games,
                a.placement_points / a.games.max(1) as f64,
                a.rank_sum as f64 / a.games.max(1) as f64,
                pct(a.wins, a.hands),
                a.han_added as f64 / a.wins.max(1) as f64,
                a.uses
            );
        }
    }
    for e in r.errors.iter().take(20) {
        let what = match &e.kind {
            ErrorKind::Panic(m) => format!("패닉: {m}"),
            ErrorKind::Stuck => "진행 불능".into(),
            ErrorKind::Conservation => "점수 보존 위반".into(),
            ErrorKind::NoResult => "결과 없음".into(),
        };
        println!("오류 시드 {}: {what}", e.seed);
    }
}

fn write_json(path: &str, report: &SimReport) -> Result<(), String> {
    let text = serde_json::to_string_pretty(report).map_err(|e| format!("serialize: {e}"))?;
    std::fs::write(path, text).map_err(|e| format!("cannot write {path}: {e}"))
}

/// Keep running batches (seeds continue, never repeat) until `budget` seconds have passed.
fn run_timed(base: &SimConfig, budget: f64, started: Instant, json: Option<&str>) -> SimReport {
    const BATCH: u32 = 2_000;
    const PARTIAL_EVERY: f64 = 300.0;
    let mut total = SimReport::default();
    let mut seed = base.first_seed;
    let mut last_partial = 0.0;
    loop {
        let mut config = base.clone();
        config.games = BATCH;
        config.first_seed = seed;
        total.merge(&run(&config));
        seed += u64::from(BATCH);
        let elapsed = started.elapsed().as_secs_f64();
        eprintln!(
            "batch done: {} games, {:.0} games/sec, {elapsed:.0}s",
            total.games,
            f64::from(total.games) / elapsed.max(1e-9)
        );
        if elapsed >= budget {
            return total;
        }
        if let Some(path) = json
            && elapsed - last_partial >= PARTIAL_EVERY
        {
            last_partial = elapsed;
            if let Err(e) = write_json(path, &total) {
                eprintln!("partial write failed: {e}");
            }
        }
    }
}

fn main() -> ExitCode {
    let args = match parse() {
        Ok(a) => a,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::from(2);
        }
    };
    let mut config = SimConfig::new(args.games, args.seed, args.length);
    config.threads = args.threads;
    let mut standard = BotProfile::standard();
    // Sweep overrides of the standard profile.
    if let Some(w) = args.waits {
        standard.riichi_min_waits = w;
    }
    if let Some(f) = args.fold {
        standard.fold_threshold = f;
    }
    if let Some(d) = args.defend {
        standard.defend = d;
    }
    config.apostle_mode = args.apostles;
    config.quest = args.quest;
    config.focus = args.focus.clone();
    config.profile = std::array::from_fn(|seat| match args.profile.as_str() {
        "weak" => BotProfile::weak(),
        // seats 0 and 2 standard, seats 1 and 3 weak
        "mixed" if seat % 2 == 1 => BotProfile::weak(),
        "human" => BotProfile::human_for_seat(seat),
        _ => standard.clone(),
    });
    let started = Instant::now();
    let report = match args.seconds {
        None => run(&config),
        Some(budget) => run_timed(&config, budget, started, args.json.as_deref()),
    };
    let secs = started.elapsed().as_secs_f64();
    let p_value = wall_uniformity(args.walls, args.seed);
    print_summary(&report, secs, p_value);
    if let Some(path) = &args.json
        && let Err(e) = write_json(path, &report)
    {
        eprintln!("{e}");
        return ExitCode::from(2);
    }
    if report.errors.is_empty() {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(1)
    }
}
