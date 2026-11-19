//! Aragnia — 1-pin in the winning hand counts as dora.

use super::super::hooks::{Ability, AbilityCtx, Effect};
use crate::tile::TileKind;

pub(super) static ARAGNIA: &dyn Ability = &Aragnia;

struct Aragnia;

impl Ability for Aragnia {
    fn name(&self) -> &'static str {
        "파도 치는 피날레"
    }

    fn on_score(&self, ctx: &AbilityCtx) -> Vec<Effect> {
        let Some(snap) = &ctx.snap else {
            return Vec::new();
        };
        let pin = TileKind(9);
        if snap.tiles.iter().any(|t| t.kind() == pin) {
            vec![Effect::ExtraDoraKind(pin)]
        } else {
            Vec::new()
        }
    }
}
