// v2 (passive/active) abilities of the 21 pilot apostles. Helpers first; the per-apostle tests
// follow in this file and in `v2_passive_tests.rs`, `v2_active_tests.rs`.

use crate::rules::AbilityVersion;

/// A v2 round: seat 0 is dealer, all seats count as past their first draw (no tenhou,
/// chiihou or renhou), nothing is dora. `setup` runs after the apostles are armed and before the
/// dealer draws `live[0]`.
fn v2_round(
    hands: [&str; 4],
    live: &str,
    dealer: u8,
    names: [Option<&str>; 4],
    sp: u8,
    setup: impl FnOnce(&mut Round, &mut Alloc),
) -> (Round, Alloc) {
    let (mut r, mut a) = prepared(hands, live, dealer);
    no_dora(&mut r);
    r.rules.ability_version = AbilityVersion::V2;
    r.test_arm(names, sp);
    for s in 0..4 {
        r.draws[s] = 2;
    }
    setup(&mut r, &mut a);
    r.start_draw(Seat(dealer));
    (r, a)
}

/// Han of seat 0's tsumo on `live[0]` (seat 0 is dealer). `name` is seat 0's apostle.
fn tsumo_han(
    hand: &str,
    live: &str,
    name: Option<&str>,
    setup: impl FnOnce(&mut Round, &mut Alloc),
) -> u32 {
    let (mut r, _) = v2_round([hand, IDLE, IDLE, IDLE], live, 0, [name, None, None, None], 0, setup);
    let ev = act(&mut r, 0, Action::Tsumo);
    expect_win(&ev).1.han
}

/// Han of seat 0's ron on the tile seat 1 (dealer) discards: `live[0]`.
fn ron_han(
    hand: &str,
    live: &str,
    name: Option<&str>,
    setup: impl FnOnce(&mut Round, &mut Alloc),
) -> u32 {
    let (mut r, _) = v2_round([hand, IDLE, IDLE, IDLE], live, 1, [name, None, None, None], 0, setup);
    let d = drawn(&r);
    act(&mut r, 1, Action::Discard(d));
    let ev = act(&mut r, 0, Action::Ron);
    expect_win(&ev).1.han
}

/// Seat 0 with a full gauge, hand of 14 (dealer draws `live[0]`), nothing else armed.
fn v2_turn(hand: &str, live: &str, name: &str) -> (Round, Alloc) {
    v2_round([hand, IDLE, IDLE, IDLE], live, 0, [Some(name), None, None, None], 100, |_, _| {})
}

fn use_actions_of(r: &Round, seat: u8) -> Vec<Action> {
    r.legal_actions(Seat(seat))
        .into_iter()
        .filter(|a| matches!(a, Action::UseAbility { .. }))
        .collect()
}

const USE: Action = Action::UseAbility {
    target: None,
    choice: None,
};

#[test]
fn v2_pilot_seats_only_when_rules_select_v2() {
    let (mut r, _) = prepared([IDLE, IDLE, IDLE, IDLE], "1m", 0);
    r.test_arm([Some("클로에"), Some("슈팡"), None, None], 0);
    assert_eq!(r.v2, [false; 4], "default rules keep v1");
    r.rules.ability_version = AbilityVersion::V2;
    r.test_arm([Some("클로에"), Some("슈팡"), None, None], 0);
    assert_eq!(r.v2, [true, false, false, false], "only pilot apostles switch");
}

#[test]
fn v2_pilot_uses_follow_the_table() {
    let mut r = prepared([IDLE, IDLE, IDLE, IDLE], "1m", 0).0;
    r.rules.ability_version = AbilityVersion::V2;
    r.test_arm([Some("우이(기억)"), Some("시온 더 다크불릿"), Some("실비아"), Some("클로에")], 0);
    assert_eq!(
        [r.ability[0].uses_left, r.ability[1].uses_left, r.ability[2].uses_left, r.ability[3].uses_left],
        [Some(3), Some(3), Some(2), Some(1)]
    );
}

// ---- 클로에 ----

#[test]
fn chloe_passive_three_shuntsu_adds_one_han() {
    let met = |n| tsumo_han("123m456m789p23p55s", "1p", n, |_, _| {});
    assert_eq!(met(Some("클로에")) - met(None), 1);
    let not = |n| tsumo_han("111m444m777p23p55s", "1p", n, |_, _| {});
    assert_eq!(not(Some("클로에")) - not(None), 0);
}

#[test]
fn chloe_active_boosts_five_draws_and_costs_sp() {
    let (mut r, _) = v2_turn("147m147p147s1234z", "2m3m4m5m", "클로에");
    assert!(has(&r, 0, USE));
    let ev = act(&mut r, 0, USE);
    assert!(ability_fired(&ev, Seat(0), "클로에"));
    assert_eq!((r.ability[0].sp, r.ability[0].uses_left), (0, Some(0)));
    assert_eq!(r.mods.odds[0][0].left, 5);
    assert!(!has(&r, 0, USE), "no SP, no second use");
}

#[test]
fn chloe_active_without_sp_is_not_offered() {
    let (r, _) = v2_round(["147m147p147s1234z", IDLE, IDLE, IDLE], "2m", 0, [Some("클로에"), None, None, None], 50, |_, _| {});
    assert!(!has(&r, 0, USE));
}

#[test]
fn v2_games_are_deterministic() {
    use crate::ability::{Personality, SeatApostle};
    use crate::game::Game;
    let play = || {
        let apostles = std::array::from_fn(|i| {
            Some(SeatApostle {
                apostle: crate::ability::v2::PILOT[(i * 5 + 3) % 21].to_owned(),
                personality: Personality::Pure,
            })
        });
        let rules = Rules {
            abilities: true,
            ability_version: AbilityVersion::V2,
            ..Rules::default()
        };
        let mut g = Game::new_with_apostles(rules, 11.into(), apostles);
        let mut log = Vec::new();
        for step in 0..30_000usize {
            if g.result().is_some() {
                break;
            }
            let seat = (0..4u8).map(Seat).find(|s| !g.legal_actions(*s).is_empty()).unwrap();
            let acts = g.legal_actions(seat);
            // Prefer abilities so the v2 paths run; otherwise a deterministic pick.
            let a = acts
                .iter()
                .copied()
                .find(|a| matches!(a, Action::UseAbility { .. } | Action::RiichiAbility(_)))
                .unwrap_or(acts[step % acts.len()]);
            log.push(format!("{:?}", g.apply(seat, a).unwrap()));
            g.start_next_round();
        }
        log
    };
    assert_eq!(play(), play());
}
