# Public-test fix 9 — yaku and han in the wait hint

Requested: when tenpai, the hint shows fixed yaku, possible yaku and the total han.

- `engine-wasm`: `win_preview(tiles, melds_json, win_kind, seat_wind, round_wind, riichi, tsumo)` decomposes the hand plus the winning tile, runs `engine::yaku::detect` on every reading and returns the best as JSON (`yaku` with han each, `han` total) or `null` when there is no yaku. Dora are not counted. Local yakuman follow `Rules::default()` (all on) — the room switch is not passed to the client yet. Test `preview_names_yaku_and_han`. Added `serde_json` to engine-wasm.
- `client/src/ui/hints.ts`: `waitYaku` (per wait, ron and tsumo readings), `doraCount` (next-tile rule over hand, melds and the win tile), `yakuSummary`: "확정: … / 가능: … / 합계 a~b판 (+도라 d)", or "역 없음 — 화료할 수 없는 대기입니다". Each wait tile in the panel shows its han or "역없음" (ron reading, tsumo if ron has none).
- Limits: situational yaku other than riichi/menzen-tsumo (ippatsu, haitei, rinshan, chankan) and ura-dora/aka-dora are not previewed; abilities' bonus han are not included.
- Tests: `hints.test.ts` summary split and dora count.
