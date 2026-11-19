//! The report and its statistics.
use engine::event::Event;
use engine::game::GameResult;
use engine::hand::Meld;
use engine::seed::{GameSeed, STREAM_WALL, round_rng};
use engine::wall::Wall;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum ErrorKind {
    Panic(String),
    Stuck,
    Conservation,
    NoResult,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GameError {
    pub seed: u64,
    pub kind: ErrorKind,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SimReport {
    pub games: u32,
    pub completed: u32,
    pub errors: Vec<GameError>,
    pub hands: u64,
    pub wins: u64,
    pub tsumo_wins: u64,
    pub ron_wins: u64,
    pub draws: u64,
    pub deal_ins_by_seat: [u64; 4],
    pub wins_by_seat: [u64; 4],
    /// `rank_counts[seat][rank - 1]`.
    pub rank_counts: [[u64; 4]; 4],
    /// Average placement points per seat over completed games.
    pub avg_placement_points: [f64; 4],
    pub han_histogram: BTreeMap<u32, u64>,
    pub yaku_counts: BTreeMap<String, u64>,
    pub yakuman_count: u64,
    pub max_han: u32,
    pub max_han_seed: u64,
    /// Riichi declarations per seat-hand.
    pub riichi_rate: f64,
    /// Seat-hands with at least one open meld, per seat-hand.
    pub call_rate: f64,
    /// `AbilityUsed` events per apostle name.
    pub ability_uses: BTreeMap<String, u64>,
    /// Per-apostle totals over the seats that held the apostle (empty without apostles).
    pub apostle_stats: BTreeMap<String, ApostleStats>,
}

/// Totals for one apostle over every seat-game it played.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ApostleStats {
    pub games: u64,
    pub hands: u64,
    /// `AbilityUsed` events fired by a seat holding this apostle.
    pub uses: u64,
    pub wins: u64,
    /// Han of the win beyond its yaku + dora + red + ura + honba components
    /// (ability bonuses minus payment reductions), summed over this apostle's wins.
    pub han_added: i64,
    pub placement_points: f64,
    pub rank_sum: u64,
}

/// Counters of one finished game; merged in seed order into the report.
#[derive(Clone, Debug, Default)]
pub(crate) struct GameStats {
    hands: u64,
    wins: u64,
    tsumo_wins: u64,
    draws: u64,
    deal_ins_by_seat: [u64; 4],
    wins_by_seat: [u64; 4],
    han_histogram: BTreeMap<u32, u64>,
    yaku_counts: BTreeMap<String, u64>,
    yakuman_count: u64,
    max_han: u32,
    riichi_hands: u64,
    call_hands: u64,
    // per-hand flags
    riichi_flag: [bool; 4],
    call_flag: [bool; 4],
    ability_uses: BTreeMap<String, u64>,
    uses_by_seat: [u64; 4],
    han_added_by_seat: [i64; 4],
}

impl GameStats {
    pub(crate) fn record(&mut self, events: &[Event]) {
        for e in events {
            match e {
                Event::Discarded {
                    seat, riichi: true, ..
                } => self.riichi_flag[seat.0 as usize] = true,
                Event::Called { seat, meld } => {
                    if !matches!(meld, Meld::Ankan { .. }) {
                        self.call_flag[seat.0 as usize] = true;
                    }
                }
                Event::Win {
                    winner,
                    from,
                    result,
                    ..
                } => {
                    self.wins += 1;
                    self.wins_by_seat[winner.0 as usize] += 1;
                    let shown: u32 = result.yaku.iter().map(|&(_, h)| h).sum::<u32>()
                        + result.dora
                        + result.red
                        + result.ura
                        + result.honba_han;
                    self.han_added_by_seat[winner.0 as usize] +=
                        i64::from(result.han) - i64::from(shown);
                    match from {
                        Some(f) => self.deal_ins_by_seat[f.0 as usize] += 1,
                        None => self.tsumo_wins += 1,
                    }
                    *self.han_histogram.entry(result.han).or_default() += 1;
                    self.max_han = self.max_han.max(result.han);
                    if result.yaku.iter().any(|&(_, h)| h >= 13) {
                        self.yakuman_count += 1;
                    }
                    for (y, _) in &result.yaku {
                        *self.yaku_counts.entry(format!("{y:?}")).or_default() += 1;
                    }
                    self.end_hand();
                }
                Event::Draw { .. } => {
                    self.draws += 1;
                    self.end_hand();
                }
                Event::AbilityUsed { apostle, seat, .. } => {
                    self.uses_by_seat[seat.0 as usize] += 1;
                    *self.ability_uses.entry(apostle.clone()).or_default() += 1;
                }
                _ => {}
            }
        }
    }

    fn end_hand(&mut self) {
        self.hands += 1;
        self.riichi_hands += self.riichi_flag.iter().filter(|&&f| f).count() as u64;
        self.call_hands += self.call_flag.iter().filter(|&&f| f).count() as u64;
        self.riichi_flag = [false; 4];
        self.call_flag = [false; 4];
    }
}

/// Accumulates games in seed order.
#[derive(Default)]
pub(crate) struct Accumulator {
    report: SimReport,
    placement_sum: [f64; 4],
    riichi_hands: u64,
    call_hands: u64,
}

impl Accumulator {
    pub(crate) fn add_ok(
        &mut self,
        seed: u64,
        stats: GameStats,
        result: GameResult,
        names: [Option<String>; 4],
    ) {
        let r = &mut self.report;
        r.games += 1;
        r.completed += 1;
        r.hands += stats.hands;
        r.wins += stats.wins;
        r.tsumo_wins += stats.tsumo_wins;
        r.ron_wins += stats.wins - stats.tsumo_wins;
        r.draws += stats.draws;
        #[allow(clippy::needless_range_loop)]
        for s in 0..4 {
            r.deal_ins_by_seat[s] += stats.deal_ins_by_seat[s];
            r.wins_by_seat[s] += stats.wins_by_seat[s];
            r.rank_counts[s][result.ranks[s] as usize - 1] += 1;
            self.placement_sum[s] += result.placement_points[s];
            if let Some(name) = &names[s] {
                let a = r.apostle_stats.entry(name.clone()).or_default();
                a.games += 1;
                a.hands += stats.hands;
                a.uses += stats.uses_by_seat[s];
                a.wins += stats.wins_by_seat[s];
                a.han_added += stats.han_added_by_seat[s];
                a.placement_points += result.placement_points[s];
                a.rank_sum += u64::from(result.ranks[s]);
            }
        }
        for (h, n) in stats.han_histogram {
            *r.han_histogram.entry(h).or_default() += n;
        }
        for (y, n) in stats.yaku_counts {
            *r.yaku_counts.entry(y).or_default() += n;
        }
        for (name, n) in stats.ability_uses {
            *r.ability_uses.entry(name).or_default() += n;
        }
        r.yakuman_count += stats.yakuman_count;
        if stats.max_han > r.max_han {
            r.max_han = stats.max_han;
            r.max_han_seed = seed;
        }
        self.riichi_hands += stats.riichi_hands;
        self.call_hands += stats.call_hands;
    }

    pub(crate) fn add_error(&mut self, error: GameError) {
        self.report.games += 1;
        self.report.errors.push(error);
    }

    pub(crate) fn finish(mut self) -> SimReport {
        let r = &mut self.report;
        if r.completed > 0 {
            for s in 0..4 {
                r.avg_placement_points[s] = self.placement_sum[s] / f64::from(r.completed);
            }
        }
        if r.hands > 0 {
            r.riichi_rate = self.riichi_hands as f64 / (4 * r.hands) as f64;
            r.call_rate = self.call_hands as f64 / (4 * r.hands) as f64;
        }
        self.report
    }
}

/// Chi-square p-value of the round-0 walls of `walls` consecutive seeds: counts of every tile
/// kind at every one of the 136 wall positions against the uniform expectation.
pub fn wall_uniformity(walls: u32, first_seed: u64) -> f64 {
    let mut counts = vec![0u32; 136 * 34];
    for i in 0..walls {
        let seed = GameSeed::from(first_seed + u64::from(i));
        let wall = Wall::shuffled(&mut round_rng(&seed, STREAM_WALL, 0));
        let notation = wall.notation();
        for (pos, pair) in notation.as_bytes().chunks(2).enumerate() {
            let digit = (pair[0] - b'0') as usize;
            let digit = if digit == 0 { 5 } else { digit };
            let kind = match pair[1] {
                b'm' => digit - 1,
                b'p' => 9 + digit - 1,
                b's' => 18 + digit - 1,
                _ => 27 + digit - 1,
            };
            counts[pos * 34 + kind] += 1;
        }
    }
    let expected = f64::from(walls) / 34.0;
    let chi2: f64 = counts
        .iter()
        .map(|&o| (f64::from(o) - expected).powi(2) / expected)
        .sum();
    // Each wall is a permutation of a fixed multiset, so the table has (136-1)(34-1) degrees
    // of freedom.
    chi_square_p(chi2, 135.0 * 33.0)
}

/// Upper-tail p-value of a chi-square statistic by the Wilson-Hilferty normal approximation
/// (accurate for the thousands of degrees of freedom used here).
fn chi_square_p(chi2: f64, df: f64) -> f64 {
    let c = 2.0 / (9.0 * df);
    let z = ((chi2 / df).cbrt() - (1.0 - c)) / c.sqrt();
    0.5 * erfc(z / std::f64::consts::SQRT_2)
}

/// Complementary error function (Numerical Recipes `erfcc`, error below 1.2e-7).
fn erfc(x: f64) -> f64 {
    let z = x.abs();
    let t = 1.0 / (1.0 + 0.5 * z);
    let poly = -z * z - 1.265_512_23
        + t * (1.000_023_68
            + t * (0.374_091_96
                + t * (0.096_784_18
                    + t * (-0.186_288_06
                        + t * (0.278_868_07
                            + t * (-1.135_203_98
                                + t * (1.488_515_87 + t * (-0.822_152_23 + t * 0.170_872_77))))))));
    let r = t * poly.exp();
    if x >= 0.0 { r } else { 2.0 - r }
}
