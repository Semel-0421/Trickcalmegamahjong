use super::super::hooks::{Ability, AbilityCtx, Effect};
use crate::hand::waits;
use crate::yaku::Yaku;

/// Her own next draw sits behind three other draws.
const OWN_DRAW_INDEX: u8 = 3;

pub(super) static RINYUA: &dyn Ability = &Rinyua;

struct Rinyua;

impl Ability for Rinyua {
    fn name(&self) -> &'static str {
        "타임 브레이크"
    }

    fn on_discard(&self, ctx: &AbilityCtx) -> Vec<Effect> {
        if ctx.declaring_riichi {
            let mut effects = vec![
                Effect::ForbidCallsUntilTurn,
                Effect::ReplaceYakuHan(Yaku::Ippatsu, 4),
            ];
            // Designate the ippatsu draw: the first winning tile among the next four.
            let wins = waits(&super::super::cond::counts_of(&ctx.hand), ctx.melds.len());
            if let Some(&tile) = ctx
                .wall_front
                .iter()
                .find(|tile| wins.contains(&tile.kind()))
            {
                effects.push(Effect::ReserveDraw {
                    draw_index: OWN_DRAW_INDEX,
                    tile,
                });
            }
            effects
        } else {
            Vec::new()
        }
    }
}
