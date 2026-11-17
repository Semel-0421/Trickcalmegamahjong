# M0 Repository Scaffold Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking. Builder: Codex. One commit per task, report in `.superpowers/sdd/01_m0-scaffold/task-N-report.md`.

**Goal:** A Rust workspace and a TypeScript web app that build, and whose tests run with one command.

**Architecture:** Cargo workspace with `engine` (pure rules library, empty for now) and `engine-wasm` (wasm-bindgen wrapper). `client/` is a Vite + TypeScript app that loads the wasm build and shows the engine version and the fan-work notice. `tools/check.py` runs every check in order. `server/`, `bot/`, `sim/` crates are created in M3/M2, not here.

**Tech Stack:** Rust 1.99.1 (edition 2024), wasm-bindgen + wasm-bindgen-cli (same exact version), Node 24 + npm, Vite, TypeScript (strict), Vitest, Python 3 for scripts.

**Spec:** `docs/plans/00_master-plan.ko.md` (M0 row and structure table), `AGENTS.md`, `docs/design/07_2차창작가이드라인.md`.

## Global Constraints

- Code, identifiers, commits in English. UI text in Korean.
- Commit by path (`git commit -- <paths>`), never `git add -A`. No build output, no files over 5 MB.
- No ripped game assets; placeholder text only. The page shows the unofficial fan-work notice.
- `engine` must stay free of I/O, threads and clocks (deterministic library). `#![forbid(unsafe_code)]` in `engine`.
- The wasm build output (`client/src/wasm/`) is generated, never committed.
- Machine state at planning time: rustc 1.99.1, Node 24.20, npm 11.19, Python 3.15; `wasm32-unknown-unknown` target and `wasm-bindgen-cli` are **not installed** yet.

## Review Focus

1. Fresh clone on Windows: `python tools/check.py` must work from the repo root with no manual step other than the documented installs (README dev section).
2. wasm-bindgen crate version ≠ CLI version → the build fails with a confusing schema error. Pin both to the same exact version; check.py prints a clear message when they differ (Task 2 test).
3. `npm test` run before the wasm was built must fail with a message naming `python tools/build_wasm.py`, not a module-not-found stack (Task 3).
4. Line endings: add `.gitattributes` (`* text=auto eol=lf`) so rustfmt check passes on Windows checkouts (Task 1).
5. check.py must stop at the first failing step and exit non-zero (Task 4).

---

### Task 1: Baseline commit and Rust workspace with `engine`

**Files:**
- Create: `Cargo.toml`, `rust-toolchain.toml`, `.gitattributes`, `engine/Cargo.toml`, `engine/src/lib.rs`
- Modify: `.gitignore` (add `client/src/wasm/`)

**Interfaces:**
- Produces: crate `engine` with `pub fn version() -> &'static str` (returns `env!("CARGO_PKG_VERSION")`, `"0.1.0"`).

- [ ] **Step 1: Baseline commit of the existing docs** — `git commit` with paths `.gitignore AGENTS.md CLAUDE.md README.md data docs tools`, message `docs: initial design documents`.
- [ ] **Step 2: Workspace files**
  - `rust-toolchain.toml`: `channel = "1.99.1"`, `components = ["rustfmt", "clippy"]`, `targets = ["wasm32-unknown-unknown"]`.
  - `Cargo.toml`: `[workspace] resolver = "3"`, `members = ["engine", "engine-wasm"]` (add `engine-wasm` in Task 2), `[workspace.package] edition = "2024"`, `version = "0.1.0"`, `publish = false`. `[profile.release] opt-level = "s"` is not needed yet.
  - `.gitattributes`: `* text=auto eol=lf`.
- [ ] **Step 3: Failing test** in `engine/src/lib.rs`:

```rust
#[test]
fn version_matches_cargo() { assert_eq!(crate::version(), "0.1.0"); }
```

- [ ] **Step 4:** `cargo test -p engine` → FAIL (`version` not found).
- [ ] **Step 5:** Implement `version()`. Add `#![forbid(unsafe_code)]`.
- [ ] **Step 6:** `cargo fmt --all --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace` → all pass.
- [ ] **Step 7: Commit** `build: add Rust workspace and engine crate`.

### Task 2: `engine-wasm` crate and wasm build script

**Files:**
- Create: `engine-wasm/Cargo.toml`, `engine-wasm/src/lib.rs`, `tools/build_wasm.py`
- Modify: `Cargo.toml` (member)

**Interfaces:**
- Consumes: `engine::version()`.
- Produces: JS export `engine_version(): string` in `client/src/wasm/engine_wasm.js` (+ `engine_wasm_bg.wasm`, `.d.ts`), built by `python tools/build_wasm.py`.

- [ ] **Step 1:** `engine-wasm/Cargo.toml`: `crate-type = ["cdylib", "rlib"]`, deps `engine = { path = "../engine" }`, `wasm-bindgen = "=X.Y.Z"` where X.Y.Z is the latest release at implementation time. Record X.Y.Z in the report.
- [ ] **Step 2: Failing native test** in `engine-wasm/src/lib.rs`: `assert_eq!(engine_version(), engine::version());` → `cargo test -p engine-wasm` FAIL.
- [ ] **Step 3:** Implement `#[wasm_bindgen] pub fn engine_version() -> String`.
- [ ] **Step 4:** `tools/build_wasm.py`:
  1. Read the pinned wasm-bindgen version from `engine-wasm/Cargo.toml`; run `wasm-bindgen --version`; if missing or different, exit 1 with `wasm-bindgen-cli X.Y.Z required: cargo install wasm-bindgen-cli --version X.Y.Z --locked`.
  2. `cargo build -p engine-wasm --target wasm32-unknown-unknown --release`.
  3. `wasm-bindgen --target web --out-dir client/src/wasm target/wasm32-unknown-unknown/release/engine_wasm.wasm`.
  Paths are resolved from the script's location, so it works from any cwd.
- [ ] **Step 5:** Install the CLI (`cargo install wasm-bindgen-cli --version X.Y.Z --locked`), run `python tools/build_wasm.py` → `client/src/wasm/engine_wasm.js` exists. Temporarily change the pin in a scratch copy or env to confirm the mismatch message; note the result in the report.
- [ ] **Step 6: Commit** `build: add engine-wasm crate and wasm build script`.

### Task 3: Web client (Vite + TypeScript + Vitest)

**Files:**
- Create: `client/package.json`, `client/package-lock.json`, `client/tsconfig.json`, `client/vite.config.ts`, `client/index.html`, `client/src/main.ts`, `client/src/notice.ts`, `client/src/notice.test.ts`, `client/src/wasm.test.ts`

**Interfaces:**
- Consumes: `client/src/wasm/engine_wasm.js` (`default` init, `initSync`, `engine_version`).
- Produces: npm scripts `dev`, `build` (`tsc --noEmit && vite build`), `test` (`vitest run`), `typecheck`; `export const FAN_NOTICE: string` in `notice.ts`.

- [ ] **Step 1:** Create the app with current Vite (vanilla-ts template shape, no framework), TypeScript `strict: true`, Vitest. Commit `package-lock.json`.
- [ ] **Step 2: Failing tests**
  - `notice.test.ts`: `expect(FAN_NOTICE).toBe("비공식 팬게임입니다. 트릭컬 리바이브와 관련 권리는 에피드게임즈에 있습니다. 이 게임은 무료이며 상업적으로 이용하지 않습니다.")`.
  - `wasm.test.ts`: if `src/wasm/engine_wasm_bg.wasm` is missing, fail with message `run: python tools/build_wasm.py`; else `initSync({ module: readFileSync(...) })` and `expect(engine_version()).toBe("0.1.0")`.
- [ ] **Step 3:** `npm test` → FAIL (notice missing).
- [ ] **Step 4:** Implement `notice.ts` and `main.ts`: page title `트릭컬 판타지 마작 대전`, line `엔진 버전 {engine_version()}` after `await init()`, and the notice in a `<footer>`.
- [ ] **Step 5:** `npm test`, `npm run build` → pass. `npm run dev` shows the page (screenshot or text in report).
- [ ] **Step 6: Commit** `feat(client): add Vite app showing engine version and fan notice`.

### Task 4: One-command check and README dev section

**Files:**
- Create: `tools/check.py`
- Modify: `README.md` (add `## 개발 환경` section)

**Interfaces:**
- Produces: `python tools/check.py` — runs in order, stops at first failure, exit code = that step's code, prints `[n/8] <step>` before each step and `OK` at the end:
  1. `cargo fmt --all --check`
  2. `cargo clippy --workspace --all-targets -- -D warnings`
  3. `cargo test --workspace`
  4. `python tools/build_wasm.py`
  5. `npm ci` in `client/` (skip if `node_modules` is newer than `package-lock.json`)
  6. `npm run typecheck`
  7. `npm test`
  8. `npm run build`

- [ ] **Step 1:** Write `check.py` (subprocess, `shell=False`, on Windows resolve `npm` via `shutil.which("npm")`).
- [ ] **Step 2:** Break formatting in a scratch edit, run → stops at `[1/8]` with non-zero exit; revert.
- [ ] **Step 3:** Run clean → `OK`, exit 0.
- [ ] **Step 4:** README `## 개발 환경` (Korean): required installs (Rust via rustup — toolchain file does the rest; `cargo install wasm-bindgen-cli --version X.Y.Z --locked`; Node 24; Python 3) and the commands `python tools/check.py`, `cd client && npm run dev`.
- [ ] **Step 5: Commit** `build: add tools/check.py and dev setup docs`.

## Done when

`python tools/check.py` prints `OK` on this machine from a clean `git clone`.
