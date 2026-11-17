# Agent roles — Trickcal Fantasy Mahjong (트릭컬 판타지 마작 대전)

A non-commercial fan game: online web riichi mahjong set in the Trickcal Revive world.
Two AI agents work here. The design source of truth is `docs/design/` (Korean) and `data/abilities.csv`.

| Role | Agent | Does | Does not |
|---|---|---|---|
| Planner | Claude Code | Writes and reviews design docs and plans; checks finished work against them; settles rule questions | Implement plan tasks unless the user asks |
| Builder | Codex | Executes plan tasks: code, tests, one commit per task, a report per task | Change a plan's scope or a design rule; push |

## Flow

1. Claude writes a plan in `docs/plans/<name>.md` (English) with a Korean copy `<name>.ko.md` for the user.
2. Codex implements one task at a time, runs the tests, commits locally, and writes `.superpowers/sdd/<plan>/task-N-report.md`.
3. Claude checks the report against the plan; gaps go back to Codex.
4. A push happens only after the user's yes.

## Rules

- **Everything delivered to the user is in Korean.** Code, identifiers, commits and agent-to-agent files are in English. Design docs under `docs/design/` stay in Korean.
- A design question the docs do not answer goes to the user (through Claude), never guessed in code. Record the answer in `docs/design/05_결정기록.md`.
- `data/abilities.csv` is the single source for 사도 abilities. Regenerate `docs/design/04_사도능력.md` with `python tools/gen_ability_doc.py` after editing it; never edit the generated file by hand.
- Mahjong rules follow `docs/design/01_대국규칙.md`; anything not written there follows the M리그 official rules.
- Commit by path (`git commit -- <paths>`), never `git add -A`. No secrets, no build output, no files over 5 MB.
- Fan-game limits (see `docs/design/07_2차창작가이드라인.md`): never use assets ripped from the game (art, sprites, voices, BGM, logos, 헌글 font); no ads, donations or sales; show an unofficial fan-work notice. Use placeholders.
- Token efficiency: the cheapest model and lowest effort that do the task well.
