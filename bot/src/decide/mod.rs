//! Decision modules. Each looks at the view and either decides or leaves it to the next one:
//! win, riichi, call, kan, discard.

mod ability;
mod call;
mod discard;
mod kan;
mod riichi;
mod win;

use crate::danger::max_threat;
use crate::profile::BotProfile;
use engine::action::Action;
use engine::hand::Counts;
use engine::tile::TileKind;
use engine::view::PlayerView;

/// Pick an action from `view.legal_actions`. In a response window the bot passes unless a
/// rule says otherwise; with nothing to decide it returns `Pass`.
pub fn choose(view: &PlayerView, profile: &BotProfile) -> Action {
    choose_with(view, profile, None)
}

/// Same as [`choose`], but uses `apostle` for active `UseAbility` decisions.
pub fn choose_with(view: &PlayerView, profile: &BotProfile, apostle: Option<&str>) -> Action {
    if let Some(name) = apostle
        && let Some(action) = ability::decide(view, name)
    {
        return action;
    }
    win::decide(view)
        .or_else(|| riichi::decide(view, profile))
        .or_else(|| call::decide(view, profile))
        .or_else(|| kan::decide(view))
        .or_else(|| discard::decide(view, profile))
        .unwrap_or_else(|| {
            if view.legal_actions.contains(&Action::Pass) {
                Action::Pass
            } else {
                view.legal_actions.first().copied().unwrap_or(Action::Pass)
            }
        })
}

/// Own concealed tiles including the drawn one.
pub(crate) fn closed_counts(view: &PlayerView) -> Counts {
    let mut c = [0u8; 34];
    for t in view.my_hand.iter().chain(view.my_draw.iter()) {
        c[t.kind().0 as usize] += 1;
    }
    c
}

/// Tiles everybody can see except the own concealed hand: rivers (a called tile is counted
/// in the meld), all melds and the dora indicators.
pub(crate) fn visible_counts(view: &PlayerView) -> Counts {
    let mut c = [0u8; 34];
    for river in &view.rivers {
        for r in river
            .iter()
            .filter(|r| r.called_by.is_none() && r.face_down != Some(true))
        {
            c[r.tile.kind().0 as usize] += 1;
        }
    }
    for melds in &view.melds {
        for m in melds {
            for t in m.tiles() {
                c[t.kind().0 as usize] += 1;
            }
        }
    }
    for t in &view.dora_indicators {
        c[t.kind().0 as usize] += 1;
    }
    c
}

fn seat_wind(view: &PlayerView) -> TileKind {
    let dealer = view.round.1.saturating_sub(1);
    TileKind(27 + (view.seat.0 + 4 - dealer) % 4)
}

/// Dragons, the round wind and the own seat wind.
pub(crate) fn is_own_yakuhai(view: &PlayerView, kind: TileKind) -> bool {
    (31..34).contains(&kind.0) || kind == view.round.0 || kind == seat_wind(view)
}

/// Rough worth of the own hand: closer to tenpai and more dora is worth more.
fn hand_value(view: &PlayerView, shanten: i8) -> f32 {
    let base = match shanten {
        i8::MIN..=0 => 1.0,
        1 => 0.6,
        2 => 0.3,
        _ => 0.1,
    };
    let dora: Vec<TileKind> = view
        .dora_indicators
        .iter()
        .map(|t| t.kind().dora_from_indicator())
        .collect();
    let melds = view.melds[view.seat.0 as usize]
        .iter()
        .flat_map(|m| m.tiles());
    let bonus = view
        .my_hand
        .iter()
        .chain(view.my_draw.iter())
        .chain(melds)
        .filter(|t| t.is_red() || dora.contains(&t.kind()))
        .count();
    base + 0.1 * bonus as f32
}

/// True when the bot should give up its hand and only avoid dealing in.
pub(crate) fn should_fold(view: &PlayerView, profile: &BotProfile, shanten: i8) -> bool {
    if !profile.defend {
        return false;
    }
    let threat = max_threat(view);
    threat > 0.0 && (shanten >= 2 || hand_value(view, shanten) < profile.fold_threshold * threat)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testkit::*;
    use engine::game::Game;
    use engine::rules::{GameLength, Rules};
    use engine::tile::{Seat, TileId};

    /// The standard profile with defence on: the tests below exercise the fold logic.
    fn std() -> BotProfile {
        BotProfile {
            defend: true,
            ..BotProfile::standard()
        }
    }

    #[test]
    fn takes_tsumo() {
        let mut pool = Pool::default();
        let mut v = turn_view(&mut pool, 0, "123m456p789p23s44z", "4s");
        v.legal_actions.push(Action::Tsumo);
        assert_eq!(choose(&v, &std()), Action::Tsumo);
    }

    #[test]
    fn takes_ron() {
        let mut v = empty_view(0);
        v.legal_actions = vec![Action::Ron, Action::Pass];
        assert_eq!(choose(&v, &std()), Action::Ron);
    }

    fn riichi_view(pool: &mut Pool) -> (PlayerView, TileId) {
        let mut v = turn_view(pool, 0, "123m456p789p23s55z", "9s");
        let draw = v.my_draw.unwrap();
        v.legal_actions.push(Action::Riichi(draw));
        (v, draw)
    }

    #[test]
    fn riichi_when_tenpai_menzen() {
        let (v, draw) = riichi_view(&mut Pool::default());
        assert_eq!(choose(&v, &std()), Action::Riichi(draw));
    }

    #[test]
    fn no_riichi_below_min_waits() {
        let (v, draw) = riichi_view(&mut Pool::default());
        let p = BotProfile {
            riichi_min_waits: 20,
            ..std()
        };
        assert_ne!(choose(&v, &p), Action::Riichi(draw));
    }

    fn pon_view(hand: &str, pair: &str, seat: u8) -> PlayerView {
        let mut pool = Pool::default();
        let mut v = empty_view(seat);
        v.my_hand = pool.take(hand);
        let two = pool.take(pair);
        v.legal_actions = vec![Action::Pon([two[0], two[1]]), Action::Pass];
        v.my_hand.extend(two);
        v
    }

    #[test]
    fn pons_dragon() {
        let v = pon_view("123m456p789s1m55z", "66z", 1);
        assert!(matches!(choose(&v, &std()), Action::Pon(_)));
    }

    #[test]
    fn pons_round_and_seat_wind_only() {
        // round wind east, seat 1 is south: east and south are yakuhai, west is not
        assert!(matches!(
            choose(&pon_view("123m456p789s1m55z", "11z", 1), &std()),
            Action::Pon(_)
        ));
        assert!(matches!(
            choose(&pon_view("123m456p789s1m55z", "22z", 1), &std()),
            Action::Pon(_)
        ));
        assert_eq!(
            choose(&pon_view("123m456p789s1m55z", "33z", 1), &std()),
            Action::Pass
        );
    }

    #[test]
    fn passes_non_yakuhai_pon() {
        let v = pon_view("123m456p789s1m55z", "22m", 1);
        assert_eq!(choose(&v, &std()), Action::Pass);
    }

    #[test]
    fn no_pon_when_profile_forbids() {
        let v = pon_view("123m456p789s1m55z", "66z", 1);
        let p = BotProfile {
            call_yakuhai: false,
            ..std()
        };
        assert_eq!(choose(&v, &p), Action::Pass);
    }

    #[test]
    fn never_chis() {
        let mut pool = Pool::default();
        let mut v = empty_view(0);
        v.my_hand = pool.take("23m456p789s1m55z");
        let two = [v.my_hand[0], v.my_hand[1]];
        v.legal_actions = vec![Action::Chi(two), Action::Pass];
        assert_eq!(choose(&v, &std()), Action::Pass);
    }

    #[test]
    fn ankan_when_shanten_unchanged() {
        let mut pool = Pool::default();
        let mut v = turn_view(&mut pool, 0, "1111m456p789p23s55z", "9s");
        v.legal_actions.push(Action::Ankan(k("1m")));
        assert_eq!(choose(&v, &std()), Action::Ankan(k("1m")));
        // here the fourth 1m belongs to a run (1m2m3m), so the kan would cost a shanten
        let mut pool = Pool::default();
        let mut v = turn_view(&mut pool, 0, "1111m23m456p23s77z", "9p");
        v.legal_actions.push(Action::Ankan(k("1m")));
        assert_ne!(choose(&v, &std()), Action::Ankan(k("1m")));
    }

    /// Opponent 1 is in riichi and has discarded 5m. Hand is far from tenpai.
    fn defend_view() -> PlayerView {
        let mut pool = Pool::default();
        let mut v = turn_view(&mut pool, 0, "2358m147p369s123z", "4m");
        v.riichi[1] = true;
        v.rivers[1] = pool.take("5m").into_iter().map(river_tile).collect();
        v
    }

    #[test]
    fn folds_with_genbutsu_against_riichi() {
        let v = defend_view();
        let a = choose(&v, &std());
        assert_eq!(kind_of(a), k("5m"), "{a:?}");
    }

    #[test]
    fn weak_profile_does_not_fold() {
        let v = defend_view();
        let a = choose(&v, &BotProfile::weak());
        assert_ne!(kind_of(a), k("5m"), "{a:?}");
    }

    #[test]
    fn pushes_when_tenpai_against_riichi() {
        let mut pool = Pool::default();
        let mut v = turn_view(&mut pool, 0, "123m456p789p23s55z", "6s");
        v.riichi[1] = true;
        // 1m is genbutsu but breaks the tenpai; 6s is dangerous but keeps it
        v.rivers[1] = pool.take("1m").into_iter().map(river_tile).collect();
        let a = choose(&v, &std());
        assert_eq!(kind_of(a), k("6s"), "{a:?}");
    }

    #[test]
    fn discards_isolated_honor_first() {
        let mut pool = Pool::default();
        let v = turn_view(&mut pool, 0, "123m456m78m23p44s3z", "9p");
        let a = choose(&v, &std());
        assert_eq!(kind_of(a), k("3z"), "{a:?}");
    }

    #[test]
    fn keeps_red_five_over_plain_five() {
        let mut pool = Pool::default();
        let mut v = empty_view(0);
        // only the two 5p may be discarded (say, the rest are forbidden); the red one (id 52) stays
        v.my_hand = vec![TileId(52), TileId(53)];
        v.my_hand.extend(pool.take("123m456m789s234p"));
        v.legal_actions = vec![Action::Discard(TileId(52)), Action::Discard(TileId(53))];
        assert_eq!(choose(&v, &std()), Action::Discard(TileId(53)));
    }

    fn play_game(seed: u64, profiles: [&BotProfile; 4], check: bool) -> Vec<Action> {
        let rules = Rules {
            length: GameLength::Tonpuu,
            ..Rules::default()
        };
        let mut g = Game::new(rules, seed.into());
        let mut log = Vec::new();
        for _ in 0..50_000 {
            if g.result().is_some() {
                return log;
            }
            let seat = (0..4u8)
                .map(Seat)
                .find(|&s| !g.legal_actions(s).is_empty())
                .expect("someone must act");
            let view = g.view(seat);
            let a = choose(&view, profiles[seat.0 as usize]);
            if check {
                assert!(
                    view.legal_actions.contains(&a),
                    "seed {seed}: {a:?} not legal for {seat:?}"
                );
            }
            log.push(a);
            g.apply(seat, a).expect("legal action");
            g.start_next_round();
        }
        panic!("seed {seed}: game did not finish");
    }

    #[test]
    fn always_legal_50_games() {
        let p = std();
        let w = BotProfile::weak();
        for seed in 1..=50 {
            let mix = if seed % 2 == 0 {
                [&p, &w, &p, &w]
            } else {
                [&p; 4]
            };
            play_game(seed, mix, true);
        }
    }

    #[test]
    fn deterministic() {
        let p = std();
        assert_eq!(play_game(7, [&p; 4], false), play_game(7, [&p; 4], false));
        let v = defend_view();
        assert_eq!(choose(&v, &p), choose(&v, &p));
    }
}
