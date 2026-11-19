//! 리뉴아 — a riichi declaration stops opponents' calls for one go-around and makes ippatsu
//! worth 4 han. Once the riichi discard stands she names the winning tile among the next four
//! that becomes her ippatsu draw (the round asks: `Phase::Pick`, only winning tiles are offered).

use super::super::hooks::{Ability, AbilityCtx, Effect};
use crate::yaku::Yaku;

pub(super) static RINYUA: &dyn Ability = &Rinyua;

struct Rinyua;

impl Ability for Rinyua {
    fn name(&self) -> &'static str {
        "타임 브레이크"
    }

    fn on_discard(&self, ctx: &AbilityCtx) -> Vec<Effect> {
        if ctx.declaring_riichi {
            vec![
                Effect::ForbidCallsUntilTurn,
                Effect::ReplaceYakuHan(Yaku::Ippatsu, 4),
                Effect::OfferDesignation,
            ]
        } else {
            Vec::new()
        }
    }
}
