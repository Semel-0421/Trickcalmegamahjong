# Master plan — Trickcal Fantasy Mahjong

Status: approved direction (2026-11-18). Each milestone gets its own detailed plan (`docs/plans/NN_<name>.md` + `.ko.md`) written by Claude before Codex starts it. Design source of truth: `docs/design/`, `data/abilities.csv`.

## Architecture

| Part | Tech | Notes |
|---|---|---|
| `engine/` | Rust crate, no I/O | Pure rules engine: `step(state, input) -> (state, events)`, seeded RNG (one generator for everything), per-player view builder. Deterministic. |
| `engine-wasm/` | Rust → WebAssembly (wasm-bindgen) | Exposes engine types and hand/score helpers to the client (hints, result screens, offline practice vs bots). |
| `server/` | Rust (axum + WebSocket) | Uses `engine` natively. Rooms, lobby board, matching, timers, bot seats, auth. Server-authoritative: clients only send inputs and receive their own view. |
| `bot/` | Rust crate | Rule-based bot (efficiency + basic defense). Used for empty seats, disconnects and simulations. |
| `sim/` | Rust binary | Headless bot-vs-bot games for crash testing and balance. |
| `client/` | TypeScript + Vite (renderer chosen in M4 plan) | Table UI, lobby, 사도 select. Placeholder art only. |

Rule references: `01_대국규칙.md` (scoring, han order, yakuman, M-League table, personality), `02_능력시스템.md`, `08_기술설계.md` (hooks, views).

## Milestones

| # | Milestone | Done when |
|---|---|---|
| M0 | Repo bootstrap | Cargo workspace (`engine`, `engine-wasm`, `server`, `bot`, `sim`) + `client/` Vite app build; `cargo test` and client build pass; README dev commands |
| M1 | Rules engine (no abilities) | Full 반장전/동풍전 with M-League rules as amended: aotenjo scoring, 본장 +1 han (cap +3), 리치봉 1,000,000, 노텐 3,000,000, 머리치기, 파오, red fives, kan dora/ura, standard + local + Trickcal original yaku, subsumed-yaku exclusion, final points. Table-driven tests for yaku/fu/score. |
| M2 | Bot + simulator | Bot plays legal games; `sim` runs 10,000 games with no panic and reports stats |
| M3 | Server | Room create/join by code, WebSocket protocol, per-player views, turn timer (5 s + 20 s bank, auto tsumogiri), disconnect → bot → reclaim |
| M4 | Web client — **first target** | One full game of ability-free aotenjo mahjong playable in the browser (4 humans or humans + bots), discard origin and tsumogiri hints, results screen |
| M5 | Lobby | Nickname + room code; public room board; game mode (반장/동풍); 사도 select (duplicates allowed, 공명 personality pick, lock when table fills); lobby shows all abilities; unofficial fan-work notice |
| M6 | Ability framework | Hook system, SP gauge, per-game limits, simultaneous resolution (dealer first, then seat order), personality payment multipliers; one representative 사도 per race + 2 엘다인 |
| M7 | All 137 abilities | Every row of `abilities.csv` implemented with a pass/fail-condition test each; special views (face-down, disguise, hidden riichi, river shuffle) |
| M8 | Balance | Sim-driven win-rate report per 사도; SP numbers and limits proposed to the user |
| M9 | Accounts and launch | Social login + auto-matching alongside guest play; hosting; abuse limits; **Epid Games inquiry answered before going public** |

Order: M0 → M1 → M2 → M3 → M4 is the first target the user chose. M5–M9 follow in order; M6 may start after M4.

## Working rules

- Claude writes one detailed plan per milestone, then Codex executes it task by task (one commit per task, report in `.superpowers/sdd/<plan>/`).
- Questions the docs do not answer go to the user via Claude; answers go to `05_결정기록.md`.
- No ripped game assets, no ads/donations/sales (see `07_2차창작가이드라인.md`).
- Public launch (M9) waits for the user's Epid inquiry (`docs/에피드_문의_초안.md`).

## Open items carried forward

- Hosting provider and social-login providers (decide in the M9 plan).
- Client renderer (DOM vs canvas/Pixi) — decide in the M4 plan.
- SP numbers and ability tuning — M8.
