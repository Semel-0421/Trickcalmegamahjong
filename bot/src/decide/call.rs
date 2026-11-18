//! Calls: pon of own yakuhai only. Never chi, never daiminkan.

use super::is_own_yakuhai;
use crate::profile::BotProfile;
use engine::action::Action;
use engine::view::PlayerView;

pub(super) fn decide(view: &PlayerView, profile: &BotProfile) -> Option<Action> {
    if !profile.call_yakuhai || view.riichi[view.seat.0 as usize] {
        return None;
    }
    view.legal_actions.iter().copied().find(|a| match a {
        Action::Pon([t, _]) => is_own_yakuhai(view, t.kind()),
        _ => false,
    })
}
