//! Active ability use from `legal_actions` and `should_use`, plus the answers to every
//! ability choice (`Phase::Pick`, wall choices, Bella's river exchange).
//!
//! Rules (M7 Task 7): the bot only ever returns an action the engine offered; it builds an
//! `AbilityContext` from the view; the target is the opponent with the highest threat (the
//! leader per A1 for "1위" abilities); a tile choice is the one with the lowest shanten after;
//! nothing is used when the effect would be empty (A8: no offered target, no candidate tile).

use crate::ability::{
    AbilityContext, AbilityKind, AbilityMeta, base_gain_default, by_name, should_use,
};
use crate::danger::{max_threat, threat};
use crate::shanten::shanten;
use engine::ability::PrivateNote;
use engine::action::Action;
use engine::tile::{Seat, TileId, TileKind};
use engine::view::{PlayerView, PromptKind};

use super::closed_counts;

/// Apostles whose `choice` indexes their own river and picks the tile the effect works on.
const RIVER_TILE_PICK: [&str; 3] = ["레테", "셀리네", "시온 더 다크불릿"];

pub fn decide(view: &PlayerView, apostle: &str) -> Option<Action> {
    let action = decide_unchecked(view, apostle)?;
    view.legal_actions.contains(&action).then_some(action)
}

fn decide_unchecked(view: &PlayerView, apostle: &str) -> Option<Action> {
    if let Some(prompt) = &view.prompt
        && let Some(answer) = answer_prompt(view, prompt.kind, &prompt.tiles)
    {
        return answer;
    }
    // The free swap after 비비's active; before the active is used the generic path decides.
    if apostle == "비비"
        && view.legal_actions.iter().any(|a| {
            matches!(
                a,
                Action::UseAbility {
                    target: None,
                    choice: Some(engine::round::SWAP_CHOICE)
                }
            )
        })
    {
        return vivi_swap(view);
    }
    if apostle == "아네트" {
        return anette_nominate(view);
    }
    let meta = by_name(apostle)?;
    let uses = view.uses_left[view.seat.0 as usize];
    if uses == Some(0) {
        return None;
    }
    let ctx = ability_context(view, meta);
    if view
        .legal_actions
        .iter()
        .any(|a| matches!(a, Action::RiverExchange { .. }))
    {
        return should_use(meta, &ctx)
            .then(|| river_exchange(view))
            .flatten();
    }
    let options: Vec<&Action> = view
        .legal_actions
        .iter()
        .filter(|a| matches!(a, Action::UseAbility { .. }))
        .collect();
    if options.is_empty() || !should_use(meta, &ctx) {
        return None;
    }
    pick_use(view, options, meta)
}

/// Answers a pending choice. `None` leaves the prompt to the generic path (ordinary uses,
/// 벨라's exchange, 우로스's cycle and 비비's swap are decided there); `Some(answer)` is final,
/// where an answer of `None` means "decline / play on".
#[allow(clippy::option_option)]
fn answer_prompt(view: &PlayerView, kind: PromptKind, tiles: &[TileId]) -> Option<Option<Action>> {
    let offered_choices: Vec<u8> = view
        .legal_actions
        .iter()
        .filter_map(|a| match a {
            Action::UseAbility {
                target: None,
                choice: Some(c),
            } => Some(*c),
            _ => None,
        })
        .collect();
    let use_choice = |choice: u8| {
        Some(Some(Action::UseAbility {
            target: None,
            choice: Some(choice),
        }))
    };
    match kind {
        PromptKind::WallChoice => {
            let pool = view.wall_choice.as_deref().unwrap_or(tiles);
            let best = best_pick(view, pool);
            use_choice(best)
        }
        PromptKind::RinyuaDesignate => use_choice(*offered_choices.first()?),
        PromptKind::ShadyDora => {
            let held = |kind: TileKind| {
                own_tiles(view)
                    .into_iter()
                    .filter(|t| t.kind() == kind)
                    .count()
            };
            let best = offered_choices.iter().copied().max_by_key(|c| {
                let own = tiles.get(usize::from(*c)).map_or(0, |t| held(t.kind()));
                (own, std::cmp::Reverse(*c))
            })?;
            use_choice(best)
        }
        PromptKind::ShadyHide | PromptKind::ShadySeal => {
            let offered = offered_targets(view);
            let target = pick_target(view, &offered, false)?;
            Some(Some(Action::UseAbility {
                target: Some(target),
                choice: None,
            }))
        }
        // The disguise is for show only; any legal kind is fine.
        PromptKind::BaronDisguise => use_choice(*offered_choices.first()?),
        PromptKind::RiverExchange
        | PromptKind::ViviSwap
        | PromptKind::Cycle
        | PromptKind::RiichiAbility => None,
    }
}

fn offered_targets(view: &PlayerView) -> Vec<Seat> {
    view.legal_actions
        .iter()
        .filter_map(|a| match a {
            Action::UseAbility {
                target: Some(t), ..
            } if *t != view.seat => Some(*t),
            _ => None,
        })
        .collect()
}

fn own_tiles(view: &PlayerView) -> Vec<TileId> {
    let me = view.seat.0 as usize;
    view.my_hand
        .iter()
        .chain(view.my_draw.iter())
        .copied()
        .chain(
            view.melds[me]
                .iter()
                .flat_map(|m| m.tiles().iter().copied()),
        )
        .collect()
}

/// Highest-threat opponent among `offered` (riichi, then open melds, then the higher score);
/// with `leader` the top score decides (A1: ties go to the seat nearer the first dealer).
fn pick_target(view: &PlayerView, offered: &[Seat], leader: bool) -> Option<Seat> {
    let score = |s: Seat| view.scores[s.0 as usize];
    let near_first = |s: Seat| std::cmp::Reverse(s.0);
    if leader {
        return offered
            .iter()
            .copied()
            .max_by_key(|&s| (score(s), near_first(s)));
    }
    offered.iter().copied().max_by_key(|&s| {
        (
            (threat(view, s.0 as usize) * 100.0) as i32,
            score(s),
            near_first(s),
        )
    })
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
    let held = |indicator: TileId| {
        let dora = indicator.kind().dora_from_indicator();
        own_tiles(view)
            .into_iter()
            .filter(|t| t.kind() == dora)
            .count()
    };
    (held(next) > held(current)).then_some(swap)
}

/// 아네트: nominate the highest-scoring opponent once per round while offered.
fn anette_nominate(view: &PlayerView) -> Option<Action> {
    if view.uses_left[view.seat.0 as usize] == Some(0) {
        return None;
    }
    let already_nominated = view
        .private_notes
        .iter()
        .flatten()
        .any(|note| matches!(note, PrivateNote::Prediction { .. }));
    if already_nominated {
        return None;
    }
    let offered = offered_targets(view);
    let target = pick_target(view, &offered, true)?;
    Some(Action::UseAbility {
        target: Some(target),
        choice: None,
    })
}

fn ability_context(view: &PlayerView, meta: &AbilityMeta) -> AbilityContext {
    let closed = closed_counts(view);
    let meld_len = view.melds[view.seat.0 as usize].len();
    let sh = shanten(&closed, meld_len);
    let rounds_left = (view.wall_remaining / 4).max(1) as u32;
    let draws_left = view.wall_remaining.min(255) as u8;
    let cannot_win_without = matches!(
        meta.kind,
        AbilityKind::Furiten | AbilityKind::Relax | AbilityKind::Release
    ) && is_furiten(view);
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

/// Tenpai on the 13 concealed tiles with a wait the bot has already discarded.
fn is_furiten(view: &PlayerView) -> bool {
    let me = view.seat.0 as usize;
    let mut c = [0u8; 34];
    for t in &view.my_hand {
        c[t.kind().0 as usize] += 1;
    }
    let melds = view.melds[me].len();
    if c.iter().map(|&n| usize::from(n)).sum::<usize>() != 13 - 3 * melds || shanten(&c, melds) != 0
    {
        return false;
    }
    view.rivers[me].iter().any(|r| {
        let k = r.tile.kind().0 as usize;
        if k >= 34 || c[k] >= 4 {
            return false;
        }
        c[k] += 1;
        let wins = shanten(&c, melds) == -1;
        c[k] -= 1;
        wins
    })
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

/// Own river tiles in the order the engine indexes them (called tiles are gone).
fn river_pool(view: &PlayerView) -> Vec<TileId> {
    view.rivers[view.seat.0 as usize]
        .iter()
        .filter(|r| r.called_by.is_none())
        .map(|r| r.tile)
        .collect()
}

fn pick_use(view: &PlayerView, options: Vec<&Action>, meta: &AbilityMeta) -> Option<Action> {
    let targeted: Vec<Seat> = offered_targets(view);
    let wants_target = options.iter().any(|a| {
        matches!(
            a,
            Action::UseAbility {
                target: Some(_),
                ..
            }
        )
    });
    if wants_target {
        // A8: no opponent on offer means the effect would be empty.
        let target = pick_target(view, &targeted, meta.effect.contains("1위"))?;
        let choice = options.iter().find_map(|a| match a {
            Action::UseAbility {
                target: Some(t),
                choice,
            } if *t == target => Some(*choice),
            _ => None,
        })?;
        return Some(Action::UseAbility {
            target: Some(target),
            choice,
        });
    }
    let choices: Vec<u8> = options
        .iter()
        .filter_map(|a| match a {
            Action::UseAbility {
                target: None,
                choice: Some(c),
            } => Some(*c),
            _ => None,
        })
        .collect();
    if choices.is_empty() {
        return options.first().map(|a| **a);
    }
    let pick = if RIVER_TILE_PICK.contains(&meta.apostle.as_str()) {
        let pool = river_pool(view);
        let mut candidates: Vec<(u8, TileId)> = choices
            .iter()
            .filter_map(|&c| pool.get(usize::from(c)).map(|&t| (c, t)))
            .collect();
        // 시온 replaces her next draw: a tile that does not cut shanten only wastes that draw.
        if meta.apostle == "시온 더 다크불릿" {
            candidates.retain(|&(_, tile)| loaded_tile_improves(view, tile));
        }
        best_by_shanten(view, &candidates)?
    } else {
        choices[0]
    };
    Some(Action::UseAbility {
        target: None,
        choice: Some(pick),
    })
}

/// The candidate whose tile gives the lowest shanten when added to the hand (ties: first).
fn best_by_shanten(view: &PlayerView, candidates: &[(u8, TileId)]) -> Option<u8> {
    let meld_len = view.melds[view.seat.0 as usize].len();
    let base = closed_counts(view);
    candidates
        .iter()
        .map(|&(choice, tile)| {
            let mut c = base;
            c[tile.kind().0 as usize] += 1;
            (shanten(&c, meld_len), choice)
        })
        .min_by_key(|&(sh, choice)| (sh, choice))
        .map(|(_, choice)| choice)
}

/// Whether drawing `tile` next lowers shanten. With a drawn tile in hand (14), one tile leaves
/// first, so the test is a swap; with 13 it is a plain add.
fn loaded_tile_improves(view: &PlayerView, tile: TileId) -> bool {
    let meld_len = view.melds[view.seat.0 as usize].len();
    let base = closed_counts(view);
    let now = shanten(&base, meld_len);
    let k = tile.kind().0 as usize;
    if base.iter().map(|&n| usize::from(n)).sum::<usize>() % 3 == 2 {
        (0..34).filter(|&d| base[d] > 0 && d != k).any(|d| {
            let mut c = base;
            c[d] -= 1;
            c[k] += 1;
            shanten(&c, meld_len) < now
        })
    } else {
        let mut c = base;
        c[k] += 1;
        shanten(&c, meld_len) < now
    }
}

/// Index of the wall tile with the lowest shanten after drawing it.
fn best_pick(view: &PlayerView, tiles: &[TileId]) -> u8 {
    let candidates: Vec<(u8, TileId)> = tiles
        .iter()
        .enumerate()
        .map(|(i, &t)| (i as u8, t))
        .collect();
    best_by_shanten(view, &candidates).unwrap_or(0)
}

/// 벨라: take the river tile and give the hand tile that leave the lowest shanten, and only
/// when that beats the hand after the best ordinary discard.
fn river_exchange(view: &PlayerView) -> Option<Action> {
    let meld_len = view.melds[view.seat.0 as usize].len();
    let base = closed_counts(view);
    let after_discard = (0..34usize)
        .filter(|&k| base[k] > 0)
        .map(|k| {
            let mut c = base;
            c[k] -= 1;
            shanten(&c, meld_len)
        })
        .min()?;
    view.legal_actions
        .iter()
        .filter_map(|a| match a {
            Action::RiverExchange { take, give, .. } => {
                let mut c = base;
                c[give.kind().0 as usize] -= 1;
                c[take.kind().0 as usize] += 1;
                Some((shanten(&c, meld_len), *a))
            }
            _ => None,
        })
        .filter(|(sh, _)| *sh < after_discard)
        .min_by_key(|(sh, _)| *sh)
        .map(|(_, a)| a)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testkit::empty_view;
    use engine::action::Action;
    use engine::round::SWAP_CHOICE;
    use engine::tile::TileId;

    /// Tenpai on 3p with 3p already in the own river: furiten, 7 draws left in the wall.
    fn furiten_view() -> PlayerView {
        use crate::testkit::{Pool, river_tile};
        let mut pool = Pool::default();
        let mut view = empty_view(0);
        view.my_hand = pool.take("123m456m789m12p55s");
        view.rivers[0] = vec![river_tile(pool.one("3p"))];
        view.wall_remaining = 7;
        view.riichi[1] = true;
        view
    }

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
            Some(Action::UseAbility {
                target: Some(Seat(3)),
                choice: None
            })
        );
    }

    #[test]
    fn uses_active_when_should_use() {
        let mut view = furiten_view();
        view.sp[0] = 100;
        view.uses_left[0] = Some(2);
        view.legal_actions = vec![Action::UseAbility {
            target: None,
            choice: Some(0),
        }];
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

    use crate::ability::{ActivationKind, all_abilities};
    use engine::view::AbilityPrompt;

    fn plain() -> Action {
        Action::UseAbility {
            target: None,
            choice: None,
        }
    }

    /// First active ability of a kind that the rules of `should_use` can ever fire.
    fn active_of(kind: AbilityKind) -> Option<&'static AbilityMeta> {
        all_abilities().iter().find(|m| {
            m.kind == kind
                && m.activation_kind() == ActivationKind::Active
                && (!matches!(
                    kind,
                    AbilityKind::Wall | AbilityKind::Odds | AbilityKind::Predict
                ) || m.eldain)
        })
    }

    const KINDS: [AbilityKind; 22] = [
        AbilityKind::Bonus,
        AbilityKind::Replace,
        AbilityKind::Defense,
        AbilityKind::Wall,
        AbilityKind::Seal,
        AbilityKind::Odds,
        AbilityKind::Relax,
        AbilityKind::Reversal,
        AbilityKind::Furiten,
        AbilityKind::Sp,
        AbilityKind::Special,
        AbilityKind::Random,
        AbilityKind::Info,
        AbilityKind::Disrupt,
        AbilityKind::Dora,
        AbilityKind::DoubleEdged,
        AbilityKind::Release,
        AbilityKind::Counter,
        AbilityKind::Score,
        AbilityKind::Predict,
        AbilityKind::Delay,
        AbilityKind::Cost,
    ];

    /// One test over every ability kind that has an active ability: when `should_use` is true
    /// for the view the bot answers with the offered `UseAbility`, and with nothing offered it
    /// keeps playing (A8).
    #[test]
    fn bots_use_an_active_ability_of_every_kind_when_should_use_is_true() {
        let mut covered = Vec::new();
        for kind in KINDS {
            let Some(meta) = active_of(kind) else {
                continue;
            };
            let mut view = furiten_view();
            view.legal_actions = vec![plain()];
            let ctx = ability_context(&view, meta);
            assert!(should_use(meta, &ctx), "{kind:?} {}: setup", meta.apostle);
            assert_eq!(
                decide(&view, &meta.apostle),
                Some(plain()),
                "{kind:?} {}",
                meta.apostle
            );
            view.legal_actions = vec![];
            assert_eq!(decide(&view, &meta.apostle), None, "{kind:?} empty");
            covered.push(kind);
        }
        println!("kinds covered: {covered:?}");
        assert!(
            covered.len() >= 11,
            "every kind that has an active ability is covered: {covered:?}"
        );
    }

    #[test]
    fn a_spent_ability_is_never_used() {
        let meta = active_of(AbilityKind::Defense).expect("a defense ability");
        let mut view = furiten_view();
        view.legal_actions = vec![plain()];
        view.uses_left[0] = Some(0);
        assert_eq!(decide(&view, &meta.apostle), None);
    }

    #[test]
    fn target_is_the_highest_threat_opponent_and_the_leader_for_first_place_abilities() {
        let mut view = empty_view(0);
        view.scores = [25_000, 40_000, 30_000, 25_000];
        let offered = [Seat(1), Seat(2), Seat(3)];
        // No threat anywhere: the higher score.
        assert_eq!(pick_target(&view, &offered, false), Some(Seat(1)));
        // A riichi opponent outranks the leader.
        view.riichi[3] = true;
        assert_eq!(pick_target(&view, &offered, false), Some(Seat(3)));
        // "1위" abilities go for the leader even then.
        assert_eq!(pick_target(&view, &offered, true), Some(Seat(1)));
        // A1: equal scores, the seat nearer the first dealer is above.
        view.scores = [25_000, 30_000, 30_000, 15_000];
        assert_eq!(pick_target(&view, &offered, true), Some(Seat(1)));
        // Only offered seats count.
        assert_eq!(pick_target(&view, &[Seat(2)], true), Some(Seat(2)));
        assert_eq!(pick_target(&view, &[], true), None);
    }

    #[test]
    fn a_targeted_ability_with_no_offered_opponent_is_not_used() {
        let meta = active_of(AbilityKind::Seal).expect("a seal ability");
        let mut view = furiten_view();
        view.legal_actions = vec![Action::UseAbility {
            target: Some(Seat(0)),
            choice: None,
        }];
        assert_eq!(decide(&view, &meta.apostle), None, "only itself on offer");
    }

    fn prompt(view: &mut PlayerView, kind: PromptKind, tiles: Vec<TileId>) {
        view.prompt = Some(AbilityPrompt { kind, tiles });
    }

    #[test]
    fn pick_phase_answers() {
        use crate::testkit::Pool;
        let choice = |c: u8| Action::UseAbility {
            target: None,
            choice: Some(c),
        };
        let target = |s: u8| Action::UseAbility {
            target: Some(Seat(s)),
            choice: None,
        };
        // 셰이디(역전) hide / seal: the riichi opponent.
        for kind in [PromptKind::ShadyHide, PromptKind::ShadySeal] {
            let mut view = empty_view(0);
            view.riichi[2] = true;
            view.legal_actions = vec![target(1), target(2), target(3)];
            prompt(&mut view, kind, vec![]);
            assert_eq!(decide(&view, "셰이디(역전)"), Some(target(2)), "{kind:?}");
        }
        // 셰이디(역전) dora: the kind held most (two 5p in hand beat one 1m).
        let mut pool = Pool::default();
        let mut view = empty_view(0);
        view.my_hand = pool.take("5p5p1m");
        let tiles = vec![pool.one("1m"), pool.one("5p"), pool.one("9s")];
        view.legal_actions = vec![choice(0), choice(1), choice(2)];
        prompt(&mut view, PromptKind::ShadyDora, tiles);
        assert_eq!(decide(&view, "셰이디(역전)"), Some(choice(1)));
        // 리뉴아: the first offered winning tile.
        let mut view = empty_view(0);
        view.legal_actions = vec![choice(1), choice(3)];
        prompt(&mut view, PromptKind::RinyuaDesignate, vec![]);
        assert_eq!(decide(&view, "리뉴아"), Some(choice(1)));
        // 바롱: any offered kind.
        let mut view = empty_view(0);
        view.legal_actions = vec![choice(5), choice(6)];
        prompt(&mut view, PromptKind::BaronDisguise, vec![pool.one("2m")]);
        assert_eq!(decide(&view, "바롱"), Some(choice(5)));
        // Wall choice: the tile that completes the hand, whatever the apostle's gate says.
        let mut pool = Pool::default();
        let mut view = empty_view(0);
        view.my_hand = pool.take("123m456m789m12p55s");
        let wall = vec![pool.one("9s"), pool.one("3p"), pool.one("1z")];
        view.wall_choice = Some(wall.clone());
        view.legal_actions = vec![choice(0), choice(1), choice(2)];
        prompt(&mut view, PromptKind::WallChoice, wall);
        assert_eq!(decide(&view, "요미"), Some(choice(1)));
    }

    #[test]
    fn bella_exchanges_only_for_a_better_hand() {
        use crate::testkit::{Pool, river_tile};
        let mut pool = Pool::default();
        let mut view = empty_view(0);
        view.my_hand = pool.take("123m456m789m12p55s");
        let junk = pool.one("9s");
        view.my_draw = Some(junk);
        let win = pool.one("3p");
        let dud = pool.one("1z");
        view.rivers[1] = vec![river_tile(win), river_tile(dud)];
        view.wall_remaining = 40;
        let exchange = |take: TileId| Action::RiverExchange {
            from: Seat(1),
            take,
            give: junk,
        };
        view.legal_actions = vec![exchange(dud), exchange(win)];
        prompt(&mut view, PromptKind::RiverExchange, vec![]);
        assert_eq!(decide(&view, "벨라"), Some(exchange(win)));
        // Only a useless tile on offer: the hand is no better, so she plays on.
        view.legal_actions = vec![exchange(dud)];
        assert_eq!(decide(&view, "벨라"), None);
    }

    /// 100 seeded games, a random apostle on every seat: the bots never answer illegally,
    /// never stall, and the abilities do get used.
    #[test]
    fn hundred_random_apostle_games_never_get_an_illegal_bot_action() {
        use crate::profile::BotProfile;
        use engine::ability::{Personality, SeatApostle};
        use engine::game::Game;
        use engine::rules::{GameLength, Rules};
        let rules = Rules {
            length: GameLength::Tonpuu,
            abilities: true,
            ..Rules::default()
        };
        let names: Vec<&str> = all_abilities().iter().map(|m| m.apostle.as_str()).collect();
        let mut state = 0x9E37_79B9_7F4A_7C15_u64;
        let mut next = move || {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            state
        };
        let mut abilities_used = 0;
        for seed in 1..=100u64 {
            let picks: [&str; 4] =
                std::array::from_fn(|_| names[(next() % names.len() as u64) as usize]);
            let apostles = std::array::from_fn(|i| {
                Some(SeatApostle {
                    apostle: picks[i].to_owned(),
                    personality: Personality::Pure,
                })
            });
            let mut g = Game::new_with_apostles(rules, seed.into(), apostles);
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
                    Some(picks[seat.0 as usize]),
                );
                assert!(
                    view.legal_actions.contains(&action),
                    "{picks:?} seed {seed}: {action:?} is not legal"
                );
                if matches!(
                    action,
                    Action::UseAbility { .. } | Action::RiverExchange { .. }
                ) {
                    abilities_used += 1;
                }
                g.apply(seat, action).expect("legal action");
                g.start_next_round();
            }
            assert!(
                g.result().is_some(),
                "{picks:?} seed {seed}: did not finish"
            );
        }
        assert!(abilities_used > 0, "the bots used abilities");
        println!("ability actions taken by bots: {abilities_used}");
    }

    /// v2: 100 seeded games with random pilot apostles on every seat. Zero illegal bot actions,
    /// and the actives (and 리뉴아's riichi + ability) do get used.
    #[test]
    fn hundred_random_pilot_v2_games_never_get_an_illegal_bot_action() {
        use crate::profile::BotProfile;
        use engine::ability::v2::PILOT;
        use engine::ability::{Personality, SeatApostle};
        use engine::game::Game;
        use engine::rules::{AbilityVersion, GameLength, Rules};
        let rules = Rules {
            length: GameLength::Tonpuu,
            abilities: true,
            ability_version: AbilityVersion::V2,
            ..Rules::default()
        };
        let mut state = 0x1234_5678_9ABC_DEF1_u64;
        let mut next = move || {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            state
        };
        let mut used = std::collections::BTreeMap::<&str, u32>::new();
        for seed in 1..=100u64 {
            let picks: [&str; 4] = std::array::from_fn(|_| PILOT[(next() % 21) as usize]);
            let apostles = std::array::from_fn(|i| {
                Some(SeatApostle {
                    apostle: picks[i].to_owned(),
                    personality: Personality::Pure,
                })
            });
            let mut g = Game::new_with_apostles(rules, seed.into(), apostles);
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
                    Some(picks[seat.0 as usize]),
                );
                assert!(
                    view.legal_actions.contains(&action),
                    "{picks:?} seed {seed}: {action:?} is not legal"
                );
                if matches!(
                    action,
                    Action::UseAbility { .. }
                        | Action::RiverExchange { .. }
                        | Action::RiichiAbility(_)
                ) {
                    *used.entry(picks[seat.0 as usize]).or_default() += 1;
                }
                g.apply(seat, action).expect("legal action");
                g.start_next_round();
            }
            assert!(g.result().is_some(), "seed {seed} did not finish");
        }
        eprintln!("v2 uses by apostle: {used:?}");
        assert!(used.values().sum::<u32>() > 0);
    }

    #[test]
    fn anette_nominates_highest_scoring_opponent_once_per_round() {
        let mut view = empty_view(0);
        view.scores = [25_000_000, 22_000_000, 33_000_000, 20_000_000];
        view.uses_left[0] = Some(2);
        view.legal_actions = (1..=3u8)
            .map(|s| Action::UseAbility {
                target: Some(Seat(s)),
                choice: None,
            })
            .collect();
        assert_eq!(
            decide(&view, "아네트"),
            Some(Action::UseAbility {
                target: Some(Seat(2)),
                choice: None
            })
        );
        view.private_notes = Some(vec![PrivateNote::Prediction { seat: Seat(2) }]);
        assert_eq!(decide(&view, "아네트"), None);
    }
}
