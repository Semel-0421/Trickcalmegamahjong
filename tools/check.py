"""Run every check in order. Stops at the first failing step and exits with its code."""
import shutil
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
CLIENT = ROOT / "client"


def npm_cmd() -> str:
    npm = shutil.which("npm.cmd" if sys.platform == "win32" else "npm")
    if npm is None:
        print("npm not found on PATH: install Node 24")
        sys.exit(1)
    return npm


def needs_npm_ci() -> bool:
    modules = CLIENT / "node_modules"
    lock = CLIENT / "package-lock.json"
    if not modules.is_dir():
        return True
    return lock.stat().st_mtime > modules.stat().st_mtime


def build_steps() -> list[tuple[str, list[str], Path]]:
    npm = npm_cmd()
    steps: list[tuple[str, list[str], Path]] = [
        (
            "python -m unittest tools.test_check_epid_assets",
            [sys.executable, "-m", "unittest", "tools.test_check_epid_assets"],
            ROOT,
        ),
        (
            "python -m unittest tools.test_build_player_apk",
            [sys.executable, "-m", "unittest", "tools.test_build_player_apk"],
            ROOT,
        ),
        (
            "python tools/check_epid_assets.py",
            [sys.executable, str(ROOT / "tools" / "check_epid_assets.py")],
            ROOT,
        ),
        ("cargo fmt --all --check", ["cargo", "fmt", "--all", "--check"], ROOT),
        (
            "cargo clippy --workspace --all-targets -- -D warnings",
            ["cargo", "clippy", "--workspace", "--all-targets", "--", "-D", "warnings"],
            ROOT,
        ),
        ("cargo test --workspace", ["cargo", "test", "--workspace"], ROOT),
        ("cargo test -p protocol export_ts", ["cargo", "test", "-p", "protocol", "export_ts"], ROOT),
        ("protocol TS drift", ["git", "diff", "--exit-code", "--", "client/src/protocol"], ROOT),
        ("protocol wasm build", ["cargo", "build", "-p", "protocol", "--target", "wasm32-unknown-unknown"], ROOT),
        ("python tools/build_wasm.py", [sys.executable, str(ROOT / "tools" / "build_wasm.py")], ROOT),
    ]
    if needs_npm_ci():
        steps.append(("npm ci (client)", [npm, "ci"], CLIENT))
    else:
        steps.append(("npm ci (client) skipped: node_modules is up to date", [], CLIENT))
    steps += [
        ("npm run typecheck (client)", [npm, "run", "typecheck"], CLIENT),
        ("npm test (client)", [npm, "test"], CLIENT),
        ("npm run build (client)", [npm, "run", "build"], CLIENT),
    ]
    return steps


def main() -> int:
    steps = build_steps()
    total = len(steps)
    for n, (label, cmd, cwd) in enumerate(steps, start=1):
        if not cmd:
            print(f"[{n}/{total}] {label}")
            continue
        print(f"[{n}/{total}] {label}", flush=True)
        code = subprocess.run(cmd, cwd=cwd).returncode
        if code:
            print(f"FAILED at [{n}/{total}] with exit code {code}")
            return code
    print("OK")
    return 0


if __name__ == "__main__":
    sys.exit(main())
