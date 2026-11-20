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
                start.get_or_insert(now + Duration::from_millis(self.config.gap_ms.into()));
            } else {
                *start = None;
            }
        }
    }

    pub fn finish(&mut self, seat: Seat, now: Instant) {
        let i = seat.0 as usize;
        if let Some(start) = self.started[i].take() {
            self.reserve[i] = self.reserve[i].saturating_sub(
                now.saturating_duration_since(start)
                    .saturating_sub(self.turn()),
            );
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

    pub fn info(&self, now: Instant) -> TimerInfo {
        TimerInfo {
            acting: self
                .started
                .iter()
                .enumerate()
                .filter_map(|(i, start)| start.map(|_| Seat(i as u8)))
                .collect(),
            turn_ms_left: self.started.map(|start| {
                start.map_or(0, |s| {
                    self.turn()
                        .saturating_sub(now.saturating_duration_since(s))
                        .as_millis() as u32
                })
            }),
            reserve_ms_left: std::array::from_fn(|i| {
                self.started[i].map_or(0, |start| {
                    self.reserve[i]
                        .saturating_sub(
                            now.saturating_duration_since(start)
                                .saturating_sub(self.turn()),
                        )
                        .as_millis() as u32
                })
            }),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reserve_used_only_after_5s() {
        let mut clocks = Clocks::new(TimerConfig::default());
        let start = Instant::now();
        clocks.sync([true, false, false, false], start);
        let now = start + Duration::from_secs(7);
        clocks.finish(Seat(0), now);
        assert_eq!(clocks.info(now).reserve_ms_left[0], 0);
        clocks.sync([true, false, false, false], now);
        assert_eq!(clocks.info(now).reserve_ms_left[0], 18_000);
    }

    #[test]
    fn gap_does_not_consume_time() {
        let config = TimerConfig {
            turn_ms: 10_000,
            reserve_ms: 30_000,
            gap_ms: 1_500,
            ..TimerConfig::default()
        };
        let mut clocks = Clocks::new(config);
        let start = Instant::now();
        clocks.sync([true, false, false, false], start);
        let info = clocks.info(start + Duration::from_millis(1_500));
        assert_eq!(info.turn_ms_left[0], 10_000);
        assert_eq!(info.reserve_ms_left[0], 30_000);
        let (deadline, _) = clocks.next().unwrap();
        assert_eq!(deadline, start + Duration::from_millis(41_500));
    }

    #[test]
    fn timer_info_all_seats() {
        let mut clocks = Clocks::new(TimerConfig::default());
        let start = Instant::now();
        clocks.sync([false, true, false, true], start);
        let info = clocks.info(start + Duration::from_secs(1));
        assert_eq!(info.acting, [Seat(1), Seat(3)]);
        assert_eq!(info.turn_ms_left, [0, 4_000, 0, 4_000]);
    }
}
