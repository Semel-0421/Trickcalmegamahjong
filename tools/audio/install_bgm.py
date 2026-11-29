"""Convert the user's original BGM WAV files to OGG Vorbis for the dev build.

Usage: python tools/audio/install_bgm.py "<folder with the wav files>" [--out client/dev-assets/bgm]

Roles come from the file name prefix: Loby_ (lobby), Gamemain_ (game), Riichi_ (riichi).
Writes <id>.ogg, <id>.json (loop points: whole track) and manifest.json. Needs ffmpeg and ffprobe in PATH.
The output folder is git-ignored; never commit the audio.
"""

from __future__ import annotations

import argparse
import json
import re
import subprocess
import sys
from pathlib import Path

ROLES = {"loby": "title", "lobby": "title", "gamemain": "base", "riichi": "riichi"}


def slug(name: str) -> str:
    return re.sub(r"[^a-z0-9]+", "_", name.lower()).strip("_")


def duration(path: Path) -> float:
    out = subprocess.run(
        ["ffprobe", "-v", "error", "-show_entries", "format=duration", "-of", "csv=p=0", str(path)],
        capture_output=True, text=True, check=True,
    )
    return float(out.stdout.strip())


def install(src: Path, out: Path) -> dict:
    out.mkdir(parents=True, exist_ok=True)
    manifest: dict = {"title": None, "base": [], "riichi": []}
    for wav in sorted(src.glob("*.wav")):
        prefix, _, rest = wav.stem.partition("_")
        role = ROLES.get(prefix.lower())
        if role is None or not rest:
            print(f"skip {wav.name}: unknown prefix", file=sys.stderr)
            continue
        track = slug(rest)
        ogg = out / f"{track}.ogg"
        subprocess.run(
            ["ffmpeg", "-y", "-loglevel", "error", "-i", str(wav), "-vn", "-c:a", "libvorbis", "-q:a", "5", str(ogg)],
            check=True,
        )
        length = round(duration(ogg), 4)
        (out / f"{track}.json").write_text(
            json.dumps({"id": track, "loopStart": 0, "loopEnd": length}, indent=2), encoding="utf-8"
        )
        if role == "title":
            manifest["title"] = track
        else:
            manifest[role].append(track)
        print(f"{track}.ogg {ogg.stat().st_size} bytes, {length}s")
    (out / "manifest.json").write_text(json.dumps(manifest, indent=2), encoding="utf-8")
    return manifest


def main() -> int:
    root = Path(__file__).resolve().parent.parent.parent
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("src", type=Path)
    ap.add_argument("--out", type=Path, default=root / "client" / "dev-assets" / "bgm")
    args = ap.parse_args()
    print(json.dumps(install(args.src, args.out)))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
