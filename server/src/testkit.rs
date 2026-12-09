use crate::{
    apostle::SeatApostle,
    config::TimerConfig,
    db::{
        Db,
        match_records::{RecordFilter, StoredRecord},
    },
    play::Play,
    profile::aggregate,
    rooms::{AuthUser, Rooms, Session},
};
use bot::{BotProfile, choose};
use engine::{
    action::Action, event::Event, rules::GameLength, seed::GameSeed, tile::Seat, view::PlayerView,
};
use protocol::{ClientMsg, ServerMsg};
use std::{
    sync::{Arc, Mutex},
    time::Duration,
};
use tokio::sync::mpsc;

pub(crate) struct Peer {
    pub session: Session,
    pub rx: mpsc::Receiver<ServerMsg>,
}
impl Peer {
    pub fn new(rooms: &Rooms) -> Self {
        let (session, rx) = Session::new(rooms.clone());
        Self { session, rx }
    }
    pub async fn next(&mut self) -> ServerMsg {
        tokio::time::timeout(Duration::from_secs(3), self.rx.recv())
            .await
            .expect("room should reply")
            .expect("room should remain alive")
    }
    pub async fn update(&mut self) -> (PlayerView, Vec<Event>) {
        loop {
            match self.next().await {
                ServerMsg::Update { view, events, .. } => return (view, events),
                ServerMsg::Error { code, .. } => panic!("unexpected error: {code:?}"),
                _ => {}
            }
        }
    }
}

pub(crate) async fn lobby(rooms: &Rooms, humans: usize) -> (Vec<Peer>, String) {
    let mut host = Peer::new(rooms);
    host.session
        .send(ClientMsg::CreateRoom {
            settings: None,
            nickname: "host".into(),
            length: GameLength::Tonpuu,
            public: false,
            apostle: Some(protocol::ApostleChoice {
                apostle: "클로에".into(),
                personality: None,
            }),
        })
        .await;
    let ServerMsg::Joined { code, .. } = host.next().await else {
        panic!("joined")
    };
    let mut peers = vec![host];
    for _ in 1..humans {
        let mut p = Peer::new(rooms);
        p.session
            .send(ClientMsg::JoinRoom {
                code: code.clone(),
                nickname: "guest".into(),
            })
            .await;
        assert!(matches!(p.next().await, ServerMsg::Joined { .. }));
        p.session
            .send(ClientMsg::ChooseApostle {
                apostle: "클로에".into(),
                personality: None,
            })
            .await;
        peers.push(p);
    }
    (peers, code)
}

#[tokio::test]
async fn simultaneous_responses_serialized() {
    let seed = GameSeed::from(1);
    let rooms = Rooms::with_seed(TimerConfig::default(), seed);
    let (mut peers, _) = lobby(&rooms, 4).await;
    peers[0].session.send(ClientMsg::StartGame).await;
    let mut views = Vec::new();
    for p in &mut peers {
        views.push(p.update().await.0);
    }
    let apostles: [SeatApostle; 4] = std::array::from_fn(|_| SeatApostle {
        name: "클로에".into(),
        personality: protocol::Personality::Mad,
    });
    let play = Play::new_with_dice(
        GameLength::Tonpuu,
        seed,
        apostles,
        true,
        engine::dice::DiceRoll::host_dealer(),
    )
    .unwrap();
    let game = &play.game;
    for (i, view) in views.iter().enumerate() {
        assert_eq!(
            view,
            &game.view(Seat(i as u8)),
            "room must use the injected seed"
        );
    }
    // The engine only asks seats that can actually call/ron; find a real shared window.
    let mut steps = 0;
    let responders = loop {
        let responders: Vec<usize> = views
            .iter()
            .enumerate()
            .filter(|(_, v)| v.legal_actions.contains(&Action::Pass))
            .map(|(i, _)| i)
            .collect();
        if responders.len() >= 2 {
            break responders;
        }
        if views.iter().all(|view| view.legal_actions.is_empty()) {
            for peer in &mut peers {
                peer.session.send(ClientMsg::NextRound).await;
            }
            for (i, peer) in peers.iter_mut().enumerate() {
                views[i] = peer.update().await.0;
            }
            continue;
        }
        let (i, view) = views
            .iter()
            .enumerate()
            .find(|(_, v)| !v.legal_actions.is_empty())
            .expect("game should reach a shared response window");
        let action = choose(view, &BotProfile::standard());
        peers[i].session.send(ClientMsg::Act { action }).await;
        for (i, p) in peers.iter_mut().enumerate() {
            views[i] = p.update().await.0;
        }
        steps += 1;
        assert!(steps < 10_000);
    };
    let first = responders[0];
    let second = responders[1];
    let (left, right) = peers.split_at_mut(second);
    tokio::join!(
        left[first].session.send(ClientMsg::Act {
            action: Action::Pass
        }),
        right[0].session.send(ClientMsg::Act {
            action: Action::Pass
        })
    );
    for (i, p) in peers.iter_mut().enumerate() {
        p.update().await;
        let (view, _) = p.update().await;
        if i == first || i == second {
            assert!(!view.legal_actions.contains(&Action::Pass));
        }
    }
}

async fn timed_room() -> Vec<Peer> {
    let rooms = Rooms::with_seed(TimerConfig::default(), GameSeed::from(1));
    let (mut peers, _) = lobby(&rooms, 4).await;
    peers[0].session.send(ClientMsg::StartGame).await;
    peers
}

#[tokio::test(start_paused = true)]
async fn auto_tsumogiri_after_25s() {
    let mut peers = timed_room().await;
    let host = &mut peers[0];
    let draw = host.update().await.0.my_draw.unwrap();
    tokio::time::advance(Duration::from_millis(24_999)).await;
    tokio::task::yield_now().await;
    assert!(host.rx.try_recv().is_err());
    tokio::time::advance(Duration::from_millis(1)).await;
    assert!(
        host.update()
            .await
            .1
            .iter()
            .any(|e| matches!(e, Event::Discarded {tile, tsumogiri: true, ..} if *tile == draw))
    );
}

#[tokio::test(start_paused = true)]
async fn response_window_auto_pass() {
    let mut peers = timed_room().await;
    let mut views = Vec::new();
    for p in &mut peers {
        views.push(p.update().await.0);
    }
    for _ in 0..100 {
        if let Some(i) = views
            .iter()
            .position(|v| v.legal_actions.contains(&Action::Pass))
        {
            tokio::time::advance(Duration::from_secs(25)).await;
            assert!(
                !peers[i]
                    .update()
                    .await
                    .0
                    .legal_actions
                    .contains(&Action::Pass)
                    || !peers[i]
                        .update()
                        .await
                        .0
                        .legal_actions
                        .contains(&Action::Pass)
            );
            return;
        }
        let i = views
            .iter()
            .position(|v| !v.legal_actions.is_empty())
            .unwrap();
        let action = choose(&views[i], &BotProfile::standard());
        peers[i].session.send(ClientMsg::Act { action }).await;
        for (i, p) in peers.iter_mut().enumerate() {
            views[i] = p.update().await.0;
        }
    }
    panic!("response window");
}

#[tokio::test(start_paused = true)]
async fn reserve_resets_each_round() {
    let mut peers = timed_room().await;
    let mut views = Vec::new();
    for p in &mut peers {
        views.push(p.update().await.0);
    }
    tokio::time::advance(Duration::from_secs(7)).await;
    let mut spent = false;
    for _ in 0..1000 {
        if let Some(i) = views.iter().position(|v| !v.legal_actions.is_empty()) {
            let action = choose(&views[i], &BotProfile::standard());
            peers[i].session.send(ClientMsg::Act { action }).await;
        } else {
            for peer in &mut peers {
                peer.session.send(ClientMsg::NextRound).await;
            }
        }
        let mut reset = false;
        for (i, p) in peers.iter_mut().enumerate() {
            loop {
                if let ServerMsg::Update {
                    view,
                    events,
                    timer,
                } = p.next().await
                {
                    if events.iter().any(|e| matches!(e, Event::Dealt { .. })) {
                        for seat in timer.acting {
                            assert_eq!(timer.reserve_ms_left[seat.0 as usize], 20_000);
                        }
                        reset = true;
                    } else if timer.acting.contains(&Seat(0)) {
                        assert_eq!(timer.reserve_ms_left[0], 18_000);
                        spent = true;
                    }
                    views[i] = view;
                    break;
                }
            }
        }
        if reset {
            assert!(spent);
            return;
        }
    }
    panic!("round did not reset");
}

#[tokio::test(start_paused = true)]
async fn bots_have_no_timer() {
    let rooms = Rooms::with_seed(TimerConfig::default(), GameSeed::from(1));
    let (mut peers, _) = lobby(&rooms, 1).await;
    let host = &mut peers[0];
    host.session.send(ClientMsg::StartGame).await;
    let draw = host.update().await.0.my_draw.unwrap();
    let now = tokio::time::Instant::now();
    host.session
        .send(ClientMsg::Act {
            action: Action::Discard(draw),
        })
        .await;
    for _ in 0..100 {
        let (view, events) = host.update().await;
        if events
            .iter()
            .any(|e| matches!(e, Event::Discarded { seat, .. } if *seat != Seat(0)))
        {
            assert_eq!(tokio::time::Instant::now(), now);
            return;
        }
        if view.legal_actions.contains(&Action::Pass) {
            host.session
                .send(ClientMsg::Act {
                    action: Action::Pass,
                })
                .await;
        }
    }
    panic!("bot did not discard");
}

#[tokio::test(start_paused = true)]
async fn bots_wait_bot_ms_between_actions() {
    let timer = TimerConfig {
        bot_ms: 500,
        ..TimerConfig::default()
    };
    assert_bot_delay(timer, None, 500).await;
}

#[tokio::test(start_paused = true)]
async fn bots_use_the_hosts_room_speed() {
    assert_bot_delay(TimerConfig::default(), Some(protocol::BotSpeed::Fast), 300).await;
    assert_bot_delay(
        TimerConfig::default(),
        Some(protocol::BotSpeed::Normal),
        650,
    )
    .await;
}

async fn assert_bot_delay(timer: TimerConfig, speed: Option<protocol::BotSpeed>, minimum: u64) {
    let rooms = Rooms::with_seed(timer, GameSeed::from(1));
    let (mut peers, _) = lobby(&rooms, 1).await;
    let host = &mut peers[0];
    if speed.is_some() {
        host.session
            .send(ClientMsg::UpdateRoom {
                length: GameLength::Tonpuu,
                public: false,
                settings: protocol::RoomSettings {
                    bot_speed: speed,
                    ..Default::default()
                },
            })
            .await;
    }
    host.session.send(ClientMsg::StartGame).await;
    let draw = host.update().await.0.my_draw.unwrap();
    let start = tokio::time::Instant::now();
    host.session
        .send(ClientMsg::Act {
            action: Action::Discard(draw),
        })
        .await;
    let mut bot_actions = Vec::new();
    for _ in 0..200 {
        let (view, events) = host.update().await;
        if events.iter().any(|e| {
            matches!(e, Event::Discarded { seat, .. } if *seat != Seat(0))
                || matches!(e, Event::Called { seat, .. } if *seat != Seat(0))
        }) {
            bot_actions.push(tokio::time::Instant::now() - start);
            if bot_actions.len() == 2 {
                break;
            }
        }
        if view.legal_actions.contains(&Action::Pass) {
            host.session
                .send(ClientMsg::Act {
                    action: Action::Pass,
                })
                .await;
        }
    }
    assert_eq!(bot_actions.len(), 2, "two bot actions expected");
    assert!(
        bot_actions[0] >= Duration::from_millis(minimum),
        "first bot acted after {:?}",
        bot_actions[0]
    );
    assert!(
        bot_actions[1] - bot_actions[0] >= Duration::from_millis(minimum),
        "second bot acted only {:?} after the first",
        bot_actions[1] - bot_actions[0]
    );
}

#[tokio::test(start_paused = true)]
async fn reconnect_restores_control_and_view() {
    let rooms = Rooms::with_seed(TimerConfig::default(), GameSeed::from(1));
    let mut host = Peer::new(&rooms);
    host.session
        .send(ClientMsg::CreateRoom {
            settings: None,
            nickname: "host".into(),
            length: GameLength::Tonpuu,
            public: false,
            apostle: Some(protocol::ApostleChoice {
                apostle: "클로에".into(),
                personality: None,
            }),
        })
        .await;
    let ServerMsg::Joined { code, token, .. } = host.next().await else {
        panic!("joined")
    };
    let mut other = Peer::new(&rooms);
    other
        .session
        .send(ClientMsg::JoinRoom {
            code: code.clone(),
            nickname: "other".into(),
        })
        .await;
    other.next().await;
    other
        .session
        .send(ClientMsg::ChooseApostle {
            apostle: "클로에".into(),
            personality: None,
        })
        .await;
    host.session.send(ClientMsg::StartGame).await;
    let draw = host.update().await.0.my_draw.unwrap();
    other.update().await;
    drop(host);
    let ServerMsg::Room(info) = other.next().await else {
        panic!("disconnect broadcast")
    };
    assert_eq!(info.seats[0].kind, protocol::SeatKind::Disconnected);
    let (view, events) = other.update().await;
    assert!(!view.rivers[0].is_empty() || events.iter().any(|e| matches!(e, Event::Win { .. })));
    let mut back = Peer::new(&rooms);
    back.session
        .send(ClientMsg::Reconnect { code, token })
        .await;
    let ServerMsg::Room(info) = back.next().await else {
        panic!("reconnect room")
    };
    assert_eq!(info.seats[0].kind, protocol::SeatKind::Human);
    let (view, _) = back.update().await;
    assert_eq!(view.seat, Seat(0));
    assert_ne!(view.my_draw, Some(draw));
}

async fn finish_profile_match(reconnect: bool) -> (u8, Vec<StoredRecord>) {
    let db = Db::open_in_memory([9; 32]).unwrap();
    let id = db
        .find_or_create_user("google", "profile-test", "Player", 0)
        .unwrap();
    let user = AuthUser {
        id,
        nickname: "Player".into(),
    };
    let db = Arc::new(Mutex::new(db));
    // Let the test consume each update before a disconnected seat plays again.
    let timer = TimerConfig {
        bot_ms: 1,
        ..TimerConfig::default()
    };
    let rooms = Rooms::with_seed(timer, 1.into()).with_db(Some(db.clone()));
    // Choose all four apostles explicitly so the seeded match never uses random bot assignments.
    let (mut peers, code) = lobby(&rooms, 3).await;
    let (session, rx) = Session::with_user(rooms.clone(), Some(user.clone()));
    let mut player = Peer { session, rx };
    player
        .session
        .send(ClientMsg::JoinRoom {
            code: code.clone(),
            nickname: "Player".into(),
        })
        .await;
    let ServerMsg::Joined {
        token,
        seat: Seat(3),
        ..
    } = player.next().await
    else {
        panic!("expected logged-in player in seat 3");
    };
    player
        .session
        .send(ClientMsg::ChooseApostle {
            apostle: "클로에".into(),
            personality: None,
        })
        .await;
    peers[0].session.send(ClientMsg::StartGame).await;

    let mut views = Vec::new();
    for peer in &mut peers {
        views.push(peer.update().await.0);
    }
    player.update().await;
    drop(player);
    loop {
        if let ServerMsg::Room(info) = peers[0].next().await
            && info.seats[3].kind == protocol::SeatKind::Disconnected
        {
            break;
        }
    }
    if reconnect {
        let (session, rx) = Session::with_user(rooms, Some(user));
        let mut player = Peer { session, rx };
        player
            .session
            .send(ClientMsg::Reconnect { code, token })
            .await;
        let ServerMsg::Room(info) = player.next().await else {
            panic!("expected reconnected room");
        };
        assert_eq!(info.seats[3].kind, protocol::SeatKind::Human);
        views.push(player.update().await.0);
        peers.push(player);
    }

    let result = 'game: loop {
        if let Some((i, view)) = views
            .iter()
            .enumerate()
            .find(|(_, v)| !v.legal_actions.is_empty())
        {
            let action = choose(view, &BotProfile::standard());
            peers[i].session.send(ClientMsg::Act { action }).await;
        } else {
            for peer in &mut peers {
                peer.session.send(ClientMsg::NextRound).await;
            }
        }
        views.clear();
        for peer in &mut peers {
            loop {
                match peer.next().await {
                    ServerMsg::Update { view, .. } => {
                        views.push(view);
                        break;
                    }
                    ServerMsg::GameOver { result, .. } => break 'game result,
                    ServerMsg::Error { code, .. } => panic!("unexpected error: {code:?}"),
                    _ => {}
                }
            }
        }
    };
    let records = db
        .lock()
        .unwrap()
        .match_records(
            id,
            &RecordFilter {
                human_only: false,
                length: None,
            },
        )
        .unwrap();
    (result.ranks[3], records)
}

#[tokio::test(start_paused = true)]
async fn profile_disconnect_at_game_over_records_fourth_and_excludes_rounds() {
    let (engine_rank, records) = finish_profile_match(false).await;
    assert_ne!(
        engine_rank, 4,
        "fixture must distinguish engine rank from the penalty"
    );
    assert_eq!(records.len(), 1);
    let record = &records[0];
    assert!(record.left_early);
    assert_eq!(record.place, 4);
    assert!(record.counters.rounds > 0);
    let profile = aggregate(&records, 10);
    assert_eq!(profile.games, 1);
    assert_eq!(profile.places, [0, 0, 0, 1]);
    assert_eq!(profile.rounds, 0);
    assert_eq!(profile.rates.win, None);
}

#[tokio::test(start_paused = true)]
async fn profile_disconnect_then_reconnect_keeps_engine_rank_and_rounds() {
    let (engine_rank, records) = finish_profile_match(true).await;
    assert_ne!(
        engine_rank, 4,
        "fixture must detect an incorrect fourth-place penalty"
    );
    assert_eq!(records.len(), 1);
    let record = &records[0];
    assert!(!record.left_early);
    assert_eq!(record.place, engine_rank);
    assert!(record.counters.rounds > 0);
    let profile = aggregate(&records, 10);
    assert_eq!(profile.games, 1);
    assert_eq!(profile.places[usize::from(engine_rank - 1)], 1);
    assert_eq!(profile.rounds, record.counters.rounds);
    assert!(profile.rates.win.is_some());
}

#[tokio::test(start_paused = true)]
async fn all_disconnected_closes_room() {
    let rooms = Rooms::new(TimerConfig::default());
    let (peers, code) = lobby(&rooms, 1).await;
    drop(peers);
    tokio::task::yield_now().await;
    tokio::time::advance(Duration::from_secs(121)).await;
    let mut other = Peer::new(&rooms);
    other
        .session
        .send(ClientMsg::JoinRoom {
            code,
            nickname: "other".into(),
        })
        .await;
    assert!(matches!(
        other.next().await,
        ServerMsg::Error {
            code: protocol::ErrorCode::RoomNotFound,
            ..
        }
    ));
}

#[tokio::test]
async fn wrong_token_rejected() {
    let rooms = Rooms::new(TimerConfig::default());
    let (_peers, code) = lobby(&rooms, 1).await;
    let mut stranger = Peer::new(&rooms);
    stranger
        .session
        .send(ClientMsg::Reconnect {
            code,
            token: "invalid".into(),
        })
        .await;
    assert!(matches!(
        stranger.next().await,
        ServerMsg::Error {
            code: protocol::ErrorCode::BadToken,
            ..
        }
    ));
}

#[tokio::test(start_paused = true)]
async fn reconnect_mid_response_window() {
    let rooms = Rooms::with_seed(TimerConfig::default(), GameSeed::from(1));
    let mut host = Peer::new(&rooms);
    host.session
        .send(ClientMsg::CreateRoom {
            settings: None,
            nickname: "host".into(),
            length: GameLength::Tonpuu,
            public: false,
            apostle: Some(protocol::ApostleChoice {
                apostle: "클로에".into(),
                personality: None,
            }),
        })
        .await;
    let ServerMsg::Joined { code, token, .. } = host.next().await else {
        panic!("joined")
    };
    let mut peers = vec![host];
    let mut tokens = vec![token];
    for _ in 1..4 {
        let mut peer = Peer::new(&rooms);
        peer.session
            .send(ClientMsg::JoinRoom {
                code: code.clone(),
                nickname: "guest".into(),
            })
            .await;
        let ServerMsg::Joined { token, .. } = peer.next().await else {
            panic!("joined")
        };
        peer.session
            .send(ClientMsg::ChooseApostle {
                apostle: "클로에".into(),
                personality: None,
            })
            .await;
        tokens.push(token);
        peers.push(peer);
    }
    peers[0].session.send(ClientMsg::StartGame).await;
    let mut views = Vec::new();
    for peer in &mut peers {
        views.push(peer.update().await.0);
    }
    for _ in 0..1_000 {
        let asking: Vec<_> = views
            .iter()
            .enumerate()
            .filter_map(|(i, v)| v.legal_actions.contains(&Action::Pass).then_some(i))
            .collect();
        if asking.len() >= 2 {
            let seat = asking[0];
            let mut back = Peer::new(&rooms);
            let old = std::mem::replace(&mut peers[seat], back);
            drop(old);
            peers[asking[1]].update().await;
            back = peers.swap_remove(seat);
            back.session
                .send(ClientMsg::Reconnect {
                    code,
                    token: tokens[seat].clone(),
                })
                .await;
            let (view, _) = back.update().await;
            assert_eq!(view.seat, Seat(seat as u8));
            assert!(!view.legal_actions.contains(&Action::Pass));
            return;
        }
        if views.iter().all(|view| view.legal_actions.is_empty()) {
            for peer in &mut peers {
                peer.session.send(ClientMsg::NextRound).await;
            }
            for (i, peer) in peers.iter_mut().enumerate() {
                views[i] = peer.update().await.0;
            }
            continue;
        }
        let i = views
            .iter()
            .position(|v| !v.legal_actions.is_empty())
            .unwrap();
        let action = choose(&views[i], &BotProfile::standard());
        peers[i].session.send(ClientMsg::Act { action }).await;
        for (i, peer) in peers.iter_mut().enumerate() {
            views[i] = peer.update().await.0;
        }
    }
    panic!("no shared response window");
}

async fn paused_round(peers: &mut [Peer]) {
    peers[0].session.send(ClientMsg::StartGame).await;
    loop {
        let mut views = Vec::new();
        for peer in &mut *peers {
            let (view, events) = peer.update().await;
            if events
                .iter()
                .any(|e| matches!(e, Event::Win { .. } | Event::Draw { .. }))
            {
                assert!(view.legal_actions.is_empty());
                return;
            }
            views.push(view);
        }
        if let Some((index, view)) = views
            .iter()
            .enumerate()
            .find(|(_, v)| !v.legal_actions.is_empty())
        {
            let action = choose(view, &BotProfile::standard());
            peers[index].session.send(ClientMsg::Act { action }).await;
        }
    }
}

#[tokio::test(start_paused = true)]
async fn next_round_after_all_ready() {
    let rooms = Rooms::with_seed(TimerConfig::default(), 1.into());
    let (mut peers, _) = lobby(&rooms, 2).await;
    paused_round(&mut peers).await;
    peers[1].update().await;
    peers[0].session.send(ClientMsg::NextRound).await;
    tokio::task::yield_now().await;
    assert!(peers[0].rx.try_recv().is_err());
    peers[1].session.send(ClientMsg::NextRound).await;
    assert!(
        peers[0]
            .update()
            .await
            .1
            .iter()
            .any(|e| matches!(e, Event::Dealt { .. }))
    );
}

#[tokio::test(start_paused = true)]
async fn next_round_after_30s() {
    let rooms = Rooms::with_seed(TimerConfig::default(), 1.into());
    let (mut peers, _) = lobby(&rooms, 1).await;
    paused_round(&mut peers).await;
    tokio::time::advance(Duration::from_millis(29_999)).await;
    assert!(peers[0].rx.try_recv().is_err());
    tokio::time::advance(Duration::from_millis(1)).await;
    assert!(
        peers[0]
            .update()
            .await
            .1
            .iter()
            .any(|e| matches!(e, Event::Dealt { .. }))
    );
}

#[tokio::test(start_paused = true)]
async fn reconnect_resends_wall_history() {
    let rooms = Rooms::with_seed(TimerConfig::default(), 1.into());
    let mut host = Peer::new(&rooms);
    host.session
        .send(ClientMsg::CreateRoom {
            settings: None,
            nickname: "host".into(),
            length: GameLength::Tonpuu,
            public: false,
            apostle: Some(protocol::ApostleChoice {
                apostle: "클로에".into(),
                personality: None,
            }),
        })
        .await;
    let ServerMsg::Joined { code, token, .. } = host.next().await else {
        panic!("joined")
    };
    paused_round(std::slice::from_mut(&mut host)).await;
    let mut replacement = Peer::new(&rooms);
    replacement
        .session
        .send(ClientMsg::Reconnect { code, token })
        .await;
    assert!(matches!(replacement.next().await, ServerMsg::Room(_)));
    assert!(matches!(
        replacement.next().await,
        ServerMsg::Catalog { .. }
    ));
    assert!(matches!(
        replacement.next().await,
        ServerMsg::WallCommit { round_index: 0, .. }
    ));
    assert!(matches!(
        replacement.next().await,
        ServerMsg::WallReveal { round_index: 0, .. }
    ));
    assert!(matches!(replacement.next().await, ServerMsg::Update { .. }));
}
#[tokio::test]
async fn disconnected_unchosen_gets_random_on_start() {
    let rooms = Rooms::new(TimerConfig::default());
    let (mut peers, code) = lobby(&rooms, 1).await;
    let host = &mut peers[0];
    let mut guest = Peer::new(&rooms);
    guest
        .session
        .send(ClientMsg::JoinRoom {
            code: code.clone(),
            nickname: "guest".into(),
        })
        .await;
    let ServerMsg::Joined { token, .. } = guest.next().await else {
        panic!("joined")
    };
    drop(guest);
    loop {
        if let ServerMsg::Room(room) = host.next().await
            && room.seats[1].kind == protocol::SeatKind::Disconnected
        {
            break;
        }
    }
    host.session.send(ClientMsg::StartGame).await;
    let assigned = loop {
        if let ServerMsg::Room(room) = host.next().await
            && room.started
        {
            let value = serde_json::to_value(room).unwrap();
            let assigned = value["seats"][1]["apostle"]
                .as_str()
                .expect("random apostle");
            assert!(!assigned.is_empty());
            break assigned.to_owned();
        }
    };
    let mut returned = Peer::new(&rooms);
    returned
        .session
        .send(ClientMsg::Reconnect { code, token })
        .await;
    let ServerMsg::Room(room) = returned.next().await else {
        panic!("reconnected room")
    };
    assert_eq!(
        serde_json::to_value(room).unwrap()["seats"][1]["apostle"],
        assigned
    );
}

async fn select_wire(peer: &mut Peer, apostle: &str, personality: Option<&str>) {
    peer.session
        .send(
            serde_json::from_value(serde_json::json!({
                "type": "choose_apostle", "apostle": apostle, "personality": personality
            }))
            .unwrap(),
        )
        .await;
}

async fn until(
    peer: &mut Peer,
    predicate: impl Fn(&serde_json::Value) -> bool,
) -> serde_json::Value {
    loop {
        let value = serde_json::to_value(peer.next().await).unwrap();
        if predicate(&value) {
            return value;
        }
        assert_ne!(value["type"], "error", "{value}");
    }
}

#[tokio::test]
async fn catalog_has_139() {
    let rooms = Rooms::new(TimerConfig::default());
    let (mut peers, _) = lobby(&rooms, 1).await;
    let msg = until(&mut peers[0], |msg| msg["type"] == "catalog").await;
    assert_eq!(msg["apostles"].as_array().unwrap().len(), 139);
}

#[tokio::test]
async fn choose_updates_room() {
    let rooms = Rooms::new(TimerConfig::default());
    let (mut peers, _) = lobby(&rooms, 1).await;
    select_wire(&mut peers[0], "클로에", None).await;
    let msg = until(&mut peers[0], |msg| msg["seats"][0]["apostle"] == "클로에").await;
    assert_eq!(msg["seats"][0]["personality"], "mad");
}

#[tokio::test]
async fn duplicate_apostles_allowed() {
    let rooms = Rooms::new(TimerConfig::default());
    let (mut peers, _) = lobby(&rooms, 2).await;
    select_wire(&mut peers[0], "클로에", None).await;
    select_wire(&mut peers[1], "클로에", None).await;
    until(&mut peers[0], |msg| {
        msg["seats"][0]["apostle"] == "클로에" && msg["seats"][1]["apostle"] == "클로에"
    })
    .await;
}

#[tokio::test]
async fn unknown_apostle_rejected() {
    let rooms = Rooms::new(TimerConfig::default());
    let (mut peers, _) = lobby(&rooms, 1).await;
    select_wire(&mut peers[0], "absent", None).await;
    let msg = until(&mut peers[0], |msg| msg["type"] == "error").await;
    assert_eq!(msg["code"], "unknown_apostle");
}

#[tokio::test]
async fn resonance_needs_personality() {
    let rooms = Rooms::new(TimerConfig::default());
    let (mut peers, _) = lobby(&rooms, 1).await;
    select_wire(&mut peers[0], "우로스", None).await;
    let msg = until(&mut peers[0], |msg| msg["type"] == "error").await;
    assert_eq!(msg["code"], "need_personality");
}

#[tokio::test]
async fn switch_from_resonance_clears_personality() {
    let rooms = Rooms::new(TimerConfig::default());
    let (mut peers, _) = lobby(&rooms, 1).await;
    select_wire(&mut peers[0], "우로스", Some("pure")).await;
    until(&mut peers[0], |msg| {
        msg["seats"][0]["personality"] == "pure"
    })
    .await;
    select_wire(&mut peers[0], "클로에", Some("pure")).await;
    let msg = until(&mut peers[0], |msg| msg["seats"][0]["apostle"] == "클로에").await;
    assert_eq!(msg["seats"][0]["personality"], "mad");
}

#[tokio::test]
async fn fourth_human_can_still_choose() {
    let rooms = Rooms::new(TimerConfig::default());
    let (mut peers, _) = lobby(&rooms, 4).await;
    select_wire(&mut peers[3], "우로스", Some("cool")).await;
    let msg = until(&mut peers[3], |msg| msg["seats"][3]["apostle"] == "우로스").await;
    assert_eq!(msg["locked"], false);
}

#[tokio::test]
async fn locks_on_start() {
    let rooms = Rooms::new(TimerConfig::default());
    let (mut peers, _) = lobby(&rooms, 1).await;
    peers[0].session.send(ClientMsg::StartGame).await;
    let msg = until(&mut peers[0], |msg| msg["started"] == true).await;
    assert_eq!(msg["locked"], true);
}

#[tokio::test]
async fn create_room_with_apostle() {
    let rooms = Rooms::new(TimerConfig::default());
    let mut host = Peer::new(&rooms);
    host.session
        .send(
            serde_json::from_value(serde_json::json!({
                "type":"create_room", "nickname":"host", "length":"Tonpuu", "public":false,
                "apostle":{"apostle":"우로스","personality":"cool"}
            }))
            .unwrap(),
        )
        .await;
    let msg = until(&mut host, |msg| msg["type"] == "joined").await;
    assert_eq!(msg["room"]["seats"][0]["personality"], "cool");
}

#[tokio::test]
async fn choose_after_lock_rejected() {
    let rooms = Rooms::new(TimerConfig::default());
    let (mut peers, _) = lobby(&rooms, 1).await;
    peers[0].session.send(ClientMsg::StartGame).await;
    select_wire(&mut peers[0], "클로에", None).await;
    let msg = until(&mut peers[0], |msg| msg["type"] == "error").await;
    assert_eq!(msg["code"], "locked");
}

#[tokio::test]
async fn start_requires_all_humans_chosen() {
    let rooms = Rooms::new(TimerConfig::default());
    let (mut peers, code) = lobby(&rooms, 1).await;
    let mut guest = Peer::new(&rooms);
    guest
        .session
        .send(ClientMsg::JoinRoom {
            code,
            nickname: "guest".into(),
        })
        .await;
    peers[0].session.send(ClientMsg::StartGame).await;
    let msg = until(&mut peers[0], |msg| {
        msg["type"] == "error" || msg["type"] == "started"
    })
    .await;
    assert_eq!(msg["code"], "apostle_missing");
}

#[tokio::test]
async fn bots_get_random_apostles() {
    let rooms = Rooms::new(TimerConfig::default());
    let (mut peers, _) = lobby(&rooms, 1).await;
    peers[0].session.send(ClientMsg::StartGame).await;
    let msg = until(&mut peers[0], |msg| msg["started"] == true).await;
    for seat in &msg["seats"].as_array().unwrap()[1..] {
        assert_eq!(seat["kind"], "bot");
        assert!(seat["apostle"].is_string());
        assert!(seat["personality"].is_string());
        assert_ne!(seat["personality"], "resonance");
    }
}

#[tokio::test]
async fn reconnect_gets_catalog_and_choices() {
    let rooms = Rooms::new(TimerConfig::default());
    let mut host = Peer::new(&rooms);
    host.session
        .send(
            serde_json::from_value(serde_json::json!({
                "type":"create_room", "nickname":"host", "length":"Tonpuu", "public":false,
                "apostle":{"apostle":"우로스","personality":"cool"}
            }))
            .unwrap(),
        )
        .await;
    let ServerMsg::Joined { code, token, .. } = host.next().await else {
        panic!("joined")
    };
    let mut returned = Peer::new(&rooms);
    returned
        .session
        .send(ClientMsg::Reconnect { code, token })
        .await;
    let msg = until(&mut returned, |msg| msg["type"] == "room").await;
    assert_eq!(msg["seats"][0]["apostle"], "우로스");
    until(&mut returned, |msg| msg["type"] == "catalog").await;
}

async fn subscribe(rooms: &Rooms) -> Peer {
    let mut watcher = Peer::new(rooms);
    watcher
        .session
        .send(serde_json::from_value(serde_json::json!({"type":"subscribe"})).unwrap())
        .await;
    let board = board_next(&mut watcher).await;
    assert_eq!(board, serde_json::json!([]));
    watcher
}

async fn board_next(watcher: &mut Peer) -> serde_json::Value {
    until(watcher, |msg| msg["type"] == "board").await["rooms"].clone()
}

async fn make_board_room(rooms: &Rooms, public: bool, nickname: &str) -> (Peer, String) {
    let mut host = Peer::new(rooms);
    host.session
        .send(ClientMsg::CreateRoom {
            settings: None,
            nickname: nickname.into(),
            length: GameLength::Tonpuu,
            public,
            apostle: Some(protocol::ApostleChoice {
                apostle: "클로에".into(),
                personality: None,
            }),
        })
        .await;
    let ServerMsg::Joined { code, .. } = host.next().await else {
        panic!("joined")
    };
    (host, code)
}

#[tokio::test(start_paused = true)]
async fn public_room_listed() {
    let rooms = Rooms::new(TimerConfig::default());
    let mut watcher = subscribe(&rooms).await;
    let (_host, code) = make_board_room(&rooms, true, "host").await;
    let board = board_next(&mut watcher).await;
    assert_eq!(
        board,
        serde_json::json!([{"code":code,"host":"host","length":"Tonpuu","humans":1}])
    );
}

#[tokio::test(start_paused = true)]
async fn private_room_not_listed() {
    let rooms = Rooms::new(TimerConfig::default());
    let (_host, _) = make_board_room(&rooms, false, "private").await;
    let _watcher = subscribe(&rooms).await;
}

#[tokio::test(start_paused = true)]
async fn started_room_removed() {
    let rooms = Rooms::new(TimerConfig::default());
    let mut watcher = subscribe(&rooms).await;
    let (mut host, _) = make_board_room(&rooms, true, "host").await;
    assert_eq!(board_next(&mut watcher).await.as_array().unwrap().len(), 1);
    host.session.send(ClientMsg::StartGame).await;
    assert_eq!(board_next(&mut watcher).await, serde_json::json!([]));
}

#[tokio::test(start_paused = true)]
async fn full_room_removed() {
    let rooms = Rooms::new(TimerConfig::default());
    let mut watcher = subscribe(&rooms).await;
    let (_host, code) = make_board_room(&rooms, true, "host").await;
    board_next(&mut watcher).await;
    let mut guests = Vec::new();
    for _ in 0..3 {
        let mut guest = Peer::new(&rooms);
        guest
            .session
            .send(ClientMsg::JoinRoom {
                code: code.clone(),
                nickname: "guest".into(),
            })
            .await;
        assert!(matches!(guest.next().await, ServerMsg::Joined { .. }));
        guests.push(guest);
    }
    assert_eq!(board_next(&mut watcher).await, serde_json::json!([]));
}

#[tokio::test(start_paused = true)]
async fn closed_room_removed() {
    let rooms = Rooms::new(TimerConfig::default());
    let mut watcher = subscribe(&rooms).await;
    let (host, _) = make_board_room(&rooms, true, "host").await;
    board_next(&mut watcher).await;
    drop(host);
    tokio::task::yield_now().await;
    tokio::time::advance(Duration::from_secs(121)).await;
    assert_eq!(board_next(&mut watcher).await, serde_json::json!([]));
}

#[tokio::test(start_paused = true)]
async fn slow_subscriber_does_not_block() {
    let rooms = Rooms::new(TimerConfig::default());
    let mut slow = subscribe(&rooms).await;
    let mut fast = subscribe(&rooms).await;
    for _ in 0..256 {
        slow.session.send(ClientMsg::Ping).await;
    }
    let (_host, code) = make_board_room(&rooms, true, "host").await;
    assert_eq!(board_next(&mut fast).await[0]["code"], code);
}

#[tokio::test(start_paused = true)]
async fn debounce_coalesces_changes() {
    let rooms = Rooms::new(TimerConfig::default());
    let mut watcher = subscribe(&rooms).await;
    let (_first, first) = make_board_room(&rooms, true, "first").await;
    let (_second, second) = make_board_room(&rooms, true, "second").await;
    let started = tokio::time::Instant::now();
    let reply = board_next(&mut watcher).await;
    assert!(started.elapsed() >= Duration::from_millis(250));
    assert_eq!(reply[0]["code"], second);
    assert_eq!(reply[1]["code"], first);
}
