# CI on GitHub Actions Implementation Plan

> Builder: **Codex** (Orca worktree). One commit per task, report in `.superpowers/sdd/08_ci-github-actions/task-N-report.md`. Runs in parallel with M6 (Cursor) and ui-3d-table; may touch only `.github/`, `tools/check.py`, `tools/build_wasm.py`, `README.md` (CI section).

**Goal:** Every push and pull request to GitHub runs `python tools/check.py` on Linux and Windows, with caching, so a broken build is visible without running it locally.

**Spec:** `AGENTS.md`, `docs/plans/01_m0-scaffold.md` Task 4 (check.py steps), README 개발 환경.

## Global Constraints

- The workflow runs exactly `python tools/check.py` (no duplicated step list), so local and CI checks cannot drift.
- Toolchain from `rust-toolchain.toml`; Node 24; Python 3.x; `wasm-bindgen-cli` pinned to the version in `engine-wasm/Cargo.toml` (read it in the workflow, install with `cargo install --locked`, cache the binary).
- Caches: cargo registry + target (`Swatinem/rust-cache` pinned to a commit SHA), npm (`actions/setup-node` cache with `client/package-lock.json`). All third-party actions pinned to full commit SHAs.
- No secrets, no deploy, no push from CI. `permissions: contents: read`.
- `tools/check.py` must work on Linux (`npm` resolution, path separators, executable names); fix only portability, never change the step list.

## Tasks

### Task 1: Linux portability of check scripts
- Run `python tools/check.py` in WSL or a Linux container if available; otherwise review and fix code paths that assume Windows (`npm.cmd`, `.exe`, backslashes). Add a unit test `tools/test_check.py` (plain `unittest`, run by `python -m unittest tools/test_check.py`) for the helpers that resolve executables and paths.
- Commit `build: make check scripts portable to Linux`.

### Task 2: Workflow
- `.github/workflows/check.yml`: triggers `push`, `pull_request`, `workflow_dispatch`; matrix `ubuntu-latest`, `windows-latest`; steps: checkout, Rust toolchain from file (+ `wasm32-unknown-unknown`), rust-cache, setup-node 24 with npm cache, setup-python, install pinned wasm-bindgen-cli (cached), `python -m unittest tools/test_check.py`, `python tools/check.py`. Timeout 45 min. Concurrency group cancels superseded runs per branch.
- Validate the YAML with `actionlint` if available (report if not).
- README: `## CI` (Korean, 3 lines: what runs, where to see it).
- Commit `ci: run tools/check.py on GitHub Actions`.

## Done when

`actionlint` (or a careful manual review noted in the report) passes and `python tools/check.py` still prints OK locally. The first real GitHub run happens after the user pushes; the report says so.
