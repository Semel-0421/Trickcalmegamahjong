use super::super::hooks::{Ability, AbilityCtx, Effect, UseOption};
use crate::tile::Seat;

pub(super) static CELINE: &dyn Ability = &Celine;

struct Celine;

impl Ability for Celine {
    fn name(&self) -> &'static str {
        "핑크 더스트"
    }

    fn active_option(&self, ctx: &AbilityCtx) -> Option<UseOption> {
        (ctx.riichi
            .iter()
            .enumerate()
            .any(|(seat, riichi)| seat != ctx.seat.0 as usize && *riichi)
            && !ctx.river.is_empty())
        .then(|| UseOption {
            targets: Vec::new(),
            choices: (0..ctx.river.len() as u8).collect(),
        })
    }

    fn on_use(&self, ctx: &AbilityCtx, _target: Option<Seat>, choice: Option<u8>) -> Vec<Effect> {
        choice
            .and_then(|index| ctx.river.get(index as usize))
            .map(|tile| Effect::FuritenBait(tile.kind()))
            .into_iter()
            .collect()
    }
}
