use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub fn engine_version() -> String {
    engine::version().to_string()
}

#[cfg(test)]
mod tests {
    #[test]
    fn version_matches_engine() {
        assert_eq!(crate::engine_version(), engine::version());
    }
}
