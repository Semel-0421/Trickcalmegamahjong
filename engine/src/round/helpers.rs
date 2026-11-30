use super::*;

pub(super) fn can_use_after_claim(name: &str) -> bool {
    matches!(name, "디아나(왕년)" | "우로스" | "셀리네")
}

pub(super) fn effect_target(effect: &Effect) -> Option<Seat> {
    match effect {
        Effect::Seal { seat, .. }
        | Effect::ForbidCalls { seat, .. }
        | Effect::GainHoney { seat } => Some(*seat),
        Effect::Odds { drawer, .. } => *drawer,
        Effect::AddHan(_)
        | Effect::ReplaceYakuHan(_, _)
        | Effect::ReducePaymentHan(_)
        | Effect::ExtraDoraKind(_)
        | Effect::EraseRiverTile(_)
        | Effect::HideDiscards
        | Effect::WallChoice(_)
        | Effect::MoveTileToDeadWall(_)
        | Effect::OddsRandomOpponent { .. }
        | Effect::ReserveDraw { .. }
        | Effect::LoadDraw(_)
        | Effect::CycleFront
        | Effect::ExchangeNextWithDead(_)
        | Effect::ScorePond
        | Effect::SwapIndicator
        | Effect::AddSilverIndicator
        | Effect::WallChoiceEvery { .. }
        | Effect::ArmScore { .. }
        | Effect::KotsuBless
        | Effect::HalvePayment
        | Effect::StorePayment
        | Effect::SpreadRon
        | Effect::ExtendIppatsu
        | Effect::RankRiseHan(_)
        | Effect::Spotlight
        | Effect::Fortune
        | Effect::PoisonHan
        | Effect::PickFollowUp
        | Effect::Branch(_)
        | Effect::Disguise { .. }
        | Effect::ShuffleRivers
        | Effect::PeekWaits { .. }
        | Effect::RevealDoraCount { .. }
        | Effect::OfferSwap
        | Effect::OfferDesignation => None,
        Effect::HideLatestDiscard { target } => Some(*target),
        Effect::ReduceWinnerHan { seat, .. }
        | Effect::DisableDora { seat }
        | Effect::ExtraPayerHan { seat, .. } => Some(*seat),
        Effect::RiverExchange { from, .. }
        | Effect::FixedTransfer { from, .. }
        | Effect::TransferSp { from }
        | Effect::CopyAbility { from } => Some(*from),
        Effect::ChangeSp { seat, .. } | Effect::NullifyNext { seat } => Some(*seat),
        Effect::Immunity
        | Effect::ClearDebuffs
        | Effect::RiichiDepositRefund { .. }
        | Effect::HiddenRiichi
        | Effect::AllowChiFromAny
        | Effect::FuritenAgainstLeader
        | Effect::FuritenBait(_)
        | Effect::TreatPonAsConcealed(_)
        | Effect::GhostDiscard(_)
        | Effect::CleanRiver
        | Effect::FreezeWaits { .. }
        | Effect::ProtectDiscards { .. }
        | Effect::ForbidCallsUntilTurn
        | Effect::DianaExchange(_)
        | Effect::DianaSwap(_)
        | Effect::MoveBackToDead(_)
        | Effect::NoEffect
        | Effect::ImmunityFor { .. }
        | Effect::InterceptCall
        | Effect::GainStack { .. }
        | Effect::ScoreStacks
        | Effect::GainMedal
        | Effect::ScoreMedals
        | Effect::GainDoraDrawn(_)
        | Effect::ScoreDoraDrawn
        | Effect::RememberAngry { .. }
        | Effect::ArmAngry { .. }
        | Effect::Nominate { .. } => None,
    }
}

pub(super) fn other_seats(seat: Seat) -> [Seat; 3] {
    let mut out = [Seat(0); 3];
    let mut n = 0;
    for s in 0..4u8 {
        if s != seat.0 {
            out[n] = Seat(s);
            n += 1;
        }
    }
    out
}

pub(super) fn ability_label(apostle: &str, ability: &dyn crate::ability::Ability) -> String {
    meta::by_name(apostle)
        .map(|m| m.name.clone())
        .unwrap_or_else(|| ability.name().to_string())
}

pub(super) fn expand_use(opt: UseOption) -> Vec<Action> {
    let targets: Vec<Option<Seat>> = if opt.targets.is_empty() {
        vec![None]
    } else {
        opt.targets.into_iter().map(Some).collect()
    };
    let choices: Vec<Option<u8>> = if opt.choices.is_empty() {
        vec![None]
    } else {
        opt.choices.into_iter().map(Some).collect()
    };
    let mut out = Vec::new();
    for target in targets {
        for choice in &choices {
            out.push(Action::UseAbility {
                target,
                choice: *choice,
            });
        }
    }
    out
}
