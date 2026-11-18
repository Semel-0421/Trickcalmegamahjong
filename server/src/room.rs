use crate::catalog::{self, catalog};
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
use rand::{
    SeedableRng, TryRng,
    rngs::{StdRng, SysRng},
};
use std::{sync::Weak, time::Duration};
use tokio::sync::{mpsc, oneshot};
use tokio::time::Instant;

#[derive(Clone)]
pub struct RoomHandle {
    tx: mpsc::Sender<Command>,
}

enum Command {
    Closed(Seat, Outbox),
    Reconnect(String, Outbox, oneshot::Sender<Result<Seat, ErrorCode>>),
    Join {
        nickname: String,
        out: Outbox,
        reply: oneshot::Sender<Result<Seat, ErrorCode>>,
    },
    Message {
        seat: Seat,
        out: Outbox,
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

    pub(crate) async fn reconnect(&self, token: String, out: Outbox) -> Result<Seat, ErrorCode> {
        let (reply, rx) = oneshot::channel();
        self.tx
            .send(Command::Reconnect(token, out, reply))
            .await
            .map_err(|_| ErrorCode::RoomNotFound)?;
        rx.await.map_err(|_| ErrorCode::RoomNotFound)?
    }

    pub(crate) async fn send(
        &self,
        seat: Seat,
        out: Outbox,
        msg: ClientMsg,
    ) -> Result<(), ErrorCode> {
        self.tx
            .send(Command::Message { seat, out, msg })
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
    wall_history: Vec<ServerMsg>,
    result_deadline: Option<Instant>,
    ready: [bool; 4],
    tx: mpsc::WeakSender<Command>,
    disconnected_deadline: Option<Instant>,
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

#[allow(clippy::too_many_arguments)]
pub(crate) fn spawn_room(
    code: String,
    length: GameLength,
    host: String,
    public: bool,
    host_apostle: Option<protocol::ApostleChoice>,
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
                apostle: None,
                personality: None,
            }),
            public,
            locked: false,
            started: false,
        },
        players: std::array::from_fn(|_| None),
        timer,
        clocks: Clocks::new(timer),
        #[cfg(test)]
        seed,
        play: None,
        wall_history: Vec::new(),
        result_deadline: None,
        ready: [false; 4],
        tx: tx.downgrade(),
        disconnected_deadline: None,
        game_over_deadline: None,
    };
    room.add(Seat(0), host, out, token, host_apostle)?;
    let mut idle_deadline = tokio::time::Instant::now() + Duration::from_secs(30 * 60);
    tokio::spawn(async move {
        loop {
            let deadline = room
                .game_over_deadline
                .unwrap_or(idle_deadline)
                .min(room.disconnected_deadline.unwrap_or(idle_deadline));
            let decision = room.clocks.next().filter(|(at, _)| *at < deadline);
            let wake = decision
                .map_or(deadline, |(at, _)| at)
                .min(room.result_deadline.unwrap_or(deadline));
            if Instant::now() >= wake {
                if wake == deadline {
                    break;
                }
                let result = if room.result_deadline == Some(wake) {
                    room.next_round()
                } else {
                    room.expire(decision.expect("decision deadline").1)
                };
                if result.is_err() {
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
                Command::Closed(seat, out) => room.disconnect(seat, &out),
                Command::Reconnect(token, out, reply) => {
                    let _ = reply.send(room.reconnect(&token, out));
                }
                Command::Message { seat, out, msg } => {
                    if room.matches(seat, &out) {
                        room.message(seat, msg);
                    }
                }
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
            // Keep the connection identity until its queued close is processed.
        }
    }

    fn broadcast(&mut self, msg: ServerMsg) {
        for i in 0..4 {
            self.send(Seat(i), msg.clone());
        }
    }

    fn add(
        &mut self,
        seat: Seat,
        nickname: String,
        out: Outbox,
        token: String,
        apostle: Option<protocol::ApostleChoice>,
    ) -> Result<(), ErrorCode> {
        let i = seat.0 as usize;
        self.info.seats[i] = SeatInfo {
            nickname: Some(nickname),
            kind: SeatKind::Human,
            apostle: None,
            personality: None,
        };
        if let Some(choice) = apostle {
            catalog::apply_choice(&mut self.info.seats[i], choice.apostle, choice.personality)?;
        }
        self.watch(seat, out.clone());
        self.disconnected_deadline = None;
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
        self.send(
            seat,
            ServerMsg::Catalog {
                apostles: catalog().to_vec(),
            },
        );
        self.broadcast(ServerMsg::Room(self.info.clone()));
        Ok(())
    }

    fn watch(&self, seat: Seat, out: Outbox) {
        let tx = self.tx.clone();
        tokio::spawn(async move {
            out.closed().await;
            if let Some(tx) = tx.upgrade() {
                let _ = tx.send(Command::Closed(seat, out)).await;
            }
        });
    }

    fn matches(&self, seat: Seat, out: &Outbox) -> bool {
        self.players[seat.0 as usize]
            .as_ref()
            .and_then(|p| p.out.as_ref())
            .is_some_and(|current| current.same(out))
    }

    fn disconnect(&mut self, seat: Seat, out: &Outbox) {
        if !self.matches(seat, out) {
            return;
        }
        let i = seat.0 as usize;
        self.players[i].as_mut().unwrap().out = None;
        self.info.seats[i].kind = SeatKind::Disconnected;
        self.clocks.finish(seat, Instant::now());
        if !self
            .info
            .seats
            .iter()
            .any(|seat| seat.kind == SeatKind::Human)
        {
            self.disconnected_deadline = Some(Instant::now() + Duration::from_secs(120));
        }
        self.broadcast(ServerMsg::Room(self.info.clone()));
        if self.play.is_some() {
            let _ = self.advance_if_ready().and_then(|_| self.drive_bots());
        }
    }

    fn reconnect(&mut self, token: &str, out: Outbox) -> Result<Seat, ErrorCode> {
        let i = self
            .players
            .iter()
            .position(|p| p.as_ref().is_some_and(|p| p.token == token))
            .ok_or(ErrorCode::BadToken)?;
        let seat = Seat(i as u8);
        if let Some(previous) = self.players[i].as_mut().unwrap().out.replace(out.clone()) {
            previous.close();
        }
        self.watch(seat, out);
        self.info.seats[i].kind = SeatKind::Human;
        self.disconnected_deadline = None;
        self.broadcast(ServerMsg::Room(self.info.clone()));
        for msg in self.wall_history.clone() {
            self.send(seat, msg);
        }
        self.send(
            seat,
            ServerMsg::Catalog {
                apostles: catalog().to_vec(),
            },
        );
        if let Some(play) = &self.play {
            let msg = ServerMsg::Update {
                view: play.game.view(seat),
                events: Vec::new(),
                timer: Box::new(self.clocks.info(Instant::now())),
            };
            self.deliver(vec![(Some(seat), msg)]);
        }
        Ok(seat)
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
        self.add(seat, nickname, out, token, None)?;
        Ok(seat)
    }

    fn message(&mut self, seat: Seat, msg: ClientMsg) {
        let result = match msg {
            ClientMsg::StartGame if seat != self.info.host => Err(ErrorCode::NotHost),
            ClientMsg::StartGame if self.info.started => Err(ErrorCode::AlreadyStarted),
            ClientMsg::StartGame => self.start(),
            ClientMsg::ChooseApostle {
                apostle,
                personality,
            } => {
                if self.info.locked {
                    Err(ErrorCode::Locked)
                } else if !matches!(self.info.seats[seat.0 as usize].kind, SeatKind::Human) {
                    Err(ErrorCode::BadMessage)
                } else {
                    match catalog::apply_choice(
                        &mut self.info.seats[seat.0 as usize],
                        apostle,
                        personality,
                    ) {
                        Ok(()) => {
                            self.broadcast(ServerMsg::Room(self.info.clone()));
                            Ok(())
                        }
                        Err(code) => Err(code),
                    }
                }
            }
            ClientMsg::NextRound => {
                if self.result_deadline.is_some() {
                    self.ready[seat.0 as usize] = true;
                }
                self.advance_if_ready()
            }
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
        if self.result_deadline.is_none()
            && self
                .play
                .as_ref()
                .is_some_and(|play| play.game.is_between_rounds())
        {
            self.result_deadline = Some(now + Duration::from_millis(self.timer.result_ms.into()));
            self.ready = [false; 4];
        }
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
            if let ServerMsg::Update { timer, .. } = &mut msg {
                **timer = self.clocks.info(now);
            }
            if matches!(
                msg,
                ServerMsg::WallCommit { .. } | ServerMsg::WallReveal { .. }
            ) {
                self.wall_history.push(msg.clone());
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
        let apostles = self.prepare_apostles_for_start()?;
        let seed = GameSeed(random_bytes()?);
        #[cfg(test)]
        let seed = self.seed.unwrap_or(seed);
        let play = Play::new(self.info.length, seed, apostles)?;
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
        let messages = self
            .play
            .as_mut()
            .ok_or(ErrorCode::NotStarted)?
            .apply(seat, action)?;
        self.clocks.finish(seat, Instant::now());
        self.deliver(messages);
        Ok(())
    }

    fn advance_if_ready(&mut self) -> Result<(), ErrorCode> {
        if self.result_deadline.is_some()
            && self
                .info
                .seats
                .iter()
                .zip(self.ready)
                .all(|(seat, ready)| seat.kind != SeatKind::Human || ready)
        {
            self.next_round()?;
        }
        Ok(())
    }

    fn next_round(&mut self) -> Result<(), ErrorCode> {
        let messages = self
            .play
            .as_mut()
            .ok_or(ErrorCode::NotStarted)?
            .start_next_round(random_bytes)?;
        self.result_deadline = None;
        self.deliver(messages);
        self.drive_bots()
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

    fn prepare_apostles_for_start(&mut self) -> Result<[protocol::SeatApostle; 4], ErrorCode> {
        let mut rng = StdRng::try_from_rng(&mut SysRng).map_err(|_| ErrorCode::BadMessage)?;
        for seat in &mut self.info.seats {
            match seat.kind {
                SeatKind::Human if seat.apostle.is_none() => {
                    return Err(ErrorCode::ApostleMissing);
                }
                SeatKind::Human => {
                    let meta = bot::ability::find_apostle(seat.apostle.as_ref().unwrap())
                        .ok_or(ErrorCode::UnknownApostle)?;
                    if bot::ability::is_resonance_apostle(&meta.apostle)
                        && seat.personality.is_none()
                    {
                        return Err(ErrorCode::NeedPersonality);
                    }
                }
                SeatKind::Disconnected if seat.apostle.is_none() => {
                    catalog::assign_random_apostle(seat, &mut rng);
                }
                SeatKind::Empty | SeatKind::Bot if seat.apostle.is_none() => {
                    catalog::assign_random_apostle(seat, &mut rng);
                }
                _ => {}
            }
        }
        self.info.locked = true;
        catalog::seat_apostles(&self.info.seats)
    }

    fn drive_bots(&mut self) -> Result<(), ErrorCode> {
        loop {
            let play = self.play.as_ref().ok_or(ErrorCode::NotStarted)?;
            let Some(seat) = (0..4).map(Seat).find(|s| {
                matches!(
                    self.info.seats[s.0 as usize].kind,
                    SeatKind::Bot | SeatKind::Disconnected
                ) && !play.game.legal_actions(*s).is_empty()
            }) else {
                break;
            };
            let action = choose(&play.game.view(seat), &BotProfile::standard());
            self.apply(seat, action)?;
        }
        Ok(())
    }
}
