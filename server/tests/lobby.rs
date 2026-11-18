use engine::{rules::GameLength, tile::Seat};
use protocol::{ClientMsg, ErrorCode, Personality, RoomInfo, SeatKind, ServerMsg};
use server::{
    config::TimerConfig,
    rooms::{Rooms, Session},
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
        tokio::time::timeout(std::time::Duration::from_secs(2), self.rx.recv())
            .await
            .unwrap()
            .unwrap()
    }
    async fn joined(&mut self) -> (Seat, String, RoomInfo) {
        loop {
            match self.next().await {
                ServerMsg::Joined {
                    seat, token, room, ..
                } => return (seat, token, room),
                ServerMsg::Catalog { .. } => {}
                msg => panic!("expected Joined, got {msg:?}"),
            }
        }
    }
    async fn choose_apostle(&mut self, apostle: &str, personality: Option<Personality>) {
        self.session
            .send(ClientMsg::ChooseApostle {
                apostle: apostle.into(),
                personality,
            })
            .await;
        loop {
            match self.next().await {
                ServerMsg::Room(_) => break,
                ServerMsg::Catalog { .. } => {}
                ServerMsg::Error { code, .. } => panic!("choose failed: {code:?}"),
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
                ServerMsg::Room(_) | ServerMsg::Catalog { .. } => {}
                msg => panic!("expected error, got {msg:?}"),
            }
        }
    }
}

pub(crate) async fn create(rooms: &Rooms) -> (Peer, String) {
    let mut host = Peer::new(rooms);
    host.session
        .send(ClientMsg::CreateRoom {
            nickname: "  host  ".into(),
            length: GameLength::Tonpuu,
            public: false,
            apostle: None,
        })
        .await;
    let (seat, token, info) = host.joined().await;
    assert!(matches!(host.next().await, ServerMsg::Catalog { .. }));
    assert_eq!(seat, Seat(0));
    assert_eq!(info.seats[0].nickname.as_deref(), Some("host"));
    assert_eq!(token.len(), 32);
    assert!(token.bytes().all(|b| b.is_ascii_hexdigit()));
    (host, info.code)
}

#[tokio::test]
async fn join_fills_seats_in_order() {
    let rooms = Rooms::new(TimerConfig::default());
    let (mut host, code) = create(&rooms).await;
    let mut tokens = std::collections::HashSet::new();
    let mut peers = Vec::new();
    for i in 1..4 {
        let mut peer = Peer::new(&rooms);
        peer.session
            .send(ClientMsg::JoinRoom {
                code: code.clone(),
                nickname: format!("player{i}"),
            })
            .await;
        let (seat, token, info) = peer.joined().await;
        assert!(matches!(peer.next().await, ServerMsg::Catalog { .. }));
        assert_eq!(seat, Seat(i));
        assert!(tokens.insert(token));
        assert_eq!(info.seats[i as usize].kind, SeatKind::Human);
        peers.push(peer);
    }
    // Every membership change was also broadcast to the host.
    for count in 1..=4 {
        let ServerMsg::Room(info) = host.next().await else {
            panic!("room broadcast")
        };
        assert_eq!(
            info.seats
                .iter()
                .filter(|s| s.kind == SeatKind::Human)
                .count(),
            count
        );
    }
}

#[tokio::test]
async fn fifth_join_room_full() {
    let rooms = Rooms::new(TimerConfig::default());
    let (_host, code) = create(&rooms).await;
    let mut peers = Vec::new();
    for _ in 1..4 {
        let mut p = Peer::new(&rooms);
        p.session
            .send(ClientMsg::JoinRoom {
                code: code.clone(),
                nickname: "guest".into(),
            })
            .await;
        p.joined().await;
        peers.push(p);
    }
    let mut fifth = Peer::new(&rooms);
    fifth
        .session
        .send(ClientMsg::JoinRoom {
            code,
            nickname: "fifth".into(),
        })
        .await;
    fifth.error(ErrorCode::RoomFull).await;
}

#[tokio::test]
async fn non_host_cannot_start() {
    let rooms = Rooms::new(TimerConfig::default());
    let (_host, code) = create(&rooms).await;
    let mut guest = Peer::new(&rooms);
    guest
        .session
        .send(ClientMsg::JoinRoom {
            code,
            nickname: "guest".into(),
        })
        .await;
    let (_, _, _) = guest.joined().await;
    guest.choose_apostle("클로에", None).await;
    guest.session.send(ClientMsg::StartGame).await;
    guest.error(ErrorCode::NotHost).await;
}

#[tokio::test]
async fn start_fills_bots() {
    let rooms = Rooms::new(TimerConfig::default());
    let (mut host, code) = create(&rooms).await;
    host.choose_apostle("클로에", None).await;
    host.session.send(ClientMsg::StartGame).await;
    loop {
        if let ServerMsg::Room(info) = host.next().await
            && info.started
        {
            assert_eq!(info.seats[0].kind, SeatKind::Human);
            assert!(info.seats[1..].iter().all(|s| s.kind == SeatKind::Bot));
            break;
        }
    }
    let mut late = Peer::new(&rooms);
    late.session
        .send(ClientMsg::JoinRoom {
            code,
            nickname: "late".into(),
        })
        .await;
    late.error(ErrorCode::AlreadyStarted).await;
}

#[tokio::test]
async fn bad_nickname_rejected() {
    let rooms = Rooms::new(TimerConfig::default());
    let (_host, code) = create(&rooms).await;
    for nickname in ["", "  ", "1234567890123", "a\nb", "a\0b", "\nname"] {
        for create in [true, false] {
            let mut p = Peer::new(&rooms);
            let msg = if create {
                ClientMsg::CreateRoom {
                    nickname: nickname.into(),
                    length: GameLength::Tonpuu,
                    public: false,
                    apostle: None,
                }
            } else {
                ClientMsg::JoinRoom {
                    code: code.clone(),
                    nickname: nickname.into(),
                }
            };
            p.session.send(msg).await;
            p.error(ErrorCode::BadNickname).await;
        }
    }
}

#[tokio::test]
async fn unknown_code_room_not_found() {
    let rooms = Rooms::new(TimerConfig::default());
    let mut p = Peer::new(&rooms);
    p.session
        .send(ClientMsg::JoinRoom {
            code: "ZZZZZZ".into(),
            nickname: "guest".into(),
        })
        .await;
    p.error(ErrorCode::RoomNotFound).await;
}

#[tokio::test(start_paused = true)]
async fn idle_room_closed() {
    let rooms = Rooms::new(TimerConfig::default());
    let (_host, code) = create(&rooms).await;
    tokio::time::advance(std::time::Duration::from_secs(30 * 60 + 1)).await;
    tokio::task::yield_now().await;
    let mut p = Peer::new(&rooms);
    p.session
        .send(ClientMsg::JoinRoom {
            code,
            nickname: "guest".into(),
        })
        .await;
    p.error(ErrorCode::RoomNotFound).await;
}

#[tokio::test]
async fn catalog_has_137() {
    let rooms = Rooms::new(TimerConfig::default());
    let mut host = Peer::new(&rooms);
    host.session
        .send(ClientMsg::CreateRoom {
            nickname: "host".into(),
            length: GameLength::Tonpuu,
            public: false,
            apostle: None,
        })
        .await;
    host.joined().await;
    match host.next().await {
        ServerMsg::Catalog { apostles } => assert_eq!(apostles.len(), 137),
        msg => panic!("expected catalog, got {msg:?}"),
    }
}

#[tokio::test]
async fn start_requires_apostle_missing() {
    let rooms = Rooms::new(TimerConfig::default());
    let (mut host, _) = create(&rooms).await;
    host.session.send(ClientMsg::StartGame).await;
    host.error(ErrorCode::ApostleMissing).await;
}

#[tokio::test]
async fn resonance_needs_personality_on_start() {
    let rooms = Rooms::new(TimerConfig::default());
    let (mut host, _) = create(&rooms).await;
    host.choose_apostle("우로스", None).await;
    host.session.send(ClientMsg::StartGame).await;
    host.error(ErrorCode::NeedPersonality).await;
}

#[tokio::test]
async fn create_room_with_apostle() {
    let rooms = Rooms::new(TimerConfig::default());
    let mut host = Peer::new(&rooms);
    host.session
        .send(ClientMsg::CreateRoom {
            nickname: "host".into(),
            length: GameLength::Tonpuu,
            public: true,
            apostle: Some(protocol::ApostleChoice {
                apostle: "클로에".into(),
                personality: None,
            }),
        })
        .await;
    let ServerMsg::Joined { room, .. } = host.next().await else {
        panic!("joined");
    };
    assert!(room.public);
    assert_eq!(room.seats[0].apostle.as_deref(), Some("클로에"));
}
