//! The report and its statistics.
use engine::event::Event;
use engine::game::GameResult;
use engine::hand::Meld;
use engine::seed::{GameSeed, STREAM_WALL, round_rng};
use engine::tile::Seat;
use engine::wall::Wall;
use engine::win::WinResult;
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
    /// Quest-condition statistics (`--quest-stats`); empty otherwise.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub quest: BTreeMap<String, QuestStat>,
    /// Seat-games behind `quest` (4 per completed game).
    #[serde(default, skip_serializing_if = "is_zero")]
    pub quest_seat_games: u64,
    /// Seat-hands behind `quest` (4 per hand).
    #[serde(default, skip_serializing_if = "is_zero")]
    pub quest_seat_hands: u64,
    /// Deal-in payment breakdown by han tier (including Aotenjou 13+ han outliers).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub deal_in_buckets: BTreeMap<String, DealInBucket>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct DealInBucket {
    pub count: u64,
    pub score_sum: f64,
    pub max_score: i128,
}

fn is_zero(n: &u64) -> bool {
    *n == 0
}

/// One quest condition over all seat-games.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct QuestStat {
    /// Seat-games in which the condition happened at least once.
    pub seat_games_hit: u64,
    /// Total occurrences (per win, per draw, or 1 per seat-game for game-level conditions).
    pub occurrences: u64,
    pub p_game: f64,
    /// Wilson 95% interval of `p_game`.
    pub ci95: [f64; 2],
    pub per_hand: f64,
    /// `1 / p_game`; `None` when never observed.
    pub expected_games: Option<f64>,
}

/// Wilson score interval (95%) of `hits` successes in `n` trials.
pub fn wilson95(hits: u64, n: u64) -> [f64; 2] {
    if n == 0 {
        return [0.0, 1.0];
    }
    let z = 1.959_963_984_540_054_f64;
    let n = n as f64;
    let p = hits as f64 / n;
    let z2 = z * z;
    let denom = 1.0 + z2 / n;
    let centre = (p + z2 / (2.0 * n)) / denom;
    let half = z * (p * (1.0 - p) / n + z2 / (4.0 * n * n)).sqrt() / denom;
    let lo = if hits == 0 {
        0.0
    } else {
        (centre - half).max(0.0)
    };
    let hi = if p == 1.0 {
        1.0
    } else {
        (centre + half).min(1.0)
    };
    [lo, hi]
}

const QUEST_FIXED: &[&str] = &[
    "win",
    "win_tsumo",
    "win_ron",
    "win_menzen",
    "win_open",
    "win_riichi",
    "ron_off_leader",
    "win_while_last",
    "win_while_leader",
    "win_after_3_calls",
    "win_han_ge_5",
    "win_han_ge_6",
    "win_han_ge_8",
    "win_han_ge_11",
    "win_han_ge_13",
    "win_dora_ge_3",
    "finish_1st",
    "finish_1st_no_dealin",
    "finish_not_4th",
    "no_dealin_game",
    "riichi_count_ge_3",
    "calls_ge_5",
    "ability_used",
    "ability_used_ge_3",
    "tenpai_at_draw",
];

impl SimReport {
    /// Recompute the derived rates of every quest condition from the raw counts.
    pub fn finalize_quest(&mut self) {
        if self.quest_seat_games == 0 {
            return;
        }
        for name in QUEST_FIXED {
            self.quest.entry((*name).to_string()).or_default();
        }
        let (n, h) = (self.quest_seat_games, self.quest_seat_hands);
        for q in self.quest.values_mut() {
            q.p_game = q.seat_games_hit as f64 / n as f64;
            q.ci95 = wilson95(q.seat_games_hit, n);
            q.per_hand = if h == 0 {
                0.0
            } else {
                q.occurrences as f64 / h as f64
            };
            q.expected_games = (q.seat_games_hit > 0).then(|| n as f64 / q.seat_games_hit as f64);
        }
    }

    /// Add another report's counts into this one. Integer fields are summed exactly; the
    /// rates are weighted by their denominators; `max_han` keeps the maximum (with its seed).
    pub fn merge(&mut self, o: &SimReport) {
        let (c1, c2) = (f64::from(self.completed), f64::from(o.completed));
        let (h1, h2) = (self.hands as f64, o.hands as f64);
        let wavg = |a: f64, w1: f64, b: f64, w2: f64| {
            if w1 + w2 > 0.0 {
                (a * w1 + b * w2) / (w1 + w2)
            } else {
                0.0
            }
        };
        for s in 0..4 {
            self.avg_placement_points[s] = wavg(
                self.avg_placement_points[s],
                c1,
                o.avg_placement_points[s],
                c2,
            );
            self.deal_ins_by_seat[s] += o.deal_ins_by_seat[s];
            self.wins_by_seat[s] += o.wins_by_seat[s];
            for k in 0..4 {
                self.rank_counts[s][k] += o.rank_counts[s][k];
            }
        }
        self.riichi_rate = wavg(self.riichi_rate, h1, o.riichi_rate, h2);
        self.call_rate = wavg(self.call_rate, h1, o.call_rate, h2);
        self.games += o.games;
        self.completed += o.completed;
        self.errors.extend(o.errors.iter().cloned());
        self.hands += o.hands;
        self.wins += o.wins;
        self.tsumo_wins += o.tsumo_wins;
        self.ron_wins += o.ron_wins;
        self.draws += o.draws;
        for (k, v) in &o.han_histogram {
            *self.han_histogram.entry(*k).or_default() += v;
        }
        for (k, v) in &o.yaku_counts {
            *self.yaku_counts.entry(k.clone()).or_default() += v;
        }
        for (k, v) in &o.ability_uses {
            *self.ability_uses.entry(k.clone()).or_default() += v;
        }
        self.yakuman_count += o.yakuman_count;
        if o.max_han > self.max_han {
            self.max_han = o.max_han;
            self.max_han_seed = o.max_han_seed;
        }
        for (k, a) in &o.apostle_stats {
            let t = self.apostle_stats.entry(k.clone()).or_default();
            t.games += a.games;
            t.hands += a.hands;
            t.uses += a.uses;
            t.wins += a.wins;
            t.han_added += a.han_added;
            t.placement_points += a.placement_points;
            t.rank_sum += a.rank_sum;
            t.deal_ins += a.deal_ins;
            t.deal_in_score_sum += a.deal_in_score_sum;
            t.deal_in_normal_count += a.deal_in_normal_count;
            t.deal_in_normal_score_sum += a.deal_in_normal_score_sum;
            t.deal_in_aotenjou_count += a.deal_in_aotenjou_count;
            t.deal_in_max = t.deal_in_max.max(a.deal_in_max);
        }
        for (k, b) in &o.deal_in_buckets {
            let t = self.deal_in_buckets.entry(k.clone()).or_default();
            t.count += b.count;
            t.score_sum += b.score_sum;
            t.max_score = t.max_score.max(b.max_score);
        }
        for (k, q) in &o.quest {
            let t = self.quest.entry(k.clone()).or_default();
            t.seat_games_hit += q.seat_games_hit;
            t.occurrences += q.occurrences;
        }
        self.quest_seat_games += o.quest_seat_games;
        self.quest_seat_hands += o.quest_seat_hands;
        self.finalize_quest();
    }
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
    #[serde(default)]
    pub deal_ins: u64,
    #[serde(default)]
    pub deal_in_score_sum: f64,
    #[serde(default)]
    pub deal_in_normal_count: u64,
    #[serde(default)]
    pub deal_in_normal_score_sum: f64,
    #[serde(default)]
    pub deal_in_aotenjou_count: u64,
    #[serde(default)]
    pub deal_in_max: i128,
}

/// Counters of one finished game; merged in seed order into the report.
#[derive(Clone, Debug, Default)]
pub(crate) struct GameStats {
    hands: u64,
    wins: u64,
    tsumo_wins: u64,
    draws: u64,
    deal_ins_by_seat: [u64; 4],
    deal_in_score_by_seat: [f64; 4],
    deal_in_normal_by_seat: [u64; 4],
    deal_in_normal_score_by_seat: [f64; 4],
    deal_in_aotenjou_by_seat: [u64; 4],
    deal_in_max_by_seat: [i128; 4],
    deal_in_buckets: BTreeMap<String, DealInBucket>,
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
    // quest tracking
    quest: [BTreeMap<String, u64>; 4],
    calls_hand: [u32; 4],
    calls_game: [u32; 4],
    riichi_game: [u32; 4],
}

impl GameStats {
    pub(crate) fn record(&mut self, events: &[Event]) {
        for e in events {
            match e {
                Event::Discarded {
                    seat, riichi: true, ..
                } => {
                    self.riichi_flag[seat.0 as usize] = true;
                    self.riichi_game[seat.0 as usize] += 1;
                }
                Event::Called { seat, meld } => {
                    if !matches!(meld, Meld::Ankan { .. }) {
                        self.call_flag[seat.0 as usize] = true;
                        self.calls_hand[seat.0 as usize] += 1;
                        self.calls_game[seat.0 as usize] += 1;
                    }
                }
                Event::Win {
                    winner,
                    from,
                    result,
                    melds,
                    deltas,
                    scores_after,
                    ..
                } => {
                    self.record_win_quest(*winner, *from, result, melds, deltas, scores_after);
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
                        Some(f) => {
                            let fi = f.0 as usize;
                            let paid = (-deltas[fi]).max(0);
                            self.deal_ins_by_seat[fi] += 1;
                            self.deal_in_score_by_seat[fi] += paid as f64;
                            self.deal_in_max_by_seat[fi] = self.deal_in_max_by_seat[fi].max(paid);
                            let bucket_key = if result.han >= 13 {
                                self.deal_in_aotenjou_by_seat[fi] += 1;
                                "13plus_aotenjou"
                            } else {
                                self.deal_in_normal_by_seat[fi] += 1;
                                self.deal_in_normal_score_by_seat[fi] += paid as f64;
                                if result.han <= 4 {
                                    "0_4han"
                                } else if result.han <= 7 {
                                    "5_7han"
                                } else {
                                    "8_12han"
                                }
                            };
                            for key in [bucket_key, "all"] {
                                let b = self.deal_in_buckets.entry(key.to_string()).or_default();
                                b.count += 1;
                                b.score_sum += paid as f64;
                                b.max_score = b.max_score.max(paid);
                            }
                        }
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
                Event::Draw { tenpai, .. } => {
                    for (seat, &t) in tenpai.iter().enumerate() {
                        if t {
                            self.bump(seat, "tenpai_at_draw", 1);
                        }
                    }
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

    fn bump(&mut self, seat: usize, key: &str, n: u64) {
        *self.quest[seat].entry(key.to_string()).or_default() += n;
    }

    fn record_win_quest(
        &mut self,
        winner: Seat,
        from: Option<Seat>,
        result: &WinResult,
        melds: &[Meld],
        deltas: &[i128; 4],
        scores_after: &[i128; 4],
    ) {
        let w = winner.0 as usize;
        let before: [i128; 4] = std::array::from_fn(|i| scores_after[i] - deltas[i]);
        // Rank before the payment; ties go to the lower seat index.
        let rank = |i: usize| {
            1 + (0..4)
                .filter(|&j| before[j] > before[i] || (before[j] == before[i] && j < i))
                .count()
        };
        let open = melds.iter().any(|m| !matches!(m, Meld::Ankan { .. }));
        let mut hit: Vec<String> = vec!["win".into()];
        let mut add = |c: bool, k: String| {
            if c {
                hit.push(k);
            }
        };
        add(from.is_none(), "win_tsumo".into());
        add(from.is_some(), "win_ron".into());
        add(!open, "win_menzen".into());
        add(open, "win_open".into());
        add(self.riichi_flag[w], "win_riichi".into());
        add(
            from.is_some_and(|f| rank(f.0 as usize) == 1),
            "ron_off_leader".into(),
        );
        add(rank(w) == 4, "win_while_last".into());
        add(rank(w) == 1, "win_while_leader".into());
        add(self.calls_hand[w] >= 3, "win_after_3_calls".into());
        for n in [5u32, 6, 8, 11, 13] {
            add(result.han >= n, format!("win_han_ge_{n}"));
        }
        // dora tiles: dora + red fives + ura dora
        add(
            result.dora + result.red + result.ura >= 3,
            "win_dora_ge_3".into(),
        );
        for (y, _) in &result.yaku {
            add(true, format!("yaku:{y:?}"));
        }
        for k in hit {
            self.bump(w, &k, 1);
        }
    }

    /// Per-seat quest counters of the finished game; `rank` is the final placement (1-4).
    pub(crate) fn quest_seat(&self, seat: usize, rank: u8) -> BTreeMap<String, u64> {
        let mut m = self.quest[seat].clone();
        let mut put = |c: bool, k: &str| {
            if c {
                m.insert(k.to_string(), 1);
            }
        };
        let no_dealin = self.deal_ins_by_seat[seat] == 0;
        put(rank == 1, "finish_1st");
        put(rank == 1 && no_dealin, "finish_1st_no_dealin");
        put(rank <= 3, "finish_not_4th");
        put(no_dealin, "no_dealin_game");
        put(self.riichi_game[seat] >= 3, "riichi_count_ge_3");
        put(self.calls_game[seat] >= 5, "calls_ge_5");
        put(self.uses_by_seat[seat] >= 3, "ability_used_ge_3");
        if self.uses_by_seat[seat] > 0 {
            m.insert("ability_used".into(), self.uses_by_seat[seat]);
        }
        m
    }

    fn end_hand(&mut self) {
        self.calls_hand = [0; 4];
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
    pub(crate) quest: bool,
}

impl Accumulator {
    pub(crate) fn new(quest: bool) -> Self {
        Accumulator {
            quest,
            ..Accumulator::default()
        }
    }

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
            if self.quest {
                for (k, n) in stats.quest_seat(s, result.ranks[s]) {
                    let q = r.quest.entry(k).or_default();
                    q.seat_games_hit += 1;
                    q.occurrences += n;
                }
            }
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
                a.deal_ins += stats.deal_ins_by_seat[s];
                a.deal_in_score_sum += stats.deal_in_score_by_seat[s];
                a.deal_in_normal_count += stats.deal_in_normal_by_seat[s];
                a.deal_in_normal_score_sum += stats.deal_in_normal_score_by_seat[s];
                a.deal_in_aotenjou_count += stats.deal_in_aotenjou_by_seat[s];
                a.deal_in_max = a.deal_in_max.max(stats.deal_in_max_by_seat[s]);
            }
        }
        for (k, b) in stats.deal_in_buckets {
            let t = r.deal_in_buckets.entry(k).or_default();
            t.count += b.count;
            t.score_sum += b.score_sum;
            t.max_score = t.max_score.max(b.max_score);
        }
        if self.quest {
            r.quest_seat_games += 4;
            r.quest_seat_hands += 4 * stats.hands;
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
        r.finalize_quest();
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
