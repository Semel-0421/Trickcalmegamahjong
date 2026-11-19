//! Active ability use from `legal_actions` and `should_use`.

use crate::ability::{
    AbilityContext, AbilityKind, AbilityMeta, base_gain_default, by_name, should_use,
};
use crate::danger::max_threat;
use crate::shanten::shanten;
use engine::ability::PrivateNote;
use engine::action::Action;
use engine::tile::Seat;
use engine::view::PlayerView;

use super::closed_counts;

pub fn decide(view: &PlayerView, apostle: &str) -> Option<Action> {
    if apostle == "비비" {
        return vivi_swap(view);
    }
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

/// 비비 swaps the dora indicator with the hidden slot only when that gives her more dora
/// (the default the engine used before the swap became a choice). Her only ability action is
/// that free swap, so nothing else is decided here.
fn vivi_swap(view: &PlayerView) -> Option<Action> {
    let swap = view.legal_actions.iter().copied().find(|a| {
        matches!(
            a,
            Action::UseAbility {
                target: None,
                choice: Some(engine::round::SWAP_CHOICE)
            }
        )
    })?;
    let next = view
        .private_notes
        .iter()
        .flatten()
        .find_map(|note| match note {
            PrivateNote::NextIndicator { tile } => Some(*tile),
            _ => None,
        })?;
    let current = *view.dora_indicators.first()?;
    let me = view.seat.0 as usize;
    let held = |indicator: engine::tile::TileId| {
        let dora = indicator.kind().dora_from_indicator();
        view.my_hand
            .iter()
            .chain(view.my_draw.iter())
            .copied()
            .chain(
                view.melds[me]
                    .iter()
                    .flat_map(|m| m.tiles().iter().copied()),
            )
            .filter(|t| t.kind() == dora)
            .count()
    };
    (held(next) > held(current)).then_some(swap)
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
        // Only seats the engine offers are legal (an immune or hidden-from seat is left out).
        let offered: Vec<Seat> = options
            .iter()
            .filter_map(|a| match a {
                Action::UseAbility {
                    target: Some(t), ..
                } => Some(*t),
                _ => None,
            })
            .collect();
        let target = offered
            .into_iter()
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
    use engine::round::SWAP_CHOICE;
    use engine::tile::TileId;

    fn vivi_view(next: u8, held: &[u8]) -> PlayerView {
        let mut view = empty_view(0);
        view.legal_actions = vec![Action::UseAbility {
            target: None,
            choice: Some(SWAP_CHOICE),
        }];
        view.dora_indicators = vec![TileId(124)];
        view.private_notes = Some(vec![PrivateNote::NextIndicator { tile: TileId(next) }]);
        view.my_hand = held.iter().map(|&t| TileId(t)).collect();
        view
    }

    #[test]
    fn vivi_swaps_only_when_the_hidden_slot_gives_more_dora() {
        // Indicator 2m (tile 4) makes 3m the dora; three 3m tiles (ids 8..11) are held.
        let better = vivi_view(4, &[9, 10, 11]);
        assert_eq!(
            decide(&better, "비비"),
            Some(Action::UseAbility {
                target: None,
                choice: Some(SWAP_CHOICE)
            })
        );
        // The hidden slot gives no dora: keep the shown indicator and play on.
        let worse = vivi_view(0, &[9, 10, 11]);
        assert_eq!(decide(&worse, "비비"), None);
    }

    #[test]
    fn target_choice_stays_inside_the_offered_seats() {
        let mut view = empty_view(0);
        view.scores = [25_000, 30_000, 20_000, 24_000];
        view.legal_actions = vec![
            Action::UseAbility {
                target: Some(Seat(2)),
                choice: None,
            },
            Action::UseAbility {
                target: Some(Seat(3)),
                choice: None,
            },
        ];
        let meta = by_name("셰이디(역전)").expect("meta");
        let options: Vec<&Action> = view.legal_actions.iter().collect();
        // Seat 1 leads but is not offered (immune), so the pick is seat 3.
        assert_eq!(
            pick_use(&view, options, meta),
            Action::UseAbility {
                target: Some(Seat(3)),
                choice: None
            }
        );
    }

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

    /// Bots keep playing legal moves through every choice phase of the Task 6 apostles.
    #[test]
    fn choice_phases_always_get_a_legal_bot_answer() {
        use crate::profile::BotProfile;
        use engine::ability::{Personality, SeatApostle};
        use engine::game::Game;
        use engine::rules::{GameLength, Rules};
        let rules = Rules {
            length: GameLength::Tonpuu,
            abilities: true,
            ..Rules::default()
        };
        let sets = [
            ["셰이디(역전)", "바롱", "리뉴아", "비비"],
            ["리스티", "오팔", "셰이디", "벨라"],
            ["비비", "셰이디(역전)", "바롱", "리뉴아"],
        ];
        for (n, names) in sets.iter().enumerate() {
            for seed in 1..=15u64 {
                let apostles = std::array::from_fn(|i| {
                    Some(SeatApostle {
                        apostle: names[i].to_owned(),
                        personality: Personality::Pure,
                    })
                });
                let mut g =
                    Game::new_with_apostles(rules, (seed + 100 * n as u64).into(), apostles);
                for _ in 0..60_000 {
                    if g.result().is_some() {
                        break;
                    }
                    let seat = (0..4u8)
                        .map(Seat)
                        .find(|s| !g.legal_actions(*s).is_empty())
                        .expect("someone must act");
                    let view = g.view(seat);
                    let action = crate::choose_with(
                        &view,
                        &BotProfile::standard(),
                        Some(names[seat.0 as usize]),
                    );
                    assert!(
                        view.legal_actions.contains(&action),
                        "{names:?} seed {seed}: {action:?} is not legal"
                    );
                    g.apply(seat, action).expect("legal action");
                    g.start_next_round();
                }
                assert!(
                    g.result().is_some(),
                    "{names:?} seed {seed}: game did not finish"
                );
            }
        }
    }
}
