# M5 lobby — Planner preflight (2026-11-19)

Scope: read-only check of `docs/plans/06_m5-lobby.md` Task 1–4 against `data/abilities.csv`, `bot/src/ability.rs`, and `protocol/src/lib.rs` before Codex starts Task 1.

## Pass

- `server` already depends on `bot`; `all_abilities()` parses 137 rows (`parses_137_abilities`).
- CSV header matches `parse_abilities` (`종족,사도,성격,엘다인,능력명,발동시점,제한,효과,유형`).
- Resonance apostles in CSV align with design: `우로스`, `비비(신성)` (성격 column `공명`).
- `RoomInfo` / `SeatInfo` / `CreateRoom` extension points are clear; no protocol fields yet (expected).

## Gaps — Codex must fix in Task 1 (do not guess)

1. **`AbilityMeta` drops CSV columns.** Parser reads `성격` and `효과` but does not store them (`bot/src/ability.rs` push only race, apostle, eldain, name, trigger, limit, kind). `ApostleInfo` in the plan needs `personality`, `effect`, and displayable `limit`. Extend `AbilityMeta` + tests; build `Catalog` from `all_abilities()`.
2. **Personality enum vs CSV.** Catalog default personality for non-resonance rows comes from CSV (순수, 냉정, 광기, 활발, 우울). Rows with `공명` are resonance: catalog marks them (e.g. `Personality::Resonance` or `needs_personality_choice: true`); seat choice is one of the five play personalities, not `공명`.
3. **`limit` display.** `Limit` is `PerGame(u8)` or `Stack(String)` in Rust. UI needs the same text users see in `04_사도능력.md` — add `limit_display: String` on `ApostleInfo` (format in server from `Limit` + CSV where needed).
4. **`kind` in UI.** `AbilityKind` is English enum in `bot`. Either map to Korean labels in server for `ApostleInfo.kind` or document a client map in Task 3; pick one in Task 1 commit message.
5. **Interim client `0492fb1`.** `봇과 바로 대국` bypasses apostle picker; keep tests from breaking until Task 3 replaces flow (`practice_picks_apostle_then_starts`).

## Task 2+ notes (no blockers)

- `Subscribe` / `Board` messages not in protocol yet (Task 2).
- M3 bounded outbox pattern applies to slow board subscribers (plan Review Focus 4).

## Planner verdict

**Task 1 may start** after extending `AbilityMeta` and documenting resonance name list in tests (`우로스`, `비비(신성)`).