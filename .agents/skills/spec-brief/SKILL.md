---
name: spec-brief
description: >-
  Token-efficient pre-task specification and parallel subagent dispatch workflow.
  Generates a compact shared contract brief (JSON/type contracts, disjoint file
  ownership, atomic pass/fail checklist, and pre-baked build/test one-liners)
  before multi-file or parallel work so zero-context subagents execute without
  exploratory token waste. Activate before any multi-file feature, server+client
  change, or parallel subagent task.
---

# Spec-Brief — Token-Lean Shared Specification & Parallel Dispatch

Use this skill before starting any multi-file task, server↔client feature, or parallel subagent execution in Trickcal Mega-Mahjong.

## Why This Exists

Subagents start with **zero conversation context**. Passing long prose or letting each worker grep the repo wastes tokens and risks interface drift. Writing **one compact Contract Brief** (≤80 lines) to `.superpowers/sdd/<slug>/scratch/brief.md` (gitignored via `.superpowers/sdd/**/scratch/`) lets every worker read one file, edit only its owned files, run one pre-baked check command, and return a 5-line report.

---

## Step-by-Step Procedure

### 1. Extract Only Shared Facts (Coordinator, 1 turn)
Read only the boundary files (e.g., protocol/API struct, config JSON, target UI component) and settle any open design numbers with the user first (`AGENTS.md`: never guess rules in code).

### 2. Write the Contract Brief
Generate `.superpowers/sdd/<slug>/scratch/brief.md` (either directly with `write_file` or via `python3 .agents/skills/spec-brief/scripts/new_brief.py <slug>`) containing **strictly these 4 blocks**:

```markdown
# Brief: <slug> (<YYYY-MM-DD>)
Worktree: `/mnt/d/Trickcalmegamahjong/.claude/worktrees/integration-m9-login` (NO git commit/push by workers)

## 1. Shared Data Contract
- Config / API route / exact JSON field names, Rust & TS types, and confirmed numeric constants.

## 2. Ownership Matrix (Zero Overlap)
| Worker | Model | May touch | Must not touch |
|---|---|---|---|
| W1-docs | flash | `data/...`, `docs/...` | `server/`, `client/` |
| W2-server | flash / inherit | `server/...` | `data/`, `client/`, `docs/` |
| W3-client | flash / inherit | `client/...` | `server/`, `data/`, `docs/` |

## 3. Atomic Checklists
### W1-docs
- [ ] ...
### W2-server
- [ ] ...
### W3-client
- [ ] ...

## 4. Pre-Baked Environment & Verification (Do Not Rediscover)
- Reserved ports (NEVER bind): `8787`, `5173`, `8790`, `3001`.
- Never touch `%LOCALAPPDATA%\trickcal-admin` or live root `/mnt/d/Trickcalmegamahjong`.
- Server check (WSL -> Windows cmd, `BypassSandbox: true`, NO space before `&&`):
  `/mnt/c/Windows/System32/cmd.exe /c "cd /d D:\Trickcalmegamahjong\.claude\worktrees\integration-m9-login && set CARGO_TARGET_DIR=D:\trickcal-cargo-target\m9&& C:\Users\Administrator\.cargo\bin\cargo.exe test -p server && C:\Users\Administrator\.cargo\bin\cargo.exe fmt --check -p server" < /dev/null`
- Client check (run serially, not concurrently with Cargo):
  `/mnt/c/Windows/System32/cmd.exe /c "cd /d D:\Trickcalmegamahjong\.claude\worktrees\integration-m9-login\client && set PATH=C:\Program Files\nodejs;%PATH%&& npx vitest run <test-files> && npm run build" < /dev/null`
```

### 3. Dispatch Subagents with Minimal Prompts + Model Tiering
When calling `invoke_subagent`, do **not** paste the whole specification into each prompt. Pass a 6-line pointer prompt and pick the lightest capable model:

- **`Model: "flash_lite"`**: Pure JSON/CSV/markdown updates, formatting, or single-file mechanical edits.
- **`Model: "flash"`**: Well-specified server route, DB query, or UI component where types & checklist are fixed in `brief.md`.
- **`Model: "inherit"`**: Cross-cutting logic or tricky borrow/async/3D layout edge cases.

**Worker prompt template:**
```text
Read `/mnt/d/Trickcalmegamahjong/.claude/worktrees/integration-m9-login/.superpowers/sdd/<slug>/scratch/brief.md`.
You are `<Worker-ID>`. Strictly obey your `May touch` / `Must not touch` row in §2, complete every item under your section in §3, and run your verification command in §4.
Do NOT run git commit or git push, and do NOT explore files outside your scope unless required for an import signature.
Reply in ≤8 bullet lines: changed files, checklist pass/fail, and exact test/build exit summary.
```

### 4. Coordinator Integration & Cleanup
1. Wait reactively for all workers (never poll).
2. Verify `git status -s` confirms zero out-of-scope edits, run any cross-boundary integration check if needed, and commit by explicit path (`git add -- <paths>`).
3. Summarize results to the user in Korean.
