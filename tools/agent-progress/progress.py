#!/usr/bin/env python3
"""CLI and stdio MCP server for Trickcal Mega-Mahjong project progress.

Aggregates GitHub state (PRs, Actions, issues), local git repository/worktrees,
plan task reports, and Claude Code session transcripts/status.
Stdlib-only implementation.
"""

from __future__ import annotations

import argparse
import csv
import datetime as dt
import glob
import io
import json
import os
import re
import subprocess
import sys
import time
from pathlib import Path
from typing import Any

REPO = os.environ.get("TRICKCAL_REPO", "/mnt/d/Trickcalmegamahjong")
CLAUDE_HOME = os.environ.get("CLAUDE_HOME", "/mnt/c/Users/Administrator/.claude")
GH_BIN = os.environ.get("GH_BIN", "/mnt/c/Program Files/GitHub CLI/gh.exe")
ENABLE_CLAUDE = os.environ.get("TRICKCAL_ENABLE_CLAUDE", "0").strip().lower() in (
    "1",
    "true",
    "yes",
    "on",
)
TASKLIST_BIN = "/mnt/c/Windows/System32/tasklist.exe"
KST = dt.timezone(dt.timedelta(hours=9), name="KST")
TAIL_BYTES = 3_000_000


def run(cmd: list[str], cwd: str | None = REPO, timeout: int = 30) -> str:
    """Run a command and return stdout, or an '[error] ...' string without raising."""
    try:
        proc = subprocess.run(
            cmd,
            cwd=cwd,
            capture_output=True,
            text=True,
            encoding="utf-8",
            errors="replace",
            timeout=timeout,
            stdin=subprocess.DEVNULL,
        )
    except Exception as exc:
        return f"[error] {exc}"
    if proc.returncode != 0:
        err = (proc.stderr or proc.stdout or "").strip()
        first_line = err.splitlines()[0] if err else f"exit code {proc.returncode}"
        return f"[error] ({proc.returncode}) {first_line}"
    return proc.stdout


def win_to_wsl(path: str) -> str:
    """Convert a Windows path like D:\\X\\Y to /mnt/d/X/Y."""
    m = re.match(r"^([A-Za-z]):[\\/](.*)$", path.strip())
    if not m:
        return path
    drive = m.group(1).lower()
    rest = m.group(2).replace("\\", "/")
    return f"/mnt/{drive}/{rest}"


def shorten_cwd(cwd: str) -> str:
    """Shorten Trickcalmegamahjong paths for compact display."""
    norm = cwd.replace("\\", "/")
    idx = norm.lower().find("trickcalmegamahjong")
    if idx >= 0:
        tail = norm[idx:]
        return tail
    return norm


def truncate(text: str, limit: int) -> str:
    """Collapse whitespace and truncate to limit characters."""
    cleaned = re.sub(r"\s+", " ", text).strip()
    if len(cleaned) <= limit:
        return cleaned
    return cleaned[: max(0, limit - 3)] + "..."


def fmt_ts_ms(ms: int | float | None) -> str:
    """Format epoch milliseconds in KST."""
    if not ms:
        return "unknown"
    try:
        d = dt.datetime.fromtimestamp(float(ms) / 1000.0, tz=KST)
        return d.strftime("%Y-%m-%d %H:%M KST")
    except Exception:
        return "unknown"


def fmt_iso_kst(iso_str: str | None) -> str:
    """Format an ISO-8601 timestamp string in KST."""
    if not iso_str:
        return ""
    try:
        s = iso_str.strip()
        if s.endswith("Z"):
            s = s[:-1] + "+00:00"
        d = dt.datetime.fromisoformat(s)
        if d.tzinfo is None:
            d = d.replace(tzinfo=dt.timezone.utc)
        return d.astimezone(KST).strftime("%Y-%m-%d %H:%M")
    except Exception:
        return iso_str[:16]


def get_gh_repo() -> str:
    """Derive owner/repo from env GH_REPO or git remote origin."""
    env_repo = os.environ.get("GH_REPO", "").strip()
    if env_repo:
        return env_repo
    out = run(["git", "remote", "get-url", "origin"], cwd=REPO, timeout=10)
    if not out.startswith("[error]"):
        url = out.strip()
        m = re.search(r"github\.com[:/]([^/]+/[^/]+?)(?:\.git)?$", url)
        if m:
            return m.group(1)
    return "Semel-0421/Trickcalmegamahjong"


def _gh_json(args: list[str]) -> tuple[Any, str | None]:
    """Run gh.exe with JSON output and parse it."""
    if not os.path.exists(GH_BIN):
        return None, f"[error] gh binary not found at {GH_BIN}"
    out = run([GH_BIN, *args], cwd=REPO, timeout=30)
    if out.startswith("[error]"):
        return None, out
    try:
        return json.loads(out), None
    except Exception as exc:
        return None, f"[error] invalid JSON from gh: {exc}"


def github_status(limit: int = 10) -> str:
    """Return open PRs, recently merged PRs, Actions runs, and open issues."""
    try:
        limit = max(1, int(limit))
        repo = get_gh_repo()
        lines: list[str] = [f"Repo: {repo}"]

        # Open PRs
        prs, err = _gh_json([
            "pr", "list", "-R", repo, "--state", "open", "--limit", str(limit),
            "--json", "number,title,headRefName,baseRefName,isDraft,updatedAt,author,reviewDecision",
        ])
        lines.append("### Open PRs")
        if err:
            lines.append(f"- {err}")
        elif not prs:
            lines.append("- (none)")
        else:
            for pr in prs:
                author = (pr.get("author") or {}).get("login", "?")
                draft = " [DRAFT]" if pr.get("isDraft") else ""
                rev = pr.get("reviewDecision") or ""
                rev_tag = f" [{rev}]" if rev else ""
                lines.append(
                    f"- #{pr.get('number')}{draft}{rev_tag} {pr.get('title')} "
                    f"({pr.get('headRefName')} -> {pr.get('baseRefName')}, @{author}, {fmt_iso_kst(pr.get('updatedAt'))})"
                )

        # Recently merged PRs
        merged, err = _gh_json([
            "pr", "list", "-R", repo, "--state", "merged", "--limit", "5",
            "--json", "number,title,headRefName,baseRefName,mergedAt",
        ])
        lines.append("### Recently Merged PRs")
        if err:
            lines.append(f"- {err}")
        elif not merged:
            lines.append("- (none)")
        else:
            for pr in merged:
                lines.append(
                    f"- #{pr.get('number')} {pr.get('title')} "
                    f"({pr.get('headRefName')} -> {pr.get('baseRefName')}, merged {fmt_iso_kst(pr.get('mergedAt'))})"
                )

        # Actions runs
        runs, err = _gh_json([
            "run", "list", "-R", repo, "--limit", str(limit),
            "--json", "databaseId,workflowName,displayTitle,headBranch,status,conclusion,createdAt",
        ])
        lines.append("### GitHub Actions")
        if err:
            lines.append(f"- {err}")
        elif not runs:
            lines.append("- (none)")
        else:
            for r in runs:
                state = r.get("conclusion") or r.get("status") or "?"
                lines.append(
                    f"- [{state}] {r.get('workflowName')}: {truncate(r.get('displayTitle', ''), 80)} "
                    f"(branch={r.get('headBranch')}, {fmt_iso_kst(r.get('createdAt'))})"
                )

        # Open issues
        issues, err = _gh_json([
            "issue", "list", "-R", repo, "--state", "open", "--limit", str(limit),
            "--json", "number,title,updatedAt,labels",
        ])
        lines.append("### Open Issues")
        if err:
            lines.append(f"- {err}")
        elif not issues:
            lines.append("- (none)")
        else:
            for iss in issues:
                labels = ",".join(lb.get("name", "") for lb in (iss.get("labels") or []) if lb.get("name"))
                lb_tag = f" [{labels}]" if labels else ""
                lines.append(
                    f"- #{iss.get('number')}{lb_tag} {iss.get('title')} ({fmt_iso_kst(iss.get('updatedAt'))})"
                )

        return "\n".join(lines)
    except Exception as exc:
        return f"[error] github_status failed: {exc}"


def _resolve_ref(name: str) -> str | None:
    """Resolve local ref or origin/<name> fallback."""
    for candidate in (name, f"origin/{name}"):
        chk = run(["git", "rev-parse", "--verify", "--quiet", candidate], cwd=REPO, timeout=10)
        if not chk.startswith("[error]") and chk.strip():
            return candidate
    return None


def repo_status(branches: int = 15) -> str:
    """Return HEAD, working tree, master/main commits, recent branches, and worktrees."""
    try:
        branches = max(1, int(branches))
        lines: list[str] = []

        # HEAD
        head_ref = run(["git", "rev-parse", "--abbrev-ref", "HEAD"], cwd=REPO, timeout=10).strip()
        head_log = run(["git", "log", "-1", "--format=%h %cs %s"], cwd=REPO, timeout=10).strip()
        lines.append(f"HEAD: {head_ref} ({head_log})")

        # Working tree
        st = run(["git", "status", "--porcelain"], cwd=REPO, timeout=15)
        lines.append("### Working Tree")
        if st.startswith("[error]"):
            lines.append(f"- {st}")
        else:
            st_lines = [ln for ln in st.splitlines() if ln.strip()]
            untracked = sum(1 for ln in st_lines if ln.startswith("??"))
            modified = len(st_lines) - untracked
            lines.append(f"- changed: {modified} modified/staged, {untracked} untracked")
            for ln in st_lines[:30]:
                lines.append(f"  {ln}")
            if len(st_lines) > 30:
                lines.append(f"  ... (+{len(st_lines) - 30} more)")

        # master & main
        master_ref = _resolve_ref("master")
        main_ref = _resolve_ref("main")
        for label, ref in (("master", master_ref), ("main", main_ref)):
            lines.append(f"### {label} ({ref or 'missing'})")
            if not ref:
                lines.append("- (ref not found)")
                continue
            if label == "master" and ref == "master":
                orig = _resolve_ref("origin/master")
                if orig and orig == "origin/master":
                    ab = run(["git", "rev-list", "--left-right", "--count", "origin/master...master"], cwd=REPO, timeout=10).strip()
                    if not ab.startswith("[error]") and "\t" in ab:
                        behind, ahead = ab.split("\t", 1)
                        lines.append(f"- vs origin/master: behind {behind} / ahead {ahead}")
            log_out = run(["git", "log", "-5", "--format=%h %cs %an: %s", ref], cwd=REPO, timeout=10)
            if log_out.startswith("[error]"):
                lines.append(f"- {log_out}")
            else:
                for ln in log_out.splitlines():
                    lines.append(f"- {ln}")

        # Recent branches
        base_ref = master_ref or main_ref or "HEAD"
        lines.append(f"### Recent Local Branches (top {branches}, vs {base_ref})")
        ref_out = run(
            [
                "git", "for-each-ref", "--sort=-committerdate",
                f"--count={branches}", "refs/heads",
                "--format=%(refname:short)|%(committerdate:relative)|%(subject)",
            ],
            cwd=REPO,
            timeout=15,
        )
        if ref_out.startswith("[error]"):
            lines.append(f"- {ref_out}")
        elif not ref_out.strip():
            lines.append("- (none)")
        else:
            for row in ref_out.splitlines():
                parts = row.split("|", 2)
                if len(parts) != 3:
                    continue
                bname, rel, subj = parts
                ab = run(["git", "rev-list", "--left-right", "--count", f"{base_ref}...{bname}"], cwd=REPO, timeout=10).strip()
                if not ab.startswith("[error]") and "\t" in ab:
                    behind, ahead = ab.split("\t", 1)
                    diff_tag = f"-{behind}/+{ahead}"
                else:
                    diff_tag = "?/?"
                lines.append(f"- {bname} [{diff_tag}] ({rel}): {truncate(subj, 70)}")

        # Worktrees
        lines.append("### Worktrees")
        wt_out = run(["git", "worktree", "list"], cwd=REPO, timeout=10)
        if wt_out.startswith("[error]"):
            lines.append(f"- {wt_out}")
        else:
            for ln in wt_out.splitlines():
                lines.append(f"- {ln}")

        return "\n".join(lines)
    except Exception as exc:
        return f"[error] repo_status failed: {exc}"


def plan_reports(days: int = 14, include_plans: bool = True) -> str:
    """Return docs/plans index, working-tree SDD task reports, and recent committed reports across branches."""
    try:
        days = max(1, int(days))
        lines: list[str] = []
        repo_path = Path(REPO)

        if include_plans:
            lines.append("### Plans (docs/plans)")
            plans_dir = repo_path / "docs" / "plans"
            if plans_dir.is_dir():
                all_md = sorted(plans_dir.glob("*.md"))
                names_set = {p.name for p in all_md}
                selected: list[Path] = []
                for p in all_md:
                    if p.name.endswith(".ko.md"):
                        en_twin = p.name[: -len(".ko.md")] + ".md"
                        if en_twin not in names_set:
                            selected.append(p)
                    else:
                        selected.append(p)
                for p in selected:
                    title = ""
                    builder = ""
                    branch = ""
                    try:
                        with p.open("r", encoding="utf-8", errors="replace") as fh:
                            for i, raw in enumerate(fh):
                                if i >= 15:
                                    break
                                s = raw.strip()
                                if not title and s.startswith("# "):
                                    title = s[2:].strip()
                                elif s.startswith("- Builder:"):
                                    builder = s[len("- Builder:") :].strip()
                                elif s.startswith("- Branch:"):
                                    branch = s[len("- Branch:") :].strip()
                    except Exception:
                        pass
                    meta = ", ".join(x for x in (builder and f"Builder={builder}", branch and f"Branch={branch}") if x)
                    meta_tag = f" ({meta})" if meta else ""
                    lines.append(f"- {p.name}: {title or '(no title)'}{meta_tag}")
            else:
                lines.append("- (docs/plans not found)")

        # Working-tree SDD reports
        lines.append("### Working-Tree SDD Reports (.superpowers/sdd)")
        sdd_dir = repo_path / ".superpowers" / "sdd"
        if sdd_dir.is_dir():
            plan_dirs = sorted([d for d in sdd_dir.iterdir() if d.is_dir()], key=lambda d: d.name)
            if not plan_dirs:
                lines.append("- (none)")
            for d in plan_dirs:
                reports = list(d.glob("task-*-report.md"))
                if not reports:
                    lines.append(f"- {d.name}: 0 reports")
                    continue
                latest = max(reports, key=lambda r: r.stat().st_mtime)
                mtime_str = dt.datetime.fromtimestamp(latest.stat().st_mtime, tz=KST).strftime("%Y-%m-%d %H:%M")
                lines.append(f"- {d.name}: {len(reports)} reports, latest={latest.name} ({mtime_str})")
        else:
            lines.append("- (.superpowers/sdd not found)")

        # Committed reports across all branches
        lines.append(f"### Committed SDD Reports (all branches, last {days}d)")
        git_out = run(
            [
                "git", "log", "--all", "--source", f"--since={days}.days",
                "--name-only", "--format=@@%h|%cs|%S|%s", "--", ".superpowers/sdd",
            ],
            cwd=REPO,
            timeout=20,
        )
        if git_out.startswith("[error]"):
            lines.append(f"- {git_out}")
        elif not git_out.strip():
            lines.append("- (none)")
        else:
            grouped: dict[str, dict[str, str]] = {}
            cur_meta: tuple[str, str, str, str] | None = None
            for raw in git_out.splitlines():
                ln = raw.strip()
                if not ln:
                    continue
                if ln.startswith("@@"):
                    parts = ln[2:].split("|", 3)
                    if len(parts) == 4:
                        cur_meta = (parts[0], parts[1], parts[2], parts[3])
                    else:
                        cur_meta = None
                elif cur_meta is not None and ".superpowers/sdd/" in ln:
                    rel = ln.split(".superpowers/sdd/", 1)[1]
                    seg = rel.split("/", 1)
                    if len(seg) == 2:
                        pdir, fname = seg[0], seg[1]
                        if pdir not in grouped:
                            h, cs, src, subj = cur_meta
                            grouped[pdir] = {
                                "date": cs,
                                "hash": h,
                                "branch": src,
                                "file": fname,
                                "subject": subj,
                            }
            if not grouped:
                lines.append("- (none)")
            else:
                for pdir, info in sorted(grouped.items()):
                    lines.append(
                        f"- {pdir}: {info['date']} [{info['branch']}] {info['file']} "
                        f"({info['hash']} {truncate(info['subject'], 60)})"
                    )

        return "\n".join(lines)
    except Exception as exc:
        return f"[error] plan_reports failed: {exc}"


def _running_win_pids() -> set[int] | None:
    """Return set of running Windows PIDs from tasklist.exe, or None if unavailable."""
    if not os.path.exists(TASKLIST_BIN):
        return None
    out = run([TASKLIST_BIN, "/FO", "CSV", "/NH"], cwd=None, timeout=10)
    if out.startswith("[error]"):
        return None
    pids: set[int] = set()
    reader = csv.reader(io.StringIO(out))
    for row in reader:
        if len(row) >= 2:
            try:
                pids.add(int(row[1].strip()))
            except ValueError:
                pass
    return pids


def _extract_text_blocks(content: Any) -> str:
    """Extract readable text from a Claude message content (str or list of blocks)."""
    if isinstance(content, str):
        return content
    if isinstance(content, list):
        parts: list[str] = []
        for blk in content:
            if isinstance(blk, dict):
                if blk.get("type") == "text" and isinstance(blk.get("text"), str):
                    parts.append(blk["text"])
            elif isinstance(blk, str):
                parts.append(blk)
        return "\n".join(parts)
    return ""


def _is_human_user_entry(obj: dict[str, Any]) -> str | None:
    """Return user prompt text if this jsonl entry is a human user message, else None."""
    if obj.get("type") != "user":
        return None
    msg = obj.get("message")
    if not isinstance(msg, dict):
        return None
    text = _extract_text_blocks(msg.get("content")).strip()
    if not text:
        return None
    origin = obj.get("origin")
    if isinstance(origin, dict):
        if origin.get("kind") == "human":
            return text
        return None
    # Fallback when origin is absent: skip system/tool XML wrappers like <command-message>
    raw_content = msg.get("content")
    if isinstance(raw_content, str) and not raw_content.lstrip().startswith("<"):
        return text
    return None


def _parse_jsonl_tail(path: Path, tail_bytes: int = TAIL_BYTES) -> list[dict[str, Any]]:
    """Read up to the last tail_bytes of a jsonl file and parse valid JSON lines."""
    size = path.stat().st_size
    offset = max(0, size - tail_bytes)
    with path.open("rb") as fh:
        if offset > 0:
            fh.seek(offset)
            fh.readline()  # drop partial first line
        raw = fh.read().decode("utf-8", errors="replace")
    entries: list[dict[str, Any]] = []
    for line in raw.splitlines():
        line = line.strip()
        if not line:
            continue
        try:
            obj = json.loads(line)
            if isinstance(obj, dict):
                entries.append(obj)
        except Exception:
            continue
    return entries


def _read_first_human_prompt(path: Path, max_lines: int = 2000) -> str:
    """Read from start of jsonl up to max_lines to find the first human user prompt."""
    try:
        with path.open("r", encoding="utf-8", errors="replace") as fh:
            for idx, line in enumerate(fh):
                if idx >= max_lines:
                    break
                line = line.strip()
                if not line:
                    continue
                try:
                    obj = json.loads(line)
                except Exception:
                    continue
                if isinstance(obj, dict):
                    txt = _is_human_user_entry(obj)
                    if txt:
                        return truncate(txt, 200)
    except Exception:
        pass
    return ""


def _trickcal_jsonl_files() -> list[Path]:
    """Return all jsonl transcript files under CLAUDE_HOME/projects/*Trickcalmegamahjong*."""
    proj_root = Path(CLAUDE_HOME) / "projects"
    if not proj_root.is_dir():
        return []
    files: list[Path] = []
    for pdir in proj_root.iterdir():
        if pdir.is_dir() and "trickcalmegamahjong" in pdir.name.lower():
            files.extend(pdir.glob("*.jsonl"))
    return files


def claude_sessions(days: int = 3, limit: int = 10) -> str:
    """Return live Claude Code sessions and recent Trickcal transcript summaries."""
    try:
        days = max(1, int(days))
        limit = max(1, int(limit))
        lines: list[str] = []
        claude_path = Path(CLAUDE_HOME)

        # Live/recent session files
        lines.append("### Live / Recent Claude Sessions")
        sess_dir = claude_path / "sessions"
        pids = _running_win_pids()
        if sess_dir.is_dir():
            sess_entries: list[tuple[float, dict[str, Any]]] = []
            for sf in sess_dir.glob("*.json"):
                try:
                    data = json.loads(sf.read_text(encoding="utf-8", errors="replace"))
                except Exception:
                    continue
                cwd = str(data.get("cwd", ""))
                if "trickcalmegamahjong" not in cwd.lower():
                    continue
                upd = float(data.get("updatedAt") or data.get("startedAt") or 0)
                sess_entries.append((upd, data))
            sess_entries.sort(key=lambda x: x[0], reverse=True)
            if not sess_entries:
                lines.append("- (none)")
            for _, data in sess_entries:
                pid = data.get("pid")
                if pids is None:
                    alive_str = "unknown"
                elif isinstance(pid, int) and pid in pids:
                    alive_str = "alive"
                else:
                    alive_str = "exited"
                sid = str(data.get("sessionId", ""))[:8]
                name = data.get("name") or "(unnamed)"
                status = data.get("status") or "?"
                cwd_short = shorten_cwd(str(data.get("cwd", "")))
                upd_str = fmt_ts_ms(data.get("updatedAt") or data.get("startedAt"))
                lines.append(
                    f"- [{sid}] {name} | status={status} ({alive_str}, pid={pid}) | "
                    f"cwd={cwd_short} | updated={upd_str}"
                )
        else:
            lines.append(f"- (sessions dir not found at {sess_dir})")

        # Recent transcripts
        lines.append(f"### Recent Transcripts (last {days}d, limit {limit})")
        cutoff = time.time() - days * 86400
        jfiles = [f for f in _trickcal_jsonl_files() if f.stat().st_mtime >= cutoff]
        jfiles.sort(key=lambda f: f.stat().st_mtime, reverse=True)
        if not jfiles:
            lines.append("- (none)")
        for jf in jfiles[:limit]:
            sid = jf.stem[:8]
            proj_name = jf.parent.name
            for prefix in (
                "D--Trickcalmegamahjong--claude-worktrees-",
                "C--Users-Administrator-orca-workspaces-",
            ):
                if proj_name.startswith(prefix):
                    proj_name = proj_name[len(prefix) :]
                    break
            first_prompt = _read_first_human_prompt(jf)
            tail_entries = _parse_jsonl_tail(jf)

            last_assistant = ""
            todos_summary = ""
            cost_summary = ""
            branch = ""
            last_ts = ""

            for obj in reversed(tail_entries):
                if not last_ts and isinstance(obj.get("timestamp"), str):
                    last_ts = fmt_iso_kst(obj["timestamp"])
                if not branch and isinstance(obj.get("gitBranch"), str) and obj.get("gitBranch"):
                    branch = obj["gitBranch"]

                otype = obj.get("type")
                if otype == "cost-state" and not cost_summary:
                    usd = obj.get("totalCostUSD")
                    added = obj.get("totalLinesAdded")
                    removed = obj.get("totalLinesRemoved")
                    if usd is not None:
                        cost_summary = f"${float(usd):.2f} (+{added or 0}/-{removed or 0} lines)"

                if otype == "assistant":
                    msg = obj.get("message")
                    if isinstance(msg, dict) and isinstance(msg.get("content"), list):
                        if not last_assistant:
                            txt = _extract_text_blocks(msg["content"]).strip()
                            if txt:
                                last_assistant = truncate(txt, 400)
                        if not todos_summary:
                            for blk in reversed(msg["content"]):
                                if (
                                    isinstance(blk, dict)
                                    and blk.get("type") == "tool_use"
                                    and blk.get("name") == "TodoWrite"
                                ):
                                    inp = blk.get("input") or {}
                                    todos = inp.get("todos")
                                    if isinstance(todos, list):
                                        counts: dict[str, int] = {}
                                        in_prog: list[str] = []
                                        for td in todos:
                                            if isinstance(td, dict):
                                                st = str(td.get("status", "unknown"))
                                                counts[st] = counts.get(st, 0) + 1
                                                if st == "in_progress":
                                                    in_prog.append(truncate(str(td.get("content", "")), 60))
                                        cstr = ", ".join(f"{k}={v}" for k, v in sorted(counts.items()))
                                        ip = f" | active: {'; '.join(in_prog)}" if in_prog else ""
                                        todos_summary = f"{cstr}{ip}"
                                        break

                if last_assistant and todos_summary and cost_summary and branch and last_ts:
                    break

            if not last_ts:
                last_ts = dt.datetime.fromtimestamp(jf.stat().st_mtime, tz=KST).strftime("%Y-%m-%d %H:%M")

            lines.append(
                f"- [{sid}] dir={proj_name} | branch={branch or '?'} | last={last_ts}"
                + (f" | cost={cost_summary}" if cost_summary else "")
            )
            if first_prompt:
                lines.append(f"  prompt: {first_prompt}")
            if todos_summary:
                lines.append(f"  todos: {todos_summary}")
            if last_assistant:
                lines.append(f"  last_assistant: {last_assistant}")

        return "\n".join(lines)
    except Exception as exc:
        return f"[error] claude_sessions failed: {exc}"


def claude_session_tail(session: str, n: int = 10) -> str:
    """Return the last n human user and assistant text messages of a Claude Code session."""
    try:
        prefix = (session or "").strip()
        if not prefix:
            return "[error] session id prefix is required"
        n = max(1, int(n))
        matches = [f for f in _trickcal_jsonl_files() if f.stem.startswith(prefix)]
        if not matches:
            return f"[error] no session transcript matching prefix '{prefix}'"
        if len(matches) > 1:
            names = ", ".join(f"{m.stem[:12]} ({m.parent.name})" for m in matches[:10])
            return f"[error] ambiguous prefix '{prefix}', matches: {names}"

        target = matches[0]
        entries = _parse_jsonl_tail(target)
        messages: list[str] = []
        for obj in entries:
            ts = fmt_iso_kst(obj.get("timestamp")) if isinstance(obj.get("timestamp"), str) else ""
            ts_tag = f"[{ts}] " if ts else ""
            htxt = _is_human_user_entry(obj)
            if htxt:
                messages.append(f"{ts_tag}USER: {truncate(htxt, 800)}")
                continue
            if obj.get("type") == "assistant":
                msg = obj.get("message")
                if isinstance(msg, dict):
                    atxt = _extract_text_blocks(msg.get("content")).strip()
                    if atxt:
                        messages.append(f"{ts_tag}ASSISTANT: {truncate(atxt, 800)}")

        if not messages:
            return f"Session {target.stem} ({target.parent.name}): no user/assistant text messages in tail."
        selected = messages[-n:]
        header = f"Session {target.stem} ({target.parent.name}) - last {len(selected)} messages:"
        return header + "\n" + "\n".join(f"- {m}" for m in selected)
    except Exception as exc:
        return f"[error] claude_session_tail failed: {exc}"


def overview() -> str:
    """Concatenate compact GitHub, repo, plans/reports, and (if enabled) Claude Code sections."""
    sections = [
        ("GitHub", github_status(limit=5)),
        ("Repo", repo_status(branches=8)),
        ("Plans/Reports", plan_reports(days=7, include_plans=False)),
    ]
    if ENABLE_CLAUDE:
        sections.append(("Claude Code", claude_sessions(days=2, limit=5)))
    return "\n\n".join(f"## {title}\n{body}" for title, body in sections)


# --- MCP Server (stdio, newline-delimited JSON-RPC 2.0) ---

MCP_TOOLS: list[dict[str, Any]] = [
    {
        "name": "progress_overview",
        "description": "Get a compact combined overview of GitHub (PRs, Actions, issues), local repo/branches/worktrees, SDD plan reports, and Claude Code sessions.",
        "inputSchema": {
            "type": "object",
            "properties": {},
            "additionalProperties": False,
        },
    },
    {
        "name": "github_status",
        "description": "Check GitHub open PRs, recently merged PRs, GitHub Actions runs, and open issues.",
        "inputSchema": {
            "type": "object",
            "properties": {
                "limit": {"type": "integer", "description": "Max items per section (default 10).", "default": 10},
            },
            "additionalProperties": False,
        },
    },
    {
        "name": "repo_status",
        "description": "Check local git HEAD, working tree changes, master/main commits, recent branches ahead/behind, and worktrees.",
        "inputSchema": {
            "type": "object",
            "properties": {
                "branches": {"type": "integer", "description": "Number of recent local branches (default 15).", "default": 15},
            },
            "additionalProperties": False,
        },
    },
    {
        "name": "plan_reports",
        "description": "List docs/plans headers, working-tree .superpowers/sdd reports, and recent committed SDD task reports across all branches.",
        "inputSchema": {
            "type": "object",
            "properties": {
                "days": {"type": "integer", "description": "Lookback days for committed reports (default 14).", "default": 14},
            },
            "additionalProperties": False,
        },
    },
    {
        "name": "claude_sessions",
        "description": "List live/recent Claude Code sessions and summarize recent Trickcal transcripts (prompt, todos, cost, last assistant reply).",
        "inputSchema": {
            "type": "object",
            "properties": {
                "days": {"type": "integer", "description": "Lookback days for transcripts (default 3).", "default": 3},
                "limit": {"type": "integer", "description": "Max transcripts to summarize (default 10).", "default": 10},
            },
            "additionalProperties": False,
        },
    },
    {
        "name": "claude_session_tail",
        "description": "Show the last n human user and assistant text messages from a specific Claude Code session transcript.",
        "inputSchema": {
            "type": "object",
            "properties": {
                "session": {"type": "string", "description": "Session ID or prefix (e.g. '4521926e')."},
                "n": {"type": "integer", "description": "Number of recent messages (default 10).", "default": 10},
            },
            "required": ["session"],
            "additionalProperties": False,
        },
    },
]


def active_mcp_tools() -> list[dict[str, Any]]:
    """Return MCP tools; omit Claude tools unless TRICKCAL_ENABLE_CLAUDE=1."""
    if ENABLE_CLAUDE:
        return MCP_TOOLS
    return [t for t in MCP_TOOLS if not t["name"].startswith("claude_")]


def _dispatch_mcp_tool(name: str, args: dict[str, Any]) -> str:
    if name == "progress_overview":
        return overview()
    if name == "github_status":
        return github_status(limit=int(args.get("limit", 10)))
    if name == "repo_status":
        return repo_status(branches=int(args.get("branches", 15)))
    if name == "plan_reports":
        return plan_reports(days=int(args.get("days", 14)))
    if name == "claude_sessions":
        return claude_sessions(days=int(args.get("days", 3)), limit=int(args.get("limit", 10)))
    if name == "claude_session_tail":
        if "session" not in args or not str(args["session"]).strip():
            raise ValueError("Missing required parameter: session")
        return claude_session_tail(session=str(args["session"]), n=int(args.get("n", 10)))
    raise ValueError(f"Unknown tool: {name}")


def _write_rpc(payload: dict[str, Any]) -> None:
    sys.stdout.write(json.dumps(payload, ensure_ascii=False) + "\n")
    sys.stdout.flush()


def serve_mcp() -> int:
    """Run newline-delimited JSON-RPC 2.0 MCP server on stdin/stdout."""
    for raw_line in sys.stdin:
        line = raw_line.strip()
        if not line:
            continue
        try:
            req = json.loads(line)
        except Exception as exc:
            _write_rpc({
                "jsonrpc": "2.0",
                "id": None,
                "error": {"code": -32700, "message": f"Parse error: {exc}"},
            })
            continue

        if not isinstance(req, dict):
            continue

        req_id = req.get("id")
        has_id = "id" in req and req_id is not None
        method = req.get("method", "")
        params = req.get("params") or {}

        # Notifications have no id -> do not reply
        if not has_id:
            continue

        try:
            if method == "initialize":
                proto = params.get("protocolVersion") or "2025-06-18"
                _write_rpc({
                    "jsonrpc": "2.0",
                    "id": req_id,
                    "result": {
                        "protocolVersion": proto,
                        "capabilities": {"tools": {}},
                        "serverInfo": {"name": "trickcal-progress", "version": "0.1.0"},
                    },
                })
            elif method == "ping":
                _write_rpc({"jsonrpc": "2.0", "id": req_id, "result": {}})
            elif method == "tools/list":
                _write_rpc({"jsonrpc": "2.0", "id": req_id, "result": {"tools": active_mcp_tools()}})
            elif method == "tools/call":
                tname = params.get("name", "")
                targs = params.get("arguments") or {}
                try:
                    text = _dispatch_mcp_tool(tname, targs)
                    _write_rpc({
                        "jsonrpc": "2.0",
                        "id": req_id,
                        "result": {"content": [{"type": "text", "text": text}], "isError": False},
                    })
                except Exception as exc:
                    _write_rpc({
                        "jsonrpc": "2.0",
                        "id": req_id,
                        "result": {"content": [{"type": "text", "text": f"[error] {exc}"}], "isError": True},
                    })
            else:
                _write_rpc({
                    "jsonrpc": "2.0",
                    "id": req_id,
                    "error": {"code": -32601, "message": "Method not found"},
                })
        except Exception as exc:
            sys.stderr.write(f"MCP error handling {method}: {exc}\n")
            sys.stderr.flush()
            _write_rpc({
                "jsonrpc": "2.0",
                "id": req_id,
                "error": {"code": -32603, "message": f"Internal error: {exc}"},
            })
    return 0


def build_parser() -> argparse.ArgumentParser:
    p = argparse.ArgumentParser(description="Trickcal Mega-Mahjong progress CLI and MCP server.")
    sub = p.add_subparsers(dest="cmd")

    sub.add_parser("overview", help="Compact overview of GitHub, repo, plans/reports, and Claude Code.")

    p_gh = sub.add_parser("github", help="GitHub PRs, Actions runs, and open issues.")
    p_gh.add_argument("--limit", type=int, default=10)

    p_repo = sub.add_parser("repo", help="Local git repo, branches, and worktrees.")
    p_repo.add_argument("--branches", type=int, default=15)

    p_plans = sub.add_parser("plans", help="Plan docs and SDD task reports.")
    p_plans.add_argument("--days", type=int, default=14)

    p_cl = sub.add_parser("claude", help="Claude Code sessions and recent transcripts.")
    p_cl.add_argument("--days", type=int, default=3)
    p_cl.add_argument("--limit", type=int, default=10)

    p_tail = sub.add_parser("claude-tail", help="Last messages of a Claude Code session.")
    p_tail.add_argument("session", help="Session ID or prefix")
    p_tail.add_argument("--n", type=int, default=10)

    sub.add_parser("mcp", help="Run stdio JSON-RPC 2.0 MCP server.")
    return p


def main(argv: list[str] | None = None) -> int:
    parser = build_parser()
    args = parser.parse_args(argv)
    cmd = args.cmd or "overview"

    if cmd == "mcp":
        return serve_mcp()
    if cmd == "overview":
        print(overview())
    elif cmd == "github":
        print(github_status(limit=args.limit))
    elif cmd == "repo":
        print(repo_status(branches=args.branches))
    elif cmd == "plans":
        print(plan_reports(days=args.days))
    elif cmd == "claude":
        print(claude_sessions(days=args.days, limit=args.limit))
    elif cmd == "claude-tail":
        print(claude_session_tail(session=args.session, n=args.n))
    else:
        parser.print_help()
        return 2
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
