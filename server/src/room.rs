use crate::play::{Delivery, Play};
use crate::timer::Clocks;
use crate::{
    config::TimerConfig,
    rooms::{Outbox, Registry, error},
};
use bot::{BotProfile, choose};
use engine::action::Action;
use engine::{rules::GameLength, seed::GameSeed, tile::Seat};
use protocol::{ClientMsg, ErrorCode, RoomInfo, SeatInfo, SeatKind, ServerMsg};
use rand::{TryRng, rngs::SysRng};
use std::{sync::Weak, time::Duration};
use tokio::sync::{mpsc, oneshot};
use tokio::time::Instant;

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
    timer: TimerConfig,
    clocks: Clocks,
    #[cfg(test)]
    seed: Option<GameSeed>,
    play: Option<Play>,
    game_over_deadline: Option<tokio::time::Instant>,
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
    timer: TimerConfig,
    #[cfg(test)] seed: Option<GameSeed>,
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
        timer,
        clocks: Clocks::new(timer),
        #[cfg(test)]
        seed,
        play: None,
        game_over_deadline: None,
    };
    room.add(Seat(0), host, out, token);
    let mut idle_deadline = tokio::time::Instant::now() + Duration::from_secs(30 * 60);
    tokio::spawn(async move {
        loop {
            let deadline = room.game_over_deadline.unwrap_or(idle_deadline);
            let decision = room.clocks.next().filter(|(at, _)| *at < deadline);
            let wake = decision.map_or(deadline, |(at, _)| at);
            if Instant::now() >= wake {
                let Some((_, seat)) = decision else { break };
                if room.expire(seat).is_err() {
                    break;
                }
                idle_deadline = Instant::now() + Duration::from_secs(30 * 60);
                continue;
            }
            let Ok(Some(command)) = tokio::time::timeout_at(wake, rx.recv()).await else {
                if rx.is_closed() {
                    break;
                }
                continue;
            };
            if tokio::time::Instant::now() > deadline {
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
            ClientMsg::StartGame => self.start(),
            ClientMsg::Act { action } => self.apply(seat, action).and_then(|_| self.drive_bots()),
            _ => Err(ErrorCode::BadMessage),
        };
        if let Err(code) = result {
            self.send(seat, error(code));
        }
    }

    fn deliver(&mut self, messages: Vec<Delivery>) {
        if messages
            .iter()
            .any(|(_, msg)| matches!(msg, ServerMsg::WallCommit { .. }))
        {
            self.clocks = Clocks::new(self.timer);
        }
        let now = Instant::now();
        self.clocks.sync(
            std::array::from_fn(|i| {
                self.info.seats[i].kind == SeatKind::Human
                    && self
                        .play
                        .as_ref()
                        .is_some_and(|play| !play.game.legal_actions(Seat(i as u8)).is_empty())
            }),
            now,
        );
        for (seat, mut msg) in messages {
            if let (Some(seat), ServerMsg::Update { timer, .. }) = (seat, &mut msg) {
                *timer = self.clocks.info(seat, now);
            }
            if matches!(msg, ServerMsg::GameOver { .. }) {
                self.game_over_deadline =
                    Some(tokio::time::Instant::now() + Duration::from_secs(5 * 60));
            }
            if let Some(seat) = seat {
                self.send(seat, msg);
            } else {
                self.broadcast(msg);
            }
        }
    }

    fn start(&mut self) -> Result<(), ErrorCode> {
        let seed = GameSeed(random_bytes()?);
        #[cfg(test)]
        let seed = self.seed.unwrap_or(seed);
        let play = Play::new(self.info.length, self.timer, seed)?;
        let opening = play.opening();
        self.play = Some(play);
        self.info.started = true;
        for seat in &mut self.info.seats {
            if seat.kind == SeatKind::Empty {
                seat.kind = SeatKind::Bot;
            }
        }
        self.broadcast(ServerMsg::Room(self.info.clone()));
        self.broadcast(ServerMsg::Started);
        self.deliver(opening);
        self.drive_bots()
    }

    fn apply(&mut self, seat: Seat, action: Action) -> Result<(), ErrorCode> {
        let messages =
            self.play
                .as_mut()
                .ok_or(ErrorCode::NotStarted)?
                .apply(seat, action, random_bytes)?;
        self.clocks.finish(seat, Instant::now());
        self.deliver(messages);
        Ok(())
    }

    fn expire(&mut self, seat: Seat) -> Result<(), ErrorCode> {
        let view = self
            .play
            .as_ref()
            .ok_or(ErrorCode::NotStarted)?
            .game
            .view(seat);
        let action = if view.legal_actions.contains(&Action::Pass) {
            Action::Pass
        } else {
            view.my_draw
                .into_iter()
                .chain(view.my_hand.into_iter().rev())
                .map(Action::Discard)
                .find(|action| view.legal_actions.contains(action))
                .ok_or(ErrorCode::IllegalAction)?
        };
        self.apply(seat, action)?;
        self.drive_bots()
    }

    fn drive_bots(&mut self) -> Result<(), ErrorCode> {
        loop {
            let play = self.play.as_ref().ok_or(ErrorCode::NotStarted)?;
            let Some(seat) = (0..4).map(Seat).find(|s| {
                self.info.seats[s.0 as usize].kind == SeatKind::Bot
                    && !play.game.legal_actions(*s).is_empty()
            }) else {
                break;
            };
            let action = choose(&play.game.view(seat), &BotProfile::standard());
            self.apply(seat, action)?;
        }
        Ok(())
    }
}
