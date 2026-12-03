//! 아이리스 — marks the best-ranked opponent with 정령 꼬임 for this hand: that seat cannot
//! call for one draw (감전), and when she wins this hand that seat pays 2 extra han of its
//! share (ron off it or tsumo; balance 2026-11-30).

use super::super::cond;
use super::super::hooks::{Ability, AbilityCtx, Effect, UseOption};
use crate::tile::Seat;

pub(super) static IRIS: &dyn Ability = &Iris;

struct Iris;

/// Best-placed opponent that can be targeted. `None` when she leads or that seat is immune.
fn top_opponent(ctx: &AbilityCtx) -> Option<Seat> {
    let ranks = cond::ranks(ctx.scores, ctx.first_dealer);
    let own = ranks[usize::from(ctx.seat.0)];
    let top = (0..4u8)
        .filter(|&s| s != ctx.seat.0)
        .min_by_key(|&s| ranks[usize::from(s)])?;
    (ranks[usize::from(top)] < own && !ctx.immune[usize::from(top)]).then_some(Seat(top))
}

impl Ability for Iris {
    fn name(&self) -> &'static str {
        "브언개 프억포웅"
    }

    fn active_option(&self, ctx: &AbilityCtx) -> Option<UseOption> {
        top_opponent(ctx).map(|seat| UseOption {
            targets: vec![seat],
            choices: Vec::new(),
        })
    }

    fn on_use(&self, ctx: &AbilityCtx, target: Option<Seat>, _choice: Option<u8>) -> Vec<Effect> {
        let Some(seat) = target.or_else(|| top_opponent(ctx)) else {
            return Vec::new();
        };
        vec![
            Effect::ForbidCalls { seat, draws: 1 },
            Effect::ArmScore { mark: Some(seat) },
        ]
    }

    fn on_score(&self, ctx: &AbilityCtx) -> Vec<Effect> {
        let Some(snap) = &ctx.snap else {
            return Vec::new();
        };
        let Some(mark) = ctx.mark else {
            return Vec::new();
        };
        if snap.tsumo || snap.payer == Some(mark) {
            vec![Effect::ExtraPayerHan { seat: mark, han: 2 }]
        } else {
            Vec::new()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ability::hooks::ScoreSnap;

    fn ctx(scores: [i128; 4]) -> AbilityCtx {
        AbilityCtx {
            seat: Seat(0),
            dealer: Seat(0),
            hand: Vec::new(),
            melds: Vec::new(),
            draws: 0,
            rinshan: false,
            tile: None,
            from: None,
            sp: 0,
            uses_left: None,
            sealed_draws: 0,
            round_flags: 0,
            wall_remaining: 0,
            calls: 0,
            rank: 0,
            river: Vec::new(),
            live_back: None,
            scores,
            first_dealer: Seat(0),
            riichi: [false; 4],
            open_of: [0; 4],
            dora_kinds: Vec::new(),
            dora_discarded: 0,
            draws_since_riichi: None,
            discards_after_riichi: None,
            riichi_count: 0,
            first_riichi: None,
            mark: None,
            tenpai: false,
            call: None,
            called_from: None,
            snap: None,
            winner: None,
            declaring_riichi: false,
            hidden_riichi: false,
            stacks: 0,
            medals: 0,
            dora_drawn: 0,
            own_wins: 0,
            pending_angry: None,
            han_down: 0,
            sp_of: [0; 4],
            immune: [false; 4],
            honey: [0; 4],
            apostles: [None, None, None, None],
            wall_front: Vec::new(),
            dead_rinshan: Vec::new(),
            next_indicator: None,
            pond: 0,
            calls_from: [0; 4],
            indicators: Vec::new(),
            fetched: None,
            silver_kinds: Vec::new(),
            river_total: 0,
        }
    }

    fn snap(tsumo: bool, payer: Option<Seat>) -> ScoreSnap {
        ScoreSnap {
            yaku: Vec::new(),
            menzen: false,
            tsumo,
            wait: None,
            waits: 0,
            dora: 0,
            red: 0,
            ura: 0,
            kotsu: 0,
            shuntsu: 0,
            bodies: Vec::new(),
            tiles: Vec::new(),
            unseen_waits: 0,
            first_round: false,
            payer,
            payer_score: 0,
            payer_rank: 0,
            payer_open: false,
            payer_riichi: false,
            declare_tile: false,
            chase: false,
            best_payer_score: 0,
            calls_from_payer: 0,
            prior_win_copies: 0,
            hand_dora: 0,
        }
    }

    // Seat 1 = 아이리스. Seat 3 leads, seat 0 second.
    const SCORES: [i128; 4] = [30_000, 20_000, 10_000, 40_000];

    fn iris_ctx() -> AbilityCtx {
        AbilityCtx {
            seat: Seat(1),
            ..ctx(SCORES)
        }
    }

    #[test]
    fn offered_when_an_opponent_outranks_her() {
        let opt = Iris.active_option(&iris_ctx()).expect("offered");
        assert_eq!(opt.targets, vec![Seat(3)]);
        assert!(opt.choices.is_empty());
    }

    #[test]
    fn not_offered_when_she_leads() {
        let c = AbilityCtx {
            seat: Seat(3),
            ..ctx(SCORES)
        };
        assert!(Iris.active_option(&c).is_none());
    }

    #[test]
    fn immune_top_opponent_is_not_offered() {
        let mut c = iris_ctx();
        c.immune[3] = true;
        assert!(Iris.active_option(&c).is_none());
    }

    #[test]
    fn use_forbids_calls_and_marks() {
        let fx = Iris.on_use(&iris_ctx(), Some(Seat(3)), None);
        assert_eq!(
            fx,
            vec![
                Effect::ForbidCalls {
                    seat: Seat(3),
                    draws: 1
                },
                Effect::ArmScore {
                    mark: Some(Seat(3))
                },
            ]
        );
    }

    #[test]
    fn ron_off_the_mark_adds_two_han() {
        let c = AbilityCtx {
            mark: Some(Seat(3)),
            snap: Some(snap(false, Some(Seat(3)))),
            ..iris_ctx()
        };
        assert_eq!(
            Iris.on_score(&c),
            vec![Effect::ExtraPayerHan {
                seat: Seat(3),
                han: 2
            }]
        );
    }

    #[test]
    fn tsumo_makes_the_mark_pay_two_more_han() {
        let tsumo = AbilityCtx {
            mark: Some(Seat(3)),
            snap: Some(snap(true, None)),
            ..iris_ctx()
        };
        assert_eq!(
            Iris.on_score(&tsumo),
            vec![Effect::ExtraPayerHan {
                seat: Seat(3),
                han: 2
            }]
        );
    }

    #[test]
    fn ron_off_another_seat_adds_nothing() {
        let other = AbilityCtx {
            mark: Some(Seat(3)),
            snap: Some(snap(false, Some(Seat(0)))),
            ..iris_ctx()
        };
        assert!(Iris.on_score(&other).is_empty());
    }
}
