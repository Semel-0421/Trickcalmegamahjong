use crate::config::TimerConfig;
use engine::tile::Seat;
use protocol::TimerInfo;
use std::time::Duration;
use tokio::time::Instant;

pub(crate) struct Clocks {
    config: TimerConfig,
    started: [Option<Instant>; 4],
    reserve: [Duration; 4],
}

impl Clocks {
    pub fn new(config: TimerConfig) -> Self {
        Self {
            config,
            started: [None; 4],
            reserve: [Duration::from_millis(config.reserve_ms.into()); 4],
        }
    }

    fn turn(&self) -> Duration {
        Duration::from_millis(self.config.turn_ms.into())
    }

    pub fn sync(&mut self, active: [bool; 4], now: Instant) {
        for (start, active) in self.started.iter_mut().zip(active) {
            if active {
                start.get_or_insert(now);
            } else {
                *start = None;
            }
        }
    }

    pub fn finish(&mut self, seat: Seat, now: Instant) {
        let i = seat.0 as usize;
        if let Some(start) = self.started[i].take() {
            self.reserve[i] =
                self.reserve[i].saturating_sub((now - start).saturating_sub(self.turn()));
        }
    }

    pub fn next(&self) -> Option<(Instant, Seat)> {
        self.started
            .iter()
            .enumerate()
            .filter_map(|(i, start)| {
                Some(((*start)? + self.turn() + self.reserve[i], Seat(i as u8)))
            })
            .min()
    }

    pub fn info(&self, seat: Seat, now: Instant) -> TimerInfo {
        let start = self.started[seat.0 as usize];
        TimerInfo {
            seat: start.map(|_| seat),
            turn_ms_left: start.map_or(0, |s| {
                self.turn().saturating_sub(now - s).as_millis() as u32
            }),
            reserve_ms_left: std::array::from_fn(|i| {
                self.reserve[i]
                    .saturating_sub(
                        self.started[i]
                            .map_or(Duration::ZERO, |s| (now - s).saturating_sub(self.turn())),
                    )
                    .as_millis() as u32
            }),
        }
    }
}
