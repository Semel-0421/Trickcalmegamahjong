//! 리스티 — learn which suit groups (man, pin, sou, honors) one opponent waits on. Only she
//! learns it; the chosen opponent is public. A seat that is not tenpai answers "none".

use super::super::hooks::{Ability, AbilityCtx, Effect, UseOption};
use crate::tile::Seat;

pub(super) static LISTI: &dyn Ability = &Listi;

struct Listi;

impl Ability for Listi {
    fn name(&self) -> &'static str {
        "복셀 글리치"
    }

    /// Every opponent is offered, tenpai or not, so the list never hints at anyone's hand.
    fn active_option(&self, ctx: &AbilityCtx) -> Option<UseOption> {
        Some(UseOption {
            targets: (0..4u8).map(Seat).filter(|s| *s != ctx.seat).collect(),
            choices: Vec::new(),
        })
    }

    fn on_use(&self, _ctx: &AbilityCtx, target: Option<Seat>, _choice: Option<u8>) -> Vec<Effect> {
        target
            .map(|target| Effect::PeekWaits { target })
            .into_iter()
            .collect()
    }
}
