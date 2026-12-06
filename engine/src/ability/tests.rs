//! Core behaviour of SP, limits, seals and dummy abilities.
//! Dummy apostles exist only in test builds (`registry`).

use super::*;
use crate::ability::state::FLAG_ADD_HAN;
use crate::action::{Action, ActionError};
use crate::event::Event;
use crate::game::Game;
use crate::rules::{GameLength, Rules, consts};
use crate::seed::{STREAM_WALL, round_rng};
use crate::tile::{Seat, TileId, TileKind};
use crate::wall::Wall;
use proptest::prelude::*;

fn rules_on() -> Rules {
    Rules {
        abilities: true,
        length: GameLength::Hanchan,
        ..Rules::default()
    }
}

fn seat_apostle(name: &str) -> SeatApostle {
    SeatApostle {
        apostle: name.to_string(),
        personality: Personality::Pure,
    }
}

fn game_with(names: [Option<&str>; 4]) -> Game {
    let apostles = std::array::from_fn(|i| names[i].map(seat_apostle));
    Game::new_with_apostles(rules_on(), 7.into(), apostles)
}

fn discard_or_pass(g: &Game) -> (Seat, Action) {
    (0..4u8)
        .map(Seat)
        .find_map(|s| {
            g.legal_actions(s)
                .into_iter()
                .find(|a| matches!(a, Action::Discard(_) | Action::Pass))
                .map(|a| (s, a))
        })
        .expect("a discard or a pass")
}

fn drive_until<F: FnMut(&Game) -> bool>(g: &mut Game, mut done: F) {
    for _ in 0..20_000 {
        if g.result().is_some() {
            break;
        }
        if done(g) {
            return;
        }
        let (seat, action) = discard_or_pass(g);
        g.apply(seat, action).expect("discard or pass");
        g.start_next_round();
    }
}

fn use_action(g: &Game, seat: Seat) -> Option<Action> {
    g.legal_actions(seat)
        .into_iter()
        .find(|a| matches!(a, Action::UseAbility { .. }))
}

#[test]
fn use_spends_sp_and_limit() {
    let mut g = game_with([Some("test-active"), None, None, None]);
    let before = g.view(Seat(0)).sp[0];
    assert!(before < 100);
    let refused = g.apply(
        Seat(0),
        Action::UseAbility {
            target: None,
            choice: None,
        },
    );
    assert_eq!(refused, Err(ActionError::Illegal));
    assert_eq!(
        g.view(Seat(0)).sp[0],
        before,
        "a refused ability spends nothing"
    );

    drive_until(&mut g, |g| use_action(g, Seat(0)).is_some());
    assert_eq!(g.view(Seat(0)).sp[0], 100);
    assert_eq!(g.view(Seat(0)).uses_left[0], Some(1));
    let ev = g
        .apply(
            Seat(0),
            Action::UseAbility {
                target: None,
                choice: None,
            },
        )
        .expect("the offered ability is legal");
    assert!(ev.iter().any(|e| matches!(
        e,
        Event::AbilityUsed {
            seat: Seat(0),
            target: None,
            ..
        }
    )));
    match ev.iter().find(|e| matches!(e, Event::AbilityUsed { .. })) {
        Some(Event::AbilityUsed {
            apostle, ability, ..
        }) => {
            assert_eq!(apostle, "test-active");
            assert_eq!(ability, "test-active");
        }
        _ => panic!("missing AbilityUsed"),
    }
    assert_eq!(g.view(Seat(0)).sp[0], 0);
    assert_eq!(g.view(Seat(0)).uses_left[0], Some(0));
}

#[test]
fn limit_reached_not_offered() {
    let mut g = game_with([Some("test-active"), None, None, None]);
    drive_until(&mut g, |g| use_action(g, Seat(0)).is_some());
    g.apply(
        Seat(0),
        Action::UseAbility {
            target: None,
            choice: None,
        },
    )
    .unwrap();
    drive_until(&mut g, |g| g.view(Seat(0)).sp[0] >= 100);
    assert_eq!(g.view(Seat(0)).sp[0], 100);
    assert_eq!(g.view(Seat(0)).uses_left[0], Some(0));
    assert!(
        use_action(&g, Seat(0)).is_none(),
        "a spent limit is not offered even at full SP"
    );
}

#[test]
fn sealed_seat_no_fire_no_offer() {
    let mut g = game_with([
        Some("test-seal"),
        Some("test-active"),
        Some("test-reactive"),
        None,
    ]);
    drive_until(&mut g, |g| use_action(g, Seat(0)).is_some());
    let ev = g
        .apply(
            Seat(0),
            Action::UseAbility {
                target: None,
                choice: None,
            },
        )
        .unwrap();
    assert!(
        ev.iter()
            .any(|e| matches!(e, Event::AbilityUsed { seat: Seat(0), .. }))
    );
    let effects = g.view(Seat(0)).effects;
    assert!(effects.iter().any(|e| matches!(
        e,
        VisibleEffect::Sealed {
            seat: Seat(1),
            draws: 12
        }
    )));
    assert!(effects.iter().any(|e| matches!(
        e,
        VisibleEffect::Sealed {
            seat: Seat(2),
            draws: 12
        }
    )));

    let mut guarded = 0u8;
    for _ in 0..20_000 {
        if guarded >= 10 || g.result().is_some() {
            break;
        }
        if g.round.turn_seat() == Some(Seat(1)) && g.view(Seat(1)).sp[1] >= 100 {
            assert!(
                use_action(&g, Seat(1)).is_none(),
                "a sealed seat is not offered UseAbility"
            );
        }
        let (seat, action) = discard_or_pass(&g);
        let ev = g.apply(seat, action).unwrap();
        if ev
            .iter()
            .any(|e| matches!(e, Event::Drew { seat: Seat(2), .. }))
        {
            guarded += 1;
        }
        assert!(
            !ev.iter()
                .any(|e| matches!(e, Event::AbilityUsed { seat: Seat(2), .. })),
            "a sealed seat's reactive ability fired"
        );
        g.start_next_round();
    }
    assert!(guarded >= 10, "the sealed seat did not draw 10 times");
    assert_eq!(
        g.view(Seat(2)).sp[2],
        100,
        "sealed draws still fill SP and do not spend it"
    );
}

#[test]
fn sp_uses_and_seal_carry() {
    let rules = rules_on();
    let apostles = std::array::from_fn(|_| None);
    let mut ability = [AbilityState::default(); 4];
    ability[1].sp = 40;
    ability[1].uses_left = Some(2);
    ability[1].sealed_draws = 3;
    ability[1].round_flags = FLAG_ADD_HAN;
    let wall = Wall::shuffled(&mut round_rng(&7.into(), STREAM_WALL, 0));
    let (round, _) = crate::round::Round::new(
        rules,
        wall,
        Seat(0),
        TileKind(27),
        0,
        [consts::START_SCORE; 4],
        0,
        &apostles,
        ability,
        &7.into(),
        0,
    );
    assert_eq!(round.ability_sp()[1], 40);
    assert_eq!(round.ability_uses()[1], Some(2));
    assert_eq!(round.carried_ability()[1].sealed_draws, 3);
    assert_eq!(round.carried_ability()[1].round_flags, 0);
    assert_eq!(round.carried_ability()[1].sp, 40);
}

fn play_dummy(game_seed: u64, choice_seed: u64, length: GameLength) {
    let rules = Rules {
        abilities: true,
        length,
        ..Rules::default()
    };
    let apostles = std::array::from_fn(|_| Some(seat_apostle("test-reactive")));
    let mut game = Game::new_with_apostles(rules, game_seed.into(), apostles);
    let mut choices = choice_seed;
    for _ in 0..20_000 {
        if game.result().is_some() {
            break;
        }
        let options: Vec<(Seat, Action)> = (0..4u8)
            .flat_map(|s| {
                game.legal_actions(Seat(s))
                    .into_iter()
                    .map(move |a| (Seat(s), a))
            })
            .collect();
        assert!(!options.is_empty(), "stuck with no legal action");
        choices = choices.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = choices;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        let pick = ((z ^ (z >> 31)) % options.len() as u64) as usize;
        let (seat, action) = options[pick];
        game.apply(seat, action)
            .unwrap_or_else(|e| panic!("{action:?} by {seat:?} refused: {e:?}"));
        assert_eq!(
            game.scores().iter().sum::<i128>() + game.deposits(),
            consts::TOTAL_POINTS
        );
        for sp in game.view(Seat(0)).sp {
            assert!(sp <= rules.ability.sp_max);
        }
        game.start_next_round();
    }
    let result = game
        .result()
        .expect("dummy abilities still finish the game");
    assert_eq!(
        result.final_scores.iter().sum::<i128>(),
        consts::TOTAL_POINTS
    );
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(40))]

    #[test]
    fn random_play_with_dummy_abilities(seed in any::<u64>(), choice in any::<u64>()) {
        let length = if seed % 2 == 0 { GameLength::Hanchan } else { GameLength::Tonpuu };
        play_dummy(seed, choice, length);
    }
}

fn hand_ids(notation: &str) -> Vec<TileId> {
    let c = crate::hand::counts_from_notation(notation);
    let mut out = Vec::new();
    for (k, &n) in c.iter().enumerate() {
        for i in 0..n {
            out.push(TileId(k as u8 * 4 + 1 + i));
        }
    }
    out
}

fn base_ctx() -> AbilityCtx {
    AbilityCtx {
        seat: Seat(0),
        dealer: Seat(0),
        hand: Vec::new(),
        melds: Vec::new(),
        draws: 1,
        rinshan: false,
        tile: None,
        from: None,
        sp: 100,
        uses_left: Some(1),
        sealed_draws: 0,
        round_flags: 0,
        wall_remaining: 40,
        calls: 0,
        rank: 2,
        river: Vec::new(),
        live_back: None,
        scores: [25_000_000; 4],
        first_dealer: Seat(0),
        riichi: [false; 4],
        open_of: [0; 4],
        dora_kinds: Vec::new(),
        dora_discarded: 0,
        draws_since_riichi: None,
        discards_after_riichi: None,
        riichi_count: 0,
        first_riichi: None,
        mark: None,
        tenpai: false,
        call: None,
        called_from: None,
        snap: None,
        winner: None,
        declaring_riichi: false,
        hidden_riichi: false,
        stacks: 0,
        medals: 0,
        dora_drawn: 0,
        own_wins: 0,
        pending_angry: None,
        han_down: 0,
        sp_of: [50; 4],
        immune: [false; 4],
        honey: [0; 4],
        apostles: [None, None, None, None],
        wall_front: vec![TileId(0), TileId(4), TileId(8), TileId(12)],
        dead_rinshan: Vec::new(),
        next_indicator: None,
        pond: 0,
        calls_from: [0; 4],
        indicators: Vec::new(),
        fetched: None,
        silver_kinds: Vec::new(),
        river_total: 0,
    }
}

fn base_snap() -> hooks::ScoreSnap {
    hooks::ScoreSnap {
        yaku: Vec::new(),
        menzen: true,
        tsumo: false,
        wait: None,
        waits: 1,
        dora: 0,
        red: 0,
        ura: 0,
        kotsu: 0,
        shuntsu: 0,
        bodies: Vec::new(),
        tiles: Vec::new(),
        unseen_waits: 4,
        first_round: false,
        payer: Some(Seat(1)),
        payer_score: 25_000_000,
        payer_rank: 2,
        payer_open: false,
        payer_riichi: false,
        declare_tile: false,
        chase: false,
        best_payer_score: 25_000_000,
        calls_from_payer: 0,
        prior_win_copies: 0,
        hand_dora: 0,
    }
}

#[test]
fn balance_pass1_nerfs_jade_ui_memory_and_jubi() {
    let jade = implementation("제이드").unwrap();
    let mut ctx = base_ctx();
    ctx.tile = Some(TileId(19 * 4)); // 2s (green)
    assert_eq!(
        jade.accrue(hooks::Hook::Draw, &ctx),
        vec![Effect::GainStack {
            cap: 2,
            persist: false
        }]
    );

    let ui = implementation("우이(기억)").unwrap();
    let mut ctx = base_ctx();
    ctx.hand = hand_ids("123456m123p12s1z");
    ctx.tile = Some(TileId(6 * 4)); // 7m
    ctx.dead_rinshan = vec![TileId(7 * 4)]; // 8m
    ctx.wall_front = vec![TileId(0), TileId(4), TileId(8), TileId(108)]; // next draw is 1z
    assert_eq!(
        ui.accrue(hooks::Hook::Draw, &ctx),
        vec![Effect::GainStack {
            cap: 1,
            persist: false
        }]
    );
    ctx.stacks = 1;
    assert!(ui.accrue(hooks::Hook::Draw, &ctx).is_empty());
    ctx.pond = 1;
    assert!(ui.accrue(hooks::Hook::Draw, &ctx).is_empty());
    assert!(ui.active_option(&ctx).is_some());
    ctx.stacks = 0;
    assert_eq!(
        ui.accrue(hooks::Hook::Draw, &ctx),
        vec![Effect::GainStack {
            cap: 1,
            persist: false
        }]
    );
    ctx.stacks = 1;
    ctx.pond = 2;
    assert!(ui.accrue(hooks::Hook::Draw, &ctx).is_empty());
    assert!(ui.active_option(&ctx).is_none());

    let jubi = implementation("쥬비").unwrap();
    let mut ctx = base_ctx();
    ctx.stacks = 3;
    assert_eq!(jubi.on_score(&ctx), vec![Effect::AddHan(2)]);
}

#[test]
fn balance_pass1_low_activation_buffs() {
    let uros = implementation("우로스").unwrap();
    let mut ctx = base_ctx();
    ctx.call = Some(hooks::CallKind::Pon);
    assert_eq!(
        uros.accrue(hooks::Hook::Call, &ctx),
        vec![Effect::GainStack {
            cap: 2,
            persist: false
        }]
    );
    ctx.stacks = 1;
    assert!(uros.active_option(&ctx).is_none());
    ctx.stacks = 2;
    assert!(uros.active_option(&ctx).is_some());
    assert_eq!(
        uros.on_use(&ctx, None, None),
        vec![Effect::ProtectDiscards { draws: 3 }, Effect::AddHan(2)]
    );

    let snoki = implementation("스노키").unwrap();
    let mut ctx = base_ctx();
    ctx.open_of = [0, 1, 0, 0];
    ctx.snap = Some(base_snap());
    assert!(snoki.on_score(&ctx).is_empty());
    ctx.open_of = [0, 1, 1, 0];
    assert_eq!(snoki.on_score(&ctx), vec![Effect::AddHan(3)]);

    let nicole = implementation("니콜").unwrap();
    let mut ctx = base_ctx();
    let mut snap = base_snap();
    snap.yaku = vec![(crate::yaku::Yaku::Honitsu, 2)];
    snap.bodies = vec![hooks::ScoreBody {
        kind: TileKind(27),
        shuntsu: false,
        kan: false,
    }];
    ctx.snap = Some(snap.clone());
    assert_eq!(nicole.on_score(&ctx), vec![Effect::AddHan(3)]);
    snap.yaku = vec![(crate::yaku::Yaku::Chinitsu, 5)];
    snap.bodies.clear();
    ctx.snap = Some(snap);
    assert_eq!(nicole.on_score(&ctx), vec![Effect::AddHan(3)]);

    let open_pon = crate::hand::Meld::Pon {
        tiles: [TileId(0), TileId(1), TileId(2)],
        called: TileId(0),
        from: Seat(1),
    };
    for name in ["바나", "베니"] {
        let ab = implementation(name).unwrap();
        let mut ctx = base_ctx();
        assert!(ab.on_deal_in(&ctx).is_empty());
        ctx.melds = vec![open_pon];
        assert_eq!(ab.on_deal_in(&ctx), vec![Effect::ReducePaymentHan(2)]);
    }

    let murphy = implementation("머피").unwrap();
    let mut ctx = base_ctx();
    let me = ctx.seat.0 as usize;
    let winner = Seat((ctx.seat.0 + 1) % 4);
    ctx.winner = Some(winner);
    assert!(murphy.on_deal_in(&ctx).is_empty());
    ctx.riichi[winner.0 as usize] = true;
    assert_eq!(murphy.on_deal_in(&ctx), vec![Effect::ReducePaymentHan(2)]);
    ctx.riichi[me] = true;
    assert!(murphy.on_deal_in(&ctx).is_empty());

    let kanta = implementation("칸타").unwrap();
    let mut ctx = base_ctx();
    let mut snap = base_snap();
    snap.yaku = vec![(crate::yaku::Yaku::Ittsu, 2)];
    ctx.snap = Some(snap);
    assert_eq!(kanta.on_score(&ctx), vec![Effect::AddHan(3)]);

    let eshur = implementation("에슈르").unwrap();
    let mut ctx = base_ctx();
    let mut snap = base_snap();
    snap.kotsu = 2;
    ctx.snap = Some(snap.clone());
    assert_eq!(eshur.on_score(&ctx), vec![Effect::AddHan(1)]);
    snap.kotsu = 3;
    ctx.snap = Some(snap);
    assert_eq!(eshur.on_score(&ctx), vec![Effect::AddHan(2)]);

    let mute = implementation("뮤트").unwrap();
    let mut ctx = base_ctx();
    ctx.scores = [20_000_000, 30_000_000, 25_000_000, 25_000_000];
    ctx.hand = hand_ids("12345678m12p123z");
    assert!(mute.active_option(&ctx).is_some());
    assert_eq!(
        mute.on_use(&ctx, Some(Seat(1)), None),
        vec![Effect::Seal {
            seat: Seat(1),
            draws: 4
        }]
    );

    let rim = implementation("림(혼돈)").unwrap();
    let mut ctx = base_ctx();
    assert_eq!(
        rim.on_use(&ctx, None, None),
        vec![
            Effect::FuritenAgainstLeader,
            Effect::ArmScore { mark: None }
        ]
    );
    let mut snap = base_snap();
    snap.payer_rank = 1;
    ctx.snap = Some(snap);
    assert_eq!(rim.on_score(&ctx), vec![Effect::AddHan(1)]);
}

#[test]
fn balance_pass1_zero_activation_relaxations() {
    let mut ctx = base_ctx();
    ctx.hand = hand_ids("1234567m12p123z"); // 7m -> below 8
    assert!(
        implementation("라이카")
            .unwrap()
            .active_option(&ctx)
            .is_none()
    );
    assert!(
        implementation("시저")
            .unwrap()
            .active_option(&ctx)
            .is_none()
    );
    assert!(
        implementation("빅우드")
            .unwrap()
            .on_deal_in(&ctx)
            .is_empty()
    );

    ctx.hand = hand_ids("12345678m12p12z"); // 8m + mixed 2p -> relaxed!
    assert!(
        implementation("라이카")
            .unwrap()
            .active_option(&ctx)
            .is_some()
    );
    assert!(
        implementation("시저")
            .unwrap()
            .active_option(&ctx)
            .is_some()
    );
    assert_eq!(
        implementation("빅우드").unwrap().on_deal_in(&ctx),
        vec![Effect::ReducePaymentHan(1)]
    );

    let sari = implementation("사리").unwrap();
    let mut ctx = base_ctx();
    ctx.snap = Some(base_snap());
    ctx.draws = 4;
    assert_eq!(sari.on_score(&ctx), vec![Effect::AddHan(2)]);
    ctx.draws = 5;
    assert!(sari.on_score(&ctx).is_empty());

    let anette = implementation("아네트").unwrap();
    assert_eq!(
        meta::by_name("아네트").unwrap().activation_kind(),
        meta::ActivationKind::Active
    );
    let mut ctx = base_ctx();
    ctx.draws = 1;
    assert!(anette.active_option(&ctx).is_none());
    ctx.draws = 6;
    let opt = anette.active_option(&ctx).unwrap();
    assert_eq!(opt.targets, vec![Seat(1), Seat(2), Seat(3)]);
    assert_eq!(
        anette.on_use(&ctx, Some(Seat(2)), None),
        vec![Effect::Nominate { seat: Seat(2) }]
    );
    ctx.draws = 7;
    assert!(anette.active_option(&ctx).is_none());

    let asana = implementation("아사나").unwrap();
    let mut ctx = base_ctx();
    let mut snap = base_snap();
    snap.tsumo = true;
    ctx.snap = Some(snap);
    assert_eq!(asana.on_score(&ctx), vec![Effect::AddHan(2)]);
    ctx.riichi[0] = true;
    assert!(asana.on_score(&ctx).is_empty());

    let hailey = implementation("헤일리").unwrap();
    let mut ctx = base_ctx();
    let mut snap = base_snap();
    snap.tsumo = true;
    snap.yaku = vec![(crate::yaku::Yaku::MenzenTsumo, 1)];
    ctx.snap = Some(snap);
    assert_eq!(
        hailey.on_score(&ctx),
        vec![Effect::ReplaceYakuHan(crate::yaku::Yaku::MenzenTsumo, 4)]
    );
}

#[test]
fn balance_pass2_adjustments() {
    // 아르코: < START_SCORE ron or tsumo when self < START_SCORE.
    let arco = implementation("아르코").unwrap();
    let mut ctx = base_ctx();
    let mut snap = base_snap();
    snap.yaku = vec![(crate::yaku::Yaku::Honitsu, 2)];
    snap.payer_score = crate::rules::consts::START_SCORE - 1;
    ctx.snap = Some(snap.clone());
    assert_eq!(arco.on_score(&ctx), vec![Effect::AddHan(2)]);
    snap.tsumo = true;
    ctx.scores[0] = crate::rules::consts::START_SCORE - 1;
    ctx.snap = Some(snap.clone());
    assert_eq!(arco.on_score(&ctx), vec![Effect::AddHan(2)]);
    ctx.scores[0] = crate::rules::consts::START_SCORE;
    assert!(arco.on_score(&ctx).is_empty());

    // 롤렛: hidden riichi arms +1 han on win.
    let roulette = implementation("롤렛").unwrap();
    let mut ctx = base_ctx();
    ctx.tenpai = true;
    assert_eq!(
        roulette.on_discard(&ctx),
        vec![Effect::HiddenRiichi, Effect::ArmScore { mark: None }]
    );
    ctx.hidden_riichi = true;
    ctx.snap = Some(base_snap());
    assert_eq!(roulette.on_score(&ctx), vec![Effect::AddHan(1)]);

    // 파트라: ron off riichi gives +2, +3 with body yaku.
    let patra = implementation("파트라").unwrap();
    let mut ctx = base_ctx();
    let mut snap = base_snap();
    snap.payer_riichi = true;
    snap.yaku = vec![(crate::yaku::Yaku::Tanyao, 1)];
    ctx.snap = Some(snap.clone());
    assert_eq!(patra.on_score(&ctx), vec![Effect::AddHan(2)]);
    snap.yaku = vec![(crate::yaku::Yaku::Pinfu, 1)];
    ctx.snap = Some(snap);
    assert_eq!(patra.on_score(&ctx), vec![Effect::AddHan(3)]);

    // 리온: open melds count on both ron and tsumo, independent of payer.
    let rion = implementation("리온").unwrap();
    let mut ctx = base_ctx();
    ctx.melds = vec![crate::hand::Meld::Pon {
        tiles: [TileId(0), TileId(1), TileId(2)],
        called: TileId(0),
        from: Seat(2),
    }];
    let mut snap = base_snap();
    snap.tsumo = true;
    ctx.snap = Some(snap);
    assert_eq!(rion.on_score(&ctx), vec![Effect::AddHan(1)]);

    // 에피카: 4 draws; 코미: +3 han.
    let epica = implementation("에피카").unwrap();
    let mut ctx = base_ctx();
    ctx.calls = 3;
    assert_eq!(
        epica.on_call(&ctx),
        vec![Effect::Odds {
            goal: hooks::OddsGoal::Waits,
            draws: 4,
            drawer: None,
        }]
    );
    let komi = implementation("코미").unwrap();
    assert_eq!(komi.on_call(&ctx), vec![Effect::AddHan(3)]);
}
