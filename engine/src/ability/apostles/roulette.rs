//! 롤렛 — the first menzen tenpai discard becomes a hidden riichi (B19) and grants +1 han on win.
//! Scoring counts riichi and not ippatsu or ura. The public riichi flag stays
//! off. Hand lock and kan restrictions follow normal riichi (B19).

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
        vec![Effect::HiddenRiichi, Effect::ArmScore { mark: None }]
    }

    fn on_score(&self, ctx: &AbilityCtx) -> Vec<Effect> {
        if ctx.snap.is_some() && ctx.hidden_riichi {
            vec![Effect::AddHan(1)]
        } else {
            Vec::new()
        }
    }
}
