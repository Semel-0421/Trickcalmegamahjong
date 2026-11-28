"""Auto-deploy the latest origin/main to the local Cloudflare test tunnel.

The current game keeps running while a separate Git worktree is checked and built.
Only the game processes are restarted on promotion; cloudflared stays up.
The user's working tree and local uncommitted changes are never reset or pulled.
"""

from __future__ import annotations

import json
import logging
import os
from pathlib import Path
import re
import shutil
import signal
import subprocess
import sys
import time
from urllib.error import URLError
from urllib.request import urlopen

ROOT = Path(__file__).resolve().parent.parent
DEPLOY = ROOT / ".autodeploy"
LOG_DIR = ROOT / ".superpowers" / "sdd" / "12_dev-tunnel" / "logs"
ACTIVE_FILE = DEPLOY / "active.json"
SLOTS = ("slot-a", "slot-b")
POLL_SECONDS = 60
READY_SECONDS = 120
CHECK_TIMEOUT_SECONDS = 1800
SHA_PATTERN = re.compile(r"^[0-9a-f]{40}$")


def tailscale_exe() -> str | None:
    found = shutil.which("tailscale")
    if found:
        return found
    windows = Path(r"C:\Program Files\Tailscale\tailscale.exe")
    if windows.is_file():
        return str(windows)
    return None


def tailscale_has_dns() -> bool:
    exe = tailscale_exe()
    if not exe:
        return False
    try:
        result = subprocess.run(
            [exe, "status", "--json"],
            capture_output=True,
            text=True,
            timeout=15,
            check=False,
        )
    except (OSError, subprocess.TimeoutExpired):
        return False
    if result.returncode != 0:
        return False
    try:
        dns = json.loads(result.stdout).get("Self", {}).get("DNSName", "")
    except json.JSONDecodeError:
        return False
    return isinstance(dns, str) and dns.strip().strip(".").endswith(".ts.net")


def tunnel_argv() -> list[str]:
    """Stable Tailscale Funnel when this PC is on a tailnet. Quick tunnel otherwise."""
    mode = os.environ.get("TRICKCAL_TUNNEL_MODE", "").strip().lower()
    exe = tailscale_exe()
    if mode == "funnel" and not exe:
        raise RuntimeError("TRICKCAL_TUNNEL_MODE=funnel but tailscale was not found")
    if mode != "quick" and exe and (mode == "funnel" or tailscale_has_dns()):
        return [exe, "funnel", "--bg", "--yes", "5173"]
    cloudflared = shutil.which("cloudflared")
    if not cloudflared:
        raise RuntimeError(
            "cloudflared is missing; install it with winget install --id Cloudflare.cloudflared"
        )
    return [cloudflared, "tunnel", "--url", "http://localhost:5173"]


def git(*args: str, timeout: int = 120) -> str:
    env = os.environ.copy()
    env["GIT_TERMINAL_PROMPT"] = "0"
    result = subprocess.run(
        ["git", "-C", str(ROOT), *args],
        capture_output=True,
        text=True,
        encoding="utf-8",
        errors="replace",
        env=env,
        timeout=timeout,
        check=True,
    )
    return result.stdout.strip()


def private_client_dir(root: Path = ROOT) -> Path:
    """Client dir of the main checkout, which holds the gitignored assets-private/ and dev-assets/.

    A linked worktree resolves to the main checkout through the shared git dir.
    """
    try:
        result = subprocess.run(
            ["git", "-C", str(root), "rev-parse", "--path-format=absolute", "--git-common-dir"],
            capture_output=True,
            text=True,
            check=True,
            timeout=30,
        )
        common = Path(result.stdout.strip())
        if common.name == ".git":
            return common.parent / "client"
    except (OSError, subprocess.SubprocessError):
        pass
    return root / "client"


def checkout_commit(path: Path) -> str | None:
    if not (path / ".git").exists():
        return None
    result = subprocess.run(
        ["git", "-C", str(path), "rev-parse", "HEAD"],
        capture_output=True,
        text=True,
        check=False,
    )
    return result.stdout.strip() if result.returncode == 0 else None


def previous_deployment() -> tuple[Path, str, str | None]:
    """Return a verified, locally cached deployment, or the existing checkout."""
    try:
        state = json.loads(ACTIVE_FILE.read_text(encoding="utf-8"))
        slot = state["slot"]
        sha = state["sha"]
        if slot in SLOTS and isinstance(sha, str) and SHA_PATTERN.fullmatch(sha):
            path = DEPLOY / slot
            if checkout_commit(path) == sha:
                return path, sha, slot
    except (OSError, ValueError, KeyError, TypeError):
        pass
    return ROOT, git("rev-parse", "HEAD"), None


def stop_process(process: subprocess.Popen[bytes]) -> None:
    if process.poll() is not None:
        return
    if os.name == "nt":
        subprocess.run(
            ["taskkill.exe", "/PID", str(process.pid), "/T", "/F"],
            stdout=subprocess.DEVNULL,
            stderr=subprocess.DEVNULL,
            check=False,
        )
    else:
        try:
            os.killpg(process.pid, signal.SIGTERM)
        except ProcessLookupError:
            pass
    try:
        process.wait(timeout=10)
    except subprocess.TimeoutExpired:
        process.kill()
        process.wait()


def launch(name: str, command: list[str], cwd: Path) -> subprocess.Popen[bytes]:
    LOG_DIR.mkdir(parents=True, exist_ok=True)
    creation: dict[str, object]
    if os.name == "nt":
        creation = {
            "creationflags": subprocess.CREATE_NEW_PROCESS_GROUP | subprocess.CREATE_NO_WINDOW
        }
    else:
        creation = {"start_new_session": True}
    with (LOG_DIR / f"{name}.out.log").open("wb") as out:
        with (LOG_DIR / f"{name}.err.log").open("wb") as err:
            return subprocess.Popen(
                command, cwd=cwd, stdout=out, stderr=err, **creation
            )


def reachable(url: str) -> bool:
    try:
        with urlopen(url, timeout=2) as response:
            return response.status == 200
    except (URLError, OSError, TimeoutError):
        return False


class GameServices:
    def __init__(self, directory: Path):
        self.directory = directory
        self.processes: list[subprocess.Popen[bytes]] = []

    def alive(self) -> bool:
        return len(self.processes) == 2 and all(
            process.poll() is None for process in self.processes
        )

    def start(self) -> "GameServices":
        logging.info("Starting game from %s", self.directory)
        os.environ["TUNNEL"] = "1"
        # Alpha testers get the private atlas and BGM (user decision 2026-11-24); deploy worktrees lack the gitignored files.
        os.environ["TRICKCAL_PRIVATE_CLIENT_DIR"] = str(private_client_dir())
        cargo = shutil.which("cargo")
        npm = shutil.which("npm.cmd" if os.name == "nt" else "npm")
        if not cargo or not npm:
            raise RuntimeError("cargo and npm must be installed and in PATH")
        try:
            self.processes.append(
                launch("server", [cargo, "run", "-p", "server"], self.directory)
            )
            self.processes.append(
                launch(
                    "client",
                    [npm, "run", "dev", "--", "--strictPort"],
                    self.directory / "client",
                )
            )
            deadline = time.monotonic() + READY_SECONDS
            while time.monotonic() < deadline:
                if not self.alive():
                    raise RuntimeError("Game process exited; inspect server/client logs")
                if reachable("http://127.0.0.1:8787/health") and reachable(
                    "http://127.0.0.1:5173/"
                ):
                    logging.info("Game server and Vite are healthy")
                    return self
                time.sleep(1)
            raise TimeoutError("Game servers were not healthy within 120 seconds")
        except Exception:
            self.stop()
            raise

    def stop(self) -> None:
        for process in reversed(self.processes):
            stop_process(process)
        self.processes.clear()


class AutoDeploy:
    def __init__(self) -> None:
        self.directory, self.sha, self.slot = previous_deployment()
        self.game: GameServices | None = None
        self.tunnel: subprocess.Popen[bytes] | None = None
        self.persistent_funnel = False
        self.failed_sha: str | None = None

    def start(self) -> None:
        argv = tunnel_argv()
        self.persistent_funnel = len(argv) > 2 and argv[1] == "funnel" and "--bg" in argv
        self.game = GameServices(self.directory).start()
        self.tunnel = launch("tunnel", argv, ROOT)
        if self.persistent_funnel:
            code = self.tunnel.wait(timeout=60)
            if code != 0:
                raise RuntimeError(
                    f"tailscale funnel exited {code}; enable Funnel once in the Tailscale admin console"
                )
            logging.info("Tailscale Funnel is running in the background; the public URL stays fixed")
            self.tunnel = None
        else:
            logging.info("Public tunnel launched (%s); see tunnel.err.log for its URL", argv[0])

    def fetch_head(self) -> str:
        # Fetch only; do not update the user's checked-out branch or staged files.
        git(
            "fetch",
            "--quiet",
            "--no-tags",
            "origin",
            "+refs/heads/main:refs/remotes/origin/main",
        )
        sha = git("rev-parse", "refs/remotes/origin/main")
        if not SHA_PATTERN.fullmatch(sha):
            raise RuntimeError("origin/main returned an invalid commit SHA")
        return sha

    def prepare_slot(self, slot: str, sha: str) -> Path:
        directory = DEPLOY / slot
        if not directory.exists():
            git("worktree", "add", "--detach", str(directory), sha)
        else:
            if checkout_commit(directory) is None:
                raise RuntimeError(
                    f"{directory} exists but is not a Git worktree; refusing to overwrite"
                )
            subprocess.run(
                ["git", "-C", str(directory), "checkout", "--force", "--detach", sha],
                capture_output=True,
                text=True,
                check=True,
                timeout=120,
            )
        return directory

    def verify(self, directory: Path, sha: str) -> None:
        logging.info("Building and testing candidate %s", sha[:12])
        with (LOG_DIR / "deploy-check.log").open("w", encoding="utf-8") as output:
            result = subprocess.run(
                [sys.executable, str(directory / "tools" / "check.py")],
                cwd=directory,
                stdout=output,
                stderr=subprocess.STDOUT,
                timeout=CHECK_TIMEOUT_SECONDS,
                check=False,
            )
        if result.returncode:
            raise RuntimeError(
                f"Candidate check failed ({result.returncode}); see deploy-check.log"
            )
        # Vite serves this diagnostic file from public/ without a separate build.
        marker = directory / "client" / "public" / "deploy-version.json"
        marker.write_text(
            json.dumps({"commit": sha, "branch": "main"}, ensure_ascii=False),
            encoding="utf-8",
        )

    def promote(self, directory: Path, sha: str, slot: str) -> None:
        old_directory = self.directory
        logging.info("Promoting %s to live game", sha[:12])
        assert self.game is not None
        self.game.stop()
        try:
            new_game = GameServices(directory).start()
        except Exception:
            logging.exception("Candidate failed to start; restoring previous game")
            self.game = GameServices(old_directory).start()
            raise
        self.game = new_game
        self.directory, self.sha, self.slot = directory, sha, slot
        temporary = ACTIVE_FILE.with_suffix(".tmp")
        temporary.write_text(
            json.dumps({"slot": slot, "sha": sha}, indent=2),
            encoding="utf-8",
        )
        temporary.replace(ACTIVE_FILE)
        logging.info("Deployed %s; Cloudflare tunnel was kept alive", sha[:12])

    def update_if_needed(self) -> None:
        sha = self.fetch_head()
        if sha == self.sha or sha == self.failed_sha:
            return
        slot = "slot-b" if self.slot == "slot-a" else "slot-a"
        try:
            directory = self.prepare_slot(slot, sha)
            self.verify(directory, sha)
            self.promote(directory, sha, slot)
            self.failed_sha = None
        except Exception:
            self.failed_sha = sha
            logging.exception(
                "Deployment of %s failed; prior working game is retained", sha[:12]
            )

    def run(self) -> None:
        try:
            self.start()
            while True:
                if not self.persistent_funnel and (
                    self.tunnel is None or self.tunnel.poll() is not None
                ):
                    raise RuntimeError("Cloudflare tunnel exited; inspect tunnel logs")
                if self.game is None or not self.game.alive():
                    logging.warning("Game exited; restarting the currently deployed version")
                    if self.game:
                        self.game.stop()
                    self.game = GameServices(self.directory).start()
                try:
                    self.update_if_needed()
                except Exception:
                    logging.exception("Cannot check origin/main; will retry")
                time.sleep(POLL_SECONDS)
        finally:
            if self.tunnel:
                stop_process(self.tunnel)
            if self.game:
                self.game.stop()


def main() -> int:
    DEPLOY.mkdir(parents=True, exist_ok=True)
    LOG_DIR.mkdir(parents=True, exist_ok=True)
    logging.basicConfig(
        level=logging.INFO,
        format="%(asctime)s %(levelname)s %(message)s",
        handlers=[
            logging.FileHandler(LOG_DIR / "auto-deploy.log", encoding="utf-8"),
            logging.StreamHandler(sys.stdout),
        ],
    )
    try:
        AutoDeploy().run()
    except KeyboardInterrupt:
        return 0
    except Exception:
        logging.exception("Auto-deploy launcher stopped")
        return 1
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
