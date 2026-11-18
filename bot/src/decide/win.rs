//! Always win when the rules allow it.

use engine::action::Action;
use engine::view::PlayerView;

pub(super) fn decide(view: &PlayerView) -> Option<Action> {
    [Action::Tsumo, Action::Ron]
        .into_iter()
        .find(|a| view.legal_actions.contains(a))
}
