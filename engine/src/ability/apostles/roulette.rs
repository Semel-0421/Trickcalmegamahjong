//! 롤렛 — the first menzen tenpai discard becomes a hidden riichi (B19).
//! Scoring counts riichi and not ippatsu or ura. The public riichi flag stays
//! off. Hand lock, kan limits and the hidden view are Tasks 4 and 6.
//! B19 does not say whether riichi furiten applies.

use super::super::hooks::{Ability, AbilityCtx, Effect};

pub(super) static ROULETTE: &dyn Ability = &Roulette;

struct Roulette;

impl Ability for Roulette {
    fn name(&self) -> &'static str {
        "관객을 사로잡는 트릭스터"
    }

    fn on_discard(&self, ctx: &AbilityCtx) -> Vec<Effect> {
        if ctx.declaring_riichi || ctx.hidden_riichi || ctx.riichi[ctx.seat.0 as usize] {
            return Vec::new();
        }
        let open = ctx.melds.iter().any(|meld| meld.is_open());
        if open || !ctx.tenpai {
            return Vec::new();
        }
        vec![Effect::HiddenRiichi]
    }
}
