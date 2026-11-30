//! 샤샤 — with a triplet in hand, the leader's wins this round lose 2 han.

use super::super::cond;
use super::super::hooks::{Ability, AbilityCtx, Effect, UseOption};
use crate::tile::Seat;

pub(super) static SHASHA: &dyn Ability = &Shasha;

struct Shasha;

impl Ability for Shasha {
    fn name(&self) -> &'static str {
        "물대포 폭격!!"
    }

    fn active_option(&self, ctx: &AbilityCtx) -> Option<UseOption> {
        if cond::kotsu_total(&ctx.hand, &ctx.melds) < 1 {
            return None;
        }
        let leader = cond::leader(ctx.scores, ctx.first_dealer);
        // "1위 플레이어" means an opponent: leading herself, she has no target.
        if leader == ctx.seat {
            return None;
        }
        Some(UseOption {
            targets: vec![leader],
            choices: Vec::new(),
        })
    }

    fn on_use(&self, ctx: &AbilityCtx, target: Option<Seat>, _choice: Option<u8>) -> Vec<Effect> {
        let leader = cond::leader(ctx.scores, ctx.first_dealer);
        if target == Some(leader) && leader != ctx.seat {
            vec![Effect::ReduceWinnerHan {
                seat: leader,
                han: 2,
            }]
        } else {
            Vec::new()
        }
    }
}
