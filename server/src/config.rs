use protocol::BotSpeed;
use std::{net::SocketAddr, path::PathBuf};

const NORMAL_BOT_MS: u32 = 800;
const NORMAL_JITTER_MS: u32 = 150;

#[derive(Clone, Copy, Debug)]
pub struct TimerConfig {
    pub turn_ms: u32,
    pub reserve_ms: u32,
    pub result_ms: u32,
    /// Pause before each bot action so the client can animate it. 0 = instant (tests).
    pub bot_ms: u32,
    pub bot_jitter_ms: u32,
    /// Animation gap at the start of each turn that does not consume time. 0 in tests.
    pub gap_ms: u32,
}

impl Default for TimerConfig {
    fn default() -> Self {
        Self {
            turn_ms: 5_000,
            reserve_ms: 20_000,
            result_ms: 30_000,
            bot_ms: 0,
            bot_jitter_ms: 0,
            gap_ms: 0,
        }
    }
}

impl TimerConfig {
    pub fn bot_delay_bounds(&self, speed: Option<BotSpeed>) -> (u32, u32) {
        let (base, jitter) = match speed {
            Some(BotSpeed::Normal) => (NORMAL_BOT_MS, NORMAL_JITTER_MS),
            Some(BotSpeed::Fast) => (300, 0),
            Some(BotSpeed::Instant) => (0, 0),
            None => (self.bot_ms, self.bot_jitter_ms),
        };
        (base.saturating_sub(jitter), base.saturating_add(jitter))
    }
}

#[derive(Clone, Debug)]
pub struct Config {
    pub bind: SocketAddr,
    pub timer: TimerConfig,
    /// Caps used when the server is shared through a tunnel. None = unlimited.
    pub max_connections: Option<usize>,
    pub max_rooms: Option<usize>,
    /// Directory holding `player-app.json` and built player APKs (`TRICKCAL_DOWNLOAD_DIR`).
    pub download_dir: PathBuf,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            bind: SocketAddr::from(([127, 0, 0, 1], 8787)),
            timer: TimerConfig {
                gap_ms: 1_500,
                ..TimerConfig::default()
            },
            max_connections: None,
            max_rooms: None,
            download_dir: crate::secrets::admin_dir().join("downloads"),
        }
    }
}

impl Config {
    pub fn from_env() -> Result<Self, Box<dyn std::error::Error>> {
        let mut config = Self::default();
        // An explicit server default is fixed, including 0 for unpaced browser checks.
        let (bot_ms, bot_jitter_ms) = optional_env("TRICKCAL_BOT_MS")?
            .map_or((NORMAL_BOT_MS, NORMAL_JITTER_MS), |ms| (ms, 0));
        config.timer.bot_ms = bot_ms;
        config.timer.bot_jitter_ms = bot_jitter_ms;
        match std::env::var("TRICKCAL_BIND") {
            Ok(bind) => config.bind = bind.parse()?,
            Err(std::env::VarError::NotPresent) => {}
            Err(error) => return Err(error.into()),
        }
        config.max_connections = optional_env("TRICKCAL_MAX_CONNECTIONS")?;
        config.max_rooms = optional_env("TRICKCAL_MAX_ROOMS")?;
        if let Ok(dir) = std::env::var("TRICKCAL_DOWNLOAD_DIR") {
            let trimmed = dir.trim();
            if !trimmed.is_empty() {
                config.download_dir = PathBuf::from(trimmed);
            }
        }
        Ok(config)
    }
}

fn optional_env<T>(name: &str) -> Result<Option<T>, Box<dyn std::error::Error>>
where
    T: std::str::FromStr,
    T::Err: std::error::Error + 'static,
{
    match std::env::var(name) {
        Ok(value) => Ok(Some(value.parse()?)),
        Err(std::env::VarError::NotPresent) => Ok(None),
        Err(error) => Err(error.into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn config_defaults() {
        let config = Config::default();
        assert_eq!(config.bind, "127.0.0.1:8787".parse::<SocketAddr>().unwrap());
        assert_eq!(config.timer.turn_ms, 5_000);
        assert_eq!(config.timer.reserve_ms, 20_000);
    }

    #[test]
    fn bot_speed_bounds_and_legacy_default() {
        let timer = TimerConfig {
            bot_ms: NORMAL_BOT_MS,
            bot_jitter_ms: NORMAL_JITTER_MS,
            ..TimerConfig::default()
        };
        assert_eq!(timer.bot_delay_bounds(None), (650, 950));
        assert_eq!(timer.bot_delay_bounds(Some(BotSpeed::Normal)), (650, 950));
        assert_eq!(timer.bot_delay_bounds(Some(BotSpeed::Fast)), (300, 300));
        assert_eq!(timer.bot_delay_bounds(Some(BotSpeed::Instant)), (0, 0));
        assert_eq!(Config::default().timer.bot_delay_bounds(None), (0, 0));
    }

    #[test]
    fn result_wait_cap_is_30s() {
        assert_eq!(TimerConfig::default().result_ms, 30_000);
    }
}
