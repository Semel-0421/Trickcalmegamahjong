use bot::{BotProfile, choose};
use engine::{
    action::Action,
    event::Event,
    game::Game,
    rules::{GameLength, Rules},
    seed::GameSeed,
    tile::{Seat, TileId, TileKind},
    view::PlayerView,
};
use protocol::{ClientMsg, ErrorCode, Personality, ServerMsg};
use server::{
    config::TimerConfig,
    rooms::{Rooms, Session},
};
use sha2::{Digest, Sha256};
use std::{
    collections::{HashMap, HashSet},
    time::Duration,
};
use tokio::sync::mpsc;

struct Peer {
    session: Session,
    rx: mpsc::Receiver<ServerMsg>,
}
impl Peer {
    fn new(rooms: &Rooms) -> Self {
        let (session, rx) = Session::new(rooms.clone());
        Self { session, rx }
    }
    async fn next(&mut self) -> ServerMsg {
        tokio::time::timeout(Duration::from_secs(3), self.rx.recv())
            .await
            .expect("room should reply")
            .expect("room should remain alive")
    }
    async fn update(&mut self) -> (PlayerView, Vec<Event>) {
        loop {
            match self.next().await {
                ServerMsg::Update { view, events, .. } => return (view, events),
                ServerMsg::Error { code, .. } => panic!("unexpected error: {code:?}"),
                _ => {}
            }
        }
    }
    async fn error(&mut self, expected: ErrorCode) {
        loop {
            match self.next().await {
                ServerMsg::Error { code, .. } => {
                    assert_eq!(code, expected);
                    return;
                }
                ServerMsg::Room(_) => {}
                msg => panic!("expected error, got {msg:?}"),
            }
        }
    }
}

async fn choose_apostle(peer: &mut Peer, apostle: &str, personality: Option<Personality>) {
    peer.session
        .send(ClientMsg::ChooseApostle {
            apostle: apostle.into(),
            personality,
        })
        .await;
    loop {
        match peer.next().await {
            ServerMsg::Room(_) => break,
            ServerMsg::Catalog { .. } => {}
            ServerMsg::Error { code, .. } => panic!("choose failed: {code:?}"),
            _ => {}
        }
    }
}

async fn lobby(rooms: &Rooms, humans: usize) -> (Vec<Peer>, String) {
    let mut host = Peer::new(rooms);
    host.session
        .send(ClientMsg::CreateRoom {
            nickname: "host".into(),
            length: GameLength::Tonpuu,
            public: false,
            apostle: None,
        })
        .await;
    let ServerMsg::Joined { code, .. } = host.next().await else {
        panic!("joined")
    };
    let _ = host.next().await;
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
        let _ = p.next().await;
        peers.push(p);
    }
    for peer in &mut peers {
        choose_apostle(peer, "클로에", None).await;
    }
    (peers, code)
}

fn unhex<const N: usize>(text: &str) -> [u8; N] {
    assert_eq!(text.len(), N * 2);
    std::array::from_fn(|i| u8::from_str_radix(&text[2 * i..2 * i + 2], 16).unwrap())
}

#[tokio::test(start_paused = true)]
async fn one_human_three_bots_progress() {
    let rooms = Rooms::new(TimerConfig::default());
    let (mut peers, code) = lobby(&rooms, 1).await;
    let host = &mut peers[0];
    host.session.send(ClientMsg::StartGame).await;
    let mut commits = HashMap::new();
    let mut salts = HashSet::new();
    let mut revealed = HashSet::new();
    let mut prompt = None;
    let mut round = 0;
    let mut started = false;
    let mut updates = 0;
    loop {
        match host.next().await {
            ServerMsg::Started => started = true,
            ServerMsg::WallCommit {
                round_index,
                hash_hex,
            } => {
                assert!(started);
                round = round_index;
                assert!(commits.insert(round_index, hash_hex).is_none());
            }
            ServerMsg::WallReveal {
                round_index,
                notation,
                salt_hex,
            } => {
                let salt = unhex::<16>(&salt_hex);
                let actual: String =
                    Sha256::digest([salt.as_slice(), notation.as_bytes()].concat())
                        .iter()
                        .map(|b| format!("{b:02x}"))
                        .collect();
                assert_eq!(&actual, commits.get(&round_index).unwrap());
                assert!(salts.insert(salt_hex));
                assert!(revealed.insert(round_index));
            }
            ServerMsg::Update { view, events, .. } => {
                if events
                    .iter()
                    .any(|event| matches!(event, Event::Win { .. } | Event::Draw { .. }))
                {
                    host.session.send(ClientMsg::NextRound).await;
                }
                assert!(commits.contains_key(&round));
                updates += 1;
                assert!(updates < 20_000, "game must make bounded progress");
                // Other responders' passes produce new snapshots of the same decision.
                let key = serde_json::to_string(&(
                    round,
                    &view.my_hand,
                    view.my_draw,
                    &view.rivers,
                    &view.melds,
                ))
                .unwrap();
                if !view.legal_actions.is_empty() && prompt.as_ref() != Some(&key) {
                    prompt = Some(key);
                    host.session
                        .send(ClientMsg::Act {
                            action: choose(&view, &BotProfile::standard()),
                        })
                        .await;
                }
            }
            ServerMsg::GameOver { result, seed_hex } => {
                unhex::<32>(&seed_hex);
                assert_eq!(result.final_scores.iter().sum::<i64>(), 100_000_000);
                assert_eq!(commits.len(), revealed.len());
                assert!(commits.len() >= 4);
                break;
            }
            ServerMsg::Error { code, .. } => panic!("unexpected error: {code:?}"),
            _ => {}
        }
    }
    tokio::time::advance(Duration::from_secs(5 * 60 + 1)).await;
    tokio::task::yield_now().await;
    let mut guest = Peer::new(&rooms);
    guest
        .session
        .send(ClientMsg::JoinRoom {
            code,
            nickname: "late".into(),
        })
        .await;
    guest.error(ErrorCode::RoomNotFound).await;
}

#[tokio::test]
async fn illegal_action_only_errors_sender() {
    let rooms = Rooms::new(TimerConfig::default());
    let (mut peers, _) = lobby(&rooms, 4).await;
    peers[0].session.send(ClientMsg::StartGame).await;
    let mut views = Vec::new();
    for p in &mut peers {
        views.push(p.update().await.0);
    }
    for action in [
        Action::Discard(TileId(255)),
        Action::Ankan(TileKind(255)),
        Action::Chi([TileId(255), TileId(254)]),
    ] {
        peers[0].session.send(ClientMsg::Act { action }).await;
        peers[0].error(ErrorCode::IllegalAction).await;
        for p in &mut peers[1..] {
            assert!(p.rx.try_recv().is_err());
        }
    }
    peers[1]
        .session
        .send(ClientMsg::Act {
            action: Action::Pass,
        })
        .await;
    peers[1].error(ErrorCode::NotYourTurn).await;
    assert!(peers[0].rx.try_recv().is_err());
    peers[0]
        .session
        .send(ClientMsg::Act {
            action: Action::Discard(views[0].my_draw.unwrap()),
        })
        .await;
    for (i, p) in peers.iter_mut().enumerate() {
        let (view, events) = p.update().await;
        assert_eq!(view.rivers[0].len(), 1);
        assert!(
            events
                .iter()
                .any(|e| matches!(e, Event::Discarded { seat: Seat(0), .. }))
        );
        assert_eq!(view.seat, Seat(i as u8));
    }
}

#[tokio::test]
async fn views_never_leak() {
    let rooms = Rooms::new(TimerConfig::default());
    let (mut peers, _) = lobby(&rooms, 4).await;
    peers[0].session.send(ClientMsg::StartGame).await;
    let mut snapshots = Vec::new();
    let mut actions = Vec::new();
    let first_end = loop {
        let mut group = Vec::new();
        for p in &mut peers {
            group.push(p.update().await);
        }
        let decision = group
            .iter()
            .enumerate()
            .find(|(_, (v, _))| !v.legal_actions.is_empty())
            .map(|(i, (v, _))| (i, choose(v, &BotProfile::standard())));
        snapshots.push(group);
        if let Some((i, action)) = decision {
            actions.push(Some((Seat(i as u8), action)));
            assert!(actions.len() < 20_000);
            peers[i].session.send(ClientMsg::Act { action }).await;
        } else {
            for peer in &mut peers {
                peer.session.send(ClientMsg::NextRound).await;
            }
            match peers[0].next().await {
                ServerMsg::WallCommit { .. } => actions.push(None),
                msg @ ServerMsg::GameOver { .. } => break msg,
                msg => panic!("unexpected transition: {msg:?}"),
            }
        }
    };
    let mut first_end = Some(first_end);
    let mut seed = None;
    for peer in &mut peers {
        let ServerMsg::GameOver { seed_hex, .. } = (match first_end.take() {
            Some(msg) => msg,
            None => peer.next().await,
        }) else {
            panic!("game over")
        };
        let bytes = unhex::<32>(&seed_hex);
        if let Some(seed) = seed {
            assert_eq!(seed, bytes);
        }
        seed = Some(bytes);
    }
    // Reconstruct the authoritative state only after its seed is publicly revealed.
    let mut game = Game::new(
        Rules {
            length: GameLength::Tonpuu,
            ..Rules::default()
        },
        GameSeed(seed.unwrap()),
    );
    let mut events = game.opening_events().to_vec();
    for (step, group) in snapshots.iter().enumerate() {
        for (i, (view, filtered)) in group.iter().enumerate() {
            let seat = Seat(i as u8);
            assert_eq!(
                serde_json::to_value(view).unwrap(),
                serde_json::to_value(game.view(seat)).unwrap()
            );
            assert_eq!(
                serde_json::to_value(filtered).unwrap(),
                serde_json::to_value(Game::events_for(seat, &events)).unwrap()
            );
            for event in filtered {
                if let Event::Dealt { hands, .. } = event {
                    assert!(
                        hands
                            .iter()
                            .enumerate()
                            .all(|(j, h)| j == i || h.is_empty())
                    );
                }
                assert!(!matches!(event, Event::Drew { seat: other, .. } if *other != seat));
            }
        }
        match actions.get(step) {
            Some(Some((seat, action))) => events = game.apply(*seat, *action).unwrap(),
            Some(None) => events = game.start_next_round(),
            None => {}
        }
    }
    assert!(game.result().is_some());
}

#[tokio::test]
async fn other_rooms_unaffected_by_bad_message() {
    use futures_util::{SinkExt, StreamExt};
    use tokio_tungstenite::{connect_async, tungstenite::Message};
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let task = tokio::spawn(async move {
        axum::serve(listener, server::app(server::AppState::default()))
            .await
            .unwrap()
    });
    let mut clients = Vec::new();
    for _ in 0..2 {
        let (mut ws, _) = connect_async(format!("ws://{addr}/ws")).await.unwrap();
        let msg = ClientMsg::CreateRoom {
            nickname: "host".into(),
            length: GameLength::Tonpuu,
            public: false,
            apostle: None,
        };
        ws.send(Message::Text(serde_json::to_string(&msg).unwrap().into()))
            .await
            .unwrap();
        for _ in 0..3 {
            let reply = tokio::time::timeout(Duration::from_secs(3), ws.next())
                .await
                .unwrap()
                .unwrap()
                .unwrap();
            let parsed: ServerMsg = serde_json::from_str(reply.to_text().unwrap()).unwrap();
            assert!(matches!(
                parsed,
                ServerMsg::Joined { .. } | ServerMsg::Room(_) | ServerMsg::Catalog { .. }
            ));
        }
        clients.push(ws);
    }
    // A malformed message must produce an Error, rather than being silently ignored.
    for text in ["{", "{}", r#"{"type":"act","action":{"Discard":999}}"#] {
        clients[0].send(Message::Text(text.into())).await.unwrap();
        let reply = tokio::time::timeout(Duration::from_secs(3), clients[0].next())
            .await
            .unwrap()
            .unwrap()
            .unwrap();
        assert!(matches!(
            serde_json::from_str::<ServerMsg>(reply.to_text().unwrap()).unwrap(),
            ServerMsg::Error {
                code: ErrorCode::BadMessage,
                ..
            }
        ));
    }
    for ws in &mut clients {
        let choose = ClientMsg::ChooseApostle {
            apostle: "클로에".into(),
            personality: None,
        };
        ws.send(Message::Text(
            serde_json::to_string(&choose).unwrap().into(),
        ))
        .await
        .unwrap();
        loop {
            let reply = tokio::time::timeout(Duration::from_secs(3), ws.next())
                .await
                .unwrap()
                .unwrap()
                .unwrap();
            if matches!(
                serde_json::from_str::<ServerMsg>(reply.to_text().unwrap()).unwrap(),
                ServerMsg::Room(_)
            ) {
                break;
            }
        }
        ws.send(Message::Text(r#"{"type":"start_game"}"#.into()))
            .await
            .unwrap();
        loop {
            let reply = tokio::time::timeout(Duration::from_secs(3), ws.next())
                .await
                .unwrap()
                .unwrap()
                .unwrap();
            if matches!(
                serde_json::from_str::<ServerMsg>(reply.to_text().unwrap()).unwrap(),
                ServerMsg::Update { .. }
            ) {
                break;
            }
        }
        ws.close(None).await.unwrap();
    }
    task.abort();
}
