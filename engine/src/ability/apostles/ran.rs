//! 란 — her first draw brands the lowest-ranked opponent. A call from that seat gives her a
//! two-tile wall choice at her next draw. A ron from that seat adds her open calls (max 3).

use super::super::cond;
use super::super::hooks::{Ability, AbilityCtx, CallKind, Effect, Hook};
use crate::tile::Seat;

pub(super) static RAN: &dyn Ability = &Ran;

struct Ran;

impl Ability for Ran {
    fn name(&self) -> &'static str {
        "몰이 사냥"
    }

    fn on_hand_start(&self, ctx: &AbilityCtx) -> Vec<Effect> {
        if ctx.draws != 1 || ctx.rinshan {
            return Vec::new();
        }
        let ranks = cond::ranks(ctx.scores, ctx.first_dealer);
        let target = (0..4u8)
            .filter(|&s| s != ctx.seat.0)
            .max_by_key(|&s| ranks[usize::from(s)])
            .map(Seat);
        vec![Effect::ArmScore { mark: target }]
    }

    fn accrue(&self, hook: Hook, ctx: &AbilityCtx) -> Vec<Effect> {
        if hook == Hook::Call
            && ctx.call.is_some_and(CallKind::claims_discard)
            && ctx.mark.is_some()
            && ctx.mark == ctx.called_from
        {
            vec![Effect::WallChoice(2)]
        } else {
            Vec::new()
        }
    }

    fn on_score(&self, ctx: &AbilityCtx) -> Vec<Effect> {
        let Some(snap) = &ctx.snap else {
            return Vec::new();
        };
        let calls = ctx.open_of[usize::from(ctx.seat.0)].min(3);
        if !snap.tsumo && snap.payer.is_some() && ctx.mark == snap.payer && calls > 0 {
            vec![Effect::AddHan(u32::from(calls))]
        } else {
            Vec::new()
        }
    }
}
