pub const ALPHABET: &[u8] = b"23456789ABCDEFGHJKMNPQRSTUVWXYZ";

pub fn new_code(rng: &mut impl rand::Rng, taken: impl Fn(&str) -> bool) -> String {
    use rand::RngExt;
    loop {
        let code: String = (0..6)
            .map(|_| ALPHABET[rng.random_range(0..ALPHABET.len())] as char)
            .collect();
        if !taken(&code) {
            return code;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::{SeedableRng, rngs::SmallRng};
    use std::collections::HashSet;

    #[test]
    fn code_alphabet_and_length() {
        let mut rng = SmallRng::seed_from_u64(1);
        for _ in 0..100 {
            let code = new_code(&mut rng, |_| false);
            assert_eq!(code.len(), 6);
            assert!(code.bytes().all(|b| ALPHABET.contains(&b)));
        }
    }

    #[test]
    fn codes_unique() {
        let mut rng = SmallRng::seed_from_u64(2);
        let mut taken = HashSet::new();
        for _ in 0..5_000 {
            let mut replay = rng.clone();
            let first = new_code(&mut rng, |c| taken.contains(c));
            assert!(taken.insert(first));
            // Replay forces the previous candidate to collide, on every iteration.
            let second = new_code(&mut replay, |c| taken.contains(c));
            assert!(taken.insert(second));
            rng = replay;
        }
        assert_eq!(taken.len(), 10_000);
    }
}
