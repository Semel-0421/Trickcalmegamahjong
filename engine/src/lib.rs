#![forbid(unsafe_code)]

pub mod ability;
pub mod action;
pub mod dice;
pub mod event;
pub mod fu;
pub mod game;
pub mod hand;
pub mod points;
pub mod round;
pub mod rules;
pub mod seed;
pub mod settle;
pub mod shanten;
pub mod tile;
pub mod view;
pub mod wall;
pub mod win;
pub mod yaku;

pub fn version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

#[cfg(test)]
mod tests {
    #[test]
    fn version_matches_cargo() {
        assert_eq!(crate::version(), "0.1.0");
    }
}
