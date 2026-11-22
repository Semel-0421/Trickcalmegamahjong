//! 스패럿 — her first draw brands the leader. A ron from that seat gains +2 han.

use super::super::cond;
use super::super::hooks::{Ability, AbilityCtx, Effect};

pub(super) static SPARAT: &dyn Ability = &Sparat;

struct Sparat;

impl Ability for Sparat {
    fn name(&self) -> &'static str {
        "야아알~! 돌격!"
    }

    fn on_hand_start(&self, ctx: &AbilityCtx) -> Vec<Effect> {
        if ctx.draws != 1 || ctx.rinshan {
            return Vec::new();
        }
        vec![Effect::ArmScore {
            mark: Some(cond::leader(ctx.scores, ctx.first_dealer)),
        }]
    }

    fn on_score(&self, ctx: &AbilityCtx) -> Vec<Effect> {
        let Some(snap) = &ctx.snap else {
            return Vec::new();
        };
        if !snap.tsumo && snap.payer.is_some() && ctx.mark == snap.payer {
            vec![Effect::AddHan(2)]
        } else {
            Vec::new()
        }
    }
}
