//! 다야(퓨어샤인) — her first draw makes her own white dragons count as dora this round.

use super::super::hooks::{Ability, AbilityCtx, Effect};
use crate::tile::TileKind;

/// White dragon.
const HAKU: TileKind = TileKind(31);

pub(super) static DAYA_PURESHINE: &dyn Ability = &DayaPureshine;

struct DayaPureshine;

impl Ability for DayaPureshine {
    fn name(&self) -> &'static str {
        "매지컬☆샤인"
    }

    fn on_hand_start(&self, ctx: &AbilityCtx) -> Vec<Effect> {
        if ctx.draws != 1 || ctx.rinshan {
            return Vec::new();
        }
        vec![Effect::ExtraDoraKind(HAKU)]
    }
}
