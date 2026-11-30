//! 시스트 — 플렉스 건: a ron makes the discarder pay +1 han per hand dora, at most +3
//! (sniping rework 2026-12-01; the old fixed 50만/15만 transfer dwarfed han-scaled wins).

use super::super::cond;
use super::super::hooks::{Ability, AbilityCtx, Effect};

pub(super) static SYST: &dyn Ability = &Syst;

struct Syst;

const MAX_HAN: u32 = 3;

impl Ability for Syst {
    fn name(&self) -> &'static str {
        "플렉스 건"
    }

    fn on_score(&self, ctx: &AbilityCtx) -> Vec<Effect> {
        let Some(snap) = &ctx.snap else {
            return Vec::new();
        };
        let Some(payer) = snap.payer.filter(|_| !snap.tsumo) else {
            return Vec::new();
        };
        let n = cond::hand_dora(&snap.tiles, &ctx.dora_kinds);
        if n == 0 {
            return Vec::new();
        }
        vec![Effect::ExtraPayerHan {
            seat: payer,
            han: n.min(MAX_HAN),
        }]
    }
}
