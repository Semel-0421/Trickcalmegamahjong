use bot::{BotProfile, choose};
use engine::{event::Event, rules::GameLength, tile::Seat};
use futures_util::{SinkExt, StreamExt};
use protocol::{ClientMsg, ServerMsg};
use serde_json::Value;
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

async fn recv_frame(ws: &mut Socket) -> Message {
    tokio::time::timeout(Duration::from_secs(5), ws.next())
        .await
        .unwrap()
        .unwrap()
        .unwrap()
}

async fn recv(ws: &mut Socket) -> ServerMsg {
    serde_json::from_str(recv_frame(ws).await.to_text().unwrap()).unwrap()
}

async fn play(mut ws: Socket, seat: Seat, use_deltas: bool) {
    let mut commits = BTreeMap::new();
    let mut round = 0;
    let mut prompt = None;
    let mut previous: Option<serde_json::Map<String, Value>> = None;
    let mut delta_count = 0;
    let mut actual_bytes = 0;
    let mut full_bytes = 0;
    for _ in 0..20_000 {
        let frame = recv_frame(&mut ws).await;
        let json = frame.to_text().unwrap();
        let mut packet: Value = serde_json::from_str(json).unwrap();
        if packet["type"] == "view_delta" {
            assert!(use_deltas, "legacy connection received a delta");
            let view = previous.as_mut().expect("full update must come first");
            let fields = packet["patch"].as_object().unwrap();
            for (key, value) in fields {
                if value.is_null()
                    && matches!(key.as_str(), "wall_choice" | "private_notes" | "prompt")
                {
                    view.remove(key);
                } else {
                    view.insert(key.clone(), value.clone());
                }
            }
            packet["view"] = Value::Object(view.clone());
            packet["type"] = Value::from("update");
            packet.as_object_mut().unwrap().remove("patch");
            delta_count += 1;
        }
        if packet["type"] == "update" {
            previous = Some(packet["view"].as_object().unwrap().clone());
            actual_bytes += json.len();
            full_bytes += serde_json::to_vec(&packet).unwrap().len();
        }
        match serde_json::from_value::<ServerMsg>(packet).unwrap() {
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
                assert_eq!(result.final_scores.iter().sum::<i128>(), 100_000_000);
                if use_deltas {
                    assert!(delta_count > 0 && actual_bytes < full_bytes);
                    println!(
                        "view updates: {actual_bytes} wire bytes vs {full_bytes} full, {delta_count} deltas"
                    );
                }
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
    let (mut guest, _) = connect_async(format!("ws://{addr}/ws?view_delta=1"))
        .await
        .unwrap();
    send(
        &mut host,
        ClientMsg::CreateRoom {
            settings: None,
            nickname: "host".into(),
            length: GameLength::Tonpuu,
            public: false,
            apostle: Some(protocol::ApostleChoice {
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
    send(
        &mut guest,
        ClientMsg::ChooseApostle {
            apostle: "클로에".into(),
            personality: None,
        },
    )
    .await;
    loop {
        if matches!(recv(&mut host).await, ServerMsg::Room(room) if room.seats[1].apostle.is_some())
        {
            break;
        }
    }
    send(&mut host, ClientMsg::StartGame).await;
    tokio::time::timeout(Duration::from_secs(30), async {
        tokio::join!(play(host, Seat(0), false), play(guest, Seat(1), true));
    })
    .await
    .unwrap();
    server.abort();
}
