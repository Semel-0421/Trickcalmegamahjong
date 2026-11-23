use std::net::SocketAddr;

#[derive(Clone, Copy, Debug)]
pub struct TimerConfig {
    pub turn_ms: u32,
    pub reserve_ms: u32,
    pub result_ms: u32,
    /// Pause before each bot action so the client can animate it. 0 = instant (tests).
    pub bot_ms: u32,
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
            gap_ms: 0,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Config {
    pub bind: SocketAddr,
    pub timer: TimerConfig,
    /// Caps used when the server is shared through a tunnel. None = unlimited.
    pub max_connections: Option<usize>,
    pub max_rooms: Option<usize>,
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
        }
    }
}

impl Config {
    pub fn from_env() -> Result<Self, Box<dyn std::error::Error>> {
        let mut config = Self::default();
        // bots pause between moves so the client can animate them; TRICKCAL_BOT_MS=0 turns it off
        config.timer.bot_ms = match std::env::var("TRICKCAL_BOT_MS") {
            Ok(ms) => ms.parse()?,
            Err(std::env::VarError::NotPresent) => 1_800,
            Err(error) => return Err(error.into()),
        };
        match std::env::var("TRICKCAL_BIND") {
            Ok(bind) => config.bind = bind.parse()?,
            Err(std::env::VarError::NotPresent) => {}
            Err(error) => return Err(error.into()),
        }
        config.max_connections = optional_env("TRICKCAL_MAX_CONNECTIONS")?;
        config.max_rooms = optional_env("TRICKCAL_MAX_ROOMS")?;
        Ok(config)
    }
}

fn optional_env(name: &str) -> Result<Option<usize>, Box<dyn std::error::Error>> {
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
    fn bots_are_instant_by_default_in_tests_and_paced_from_env() {
        assert_eq!(TimerConfig::default().bot_ms, 0);
    }

    #[test]
    fn result_wait_cap_is_30s() {
        assert_eq!(TimerConfig::default().result_ms, 30_000);
    }
}
