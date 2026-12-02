use super::super::hooks::{Ability, AbilityCtx, Effect, UseOption};
use crate::tile::Seat;

pub(super) static RIM_CHAOS: &dyn Ability = &RimChaos;

struct RimChaos;

impl Ability for RimChaos {
    fn name(&self) -> &'static str {
        "차원의 눈"
    }

    fn active_option(&self, ctx: &AbilityCtx) -> Option<UseOption> {
        (ctx.rank != 1).then_some(UseOption {
            targets: Vec::new(),
            choices: Vec::new(),
        })
    }

    fn on_use(&self, _ctx: &AbilityCtx, _target: Option<Seat>, _choice: Option<u8>) -> Vec<Effect> {
        vec![
            Effect::FuritenAgainstLeader,
            Effect::ArmScore { mark: None },
        ]
    }

    fn on_score(&self, ctx: &AbilityCtx) -> Vec<Effect> {
        let Some(snap) = &ctx.snap else {
            return Vec::new();
        };
        if !snap.tsumo && snap.payer_rank == 1 {
            vec![Effect::AddHan(1)]
        } else {
            Vec::new()
        }
    }
}
