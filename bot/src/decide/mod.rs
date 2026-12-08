//! Decision modules. Each looks at the view and either decides or leaves it to the next one:
//! win, riichi, call, kan, discard.

mod ability;
mod call;
mod discard;
mod kan;
mod riichi;
mod win;

use crate::danger::{max_threat, threat};
use crate::profile::{BotProfile, PlayStyle};
use engine::action::Action;
use engine::hand::Counts;
use engine::tile::{Suit, TileId, TileKind};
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

pub(crate) fn seat_wind(view: &PlayerView) -> TileKind {
    let dealer = view.round.1.saturating_sub(1);
    TileKind(27 + (view.seat.0 + 4 - dealer) % 4)
}

/// Dragons, the round wind and the own seat wind.
pub(crate) fn is_own_yakuhai(view: &PlayerView, kind: TileKind) -> bool {
    (31..34).contains(&kind.0) || kind == view.round.0 || kind == seat_wind(view)
}

/// Numeric suit index: 0 = man, 1 = pin, 2 = sou.
pub(crate) fn suit_index(suit: Suit) -> u8 {
    match suit {
        Suit::Man => 0,
        Suit::Pin => 1,
        Suit::Sou => 2,
    }
}

/// All tiles owned by this seat (concealed hand, current draw, and melds).
pub(crate) fn own_tiles(view: &PlayerView) -> impl Iterator<Item = TileId> + '_ {
    let me = view.seat.0 as usize;
    view.my_hand
        .iter()
        .chain(view.my_draw.iter())
        .chain(view.melds[me].iter().flat_map(|m| m.tiles()))
        .copied()
}

/// Target suit (`0 = man, 1 = pin, 2 = sou`) when committing to honitsu, or `None`.
pub(crate) fn honitsu_target_suit(view: &PlayerView, profile: &BotProfile) -> Option<u8> {
    if !profile.chase_honitsu {
        return None;
    }
    let me = view.seat.0 as usize;
    let mut meld_suit: Option<u8> = None;
    for m in &view.melds[me] {
        for t in m.tiles() {
            if let Some(s) = t.kind().suit() {
                let idx = suit_index(s);
                if meld_suit.is_some_and(|ms| ms != idx) {
                    return None;
                }
                meld_suit = Some(idx);
            }
        }
    }
    let mut suit_counts = [0u8; 3];
    let mut honors = 0u8;
    for t in own_tiles(view) {
        let kind = t.kind();
        if kind.is_honor() {
            honors += 1;
        } else if let Some(s) = kind.suit() {
            suit_counts[suit_index(s) as usize] += 1;
        }
    }
    (0..3u8)
        .filter(|&s| meld_suit.is_none_or(|ms| ms == s))
        .filter(|&s| {
            let sc = suit_counts[s as usize];
            sc >= 5 && sc.saturating_add(honors) >= profile.honitsu_min_tiles
        })
        .max_by_key(|&s| (suit_counts[s as usize] + honors, suit_counts[s as usize]))
}

pub(crate) fn is_all_last(view: &PlayerView) -> bool {
    view.round.0.0 >= 28 && view.round.1 == 4
}

pub(crate) fn is_first_place(view: &PlayerView) -> bool {
    let me = view.seat.0 as usize;
    let mine = view.scores[me];
    (0..4).filter(|&i| i != me).all(|i| mine > view.scores[i])
}

pub(crate) fn is_last_place(view: &PlayerView) -> bool {
    let me = view.seat.0 as usize;
    let mine = view.scores[me];
    (0..4).filter(|&i| i != me).all(|i| mine <= view.scores[i])
        && view.scores.iter().any(|&s| s > mine)
}

/// Total dora + red-five count across concealed hand, draw, and melds (optionally excluding one tile).
pub(crate) fn dora_and_red_count(view: &PlayerView, excluded: Option<TileId>) -> u8 {
    let dora: Vec<TileKind> = view
        .dora_indicators
        .iter()
        .map(|t| t.kind().dora_from_indicator())
        .collect();
    let mut skipped = false;
    let mut total = 0u8;
    for t in own_tiles(view) {
        if !skipped && excluded == Some(t) {
            skipped = true;
            continue;
        }
        let dora_hits = dora.iter().filter(|&&d| d == t.kind()).count() as u8;
        total = total.saturating_add(t.is_red() as u8 + dora_hits);
    }
    total
}

/// Rough worth of the own hand: closer to tenpai and more dora is worth more.
fn hand_value(view: &PlayerView, shanten: i8) -> f32 {
    let base = match shanten {
        i8::MIN..=0 => 1.0,
        1 => 0.6,
        2 => 0.3,
        _ => 0.1,
    };
    let bonus = dora_and_red_count(view, None);
    base + 0.1 * bonus as f32
}

/// True when the bot should give up its hand and only avoid dealing in.
pub(crate) fn should_fold(view: &PlayerView, profile: &BotProfile, shanten: i8) -> bool {
    if !profile.defend {
        return false;
    }
    let max_t = max_threat(view);
    if max_t <= 0.0 {
        return false;
    }
    if profile.style == PlayStyle::Defense && is_all_last(view) && is_last_place(view) {
        return false;
    }
    let total_t: f32 = (0..4)
        .filter(|&o| o != view.seat.0 as usize)
        .map(|o| threat(view, o))
        .sum();
    if profile.style == PlayStyle::Speed && shanten <= 1 && total_t < 1.6 {
        return false;
    }
    let effective_threat = if profile.style == PlayStyle::Speed {
        total_t
    } else {
        max_t
    };
    shanten >= 2 || hand_value(view, shanten) < profile.fold_threshold * effective_threat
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

    #[test]
    fn human_for_seat_returns_four_distinct_styles() {
        let profiles = [
            BotProfile::human_for_seat(0),
            BotProfile::human_for_seat(1),
            BotProfile::human_for_seat(2),
            BotProfile::human_for_seat(3),
        ];
        assert_eq!(
            profiles.iter().map(|p| p.style).collect::<Vec<_>>(),
            vec![
                PlayStyle::Speed,
                PlayStyle::Balanced,
                PlayStyle::Defense,
                PlayStyle::Value,
            ]
        );
        assert_eq!(BotProfile::human_for_seat(4), profiles[0]);
    }

    #[test]
    fn value_commits_to_honitsu_discards_and_calls() {
        let value = BotProfile::human_value();
        // 7 man + 3 honors = 10 >= 8: Value sheds off-suit taatsu (45p/23s) instead of isolated 4z.
        let mut pool = Pool::default();
        let v = turn_view(&mut pool, 0, "1235678m11z45p23s", "4z");
        let discarded = kind_of(choose(&v, &value));
        assert!(
            matches!(
                discarded.suit(),
                Some(engine::tile::Suit::Pin | engine::tile::Suit::Sou)
            ),
            "expected off-suit discard, got {discarded:?}"
        );

        // Chi on target suit when committed to honitsu and shanten strictly drops (2 -> 1).
        let mut pool = Pool::default();
        let mut v = empty_view(0);
        v.my_hand = pool.take("1234578m11z23p45s");
        let m4 = v
            .my_hand
            .iter()
            .copied()
            .find(|t| t.kind() == k("4m"))
            .unwrap();
        let m5 = v
            .my_hand
            .iter()
            .copied()
            .find(|t| t.kind() == k("5m"))
            .unwrap();
        v.rivers[3] = vec![river_tile(pool.one("6m"))];
        v.legal_actions = vec![Action::Chi([m4, m5]), Action::Pass];
        assert_eq!(choose(&v, &value), Action::Chi([m4, m5]));

        // Value has call_yakuhai = false, so it skips yakuhai pon outside honitsu...
        let v_non_honitsu = pon_view("123m456p78s23p9s", "55z", 1);
        assert_eq!(choose(&v_non_honitsu, &value), Action::Pass);

        // ...but calls yakuhai pon when committed to honitsu and shanten strictly drops.
        let mut pool = Pool::default();
        let mut v_honitsu_pon = empty_view(1);
        v_honitsu_pon.my_hand = pool.take("123457m11z55z23p4s");
        let z5: Vec<TileId> = v_honitsu_pon
            .my_hand
            .iter()
            .copied()
            .filter(|t| t.kind() == k("5z"))
            .collect();
        v_honitsu_pon.legal_actions = vec![Action::Pon([z5[0], z5[1]]), Action::Pass];
        assert_eq!(choose(&v_honitsu_pon, &value), Action::Pon([z5[0], z5[1]]));
    }

    #[test]
    fn speed_and_balanced_call_open_tanyao_only_when_it_advances_the_hand() {
        let speed = BotProfile::human_speed();
        let balanced = BotProfile::human_balanced();

        // All simples (13 simples >= 10), shanten drops 2 -> 1 on 6m chi.
        let mut pool = Pool::default();
        let mut v = empty_view(0);
        v.my_hand = pool.take("23445m667p3488s2p");
        let m4 = v
            .my_hand
            .iter()
            .copied()
            .find(|t| t.kind() == k("4m"))
            .unwrap();
        let m5 = v
            .my_hand
            .iter()
            .copied()
            .find(|t| t.kind() == k("5m"))
            .unwrap();
        v.rivers[3] = vec![river_tile(pool.one("6m"))];
        v.legal_actions = vec![Action::Chi([m4, m5]), Action::Pass];
        assert_eq!(choose(&v, &speed), Action::Chi([m4, m5]));
        assert_eq!(choose(&v, &balanced), Action::Chi([m4, m5]));
        assert_eq!(choose(&v, &BotProfile::standard()), Action::Pass);

        // Speed refuses a 23m chi on a 1m terminal discard.
        let mut pool = Pool::default();
        let mut v_term = empty_view(0);
        v_term.my_hand = pool.take("23456m667p3488s2p");
        let m2 = v_term
            .my_hand
            .iter()
            .copied()
            .find(|t| t.kind() == k("2m"))
            .unwrap();
        let m3 = v_term
            .my_hand
            .iter()
            .copied()
            .find(|t| t.kind() == k("3m"))
            .unwrap();
        v_term.rivers[3] = vec![river_tile(pool.one("1m"))];
        v_term.legal_actions = vec![Action::Chi([m2, m3]), Action::Pass];
        assert_eq!(choose(&v_term, &speed), Action::Pass);
        assert_eq!(choose(&v_term, &balanced), Action::Pass);

        // A chi that keeps the hand in tenpai is not worth opening it.
        let mut pool = Pool::default();
        let mut v_tenpai = empty_view(0);
        v_tenpai.my_hand = pool.take("234567m345p2268s");
        let m4 = v_tenpai.my_hand[2];
        let m5 = v_tenpai.my_hand[3];
        v_tenpai.rivers[3] = vec![river_tile(pool.one("6m"))];
        v_tenpai.legal_actions = vec![Action::Chi([m4, m5]), Action::Pass];
        assert_eq!(choose(&v_tenpai, &balanced), Action::Pass);
    }

    #[test]
    fn defense_damaten_and_riichi_heuristics() {
        let defense = BotProfile::human_defense();

        // 1. High dora + non-riichi yaku (Tanyao+Pinfu, 8-wait 25s) -> Defense stays damaten.
        let mut pool = Pool::default();
        let mut v_high_dora = turn_view(&mut pool, 0, "234m456p678s34s55p", "7z");
        let draw = v_high_dora.my_draw.unwrap();
        v_high_dora.legal_actions.push(Action::Riichi(draw));
        v_high_dora.dora_indicators = vec![pool.one("4p")]; // 5p x3 = 3 dora >= 2
        assert_eq!(choose(&v_high_dora, &defense), Action::Discard(draw));

        // Same hand with 0 dora and 8 waits -> Defense declares riichi.
        let mut pool = Pool::default();
        let mut v_no_dora = turn_view(&mut pool, 0, "234m456p678s34s55p", "7z");
        let draw = v_no_dora.my_draw.unwrap();
        v_no_dora.legal_actions.push(Action::Riichi(draw));
        assert_eq!(choose(&v_no_dora, &defense), Action::Riichi(draw));

        // 2. Bad wait (4-wait kanchan 8s) WITH non-riichi yaku (Haku 555z) -> stays damaten.
        let mut pool = Pool::default();
        let mut v_bad_yaku = turn_view(&mut pool, 0, "123m456p79s555z22m", "4z");
        let draw = v_bad_yaku.my_draw.unwrap();
        v_bad_yaku.legal_actions.push(Action::Riichi(draw));
        assert_eq!(choose(&v_bad_yaku, &defense), Action::Discard(draw));

        // 3. Bad wait (4-wait kanchan 8s) WITHOUT non-riichi yaku (even with 3 dora!) -> declares riichi.
        let mut pool = Pool::default();
        let mut v_bad_no_yaku = turn_view(&mut pool, 0, "123m456p79s111m22z", "4z");
        let draw = v_bad_no_yaku.my_draw.unwrap();
        v_bad_no_yaku.legal_actions.push(Action::Riichi(draw));
        v_bad_no_yaku.dora_indicators = vec![pool.one("9m")]; // 1m x3 = 3 dora >= 2
        assert_eq!(choose(&v_bad_no_yaku, &defense), Action::Riichi(draw));
    }

    #[test]
    fn all_last_lead_damaten_and_fourth_desperation_push() {
        let balanced = BotProfile::human_balanced();
        // All Last 1st place with yaku -> damaten.
        let mut pool = Pool::default();
        let mut v_lead = turn_view(&mut pool, 0, "234m456p678s34s55p", "7z");
        let draw = v_lead.my_draw.unwrap();
        v_lead.legal_actions.push(Action::Riichi(draw));
        v_lead.round = (TileKind(28), 4);
        v_lead.scores = [40_000_000, 25_000_000, 20_000_000, 15_000_000];
        assert_eq!(choose(&v_lead, &balanced), Action::Discard(draw));

        // All Last 1st place WITHOUT yaku -> still declares riichi.
        let mut pool = Pool::default();
        let mut v_lead_no_yaku = turn_view(&mut pool, 0, "123m456p78s111m22z", "4z");
        let draw = v_lead_no_yaku.my_draw.unwrap();
        v_lead_no_yaku.legal_actions.push(Action::Riichi(draw));
        v_lead_no_yaku.round = (TileKind(28), 4);
        v_lead_no_yaku.scores = [40_000_000, 25_000_000, 20_000_000, 15_000_000];
        assert_eq!(choose(&v_lead_no_yaku, &balanced), Action::Riichi(draw));

        // Defense in All Last 4th place pushes 1-shanten against opponent riichi.
        let defense = BotProfile::human_defense();
        let mut pool = Pool::default();
        let mut v_4th = turn_view(&mut pool, 3, "123m456p78s23p44z5s", "9m");
        v_4th.riichi[0] = true;
        // 1m is genbutsu against seat 0, 9m is dangerous; discarding 1m breaks 1-shanten.
        v_4th.rivers[0] = pool.take("1m").into_iter().map(river_tile).collect();
        v_4th.round = (TileKind(28), 4);
        v_4th.scores = [35_000_000, 25_000_000, 25_000_000, 15_000_000];
        assert_eq!(kind_of(choose(&v_4th, &defense)), k("9m"));
        // Outside All Last, Defense folds with genbutsu 1m.
        v_4th.round = (TileKind(27), 1);
        assert_eq!(kind_of(choose(&v_4th, &defense)), k("1m"));

        // Speed pushes 1-shanten against 1 riichi, but folds against 2 riichi (extreme threat).
        let speed = BotProfile::human_speed();
        let mut pool = Pool::default();
        let mut v_speed = turn_view(&mut pool, 0, "123m456p78s23p44z5s", "9m");
        v_speed.riichi[1] = true;
        v_speed.rivers[1] = pool.take("1m").into_iter().map(river_tile).collect();
        assert_eq!(kind_of(choose(&v_speed, &speed)), k("9m"));
        v_speed.riichi[2] = true;
        v_speed.rivers[2] = pool.take("1m").into_iter().map(river_tile).collect();
        assert_eq!(kind_of(choose(&v_speed, &speed)), k("1m"));
    }

    #[test]
    fn always_legal_20_games_human() {
        let profiles = [
            BotProfile::human_for_seat(0),
            BotProfile::human_for_seat(1),
            BotProfile::human_for_seat(2),
            BotProfile::human_for_seat(3),
        ];
        let refs = [&profiles[0], &profiles[1], &profiles[2], &profiles[3]];
        for seed in 1..=20 {
            play_game(seed, refs, true);
        }
    }
}
