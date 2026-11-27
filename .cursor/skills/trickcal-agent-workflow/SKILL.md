---
name: trickcal-agent-workflow
description: >-
  Trickcal mega-mahjong repo agent roles, plans, verification commands, and
  which shared skills to load. Use at session start, before plans, UI work,
  Orca parallel builds, or when unsure whether Cursor is Planner vs Builder.
---

# Trickcal agent workflow (Cursor)

## Source of truth

- Roles and git rules: `AGENTS.md` (read fully).
- Design: `docs/design/` (Korean), abilities: `data/abilities.csv`.
- Active local note: `CLAUDE.local.md` (Epid plan 17, public-asset gate).
- UI tooling checklist: `docs/plans/15_ui-tooling.ko.md`.

## Roles in this repo

| Role | Typical agent | Cursor session |
|------|----------------|----------------|
| Planner | Claude Code | Plans, design review, rule questions — default from `CLAUDE.md` unless user asks Cursor to implement |
| Builder | Codex / Cursor | Execute `docs/plans/*.md` tasks one at a time; commit by path; task reports under `.superpowers/sdd/<plan>/` |
| Helper | Subagents | Small scoped search/edit via Task tool |

When the user asks Cursor to **orchestrate** or **build** plan tasks, act as **Builder**: follow the plan header (branch, may-touch, must-not-touch), not the Planner-only limit in `CLAUDE.md`.

## Shared skills (junctions in `.cursor/skills/`)

Same set as `~/.codex/skills`, plus Orca:

- **UI**: `impeccable`, `ui-ux-pro-max`, `design-system`, `ui-styling`, `design`, `brand`, `banner-design`
- **Process**: `brainstorming`, `writing-plans`, `executing-plans`, `subagent-driven-development`, `test-driven-development`, `verification-before-completion`, `systematic-debugging`, `using-git-worktrees`, `finishing-a-development-branch`, `receiving-code-review`, `requesting-code-review`, `using-superpowers`
- **Orca**: `orca-cli`, `orchestration` — parallel Codex workers, worktrees, `work/orca-plan17/ORCHESTRATION.md`

Read the relevant `SKILL.md` before creative UI work, multi-step plans, bugs, or Orca operations.

## Verification (any agent)

```text
node tools/phone-smoke/smoke.mjs <baseUrl>
cd client && npm run check:no-scroll
python tools/check.py
```

## Maintenance

After plugin cache version bumps, re-link junctions:

```powershell
powershell -ExecutionPolicy Bypass -File tools/sync-cursor-skills.ps1
```

User delivers Korean; code and commits in English.