#!/usr/bin/env python3
"""Scaffold a compact, gitignored Contract Brief for parallel subagents."""

from __future__ import annotations

import datetime as dt
import pathlib
import sys


TEMPLATE = """# Brief: {slug} ({today})
Worktree: `{worktree}` (Workers MUST NOT run `git commit` or `git push`)

## 1. Shared Data Contract
- Route / Event:
- Payload / Types:
- Confirmed Constants:

## 2. Ownership Matrix (Zero Overlap)
| Worker | Model | May touch | Must not touch |
|---|---|---|---|
| W1-docs | flash_lite | `docs/...`, `data/...` | `server/`, `client/` |
| W2-server | flash | `server/...` | `data/`, `client/`, `docs/` |
| W3-client | flash | `client/...` | `server/`, `data/`, `docs/` |

## 3. Atomic Checklists
### W1-docs
- [ ] 

### W2-server
- [ ] 

### W3-client
- [ ] 

## 4. Pre-Baked Environment & Verification
- Reserved ports (NEVER bind): `8787`, `5173`, `8790`, `3001`.
- Server check (`BypassSandbox: true`, no space before `&&`):
  `/mnt/c/Windows/System32/cmd.exe /c "cd /d D:\\Trickcalmegamahjong\\.claude\\worktrees\\integration-m9-login && set CARGO_TARGET_DIR=D:\\trickcal-cargo-target\\m9&& C:\\Users\\Administrator\\.cargo\\bin\\cargo.exe test -p server && C:\\Users\\Administrator\\.cargo\\bin\\cargo.exe fmt --check -p server" < /dev/null`
- Client check (`BypassSandbox: true`, run serially):
  `/mnt/c/Windows/System32/cmd.exe /c "cd /d D:\\Trickcalmegamahjong\\.claude\\worktrees\\integration-m9-login\\client && set PATH=C:\\Program Files\\nodejs;%PATH%&& npx vitest run && npm run build" < /dev/null`
"""


def main() -> int:
    if len(sys.argv) < 2:
        print("Usage: python3 .agents/skills/spec-brief/scripts/new_brief.py <slug>", file=sys.stderr)
        return 1
    slug = sys.argv[1].strip()
    repo_root = pathlib.Path(__file__).resolve().parents[4]
    out_path = repo_root / ".superpowers" / "sdd" / slug / "scratch" / "brief.md"
    out_path.parent.mkdir(parents=True, exist_ok=True)
    if not out_path.exists():
        out_path.write_text(
            TEMPLATE.format(
                slug=slug,
                today=dt.date.today().isoformat(),
                worktree=repo_root.as_posix(),
            ),
            encoding="utf-8",
        )
    print(out_path)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
