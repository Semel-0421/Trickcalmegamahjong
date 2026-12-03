//! Ability hooks and the effects a hook may return. The round applies effects;
//! an implementation does not touch the wall, the score or another seat directly.

use super::branch::Branch;
use crate::fu::WaitKind;
use crate::hand::Meld;
use crate::tile::{Seat, Suit, TileId, TileKind};
use crate::yaku::Yaku;

/// Which call just resolved, when the hook is a call hook.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CallKind {
    Chi,
    Pon,
    Daiminkan,
    Ankan,
    Kakan,
}

impl CallKind {
    pub(crate) fn claims_discard(self) -> bool {
        matches!(self, Self::Chi | Self::Pon | Self::Daiminkan)
    }

    pub fn is_kan(self) -> bool {
        matches!(self, Self::Daiminkan | Self::Ankan | Self::Kakan)
    }
}

/// One body of the winning reading.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScoreBody {
    pub kind: TileKind,
    pub shuntsu: bool,
    pub kan: bool,
}

/// Facts about the hand being scored. Present on the winner's score hook.
#[derive(Clone, Debug)]
pub struct ScoreSnap {
    pub yaku: Vec<(Yaku, u32)>,
    pub menzen: bool,
    pub tsumo: bool,
    pub wait: Option<WaitKind>,
    pub waits: u8,
    pub dora: u32,
    pub red: u32,
    pub ura: u32,
    pub kotsu: u8,
    pub shuntsu: u8,
    pub bodies: Vec<ScoreBody>,
    /// Winning tiles, melds included.
    pub tiles: Vec<TileId>,
    pub unseen_waits: u8,
    /// Before the dealer's second discard. That discard itself is outside.
    pub first_round: bool,
    pub payer: Option<Seat>,
    pub payer_score: i128,
    pub payer_rank: u8,
    pub payer_open: bool,
    pub payer_riichi: bool,
    pub declare_tile: bool,
    pub chase: bool,
    pub best_payer_score: i128,
    pub calls_from_payer: u8,
    /// Copies of the winning kind already in rivers, excluding the tile just discarded.
    pub prior_win_copies: u8,
    pub hand_dora: u32,
}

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
    /// 1-based standing before this win. Ties go to the seat closer to the first dealer,
    /// the same rule as the final ranking.
    pub rank: u8,
    /// This seat's discards that are still in the river (not taken by a call), in order.
    pub river: Vec<TileId>,
    /// Last live-wall tile. `None` when the live wall is empty.
    pub live_back: Option<TileId>,
    pub scores: [i128; 4],
    /// Seat of the first dealer; tie-breaks count on from it.
    pub first_dealer: Seat,
    /// Riichi or double riichi, per seat.
    pub riichi: [bool; 4],
    /// Open calls (not ankan) per seat.
    pub open_of: [u8; 4],
    pub dora_kinds: Vec<TileKind>,
    /// Tiles this seat has discarded that are dora under the indicators in force now.
    /// A later kan indicator recounts tiles already in the river, called tiles included.
    pub dora_discarded: u8,
    /// Own draws after this seat's riichi. `None` when this seat has not declared.
    pub draws_since_riichi: Option<u8>,
    /// Discards after the riichi declaration tile. `None` when this seat has not declared.
    pub discards_after_riichi: Option<u8>,
    pub riichi_count: u8,
    /// Earliest riichi declaration this round.
    pub first_riichi: Option<Seat>,
    /// Seat remembered by `ArmScore`, usually a rank target.
    pub mark: Option<Seat>,
    /// This seat's closed hand is tenpai. Meaningful for a 13-tile hand.
    pub tenpai: bool,
    pub call: Option<CallKind>,
    /// Seat who discarded the tile just called.
    pub called_from: Option<Seat>,
    pub snap: Option<ScoreSnap>,
    /// Winner being scored. Set on score and deal-in hooks.
    pub winner: Option<Seat>,
    /// This discard is a real riichi declaration.
    pub declaring_riichi: bool,
    pub hidden_riichi: bool,
    pub stacks: u8,
    pub medals: u8,
    pub dora_drawn: u8,
    pub own_wins: u8,
    pub pending_angry: Option<Seat>,
    /// Han already taken off this seat's wins this round.
    pub han_down: u32,
    pub sp_of: [u8; 4],
    pub immune: [bool; 4],
    pub honey: [u8; 4],
    pub apostles: [Option<String>; 4],
    /// The next four live tiles, in draw order. Short when the wall is short.
    pub wall_front: Vec<TileId>,
    /// Rinshan tiles of the dead wall, front first. Indicator slots are not listed.
    pub dead_rinshan: Vec<TileId>,
    /// The dead-wall indicator slot that would be revealed next (B9).
    pub next_indicator: Option<TileId>,
    /// 우이(기억) pond stage this round.
    pub pond: u8,
    /// Open calls this seat made from each seat this round.
    pub calls_from: [u8; 4],
    /// Revealed dora indicator tiles.
    pub indicators: Vec<TileId>,
    /// Tile this seat fetched into its next draw this round (시온 loaded it, 벨라 traded for it).
    pub fetched: Option<TileId>,
    /// Dora kinds of every silver indicator this seat opened (실비아), one per use.
    pub silver_kinds: Vec<TileKind>,
    /// River tiles still on the table, all seats together (not taken by a call).
    pub river_total: usize,
}

/// How `ChangeSp` rewrites one seat's gauge. Half truncates.
/// Which tiles an odds boost pulls toward the drawer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OddsGoal {
    /// Winning tiles of the source's hand (에피카, 티그(영웅)).
    Waits,
    /// Tiles that complete a body or sit next to the hand (클로에).
    Continue,
    /// Tiles that match one of the hand's pairs (네르(빡침)).
    Pairs,
    /// Numbers a suit with six or more kinds still lacks for ittsu (에르핀(왕도)).
    MissingIttsu,
    /// Any tile of this suit (우이).
    Suit(Suit),
    /// Any honor tile (우이).
    Honors,
    /// Exactly this tile kind (다야(퓨어샤인): white dragon).
    Kind(TileKind),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpDelta {
    Add(i16),
    Half,
}

/// Typed result of a hook. The round is the only code that applies these.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Effect {
    AddHan(u32),
    ReplaceYakuHan(Yaku, u32),
    ReducePaymentHan(u32),
    ExtraDoraKind(TileKind),
    Seal {
        seat: Seat,
        draws: u8,
    },
    EraseRiverTile(TileId),
    HideDiscards,
    WallChoice(u8),
    MoveTileToDeadWall(TileId),
    /// B7: for `draws` of the source's own draws, 1/3 chance per draw that the next live tile
    /// is swapped with the nearest tile ahead that matches `goal` (scored on the source's
    /// hand). `drawer` is the seat whose draws are boosted; `None` is the source.
    Odds {
        goal: OddsGoal,
        draws: u8,
        drawer: Option<Seat>,
    },
    /// Same, for one random opponent that no immunity protects.
    OddsRandomOpponent {
        goal: OddsGoal,
        draws: u8,
    },
    /// Move live `tile` to live position `draw_index` and keep it as the source's next draw.
    ReserveDraw {
        draw_index: u8,
        tile: TileId,
    },
    /// 벨라: the source's `give` goes into `from`'s river in place of `take`, and `take` becomes
    /// the source's next draw.
    RiverExchange {
        from: Seat,
        take: TileId,
        give: TileId,
    },
    /// Marks a use whose effect waits for a second choice (바롱, 셰이디(역전)). Spends, applies
    /// nothing.
    PickFollowUp,
    /// Show the branch just drawn to everyone (B22).
    Branch(Branch),
    /// 바롱: the river tile reads as `kind` to every other seat. Judgement uses the real tile.
    Disguise {
        tile: TileId,
        kind: TileKind,
    },
    /// 셰이디: shuffle the display order of every river.
    ShuffleRivers,
    /// 리스티: tell the source which suit groups `target` waits on.
    PeekWaits {
        target: Seat,
    },
    /// 오팔: show everyone how many dora `target` holds.
    RevealDoraCount {
        target: Seat,
    },
    /// 비비: the free indicator swap is offered this turn; she may look at the slot.
    OfferSwap,
    /// 리뉴아: the ippatsu draw is chosen once the riichi discard stands.
    OfferDesignation,
    /// 셰이디(역전): turn `target`'s latest discard face down.
    HideLatestDiscard {
        target: Seat,
    },
    /// Move own river tile to the source's next draw and erase it from the river.
    LoadDraw(TileId),
    /// Send the next live tile to the haitei end (우로스).
    CycleFront,
    /// Swap the next live tile with a rinshan tile of `suit`; spend a leaf, pond +1.
    ExchangeNextWithDead(Suit),
    /// Add the pond stage as han and clear it.
    ScorePond,
    /// Swap the first revealed dora indicator with the next indicator slot (비비).
    SwapIndicator,
    /// Reveal the next indicator slot now; the source counts it twice (실비아).
    AddSilverIndicator,
    /// For `draws` of the source's own draws, each draw picks one of `n` front tiles.
    WallChoiceEvery {
        n: u8,
        draws: u8,
    },
    /// Spend now. A later `on_score` may add han without spending again.
    /// `mark` is remembered for that score check (a rank target, or `None`).
    ArmScore {
        mark: Option<Seat>,
    },
    /// This seat's wins this round lose `han` before points.
    ReduceWinnerHan {
        seat: Seat,
        han: u32,
    },
    /// This seat scores no dora, red or ura this round.
    DisableDora {
        seat: Seat,
    },
    /// Kotsu-family wins gain han: the source gains 2, everyone else gains 1.
    KotsuBless,
    /// This seat's next deal-in payment is halved after points.
    HalvePayment,
    /// This payer pays an extra `han` of their own share on the win being settled.
    ExtraPayerHan {
        seat: Seat,
        han: u32,
    },
    /// `from` pays `points` to the winner, before the personality multiplier.
    FixedTransfer {
        from: Seat,
        points: i128,
    },
    /// After this deal-in is settled, remember the amount this seat paid.
    StorePayment,
    /// On a ron, the other two seats each pay half of the discarder's amount.
    SpreadRon,
    /// Ippatsu survives one extra turn of this seat (A3). A call still clears it.
    ExtendIppatsu,
    /// Add `han` only when this menzen win raises the seat's rank. The round
    /// confirms that after every score hook, and spends only if it does (A8).
    RankRiseHan(u32),
    /// 페스타: one of three lights, chosen from the ability RNG.
    Spotlight,
    /// 앨리스: one of three fortunes, chosen from the ability RNG.
    Fortune,
    /// 마요: one random payer of this tsumo pays one extra han of their share.
    PoisonHan,
    /// Add `delta` to `seat`, or replace that gauge with its truncated half.
    ChangeSp {
        seat: Seat,
        delta: SpDelta,
    },
    /// Take half of `from` (truncated) and add it to the source, capped at SP max.
    TransferSp {
        from: Seat,
    },
    /// The seat's next ability use spends its cost and applies nothing (A9).
    NullifyNext {
        seat: Seat,
    },
    /// While this is set, newly applied effects skip this seat (B20).
    Immunity,
    /// Clear this seat's seal and win-han reduction.
    ClearDebuffs,
    /// Copy `from`'s ability for one use this round. The owner is not charged.
    CopyAbility {
        from: Seat,
    },
    /// Give back the riichi deposit just taken.
    RiichiDepositRefund {
        refund: i128,
    },
    /// Score as riichi. No ippatsu, no ura, and the public riichi flag stays off.
    HiddenRiichi,
    ForbidCalls {
        seat: Seat,
        draws: u8,
    },
    AllowChiFromAny,
    FuritenAgainstLeader,
    FuritenBait(TileKind),
    TreatPonAsConcealed(TileKind),
    GhostDiscard(TileId),
    CleanRiver,
    FreezeWaits {
        draws: u8,
    },
    ForbidCallsUntilTurn,
    GainHoney {
        seat: Seat,
    },
    DianaExchange(u8),
    /// v2 디아나(왕년): swap the first `n` live tiles with rinshan tiles and shut her calls for
    /// the round. No han and no stacks (the passive pays the han).
    DianaSwap(u8),
    /// v2 이드: send this many tiles from the back of the live wall to the dead wall.
    MoveBackToDead(u8),
    /// A use that changes nothing (v2 죠안/우이(기억) when the wanted tile is not there). It
    /// still spends, so that `legal_actions` never depends on hidden wall contents.
    NoEffect,
    /// v2 비비(신성): immune to newly applied effects for this many of her own draws.
    ImmunityFor {
        draws: u8,
    },
    InterceptCall,
    ProtectDiscards {
        draws: u8,
    },
    /// +1 stack, not past `cap`. `persist` keeps it past the round (A6).
    GainStack {
        cap: u8,
        persist: bool,
    },
    /// Add the stack count as han and clear the stack (A7).
    ScoreStacks,
    /// +1 medal, not past 4. No SP.
    GainMedal,
    /// Add the medal count as han and clear the medals.
    ScoreMedals,
    /// Record a draw for later dora recounting. No SP.
    GainDoraDrawn(TileId),
    /// Add the recorded dora draws as han (capped at 4) and clear them.
    ScoreDoraDrawn,
    /// Remember who won off this seat. No SP.
    RememberAngry {
        winner: Seat,
    },
    /// This round, a ron from `from` is +2. The first-tsumo use already paid.
    ArmAngry {
        from: Seat,
    },
    /// 아네트 names `seat`. Replaces any earlier nomination and its bonus (B4).
    Nominate {
        seat: Seat,
    },
}

impl Effect {
    pub(crate) fn is_accrual(&self) -> bool {
        matches!(
            self,
            Self::GainStack { .. }
                | Self::ScorePond
                | Self::WallChoice(_)
                | Self::GainMedal
                | Self::GainDoraDrawn(_)
                | Self::RememberAngry { .. }
        )
    }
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

    /// Record a stack or a history fact. The round applies these without spending (A6).
    fn accrue(&self, _hook: Hook, _ctx: &AbilityCtx) -> Vec<Effect> {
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hook {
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
