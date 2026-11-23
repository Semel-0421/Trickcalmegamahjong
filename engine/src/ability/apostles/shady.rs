//! 셰이디 — shuffle the display order of every river. Who discarded stays; when is lost (and
//! the tsumogiri hints with it). Judgement and furiten use the real discards (B27).

use super::super::hooks::{Ability, AbilityCtx, Effect, UseOption};
use crate::tile::Seat;

pub(super) static SHADY: &dyn Ability = &Shady;

struct Shady;

impl Ability for Shady {
    fn name(&self) -> &'static str {
        "타임 오브 셰이디"
    }

    /// Needs at least two river tiles on the table, or the shuffle changes nothing (A8).
    fn active_option(&self, ctx: &AbilityCtx) -> Option<UseOption> {
        (ctx.river_total >= 2).then(|| UseOption {
            targets: Vec::new(),
            choices: Vec::new(),
        })
    }

    fn on_use(&self, _ctx: &AbilityCtx, _target: Option<Seat>, _choice: Option<u8>) -> Vec<Effect> {
        vec![Effect::ShuffleRivers]
    }
}
