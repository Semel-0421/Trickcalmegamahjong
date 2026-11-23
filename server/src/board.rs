use crate::{apostle::catalog, rooms::Outbox};
use protocol::{BoardRoom, RoomInfo, SeatKind, ServerMsg};
use std::{collections::HashMap, time::Duration};
use tokio::{
    sync::mpsc,
    time::{Instant, sleep_until},
};

const DEBOUNCE: Duration = Duration::from_millis(250);

#[derive(Clone)]
pub(crate) struct Lobby(mpsc::UnboundedSender<Command>);

enum Command {
    Update(String, Option<BoardRoom>),
    Subscribe(Outbox),
    Unsubscribe(Outbox),
}

impl Lobby {
    pub fn spawn() -> Self {
        let (tx, mut rx) = mpsc::unbounded_channel();
        tokio::spawn(async move {
            let mut rooms = HashMap::<String, (u64, BoardRoom)>::new();
            let mut subscribers = Vec::<Outbox>::new();
            let mut sequence = 0;
            let mut deadline = None;
            loop {
                tokio::select! {
                    biased;
                    () = async { sleep_until(deadline.unwrap()).await }, if deadline.is_some() => {
                        deadline = None;
                        let msg = snapshot(&rooms);
                        subscribers.retain(|out| out.try_send(msg.clone()).is_ok());
                    }
                    command = rx.recv() => match command {
                        Some(Command::Update(code, room)) => {
                            let changed = match room {
                                Some(room) => {
                                    let entry = rooms.entry(code).or_insert_with(|| {
                                        sequence += 1;
                                        (sequence, room.clone())
                                    });
                                    entry.1 = room;
                                    true
                                }
                                None => rooms.remove(&code).is_some(),
                            };
                            if changed && deadline.is_none() {
                                deadline = Some(Instant::now() + DEBOUNCE);
                            }
                        }
                        Some(Command::Subscribe(out)) => {
                            if out.try_send(snapshot(&rooms)).is_ok() && out.try_send(catalog()).is_ok() {
                                subscribers.push(out);
                            }
                        }
                        Some(Command::Unsubscribe(out)) => subscribers.retain(|sub| !sub.same(&out)),
                        None => break,
                    }
                }
            }
        });
        Self(tx)
    }

    pub fn update(&self, room: &RoomInfo) {
        if !room.public {
            // A room switched to private from the waiting room leaves the board.
            let _ = self.0.send(Command::Update(room.code.clone(), None));
            return;
        }
        let humans = room
            .seats
            .iter()
            .filter(|seat| matches!(seat.kind, SeatKind::Human | SeatKind::Disconnected))
            .count() as u8;
        let host_connected = room.seats[usize::from(room.host.0)].kind == SeatKind::Human;
        let listed = (!room.started && host_connected && humans < 4).then(|| BoardRoom {
            code: room.code.clone(),
            host: room.seats[usize::from(room.host.0)]
                .nickname
                .clone()
                .expect("host seat"),
            length: room.length,
            humans,
        });
        let _ = self.0.send(Command::Update(room.code.clone(), listed));
    }

    pub fn remove(&self, code: String) {
        let _ = self.0.send(Command::Update(code, None));
    }

    pub fn subscribe(&self, out: Outbox) {
        let _ = self.0.send(Command::Subscribe(out));
    }

    pub fn unsubscribe(&self, out: Outbox) {
        let _ = self.0.send(Command::Unsubscribe(out));
    }
}

fn snapshot(rooms: &HashMap<String, (u64, BoardRoom)>) -> ServerMsg {
    let mut rows: Vec<_> = rooms.values().collect();
    rows.sort_unstable_by_key(|(sequence, _)| std::cmp::Reverse(*sequence));
    ServerMsg::Board {
        rooms: rows
            .into_iter()
            .take(100)
            .map(|(_, room)| room.clone())
            .collect(),
    }
}
