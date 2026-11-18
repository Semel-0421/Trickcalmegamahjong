use crate::{
    config::TimerConfig,
    rooms::{Rooms, Session},
};
use bot::{BotProfile, choose};
use engine::{
    action::Action,
    event::Event,
    game::Game,
    rules::{GameLength, Rules},
    seed::GameSeed,
    tile::Seat,
    view::PlayerView,
};
use protocol::{ClientMsg, ServerMsg};
use std::time::Duration;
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
            nickname: "host".into(),
            length: GameLength::Tonpuu,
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
    let game = Game::new(
        Rules {
            length: GameLength::Tonpuu,
            ..Rules::default()
        },
        seed,
    );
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
