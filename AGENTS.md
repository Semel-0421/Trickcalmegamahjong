# Agent roles — Trickcal mega-mahjong (트릭컬 메가 마작)

A non-commercial fan game: online web riichi mahjong set in the Trickcal Revive world.
Several AI agents work here. The design source of truth is `docs/design/` (Korean) and `data/abilities.csv`.

| Role | Agent | Does | Does not |
|---|---|---|---|
| Planner | Claude Code | Writes and reviews design docs and plans; checks finished work against them; settles rule questions | Implement plan tasks unless the user asks |
| Builder | Codex or Cursor (one per plan, named in the plan header; launched through Orca worktrees) | Executes plan tasks: code, tests, one commit per task, a report per task | Change a plan's scope or a design rule; push |
| Helper | Claude subagents (Haiku/Sonnet) | Small, well-specified tasks the Planner delegates | Same limits as Builder |

## Flow

1. Claude writes a plan in `docs/plans/<name>.md` (English) with a Korean copy `<name>.ko.md` for the user.
2. The plan's Builder (Codex or Cursor) implements one task at a time, runs the tests, commits locally, and writes `.superpowers/sdd/<plan>/task-N-report.md`.
3. Claude checks the report against the plan; gaps go back to the Builder. Claude merges a finished Builder branch into master only after the user's yes.
4. A push happens only after the user's yes.

### Plan header

Every plan starts with this header:

```markdown
# <Plan title>
- Builder: Codex | Cursor
- Model / effort: <model>, <low|medium|high>
- Branch: <orca worktree branch>
- May touch: <folders/files>
- Must not touch: <folders/files owned by other open plans>
- Design refs: <docs/design/... sections>
```

### Reports

`.superpowers/sdd/<plan>/task-N-report.md` is tracked in git and committed with its task, so remote sessions can read it. Only `.superpowers/sdd/**/scratch/` is ignored.

### Branches: master = development, main = release

- `master` is the development branch. Finished work is merged into `master` (after the user's yes) and pushed.
- `main` is the release branch. The always-on play server and auto-deploy follow `main`, so it changes only when the user asks for a release: one `master` → `main` PR, plus release notes in `docs/releases/`. Do not sync `main` after every merge (user decision 2026-11-30).

### Reserved ports (play server)

The always-on play server owns ports 8787 (game server), 5173 (client) and 8790 (admin daemon) on the test PC; Uptime Kuma (`D:/uptime-kuma`, 127.0.0.1 only) owns 3001. Agents must not start their own dev servers, `vite preview` or test servers on these ports: use another port (e.g. `--port 5199 --strictPort`) and stop it when done. A stray process on 5173 took the public play URL down on 2026-11-29.

### Admin daemon data (`%LOCALAPPDATA%\trickcal-admin`)

Agent shells started by the Claude desktop app (an MSIX package) see a virtualized `%LOCALAPPDATA%`: writes land in `%LOCALAPPDATA%\Packages\Claude_*\LocalCache\Local\` and shadow the real files. On 2026-11-30 a stale virtual `token` from 2026-11-23 made an agent hand the user a wrong pairing token.
- Never read the pairing token or daemon logs from that folder. Get the pairing payload from the running daemon: `GET http://127.0.0.1:8790/pair` (the QR encodes `{url, urls, token}`), logs from `GET /logs?proc=<name>`.
- Never create files there, and never start the tray or `admin-daemon` from an agent shell: a daemon started inside the package would use its own token and log folder. Ask the user to start it, or launch it outside the package (`Invoke-CimMethod Win32_Process -MethodName Create`).
- If `%LOCALAPPDATA%\Packages\Claude_*\LocalCache\Local\trickcal-admin` exists again, move it out of the way.

### Helpers (subagents)

- Delegate independent work when it saves effort. Batch simple checks locally. Give parallel writers disjoint files.
- Start a fresh helper without parent history (Codex: `fork_context=false`; Claude Code: fresh subagent). Pass the goal, owned paths, essential facts and constraints, required tools or skills, and one acceptance check. Use low effort for routine work.
- Discover only tools needed for the assignment. Read named symbols or line ranges first. Filter large tool results in code and return counts, relevant failures and artifact paths. Request a specific missing fact if needed.
- Return the outcome, evidence and unresolved risks to the lead for integration. Launch Claude workers only with the user's explicit approval.
- The Planner may delegate a bounded task. Use the cheapest suitable model available under the active runtime rules. Preserve file claims and branch approvals.

## Rules

- Before changing or reviewing table layout, calls, or mobile meld displays, read [the seat-relative meld placement rule](docs/design/17_후로패_배치.md).

- **Everything delivered to the user is in Korean.** Code, identifiers, commits and agent-to-agent files are in English. Design docs under `docs/design/` stay in Korean.
- A design question the docs do not answer goes to the user (through Claude), never guessed in code. Record the answer in `docs/design/05_결정기록.md`.
- `data/abilities.csv` is the single source for 사도 abilities. Regenerate `docs/design/04_사도능력.md` with `python tools/gen_ability_doc.py` after editing it; never edit the generated file by hand.
- Mahjong rules follow `docs/design/01_대국규칙.md`; anything not written there follows the M리그 official rules.
- Commit by path (`git commit -- <paths>`), never `git add -A`. No secrets, no build output, no files over 5 MB.
- Fan-game limits (see `docs/design/07_2차창작가이드라인.md`): never use assets ripped from the game (art, sprites, voices, BGM, logos, 헌글 font); no ads, donations or sales; show an unofficial fan-work notice. Use placeholders.
- Token efficiency: the cheapest model and lowest effort that do the task well. Pick the Builder and model by task difficulty.
- Builders work in their own Orca worktree branch and never commit to master directly. Parallel plans must not edit the same files; a plan names the folders it may touch.

## Shared UI tooling (Claude Code, Codex, Cursor, ChatGPT)
- Plan: `docs/plans/15_ui-tooling.ko.md` (which tool at which stage). Every UI task brief carries numeric pass criteria.
- Agent-agnostic checks (any agent runs them): `node tools/phone-smoke/smoke.mjs <baseUrl>` (5 devices, 44 px targets, hand tile size, overlaps, rotate gate), `cd client && npm run check:no-scroll`, `python tools/check.py`.
- Skills shared with Codex through `~/.codex/skills` links and with **Cursor** through `.cursor/skills/` (same targets + `orca-cli`, `orchestration`, superpowers plan/SDD skills): impeccable, ui-ux-pro-max (+ design-system, ui-styling, design, brand, banner-design), brainstorming / writing-plans / test-driven-development / verification-before-completion / systematic-debugging / executing-plans / subagent-driven-development / using-git-worktrees / finishing-a-development-branch / code-review pair / using-superpowers. Links point into the Claude plugin cache (and `~/.claude/skills` for Orca); re-link after a plugin version update (`powershell tools/sync-cursor-skills.ps1` for Cursor). Repo-native index: `.cursor/skills/trickcal-agent-workflow/SKILL.md`, rules: `.cursor/rules/trickcal-agents.mdc`.
- Claude.ai connectors (Figma, screen-reference search) are not shared; ChatGPT uses its own connectors for those.
