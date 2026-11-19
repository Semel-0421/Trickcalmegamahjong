//! Passive/active (v2) abilities of the 21 pilot apostles (docs/design/14).
//!
//! A passive is checked when the seat wins and adds han in the "능력 가산" step; it costs no SP
//! and no use. An active is a button: SP 100, the CSV use limit, no han. A8: an active with no
//! effect is not offered, so it never spends. The effects are the M7 ones, applied by the round.

use super::apostles::joan;
use super::cond;
use super::hooks::{Ability, AbilityCtx, Effect, Hook, OddsGoal, UseOption};
use super::odds;
use crate::tile::{Seat, TileKind};
use crate::yaku::Yaku;
use std::sync::OnceLock;

const RAW_CSV: &str = include_str!("../../../data/abilities_v2.csv");

/// White dragon.
const HAKU: TileKind = TileKind(31);

/// The 21 apostles (20 Eldain + 다야(퓨어샤인)) that have v2 abilities.
pub const PILOT: [&str; 21] = [
    "클로에",
    "죠안",
    "네르(빡침)",
    "에르핀(왕도)",
    "에피카",
    "란",
    "디아나(왕년)",
    "티그(영웅)",
    "우로스",
    "이드",
    "리뉴아",
    "우이",
    "우이(기억)",
    "시온 더 다크불릿",
    "벨라",
    "비비",
    "실비아",
    "아야",
    "요미",
    "비비(신성)",
    "다야(퓨어샤인)",
];

pub fn is_pilot(name: &str) -> bool {
    PILOT.contains(&name)
}

/// One row of `data/abilities_v2.csv`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct V2Row {
    pub apostle: String,
    pub passive_condition: String,
    pub passive_effect: String,
    pub active_condition: String,
    pub active_effect: String,
    pub active_limit: u8,
}

/// All v2 rows, parsed once.
pub fn rows() -> &'static [V2Row] {
    static ROWS: OnceLock<Vec<V2Row>> = OnceLock::new();
    ROWS.get_or_init(|| parse_rows(RAW_CSV).expect("data/abilities_v2.csv is valid"))
}

pub fn row(apostle: &str) -> Option<&'static V2Row> {
    rows().iter().find(|r| r.apostle == apostle)
}

/// Per-game use limit of the v2 active.
pub fn uses_of(apostle: &str) -> Option<u8> {
    row(apostle).map(|r| r.active_limit)
}

pub fn parse_rows(text: &str) -> Result<Vec<V2Row>, String> {
    const HEADER: [&str; 6] = [
        "사도",
        "패시브조건",
        "패시브효과",
        "액티브조건",
        "액티브효과",
        "액티브제한",
    ];
    let mut records = super::meta::parse_records(text).into_iter().enumerate();
    match records.next() {
        Some((_, header)) if header.iter().map(String::as_str).eq(HEADER) => {}
        _ => return Err("abilities_v2.csv header does not match".to_string()),
    }
    let mut out = Vec::new();
    for (index, f) in records {
        let line = index + 1;
        if f.len() != 6 {
            return Err(format!("line {line}: expected 6 fields, found {}", f.len()));
        }
        let active_limit = f[5]
            .parse::<u8>()
            .map_err(|e| format!("line {line}: 액티브제한: {e}"))?;
        out.push(V2Row {
            apostle: f[0].clone(),
            passive_condition: f[1].clone(),
            passive_effect: f[2].clone(),
            active_condition: f[3].clone(),
            active_effect: f[4].clone(),
            active_limit,
        });
    }
    Ok(out)
}

/// The v2 ability of a pilot apostle.
pub fn implementation(name: &str) -> Option<&'static dyn Ability> {
    TABLE
        .iter()
        .find(|v| v.apostle == name)
        .map(|v| v as &'static dyn Ability)
}

struct V2 {
    apostle: &'static str,
    label: &'static str,
}

static TABLE: [V2; 21] = [
    V2 {
        apostle: "클로에",
        label: "쁘띠 세바스티안",
    },
    V2 {
        apostle: "죠안",
        label: "제가 목도한 것을",
    },
    V2 {
        apostle: "네르(빡침)",
        label: "교단의 심판",
    },
    V2 {
        apostle: "에르핀(왕도)",
        label: "에르피엔 펀치",
    },
    V2 {
        apostle: "에피카",
        label: "교주에게 바칩니다",
    },
    V2 {
        apostle: "란",
        label: "몰이 사냥",
    },
    V2 {
        apostle: "디아나(왕년)",
        label: "부순다",
    },
    V2 {
        apostle: "티그(영웅)",
        label: "맹호류 결착",
    },
    V2 {
        apostle: "우로스",
        label: "압도",
    },
    V2 {
        apostle: "이드",
        label: "너와 나의 우주",
    },
    V2 {
        apostle: "리뉴아",
        label: "타임 브레이크",
    },
    V2 {
        apostle: "우이",
        label: "말하는대로!",
    },
    V2 {
        apostle: "우이(기억)",
        label: "이젠 피하지 않아",
    },
    V2 {
        apostle: "시온 더 다크불릿",
        label: "종.말.의.폭.발★",
    },
    V2 {
        apostle: "벨라",
        label: "앳된 존재의 증명",
    },
    V2 {
        apostle: "비비",
        label: "퀵실버랜스",
    },
    V2 {
        apostle: "실비아",
        label: "소녀에게 오시려고요?",
    },
    V2 {
        apostle: "아야",
        label: "만개설화",
    },
    V2 {
        apostle: "요미",
        label: "보름달(가칭)",
    },
    V2 {
        apostle: "비비(신성)",
        label: "모든 이를 굽어살피리",
    },
    V2 {
        apostle: "다야(퓨어샤인)",
        label: "매지컬☆샤인",
    },
];

fn plain() -> Option<UseOption> {
    Some(UseOption {
        targets: Vec::new(),
        choices: Vec::new(),
    })
}

/// A suit's worth of tiles as the odds goal (우이 wants six or more).
const SIX: usize = 6;

impl Ability for V2 {
    fn name(&self) -> &'static str {
        self.label
    }

    /// First draw of the round: the automatic marks (no SP).
    fn on_hand_start(&self, ctx: &AbilityCtx) -> Vec<Effect> {
        match self.apostle {
            "란" => {
                if ctx.draws != 1 || ctx.rinshan {
                    return Vec::new();
                }
                let ranks = cond::ranks(ctx.scores);
                let target = (0..4u8)
                    .filter(|&s| s != ctx.seat.0)
                    .max_by_key(|&s| ranks[usize::from(s)])
                    .map(Seat);
                vec![Effect::ArmScore { mark: target }]
            }
            "네르(빡침)" => match ctx.pending_angry {
                Some(seat) if seat != ctx.seat => vec![Effect::ArmAngry { from: seat }],
                _ => Vec::new(),
            },
            _ => Vec::new(),
        }
    }

    fn accrue(&self, hook: Hook, ctx: &AbilityCtx) -> Vec<Effect> {
        if self.apostle == "네르(빡침)"
            && hook == Hook::DealIn
            && let Some(winner) = ctx.winner
        {
            return vec![Effect::RememberAngry { winner }];
        }
        Vec::new()
    }

    /// The passive: han added when this seat wins. The round applies it without spending.
    fn on_score(&self, ctx: &AbilityCtx) -> Vec<Effect> {
        match passive_han(self.apostle, ctx) {
            0 => Vec::new(),
            han => vec![Effect::AddHan(han)],
        }
    }

    fn active_option(&self, ctx: &AbilityCtx) -> Option<UseOption> {
        let me = usize::from(ctx.seat.0);
        let live = ctx.wall_remaining;
        match self.apostle {
            "클로에" => (live > 0
                && !odds::goal_kinds(OddsGoal::Continue, &ctx.hand, &ctx.melds).is_empty())
            .then(plain)
            .flatten(),
            "죠안" => {
                let wanted = joan::wanted_kinds(ctx);
                ctx.wall_front
                    .iter()
                    .take(3)
                    .any(|t| wanted[t.kind().0 as usize])
                    .then(plain)
                    .flatten()
            }
            "네르(빡침)" => (live > 0
                && !odds::goal_kinds(OddsGoal::Pairs, &ctx.hand, &ctx.melds).is_empty())
            .then(plain)
            .flatten(),
            "에르핀(왕도)" => (live > 0
                && !odds::goal_kinds(OddsGoal::MissingIttsu, &ctx.hand, &ctx.melds).is_empty())
            .then(plain)
            .flatten(),
            "에피카" => (live > 0 && cond::can_discard_tenpai(&ctx.hand, &ctx.melds))
                .then(plain)
                .flatten(),
            "란" => (live >= 5).then(plain).flatten(),
            "디아나(왕년)" => {
                (ctx.open_of[me] >= 1 && live > 0 && !ctx.dead_rinshan.is_empty())
                    .then(plain)
                    .flatten()
            }
            "티그(영웅)" => {
                let targets: Vec<Seat> = (0..4u8)
                    .filter(|&s| {
                        s != ctx.seat.0
                            && ctx.calls_from[usize::from(s)] >= 2
                            && !ctx.immune[usize::from(s)]
                    })
                    .map(Seat)
                    .collect();
                (live > 0 && !targets.is_empty()).then_some(UseOption {
                    targets,
                    choices: Vec::new(),
                })
            }
            "우로스" => (0..4usize)
                .any(|s| s != me && !ctx.immune[s])
                .then(plain)
                .flatten(),
            "이드" => (ctx.live_back.is_some() && (5..=8).contains(&live) && live % 4 == 1)
                .then(plain)
                .flatten(),
            // 리뉴아 and 벨라 are offered by the round (riichi + ability, river exchange).
            "리뉴아" | "벨라" => None,
            "우이" => (live > 0
                && odds::suit_with_at_least(&ctx.hand, &ctx.melds, SIX).is_some())
            .then(plain)
            .flatten(),
            "우이(기억)" => {
                let suit = odds::suit_with_at_least(&ctx.hand, &ctx.melds, SIX)?;
                let draw = ctx.wall_front.get(3)?;
                let has_dead = ctx
                    .dead_rinshan
                    .iter()
                    .any(|t| t.kind().suit() == Some(suit));
                (draw.kind().suit() != Some(suit) && has_dead)
                    .then(plain)
                    .flatten()
            }
            "시온 더 다크불릿" => {
                if ctx.river.len() < 4 || live < 4 {
                    return None;
                }
                Some(UseOption {
                    targets: Vec::new(),
                    choices: (0..ctx.river.len().min(255) as u8).collect(),
                })
            }
            "비비" => (ctx.next_indicator.is_some() && !ctx.indicators.is_empty())
                .then(plain)
                .flatten(),
            "실비아" => ctx.next_indicator.is_some().then(plain).flatten(),
            "아야" => (ctx.riichi[me] && (0..4usize).any(|s| s != me && !ctx.immune[s]))
                .then(plain)
                .flatten(),
            "요미" | "비비(신성)" => (ctx.riichi[me] && live >= 5).then(plain).flatten(),
            "다야(퓨어샤인)" => {
                let held = held_of(ctx, HAKU);
                (live > 0 && held < 4).then(plain).flatten()
            }
            _ => None,
        }
    }

    fn on_use(&self, ctx: &AbilityCtx, target: Option<Seat>, choice: Option<u8>) -> Vec<Effect> {
        let me = usize::from(ctx.seat.0);
        match self.apostle {
            "클로에" => odds(OddsGoal::Continue, 5),
            "죠안" => {
                let wanted = joan::wanted_kinds(ctx);
                ctx.wall_front
                    .iter()
                    .take(3)
                    .copied()
                    .find(|t| wanted[t.kind().0 as usize])
                    .map(|tile| {
                        vec![Effect::ReserveDraw {
                            draw_index: 3,
                            tile,
                        }]
                    })
                    .unwrap_or_default()
            }
            "네르(빡침)" => odds(OddsGoal::Pairs, 5),
            "에르핀(왕도)" => odds(OddsGoal::MissingIttsu, 3),
            "에피카" => odds(OddsGoal::Waits, 3),
            "란" => vec![Effect::WallChoice(2)],
            "디아나(왕년)" => vec![Effect::DianaSwap(ctx.open_of[me].min(4))],
            "티그(영웅)" => match target {
                Some(from) => vec![Effect::Odds {
                    goal: OddsGoal::Waits,
                    draws: 3,
                    drawer: Some(from),
                }],
                None => Vec::new(),
            },
            "우로스" => vec![Effect::ProtectDiscards { draws: 3 }],
            "이드" => ctx
                .live_back
                .map(|tile| vec![Effect::MoveTileToDeadWall(tile)])
                .unwrap_or_default(),
            "리뉴아" => vec![Effect::ForbidCallsUntilTurn, Effect::OfferDesignation],
            "우이" => match odds::suit_with_at_least(&ctx.hand, &ctx.melds, SIX) {
                Some(suit) => vec![
                    Effect::Odds {
                        goal: OddsGoal::Suit(suit),
                        draws: 3,
                        drawer: None,
                    },
                    Effect::OddsRandomOpponent {
                        goal: OddsGoal::Honors,
                        draws: 3,
                    },
                ],
                None => Vec::new(),
            },
            "우이(기억)" => odds::suit_with_at_least(&ctx.hand, &ctx.melds, SIX)
                .map(|suit| vec![Effect::ExchangeNextWithDead(suit)])
                .unwrap_or_default(),
            "시온 더 다크불릿" => choice
                .and_then(|c| ctx.river.get(usize::from(c)))
                .map(|&tile| vec![Effect::LoadDraw(tile)])
                .unwrap_or_default(),
            "비비" => vec![
                Effect::DisableDora {
                    seat: Seat((ctx.seat.0 + 2) % 4),
                },
                Effect::OfferSwap,
            ],
            "실비아" => vec![Effect::AddSilverIndicator],
            "아야" => vec![Effect::FreezeWaits { draws: 5 }],
            "요미" => vec![Effect::HideDiscards, Effect::WallChoice(3)],
            "비비(신성)" => vec![
                Effect::ImmunityFor { draws: 3 },
                Effect::WallChoiceEvery { n: 2, draws: 3 },
            ],
            "다야(퓨어샤인)" => odds(OddsGoal::Kind(HAKU), 3),
            _ => Vec::new(),
        }
    }
}

fn odds(goal: OddsGoal, draws: u8) -> Vec<Effect> {
    vec![Effect::Odds {
        goal,
        draws,
        drawer: None,
    }]
}

/// Tiles of `kind` in the closed hand and the melds.
fn held_of(ctx: &AbilityCtx, kind: TileKind) -> usize {
    ctx.hand
        .iter()
        .chain(ctx.melds.iter().flat_map(|m| m.tiles()))
        .filter(|t| t.kind() == kind)
        .count()
}

/// Han the passive of `apostle` adds to this win. Zero when the condition is not met.
pub fn passive_han(apostle: &str, ctx: &AbilityCtx) -> u32 {
    let Some(snap) = &ctx.snap else {
        return 0;
    };
    let me = usize::from(ctx.seat.0);
    let has = |yaku: Yaku| snap.yaku.iter().any(|(y, _)| *y == yaku);
    let ron_from = |seat: Option<Seat>| !snap.tsumo && seat.is_some() && snap.payer == seat;
    let calls = u32::from(ctx.open_of[me]);
    let riichi = ctx.riichi[me];
    let tiles_of = |kind: TileKind| snap.tiles.iter().filter(|t| t.kind() == kind).count() as u32;
    match apostle {
        "클로에" => u32::from(snap.shuntsu >= 3),
        "죠안" => 2 * u32::from(has(Yaku::SanshokuDoujun)),
        // The ron from the seat that won off her last round is paid by the round (`angry_from`).
        "네르(빡침)" => 0,
        "에르핀(왕도)" => 2 * u32::from(has(Yaku::Ittsu)),
        "에피카" | "디아나(왕년)" => 2 * u32::from(calls >= 3),
        "란" => {
            if ron_from(ctx.mark) {
                calls.min(3)
            } else {
                0
            }
        }
        "티그(영웅)" => match snap.payer {
            Some(payer) if !snap.tsumo && ctx.calls_from[usize::from(payer.0)] >= 2 => {
                if ctx.scores[me] <= 5_000_000 { 4 } else { 2 }
            }
            _ => 0,
        },
        "우로스" => 2 * u32::from(calls >= 3 && snap.tsumo),
        "이드" => 3 * u32::from(has(Yaku::Haitei)),
        "리뉴아" => 3 * u32::from(has(Yaku::Ippatsu)),
        "우이" => u32::from(has(Yaku::Honitsu) || has(Yaku::Chinitsu)),
        "우이(기억)" => 2 * u32::from(has(Yaku::Chinitsu)),
        "시온 더 다크불릿" | "벨라" => {
            2 * u32::from(ctx.fetched.is_some() && ctx.fetched == ctx.tile)
        }
        "비비" => u32::from(snap.hand_dora >= 3),
        "실비아" => ctx.silver_kind.map_or(0, tiles_of),
        "아야" => u32::from(riichi && snap.menzen),
        "요미" => u32::from(riichi && snap.tsumo),
        "비비(신성)" => u32::from(riichi),
        "다야(퓨어샤인)" => tiles_of(HAKU),
        _ => 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ability::meta;

    #[test]
    fn csv_has_the_21_pilot_rows_in_order() {
        let names: Vec<&str> = rows().iter().map(|r| r.apostle.as_str()).collect();
        assert_eq!(names, PILOT);
        for r in rows() {
            assert!(
                meta::by_name(&r.apostle).is_some(),
                "{} in v1 csv",
                r.apostle
            );
            assert!(implementation(&r.apostle).is_some());
            assert!(!r.passive_effect.is_empty() && !r.active_effect.is_empty());
        }
    }

    #[test]
    fn use_limits_follow_the_table() {
        let limits: Vec<u8> = rows().iter().map(|r| r.active_limit).collect();
        assert_eq!(
            limits,
            [
                1, 2, 2, 1, 1, 2, 1, 1, 1, 1, 1, 2, 3, 3, 1, 1, 2, 2, 2, 1, 2
            ]
        );
    }
}
