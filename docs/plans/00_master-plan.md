# Master plan — Trickcal mega-mahjong

Status: approved direction (2026-11-18). Milestone progress synced 2026-11-27. Each milestone gets its own detailed plan (`docs/plans/NN_<name>.md` + `.ko.md`) written by Claude before Codex starts it. Design source of truth: `docs/design/`, `data/abilities.csv`.

**Detailed plans:** [M0](01_m0-scaffold.md) … [M7](11_m7-all-abilities.md); parallel track [ui-3d-table](ui-3d-table.md) (3D presentation; not numbered M0–M9).

## Milestone status (2026-11-27)

| # | Milestone | Status |
|---|---|---|
| M0–M3 | Bootstrap through server | **Complete** (reports under `.superpowers/sdd/01_m0-scaffold/` … `04_m3-server/`) |
| M4 | Web client (first playable) | **Complete** 2026-11-18 (`.superpowers/sdd/05_m4-web-client/`) |
| M5 | Lobby | **Complete** 2026-11-19 (`.superpowers/sdd/06_m5-lobby/`) |
| M6 | Ability core | **Complete** 2026-11-19 (merge `9d3cd79`) |
| M7 | All 137 abilities | **Complete** (`.superpowers/sdd/11_m7-all-abilities/` tasks 1–8; 2,000 random-apostle games, 0 errors) |
| M8 | Balance | **List only** — [13_m8-balance](13_m8-balance.ko.md). Pilot v2 (21 apostles) is unmerged |
| M9 | Accounts and launch | **Not started** — no detailed plan yet. Gate: [17 Epid compliance](17_epid-response-compliance.md) + D4 |
| — | [ui-3d-table](ui-3d-table.md) | **Complete** (tasks 0–9 and 8a; `.superpowers/sdd/ui-3d-table/`) |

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

**First target (M0–M4)** complete 2026-11-18; **M5–M7 and ui-3d-table** complete as of 2026-11-27 sync. Next: finish plan 17 public-asset gate, then M8 detail plans and M9.

## Working rules

- Claude writes one detailed plan per milestone, then Codex executes it task by task (one commit per task, report in `.superpowers/sdd/<plan>/`).
- Questions the docs do not answer go to the user via Claude; answers go to `05_결정기록.md`.
- No ripped game assets, no ads/donations/sales (see `07_2차창작가이드라인.md`).
- Public launch (M9) waits for plan 17 compliance after the Epid reply (`docs/design/08_에피드_회신_요약.md`).

## Open items carried forward

- Hosting provider and social-login providers (decide in the M9 plan).
- Client renderer: M4 shipped **DOM + inline SVG** tiles. **three.js** table layer is specified in [ui-3d-table](ui-3d-table.md) (in progress).
- SP numbers and ability tuning — M8.
