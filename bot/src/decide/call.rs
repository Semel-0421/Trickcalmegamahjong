//! Calls: yakuhai pon, honitsu pon/chi, and open tanyao pon/chi. Never daiminkan.

use super::{
    closed_counts, honitsu_target_suit, is_own_yakuhai, own_tiles, should_fold, suit_index,
};
use crate::profile::BotProfile;
use crate::shanten::shanten;
use engine::action::Action;
use engine::hand::Counts;
use engine::tile::{TileId, TileKind};
use engine::view::PlayerView;

fn post_call_shanten(c13: &Counts, melds_len: usize, action: Action) -> Option<i8> {
    let (a, b) = match action {
        Action::Pon([a, b]) | Action::Chi([a, b]) => (a.kind().0 as usize, b.kind().0 as usize),
        _ => return None,
    };
    let mut c_after = *c13;
    if c_after[a] == 0 {
        return None;
    }
    c_after[a] -= 1;
    if c_after[b] == 0 {
        return None;
    }
    c_after[b] -= 1;
    (0..34usize)
        .filter(|&k| c_after[k] > 0)
        .map(|k| {
            let mut after_discard = c_after;
            after_discard[k] -= 1;
            shanten(&after_discard, melds_len + 1)
        })
        .min()
}

fn can_call_tanyao(view: &PlayerView, c13: &Counts) -> bool {
    let me = view.seat.0 as usize;
    let all_melds_simple = view.melds[me]
        .iter()
        .all(|m| m.tiles().iter().all(|t| !t.kind().is_yaochu()));
    if !all_melds_simple {
        return false;
    }
    let has_yakuhai_triplet =
        (0..34u8).any(|k| c13[k as usize] >= 3 && is_own_yakuhai(view, TileKind(k)));
    if has_yakuhai_triplet {
        return false;
    }
    own_tiles(view).filter(|t| !t.kind().is_yaochu()).count() >= 10
}

/// True when `Chi([a, b])` forms a sequence strictly inside `2..=8`.
fn is_simple_chi(view: &PlayerView, a: TileId, b: TileId) -> bool {
    if a.kind().is_yaochu() || b.kind().is_yaochu() {
        return false;
    }
    let (Some(sa), Some(sb)) = (a.kind().suit(), b.kind().suit()) else {
        return false;
    };
    if sa != sb {
        return false;
    }
    let (Some(na), Some(nb)) = (a.kind().number(), b.kind().number()) else {
        return false;
    };
    let (lo, hi) = (na.min(nb), na.max(nb));
    if !((lo == 2 && hi == 3) || (lo == 7 && hi == 8)) {
        return true;
    }
    // Disambiguate 23 (needs 1 or 4) and 78 (needs 6 or 9) using the discarded river tile.
    let target_nums: [u8; 2] = if lo == 2 { [1, 4] } else { [6, 9] };
    let me = view.seat.0 as usize;
    let kamicha = (me + 3) % 4;
    let seat_order = [kamicha, (me + 1) % 4, (me + 2) % 4];
    for s in seat_order {
        if let Some(last) = view.rivers[s].last()
            && last.called_by.is_none()
            && last.tile.kind().suit() == Some(sa)
            && let Some(n) = last.tile.kind().number()
            && target_nums.contains(&n)
        {
            return !last.tile.kind().is_yaochu();
        }
    }
    false
}

pub(super) fn decide(view: &PlayerView, profile: &BotProfile) -> Option<Action> {
    let me = view.seat.0 as usize;
    if view.riichi[me] {
        return None;
    }
    let has_calls = view
        .legal_actions
        .iter()
        .any(|a| matches!(a, Action::Pon(_) | Action::Chi(_)));
    if !has_calls {
        return None;
    }
    let c13 = closed_counts(view);
    let melds_len = view.melds[me].len();
    let current_shanten = shanten(&c13, melds_len);
    if should_fold(view, profile, current_shanten) {
        return None;
    }
    if profile.call_yakuhai
        && let Some(action) = view.legal_actions.iter().copied().find(|a| match a {
            Action::Pon([t, _]) => is_own_yakuhai(view, t.kind()),
            _ => false,
        })
    {
        return Some(action);
    }

    let honitsu_target = honitsu_target_suit(view, profile);
    let tanyao_ready = profile.call_tanyao && can_call_tanyao(view, &c13);
    if honitsu_target.is_none() && !tanyao_ready {
        return None;
    }

    let mut best: Option<((i8, u8, u8), Action)> = None;
    for &action in &view.legal_actions {
        let qualifies = match action {
            Action::Pon([a, _]) => {
                let kind = a.kind();
                let for_honitsu = honitsu_target.is_some_and(|target| {
                    kind.is_honor() || kind.suit().is_some_and(|s| suit_index(s) == target)
                });
                let for_tanyao = tanyao_ready && !kind.is_yaochu();
                for_honitsu || for_tanyao
            }
            Action::Chi([a, b]) => {
                let for_honitsu = honitsu_target
                    .is_some_and(|target| a.kind().suit().is_some_and(|s| suit_index(s) == target));
                let for_tanyao = tanyao_ready && is_simple_chi(view, a, b);
                for_honitsu || for_tanyao
            }
            _ => false,
        };
        if !qualifies {
            continue;
        }
        let Some(after) = post_call_shanten(&c13, melds_len, action) else {
            continue;
        };
        if after < current_shanten {
            let is_chi = matches!(action, Action::Chi(_)) as u8;
            let reds_used = match action {
                Action::Pon([a, b]) | Action::Chi([a, b]) => a.is_red() as u8 + b.is_red() as u8,
                _ => 0,
            };
            let key = (after, is_chi, reds_used);
            if best.as_ref().is_none_or(|&(best_key, _)| key < best_key) {
                best = Some((key, action));
            }
        }
    }
    best.map(|(_, action)| action)
}
