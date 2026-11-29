# Cursor 에이전트·스킬 설정 (트릭컬 메가 마작)

Codex(`~/.codex/skills`)와 동일한 스킬 세트를 이 프로젝트의 `.cursor/skills/`에 **Junction**으로 연결합니다. Claude Code 전용 Orca 스킬도 Cursor 오케스트레이션에 쓸 수 있게 포함했습니다.

## 포함 내용

| 종류 | 위치 |
|------|------|
| Always-on 규칙 | `.cursor/rules/trickcal-agents.mdc` (`AGENTS.md` 요약 + Builder 모드) |
| 공유 UI/프로세스 스킬 | `.cursor/skills/*` → Impeccable, ui-ux-pro-max, superpowers (Codex와 동일) |
| Orca | `orca-cli`, `orchestration` → `~/.claude/skills` |
| 레포 안내 스킬 | `.cursor/skills/trickcal-agent-workflow/SKILL.md` (네이티브 파일) |

## 동기화

Impeccable / ui-ux-pro-max / superpowers 플러그인을 업데이트한 뒤:

```powershell
powershell -ExecutionPolicy Bypass -File tools/sync-cursor-skills.ps1
```

`AGENTS.md`의 Shared UI tooling 절과 같은 대상 경로를 씁니다.

## Cursor 서브에이전트

Cursor 내장 Task 유형(explore, generalPurpose, Bugbot 등)은 IDE 설정이며, 이 폴더와 별개입니다. 병렬 Codex 워커는 `orchestration` 스킬과 `work/orca-plan17/` 스펙을 따릅니다.