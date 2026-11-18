use std::net::SocketAddr;

#[derive(Clone, Copy, Debug)]
pub struct TimerConfig {
    pub turn_ms: u32,
    pub reserve_ms: u32,
    pub result_ms: u32,
}

impl Default for TimerConfig {
    fn default() -> Self {
        Self {
            turn_ms: 5_000,
            reserve_ms: 20_000,
            result_ms: 30_000,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Config {
    pub bind: SocketAddr,
    pub timer: TimerConfig,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            bind: SocketAddr::from(([127, 0, 0, 1], 8787)),
            timer: TimerConfig::default(),
        }
    }
}

impl Config {
    pub fn from_env() -> Result<Self, Box<dyn std::error::Error>> {
        let mut config = Self::default();
        match std::env::var("TRICKCAL_BIND") {
            Ok(bind) => config.bind = bind.parse()?,
            Err(std::env::VarError::NotPresent) => {}
            Err(error) => return Err(error.into()),
        }
        Ok(config)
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
    fn result_wait_cap_is_30s() {
        assert_eq!(TimerConfig::default().result_ms, 30_000);
    }
}
