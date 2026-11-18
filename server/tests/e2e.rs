use bot::{BotProfile, choose};
use engine::{event::Event, rules::GameLength, tile::Seat};
use futures_util::{SinkExt, StreamExt};
use protocol::{ApostleChoice, ClientMsg, ServerMsg};
use sha2::{Digest, Sha256};
use std::{collections::BTreeMap, time::Duration};
use tokio::net::{TcpListener, TcpStream};
use tokio_tungstenite::{MaybeTlsStream, WebSocketStream, connect_async, tungstenite::Message};

type Socket = WebSocketStream<MaybeTlsStream<TcpStream>>;

async fn send(ws: &mut Socket, msg: ClientMsg) {
    ws.send(Message::Text(serde_json::to_string(&msg).unwrap().into()))
        .await
        .unwrap();
}

async fn recv(ws: &mut Socket) -> ServerMsg {
    let frame = tokio::time::timeout(Duration::from_secs(5), ws.next())
        .await
        .unwrap()
        .unwrap()
        .unwrap();
    serde_json::from_str(frame.to_text().unwrap()).unwrap()
}

async fn play(mut ws: Socket, seat: Seat) {
    let mut commits = BTreeMap::new();
    let mut round = 0;
    let mut prompt = None;
    for _ in 0..20_000 {
        match recv(&mut ws).await {
            ServerMsg::WallCommit {
                round_index,
                hash_hex,
            } => {
                round = round_index;
                assert!(commits.insert(round_index, hash_hex).is_none());
            }
            ServerMsg::WallReveal {
                round_index,
                notation,
                salt_hex,
            } => {
                assert_eq!(salt_hex.len(), 32);
                let salt: Vec<_> = (0..salt_hex.len())
                    .step_by(2)
                    .map(|i| u8::from_str_radix(&salt_hex[i..i + 2], 16).unwrap())
                    .collect();
                let actual: String =
                    Sha256::digest([salt.as_slice(), notation.as_bytes()].concat())
                        .iter()
                        .map(|byte| format!("{byte:02x}"))
                        .collect();
                assert_eq!(commits.remove(&round_index).unwrap(), actual);
            }
            ServerMsg::Update { view, events, .. } => {
                assert_eq!(view.seat, seat);
                if events
                    .iter()
                    .any(|event| matches!(event, Event::Win { .. } | Event::Draw { .. }))
                {
                    send(&mut ws, ClientMsg::NextRound).await;
                }
                for event in events {
                    match event {
                        Event::Dealt { hands, .. } => assert!(
                            hands
                                .iter()
                                .enumerate()
                                .all(|(i, h)| i == seat.0 as usize || h.is_empty())
                        ),
                        Event::Drew {
                            seat: recipient, ..
                        } => assert_eq!(recipient, seat),
                        _ => {}
                    }
                }
                let key = (
                    round,
                    view.my_hand.clone(),
                    view.my_draw,
                    view.rivers.clone(),
                    view.melds.clone(),
                );
                if !view.legal_actions.is_empty() && prompt.as_ref() != Some(&key) {
                    prompt = Some(key);
                    send(
                        &mut ws,
                        ClientMsg::Act {
                            action: choose(&view, &BotProfile::standard()),
                        },
                    )
                    .await;
                }
            }
            ServerMsg::GameOver { result, seed_hex } => {
                assert!(round >= 3);
                assert!(commits.is_empty());
                assert_eq!(seed_hex.len(), 64);
                assert_eq!(result.final_scores.iter().sum::<i64>(), 100_000_000);
                ws.close(None).await.unwrap();
                return;
            }
            ServerMsg::Error { code, message } => panic!("{code:?}: {message}"),
            _ => {}
        }
    }
    panic!("game did not finish");
}

#[tokio::test]
async fn full_game_over_websocket() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let server = tokio::spawn(async move {
        axum::serve(listener, server::app(server::AppState::default()))
            .await
            .unwrap()
    });
    let (mut host, _) = connect_async(format!("ws://{addr}/ws")).await.unwrap();
    let (mut guest, _) = connect_async(format!("ws://{addr}/ws")).await.unwrap();
    send(
        &mut host,
        ClientMsg::CreateRoom {
            nickname: "host".into(),
            length: GameLength::Tonpuu,
            public: false,
            apostle: Some(ApostleChoice {
                apostle: "클로에".into(),
                personality: None,
            }),
        },
    )
    .await;
    let ServerMsg::Joined {
        code,
        seat: Seat(0),
        ..
    } = recv(&mut host).await
    else {
        panic!("host join")
    };
    send(
        &mut guest,
        ClientMsg::JoinRoom {
            code,
            nickname: "guest".into(),
        },
    )
    .await;
    assert!(matches!(
        recv(&mut guest).await,
        ServerMsg::Joined { seat: Seat(1), .. }
    ));
    let _ = recv(&mut host).await; // catalog
    let _ = recv(&mut guest).await; // catalog
    send(
        &mut guest,
        ClientMsg::ChooseApostle {
            apostle: "죠안".into(),
            personality: None,
        },
    )
    .await;
    loop {
        match recv(&mut guest).await {
            ServerMsg::Room(room) if room.seats[1].apostle.is_some() => break,
            _ => {}
        }
    }
    send(&mut host, ClientMsg::StartGame).await;
    tokio::time::timeout(Duration::from_secs(30), async {
        tokio::join!(play(host, Seat(0)), play(guest, Seat(1)));
    })
    .await
    .unwrap();
    server.abort();
}
