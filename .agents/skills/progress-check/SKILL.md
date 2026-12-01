---
name: progress-check
description: >-
  Check GitHub (PRs, Actions, issues), repo/branch/worktree state, plan task
  reports, and Claude Code session progress for this project. Use when asked
  about progress/진척도/status of work, PRs, builders, or Claude Code sessions.
---

# Project Progress Check

Use this skill to inspect the current progress of Trickcal Mega-Mahjong across GitHub, local git/worktrees, SDD plan reports, and Claude Code sessions.

## Preferred: MCP Tools (`trickcal-progress`)

Prefer calling the `trickcal-progress` MCP tools when available:

- `progress_overview` — compact combined view of GitHub, Repo, Plans/Reports, and Claude Code.
- `github_status` (`limit`) — open PRs, recently merged PRs, GitHub Actions runs, and open issues.
- `repo_status` (`branches`) — HEAD, working tree changes, `master`/`main` commits, recent branches ahead/behind, and worktrees.
- `plan_reports` (`days`) — `docs/plans/` headers, working-tree `.superpowers/sdd/` reports, and recent committed SDD task reports across all branches.
- `claude_sessions` (`days`, `limit`) — *(only exposed when `TRICKCAL_ENABLE_CLAUDE=1`)* live/recent Claude Code sessions and transcript summaries.
- `claude_session_tail` (`session`, `n`) — *(only exposed when `TRICKCAL_ENABLE_CLAUDE=1`)* last `n` human user and assistant text messages from a specific session ID or prefix.

## Fallback: CLI

If the MCP tools are not connected in the current session, run the CLI in `/mnt/d/Trickcalmegamahjong` with `BypassSandbox: true` (required for `/mnt/c` access, `gh.exe`, and network):

```bash
python3 tools/agent-progress/progress.py overview
python3 tools/agent-progress/progress.py github --limit 10
python3 tools/agent-progress/progress.py repo --branches 15
python3 tools/agent-progress/progress.py plans --days 14
python3 tools/agent-progress/progress.py claude --days 3 --limit 10
python3 tools/agent-progress/progress.py claude-tail <id-prefix> --n 10
```

## Rules

- Read-only inspection only: never push, merge, or modify git branches/worktrees while checking progress.
- Summarize findings to the user in Korean.
