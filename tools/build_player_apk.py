"""Build and sign the release player-app APK and stage it for web download.

Shares the exact keystore (`<admin_dir>/keys/player-release.jks` + `player-keystore.pass`)
and manifest (`<download_dir>/player-app.json`) contract with `tools/admin-daemon` and
with Plan 28's GitHub-release self-updater (`--release-copy` emits `trickcal-player-<ver>.apk`).
"""
from __future__ import annotations

import argparse
import hashlib
import json
import os
from pathlib import Path
import secrets
import shutil
import subprocess
import sys
import tempfile
import time
from typing import Callable
from urllib.parse import urlsplit

ROOT = Path(__file__).resolve().parent.parent
PLAYER_APP = ROOT / "player-app"
PLAYER_META_FILE = "player-app.json"
KEYSTORE_FILE = "player-release.jks"
PASS_FILE = "player-keystore.pass"
LOCK_FILE = "player-keystore.lock"
DEFAULT_ALIAS = "trickcal-player"


def assert_not_msix_virtualized(path: Path, label: str) -> Path:
    normalized = str(path).replace("/", "\\").lower()
    if "\\packages\\claude_" in normalized:
        raise RuntimeError(
            f"Refusing virtualized MSIX {label} path ({path}); pass --admin-dir / --download-dir "
            "or run from a standard non-MSIX shell."
        )
    return path


def default_admin_dir(env: dict[str, str] | None = None) -> Path:
    e = env if env is not None else os.environ
    explicit = e.get("TRICKCAL_ADMIN_DIR", "").strip()
    if explicit:
        return assert_not_msix_virtualized(Path(explicit), "admin")
    base = e.get("LOCALAPPDATA", "").strip()
    root = Path(base) if base else Path(tempfile.gettempdir())
    return assert_not_msix_virtualized(root / "trickcal-admin", "admin")


def default_download_dir(admin_dir: Path, env: dict[str, str] | None = None) -> Path:
    e = env if env is not None else os.environ
    explicit = e.get("TRICKCAL_DOWNLOAD_DIR", "").strip()
    if explicit:
        return assert_not_msix_virtualized(Path(explicit), "download")
    return assert_not_msix_virtualized(admin_dir / "downloads", "download")


def parse_secrets_kv(text: str) -> dict[str, str]:
    out: dict[str, str] = {}
    for raw in text.splitlines():
        line = raw.lstrip("\ufeff").strip()
        if not line or line.startswith("#") or "=" not in line:
            continue
        k, v = line.split("=", 1)
        val = v.strip().strip("\"'")
        if val:
            out[k.strip()] = val
    return out


def normalize_game_url(raw: str) -> str:
    cleaned = raw.lstrip("\ufeff").strip().strip("\"'")
    parts = urlsplit(cleaned)
    if (
        parts.scheme != "https"
        or not parts.hostname
        or parts.username is not None
        or parts.password is not None
        or parts.path not in ("", "/")
        or parts.query
        or parts.fragment
    ):
        raise ValueError(
            "gameUrl must be an HTTPS origin with no path, query, fragment, or userinfo"
        )
    netloc = parts.hostname
    if parts.port is not None:
        netloc = f"{netloc}:{parts.port}"
    return f"https://{netloc}/"


def funnel_url_from_status_json(text: str) -> str | None:
    try:
        data = json.loads(text)
    except json.JSONDecodeError:
        return None
    dns = data.get("Self", {}).get("DNSName", "")
    if not isinstance(dns, str):
        return None
    name = dns.strip().rstrip(".")
    if name.endswith(".ts.net") and len(name) > len(".ts.net"):
        return f"https://{name}"
    return None


def resolve_game_url(
    cli_url: str | None,
    env_url: str | None,
    secrets_text: str | None,
    tailscale_json: str | None,
) -> str:
    if cli_url and cli_url.strip():
        return normalize_game_url(cli_url)
    if env_url and env_url.strip():
        return normalize_game_url(env_url)
    if secrets_text:
        kv = parse_secrets_kv(secrets_text)
        if "TRICKCAL_PUBLIC_URL" in kv:
            return normalize_game_url(kv["TRICKCAL_PUBLIC_URL"])
    if tailscale_json:
        funnel = funnel_url_from_status_json(tailscale_json)
        if funnel:
            return normalize_game_url(funnel)
    raise RuntimeError(
        "Cannot determine gameUrl: pass --game-url, set TRICKCAL_PUBLIC_URL in secrets.env, or connect Tailscale Funnel."
    )


def parse_output_metadata(text: str) -> tuple[int, str]:
    data = json.loads(text)
    elements = data.get("elements")
    if not isinstance(elements, list) or not elements:
        raise ValueError("output-metadata.json lacks elements")
    first = elements[0]
    code = first.get("versionCode")
    name = first.get("versionName")
    if not isinstance(code, int) or not isinstance(name, str) or not name:
        raise ValueError("output-metadata.json lacks valid versionCode/versionName")
    return code, name


def is_safe_apk_filename(name: str) -> bool:
    return (
        bool(name)
        and name.endswith(".apk")
        and "/" not in name
        and "\\" not in name
        and ".." not in name
    )


class _FileLock:
    def __init__(self, lock_path: Path):
        self.lock_path = lock_path

    def __enter__(self) -> "_FileLock":
        self.lock_path.parent.mkdir(parents=True, exist_ok=True)
        for _ in range(50):
            try:
                fd = os.open(self.lock_path, os.O_CREAT | os.O_EXCL | os.O_WRONLY)
                try:
                    os.write(fd, f"{os.getpid()}\n".encode("ascii"))
                finally:
                    os.close(fd)
                return self
            except FileExistsError:
                try:
                    if time.time() - self.lock_path.stat().st_mtime > 600:
                        self.lock_path.unlink(missing_ok=True)
                        continue
                except OSError:
                    pass
                time.sleep(0.1)
        raise TimeoutError(f"Timed out waiting for keystore lock: {self.lock_path}")

    def __exit__(self, *_exc: object) -> None:
        self.lock_path.unlink(missing_ok=True)


def find_keytool() -> str:
    exe = "keytool.exe" if os.name == "nt" else "keytool"
    candidates: list[Path] = []
    java_home = os.environ.get("JAVA_HOME", "").strip()
    if java_home:
        candidates.append(Path(java_home) / "bin" / exe)
    if os.name == "nt":
        candidates.append(Path(r"C:\Program Files\Android\Android Studio\jbr\bin\keytool.exe"))
        local = os.environ.get("LOCALAPPDATA", "").strip()
        if local:
            candidates.append(Path(local) / r"Programs\Android Studio\jbr\bin\keytool.exe")
    for cand in candidates:
        if cand.is_file():
            return str(cand)
    found = shutil.which(exe) or shutil.which("keytool")
    return found or exe


def run_keytool_genkeypair(tmp_jks: Path, password: str) -> None:
    tmp_jks.unlink(missing_ok=True)
    child_env = os.environ.copy()
    child_env["TRICKCAL_KEYSTORE_PASSWORD"] = password
    res = subprocess.run(
        [
            find_keytool(),
            "-genkeypair",
            "-noprompt",
            "-storetype",
            "PKCS12",
            "-keyalg",
            "RSA",
            "-keysize",
            "2048",
            "-validity",
            "10000",
            "-alias",
            DEFAULT_ALIAS,
            "-dname",
            "CN=TrickcalPlayer,O=UnofficialFanWork",
            "-storepass:env",
            "TRICKCAL_KEYSTORE_PASSWORD",
            "-keypass:env",
            "TRICKCAL_KEYSTORE_PASSWORD",
            "-keystore",
            str(tmp_jks),
        ],
        env=child_env,
        capture_output=True,
        text=True,
        check=False,
    )
    if res.returncode != 0:
        tmp_jks.unlink(missing_ok=True)
        raise RuntimeError(f"keytool failed with exit code {res.returncode}")


def ensure_auto_keystore(
    keys_dir: Path,
    generator: Callable[[Path, str], None] = run_keytool_genkeypair,
) -> tuple[Path, str, bool]:
    with _FileLock(keys_dir / LOCK_FILE):
        jks_path = keys_dir / KEYSTORE_FILE
        pass_path = keys_dir / PASS_FILE
        if pass_path.exists():
            password = pass_path.read_text(encoding="utf-8").lstrip("\ufeff").strip()
            if len(password) < 16:
                raise RuntimeError("player-keystore.pass is empty or corrupted")
        elif jks_path.exists():
            raise RuntimeError(
                "player-release.jks exists without player-keystore.pass; refusing to overwrite"
            )
        else:
            generated = secrets.token_hex(32)
            try:
                with pass_path.open("x", encoding="utf-8") as handle:
                    handle.write(generated)
                password = generated
            except FileExistsError:
                password = pass_path.read_text(encoding="utf-8").lstrip("\ufeff").strip()
                if len(password) < 16:
                    raise RuntimeError("player-keystore.pass is corrupted")

        if jks_path.is_file():
            return jks_path, password, False

        tmp_jks = keys_dir / f"player-release.{os.getpid()}.jks.tmp"
        tmp_jks.unlink(missing_ok=True)
        generator(tmp_jks, password)
        if not tmp_jks.is_file():
            raise RuntimeError("keytool did not create keystore output")
        if jks_path.exists():
            tmp_jks.unlink(missing_ok=True)
            return jks_path, password, False
        tmp_jks.replace(jks_path)
        return jks_path, password, True


def replace_with_retry(src: Path, dst: Path) -> None:
    last: OSError | None = None
    for attempt in range(6):
        try:
            src.replace(dst)
            return
        except OSError as err:
            last = err
            if attempt < 5:
                time.sleep(0.1)
    assert last is not None
    raise last


def stage_built_apk(
    apk_bytes: bytes,
    version_code: int,
    version_name: str,
    commit: str,
    game_url: str,
    download_dir: Path,
    release_copy_dir: Path | None = None,
    built_at: int | None = None,
) -> dict[str, object]:
    if not apk_bytes:
        raise ValueError("APK bytes cannot be empty")
    download_dir.mkdir(parents=True, exist_ok=True)

    prev_apk: str | None = None
    meta_path = download_dir / PLAYER_META_FILE
    if meta_path.is_file():
        try:
            old = json.loads(meta_path.read_text(encoding="utf-8"))
            cand = old.get("apk_file")
            if isinstance(cand, str) and is_safe_apk_filename(cand):
                prev_apk = cand
        except (OSError, ValueError):
            pass

    commit8 = commit[:8]
    apk_file = f"trickcal-mahjong-v{version_code}-{commit8}.apk"
    apk_tmp = download_dir / f"{apk_file}.tmp"
    apk_dst = download_dir / apk_file
    apk_tmp.write_bytes(apk_bytes)
    replace_with_retry(apk_tmp, apk_dst)

    sha256 = hashlib.sha256(apk_bytes).hexdigest()
    meta: dict[str, object] = {
        "apk_file": apk_file,
        "version_code": version_code,
        "version_name": version_name,
        "size_bytes": len(apk_bytes),
        "sha256": sha256,
        "built_at": int(time.time()) if built_at is None else built_at,
        "commit": commit,
        "game_url": game_url,
        "min_sdk": 26,
        "guest_only": True,
    }
    meta_tmp = download_dir / f"{PLAYER_META_FILE}.tmp"
    meta_tmp.write_text(json.dumps(meta, ensure_ascii=False, indent=2), encoding="utf-8")
    replace_with_retry(meta_tmp, meta_path)

    for entry in download_dir.iterdir():
        name = entry.name
        if (
            name.startswith("trickcal-mahjong-v")
            and name.endswith(".apk")
            and name not in (apk_file, prev_apk)
        ):
            try:
                entry.unlink()
            except OSError:
                pass

    if release_copy_dir is not None:
        release_copy_dir.mkdir(parents=True, exist_ok=True)
        rel_name = f"trickcal-player-{version_name}.apk"
        rel_tmp = release_copy_dir / f"{rel_name}.tmp"
        rel_tmp.write_bytes(apk_bytes)
        replace_with_retry(rel_tmp, release_copy_dir / rel_name)

    return meta


def player_app_commit(root: Path = ROOT) -> str:
    res = subprocess.run(
        ["git", "-C", str(root), "log", "-1", "--format=%H", "--", "player-app"],
        capture_output=True,
        text=True,
        check=True,
    )
    sha = res.stdout.strip()
    if not sha:
        raise RuntimeError("No git commit found for player-app/")
    return sha


def tailscale_status_json() -> str | None:
    candidates = ["tailscale"]
    if os.name == "nt":
        candidates.append(r"C:\Program Files\Tailscale\tailscale.exe")
    for exe in candidates:
        if exe != "tailscale" and not Path(exe).is_file():
            continue
        try:
            res = subprocess.run(
                [exe, "status", "--json"],
                capture_output=True,
                text=True,
                timeout=5,
                check=False,
            )
            if res.returncode == 0 and res.stdout.strip():
                return res.stdout
        except (OSError, subprocess.TimeoutExpired):
            continue
    return None


def default_android_sdk() -> Path | None:
    candidates = [Path(r"D:\Android\android-sdk")]
    local = os.environ.get("LOCALAPPDATA", "").strip()
    if local:
        candidates.append(Path(local) / "Android" / "Sdk")
    for cand in candidates:
        if cand.is_dir():
            return cand
    return None


def resolve_signing_creds(
    admin_dir: Path, secrets_text: str | None, env: dict[str, str] | None = None
) -> tuple[Path, str, str, str, bool]:
    e = env if env is not None else os.environ
    env_path = e.get("TRICKCAL_KEYSTORE_PATH", "").strip()
    env_pass = e.get("TRICKCAL_KEYSTORE_PASSWORD", "").strip()
    if env_path and env_pass:
        kp = Path(env_path)
        if not kp.is_file():
            raise FileNotFoundError(f"TRICKCAL_KEYSTORE_PATH not found: {kp}")
        alias = e.get("TRICKCAL_KEY_ALIAS", "").strip() or DEFAULT_ALIAS
        kpass = e.get("TRICKCAL_KEY_PASSWORD", "").strip() or env_pass
        return kp, env_pass, alias, kpass, False

    if secrets_text:
        kv = parse_secrets_kv(secrets_text)
        sp = kv.get("PLAYER_KEYSTORE_PATH", "").strip()
        spw = kv.get("PLAYER_KEYSTORE_PASSWORD", "").strip()
        if sp and spw:
            kp = Path(sp)
            if not kp.is_file():
                raise FileNotFoundError(f"PLAYER_KEYSTORE_PATH not found: {kp}")
            alias = kv.get("PLAYER_KEY_ALIAS", "").strip() or DEFAULT_ALIAS
            kpass = kv.get("PLAYER_KEY_PASSWORD", "").strip() or spw
            return kp, spw, alias, kpass, False

    jks, pw, created = ensure_auto_keystore(admin_dir / "keys")
    return jks, pw, DEFAULT_ALIAS, pw, created


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description="Build and stage the signed release player APK.")
    parser.add_argument("--game-url", help="Public HTTPS game origin (e.g. https://host.ts.net/)")
    parser.add_argument("--admin-dir", type=Path, help="Override trickcal-admin directory")
    parser.add_argument("--download-dir", type=Path, help="Override downloads output directory")
    parser.add_argument(
        "--release-copy",
        type=Path,
        help="Optional directory to also write trickcal-player-<version>.apk for GitHub Releases",
    )
    args = parser.parse_args(argv)

    admin_dir = (
        assert_not_msix_virtualized(args.admin_dir, "admin")
        if args.admin_dir
        else default_admin_dir()
    )
    download_dir = (
        assert_not_msix_virtualized(args.download_dir, "download")
        if args.download_dir
        else default_download_dir(admin_dir)
    )
    secrets_file = Path(os.environ.get("TRICKCAL_SECRETS", "").strip() or (admin_dir / "secrets.env"))
    secrets_text = secrets_file.read_text(encoding="utf-8") if secrets_file.is_file() else None

    ts_json = None
    try:
        game_url = resolve_game_url(
            args.game_url, os.environ.get("TRICKCAL_PUBLIC_URL"), secrets_text, None
        )
    except RuntimeError:
        ts_json = tailscale_status_json()
        game_url = resolve_game_url(
            args.game_url, os.environ.get("TRICKCAL_PUBLIC_URL"), secrets_text, ts_json
        )

    commit = player_app_commit(ROOT)
    ks_path, store_pw, alias, key_pw, created_key = resolve_signing_creds(admin_dir, secrets_text)

    gradlew = PLAYER_APP / ("gradlew.bat" if os.name == "nt" else "gradlew")
    child_env = os.environ.copy()
    child_env["TRICKCAL_KEYSTORE_PATH"] = str(ks_path)
    child_env["TRICKCAL_KEYSTORE_PASSWORD"] = store_pw
    child_env["TRICKCAL_KEY_ALIAS"] = alias
    child_env["TRICKCAL_KEY_PASSWORD"] = key_pw
    if not child_env.get("ANDROID_HOME") and not child_env.get("ANDROID_SDK_ROOT"):
        sdk = default_android_sdk()
        if sdk is not None:
            child_env["ANDROID_HOME"] = str(sdk)

    res = subprocess.run(
        [str(gradlew), "assembleRelease", "--no-daemon", f"-PgameUrl={game_url}"],
        cwd=PLAYER_APP,
        env=child_env,
        check=False,
    )
    if res.returncode != 0:
        return res.returncode

    outputs = PLAYER_APP / "app" / "build" / "outputs" / "apk" / "release"
    version_code, version_name = parse_output_metadata(
        (outputs / "output-metadata.json").read_text(encoding="utf-8")
    )
    apk_bytes = (outputs / "app-release.apk").read_bytes()
    meta = stage_built_apk(
        apk_bytes=apk_bytes,
        version_code=version_code,
        version_name=version_name,
        commit=commit,
        game_url=game_url,
        download_dir=download_dir,
        release_copy_dir=args.release_copy,
    )
    if created_key:
        print(
            f"NOTE: Created new release signing key under {admin_dir / 'keys'}. "
            "Back up player-release.jks and player-keystore.pass immediately."
        )
    print(
        f"Staged {meta['apk_file']} (v{version_name}, code={version_code}, "
        f"{meta['size_bytes']} bytes, sha256={meta['sha256']}) in {download_dir}"
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
