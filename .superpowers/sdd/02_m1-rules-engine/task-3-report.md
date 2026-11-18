# Task 3 report
Rules config. File: engine/src/rules.rs (+ `pub mod rules`).
Tests (3): default_rules_enable_all_local_yakuman (plan), constants_match_design, rules_types_derive_serde (compile-time check; engine has no serde_json dependency so no wire round trip yet).
Notes: Rules/LocalYakumanSet/GameLength derive Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize. consts: START_SCORE, RIICHI_DEPOSIT, NOTEN_PENALTY_TOTAL, HONBA_HAN_CAP, UMA ([i64;4]), PLACEMENT_DIVISOR, plus TOTAL_POINTS = 100_000_000 (for the conservation test in Task 12). No deviations.
