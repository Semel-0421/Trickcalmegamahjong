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
        Some(UseOption {
            targets: vec![cond::leader(ctx.scores, ctx.first_dealer)],
            choices: Vec::new(),
        })
    }

    fn on_use(&self, ctx: &AbilityCtx, target: Option<Seat>, _choice: Option<u8>) -> Vec<Effect> {
        let leader = cond::leader(ctx.scores, ctx.first_dealer);
        if target == Some(leader) {
            vec![Effect::ReduceWinnerHan {
                seat: leader,
                han: 2,
            }]
        } else {
            Vec::new()
        }
    }
}
