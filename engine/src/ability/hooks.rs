//! Ability hooks and the effects a hook may return. The round applies effects;
//! an implementation does not touch the wall, the score or another seat directly.

use crate::hand::Meld;
use crate::tile::{Seat, TileId, TileKind};
use crate::yaku::Yaku;

/// What an active ability is willing to accept right now.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UseOption {
    /// Empty means the ability takes no target.
    pub targets: Vec<Seat>,
    /// Empty means the ability takes no numbered choice.
    pub choices: Vec<u8>,
}

/// Read-only snapshot passed into hooks. Owned so the round can apply effects afterwards.
#[derive(Clone, Debug)]
pub struct AbilityCtx {
    pub seat: Seat,
    pub dealer: Seat,
    pub hand: Vec<TileId>,
    pub melds: Vec<Meld>,
    pub draws: u8,
    pub rinshan: bool,
    pub tile: Option<TileId>,
    pub from: Option<Seat>,
    pub sp: u8,
    pub uses_left: Option<u8>,
    pub sealed_draws: u8,
    pub round_flags: u32,
    pub wall_remaining: usize,
    /// Open calls (chi, pon, daiminkan, kakan) already on the table, including the one
    /// that just resolved. Ankan is not a call.
    pub calls: u8,
    /// 1-based standing before this win. Ties go to the lower seat index, the same
    /// rule as the final ranking (closer to the first dealer).
    pub rank: u8,
    /// This seat's discards that are still in the river (not taken by a call), in order.
    pub river: Vec<TileId>,
    /// Last live-wall tile. `None` when the live wall is empty.
    pub live_back: Option<TileId>,
}

/// Typed result of a hook. The round is the only code that applies these.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Effect {
    AddHan(u32),
    ReplaceYakuHan(Yaku, u32),
    ReducePaymentHan(u32),
    ExtraDoraKind(TileKind),
    Seal { seat: Seat, draws: u8 },
    EraseRiverTile(TileId),
    HideDiscards,
    WallChoice(u8),
    MoveTileToDeadWall(TileId),
    OddsBoost { draws: u8 },
}

/// One apostle ability. Default hooks do nothing; `active_option` declines.
pub trait Ability: Sync {
    fn name(&self) -> &'static str;

    fn on_hand_start(&self, _ctx: &AbilityCtx) -> Vec<Effect> {
        Vec::new()
    }
    fn on_draw(&self, _ctx: &AbilityCtx) -> Vec<Effect> {
        Vec::new()
    }

    /// Called before a normal draw is taken. Default does nothing.
    /// Used when the effect has to change the wall the draw will come from.
    fn before_draw(&self, _ctx: &AbilityCtx) -> Vec<Effect> {
        Vec::new()
    }
    fn on_discard(&self, _ctx: &AbilityCtx) -> Vec<Effect> {
        Vec::new()
    }
    fn on_call(&self, _ctx: &AbilityCtx) -> Vec<Effect> {
        Vec::new()
    }
    fn on_opponent_call(&self, _ctx: &AbilityCtx) -> Vec<Effect> {
        Vec::new()
    }
    fn on_riichi(&self, _ctx: &AbilityCtx) -> Vec<Effect> {
        Vec::new()
    }
    fn on_win_check(&self, _ctx: &AbilityCtx) -> Vec<Effect> {
        Vec::new()
    }
    fn on_score(&self, _ctx: &AbilityCtx) -> Vec<Effect> {
        Vec::new()
    }
    fn on_deal_in(&self, _ctx: &AbilityCtx) -> Vec<Effect> {
        Vec::new()
    }
    fn on_hand_end(&self, _ctx: &AbilityCtx) -> Vec<Effect> {
        Vec::new()
    }

    /// Offered as `Action::UseAbility` when this is `Some` and SP, uses and seal allow it.
    fn active_option(&self, _ctx: &AbilityCtx) -> Option<UseOption> {
        None
    }

    /// Effects of a confirmed `UseAbility`. Default is a no-op.
    fn on_use(&self, _ctx: &AbilityCtx, _target: Option<Seat>, _choice: Option<u8>) -> Vec<Effect> {
        Vec::new()
    }
}

#[derive(Clone, Copy, Debug)]
pub(crate) enum Hook {
    HandStart,
    Draw,
    Discard,
    Call,
    OpponentCall,
    Riichi,
    Score,
    DealIn,
    HandEnd,
}

impl Hook {
    pub(crate) fn call(self, ability: &dyn Ability, ctx: &AbilityCtx) -> Vec<Effect> {
        match self {
            Self::HandStart => ability.on_hand_start(ctx),
            Self::Draw => ability.on_draw(ctx),
            Self::Discard => ability.on_discard(ctx),
            Self::Call => ability.on_call(ctx),
            Self::OpponentCall => ability.on_opponent_call(ctx),
            Self::Riichi => ability.on_riichi(ctx),
            Self::Score => ability.on_score(ctx),
            Self::DealIn => ability.on_deal_in(ctx),
            Self::HandEnd => ability.on_hand_end(ctx),
        }
    }
}
