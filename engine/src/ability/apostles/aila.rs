//! 아일라 — a one-suit win makes the other two seats pay half of a ron.

use super::super::cond;
use super::super::hooks::{Ability, AbilityCtx, Effect};
use crate::yaku::Yaku;

pub(super) static AILA: &dyn Ability = &Aila;

struct Aila;

impl Ability for Aila {
    fn name(&self) -> &'static str {
        "활활화산"
    }

    fn on_hand_start(&self, _ctx: &AbilityCtx) -> Vec<Effect> {
        vec![Effect::ArmScore { mark: None }]
    }

    fn on_score(&self, ctx: &AbilityCtx) -> Vec<Effect> {
        let itsu = ctx.snap.as_ref().is_some_and(|snap| {
            cond::has_yaku(&snap.yaku, Yaku::Honitsu) || cond::has_yaku(&snap.yaku, Yaku::Chinitsu)
        });
        if itsu {
            vec![Effect::SpreadRon]
        } else {
            Vec::new()
        }
    }
}
