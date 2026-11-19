//! Active ability use from `legal_actions` and `should_use`.

use crate::ability::{
    AbilityContext, AbilityKind, AbilityMeta, base_gain_default, by_name, should_use,
};
use crate::danger::max_threat;
use crate::shanten::shanten;
use engine::action::Action;
use engine::tile::Seat;
use engine::view::PlayerView;

use super::closed_counts;

pub fn decide(view: &PlayerView, apostle: &str) -> Option<Action> {
    let meta = by_name(apostle)?;
    let uses = view.uses_left[view.seat.0 as usize];
    if uses == Some(0) {
        return None;
    }
    let options: Vec<&Action> = view
        .legal_actions
        .iter()
        .filter(|a| matches!(a, Action::UseAbility { .. }))
        .collect();
    if options.is_empty() {
        return None;
    }
    let ctx = ability_context(view, meta);
    if !should_use(meta, &ctx) {
        return None;
    }
    Some(pick_use(view, options, meta))
}

fn ability_context(view: &PlayerView, meta: &AbilityMeta) -> AbilityContext {
    let closed = closed_counts(view);
    let meld_len = view.melds[view.seat.0 as usize].len();
    let sh = shanten(&closed, meld_len);
    let rounds_left = (view.wall_remaining / 4).max(1) as u32;
    let draws_left = view.wall_remaining.min(255) as u8;
    let cannot_win_without = meta.kind == AbilityKind::Furiten && sh > 0;
    AbilityContext {
        gain_now: rough_gain(meta, sh),
        uses_left: uses_left(view),
        rounds_left,
        base_gain: base_gain_default(),
        threat: max_threat(view),
        shanten: sh,
        draws_left,
        cannot_win_without,
    }
}

fn uses_left(view: &PlayerView) -> u8 {
    view.uses_left[view.seat.0 as usize].unwrap_or(255)
}

fn rough_gain(meta: &AbilityMeta, shanten: i8) -> f64 {
    match meta.kind {
        AbilityKind::Furiten | AbilityKind::Relax | AbilityKind::Release => {
            if shanten <= 1 {
                5_000_000.0
            } else {
                500_000.0
            }
        }
        AbilityKind::Seal | AbilityKind::Disrupt => 2_000_000.0,
        _ => 1_000_000.0,
    }
}

fn pick_use(view: &PlayerView, options: Vec<&Action>, meta: &AbilityMeta) -> Action {
    let needs_target = options.iter().any(|a| {
        let Action::UseAbility { target, .. } = *a else {
            return false;
        };
        target.is_some()
    });
    if needs_target {
        let target = (0..4u8)
            .map(Seat)
            .filter(|s| *s != view.seat)
            .max_by_key(|s| view.scores[s.0 as usize])
            .unwrap_or(Seat((view.seat.0 + 1) % 4));
        return Action::UseAbility {
            target: Some(target),
            choice: None,
        };
    }
    if (meta.apostle == "요미"
        || options.iter().all(|a| {
            matches!(
                a,
                Action::UseAbility {
                    choice: Some(_),
                    ..
                }
            )
        }))
        && let Some(ref tiles) = view.wall_choice
    {
        let best = best_wall_pick(view, tiles);
        return Action::UseAbility {
            target: None,
            choice: Some(best),
        };
    }
    if let Some(Action::UseAbility {
        choice: Some(c), ..
    }) = options.first()
    {
        return Action::UseAbility {
            target: None,
            choice: Some(*c),
        };
    }
    *options[0]
}

fn best_wall_pick(view: &PlayerView, tiles: &[engine::tile::TileId]) -> u8 {
    let meld_len = view.melds[view.seat.0 as usize].len();
    let base = closed_counts(view);
    let base_sh = shanten(&base, meld_len);
    let mut best = 0u8;
    let mut best_sh = i8::MAX;
    for (i, &tile) in tiles.iter().enumerate() {
        let mut c = base;
        c[tile.kind().0 as usize] += 1;
        let sh = shanten(&c, meld_len);
        if sh < best_sh || (sh == best_sh && sh < base_sh) {
            best_sh = sh;
            best = i as u8;
        }
    }
    best
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testkit::empty_view;
    use engine::action::Action;

    #[test]
    fn uses_active_when_should_use() {
        let mut view = empty_view(0);
        view.sp[0] = 100;
        view.uses_left[0] = Some(2);
        view.legal_actions = vec![Action::UseAbility {
            target: None,
            choice: Some(0),
        }];
        view.rivers[0] = vec![crate::testkit::river_tile(engine::tile::TileId(0))];
        let picked = decide(&view, "레테");
        assert!(picked.is_some());
        assert!(matches!(
            picked,
            Some(Action::UseAbility {
                choice: Some(0),
                ..
            })
        ));
    }
}
