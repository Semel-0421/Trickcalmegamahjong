use crate::{
    config::TimerConfig,
    rooms::{Outbox, Registry, error},
};
use engine::{rules::GameLength, tile::Seat};
use protocol::{ClientMsg, ErrorCode, RoomInfo, SeatInfo, SeatKind, ServerMsg};
use rand::{TryRng, rngs::SysRng};
use std::{sync::Weak, time::Duration};
use tokio::sync::{mpsc, oneshot};

#[derive(Clone)]
pub struct RoomHandle {
    tx: mpsc::Sender<Command>,
}

enum Command {
    Join {
        nickname: String,
        out: Outbox,
        reply: oneshot::Sender<Result<Seat, ErrorCode>>,
    },
    Message {
        seat: Seat,
        msg: ClientMsg,
    },
}

impl RoomHandle {
    pub fn is_closed(&self) -> bool {
        self.tx.is_closed()
    }

    pub(crate) async fn join(&self, nickname: String, out: Outbox) -> Result<Seat, ErrorCode> {
        let (reply, rx) = oneshot::channel();
        self.tx
            .send(Command::Join {
                nickname,
                out,
                reply,
            })
            .await
            .map_err(|_| ErrorCode::RoomNotFound)?;
        rx.await.map_err(|_| ErrorCode::RoomNotFound)?
    }

    pub(crate) async fn send(&self, seat: Seat, msg: ClientMsg) -> Result<(), ErrorCode> {
        self.tx
            .send(Command::Message { seat, msg })
            .await
            .map_err(|_| ErrorCode::RoomNotFound)
    }
}

struct Player {
    token: String,
    out: Option<Outbox>,
}

struct Room {
    info: RoomInfo,
    players: [Option<Player>; 4],
}

pub(crate) fn random_bytes<const N: usize>() -> Result<[u8; N], ErrorCode> {
    let mut bytes = [0; N];
    SysRng
        .try_fill_bytes(&mut bytes)
        .map_err(|_| ErrorCode::BadMessage)?;
    Ok(bytes)
}

pub(crate) fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

pub(crate) fn spawn_room(
    code: String,
    length: GameLength,
    host: String,
    out: Outbox,
    _timer: TimerConfig,
    registry: Weak<Registry>,
) -> Result<RoomHandle, ErrorCode> {
    let token = hex(&random_bytes::<16>()?);
    let (tx, mut rx) = mpsc::channel(64);
    let mut room = Room {
        info: RoomInfo {
            code,
            length,
            host: Seat(0),
            seats: std::array::from_fn(|_| SeatInfo {
                nickname: None,
                kind: SeatKind::Empty,
            }),
            started: false,
        },
        players: std::array::from_fn(|_| None),
    };
    room.add(Seat(0), host, out, token);
    let mut idle_deadline = tokio::time::Instant::now() + Duration::from_secs(30 * 60);
    tokio::spawn(async move {
        while let Ok(Some(command)) = tokio::time::timeout_at(idle_deadline, rx.recv()).await {
            if tokio::time::Instant::now() > idle_deadline {
                break;
            }
            idle_deadline = tokio::time::Instant::now() + Duration::from_secs(30 * 60);
            match command {
                Command::Join {
                    nickname,
                    out,
                    reply,
                } => {
                    let result = room.join(nickname, out);
                    let _ = reply.send(result);
                }
                Command::Message { seat, msg } => room.message(seat, msg),
            }
        }
        if let Some(registry) = registry.upgrade() {
            registry
                .lock()
                .expect("registry lock")
                .remove(&room.info.code);
        }
    });
    Ok(RoomHandle { tx })
}

impl Room {
    fn send(&mut self, seat: Seat, msg: ServerMsg) {
        if let Some(player) = &mut self.players[seat.0 as usize]
            && player
                .out
                .as_ref()
                .is_some_and(|out| out.try_send(msg).is_err())
        {
            // A slow socket must not block the actor or accumulate unbounded updates.
            player.out = None;
        }
    }

    fn broadcast(&mut self, msg: ServerMsg) {
        for i in 0..4 {
            self.send(Seat(i), msg.clone());
        }
    }

    fn add(&mut self, seat: Seat, nickname: String, out: Outbox, token: String) {
        let i = seat.0 as usize;
        self.info.seats[i] = SeatInfo {
            nickname: Some(nickname),
            kind: SeatKind::Human,
        };
        self.players[i] = Some(Player {
            token,
            out: Some(out),
        });
        let token = self.players[i].as_ref().expect("just joined").token.clone();
        self.send(
            seat,
            ServerMsg::Joined {
                code: self.info.code.clone(),
                seat,
                token,
                room: self.info.clone(),
            },
        );
        self.broadcast(ServerMsg::Room(self.info.clone()));
    }

    fn join(&mut self, nickname: String, out: Outbox) -> Result<Seat, ErrorCode> {
        if self.info.started {
            return Err(ErrorCode::AlreadyStarted);
        }
        let index = self
            .info
            .seats
            .iter()
            .position(|s| s.kind == SeatKind::Empty)
            .ok_or(ErrorCode::RoomFull)?;
        let token = hex(&random_bytes::<16>()?);
        let seat = Seat(index as u8);
        self.add(seat, nickname, out, token);
        Ok(seat)
    }

    fn message(&mut self, seat: Seat, msg: ClientMsg) {
        let result = match msg {
            ClientMsg::StartGame if seat != self.info.host => Err(ErrorCode::NotHost),
            ClientMsg::StartGame if self.info.started => Err(ErrorCode::AlreadyStarted),
            ClientMsg::StartGame => {
                self.info.started = true;
                for seat in &mut self.info.seats {
                    if seat.kind == SeatKind::Empty {
                        seat.kind = SeatKind::Bot;
                    }
                }
                self.broadcast(ServerMsg::Room(self.info.clone()));
                Ok(())
            }
            ClientMsg::Act { .. } => Err(ErrorCode::NotStarted),
            _ => Err(ErrorCode::BadMessage),
        };
        if let Err(code) = result {
            self.send(seat, error(code));
        }
    }
}
