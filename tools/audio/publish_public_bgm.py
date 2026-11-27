"""Copy mastered fan BGM from private/dev-assets into the public client tree.

Usage (on a machine that has revision-6 masters):

    python tools/audio/publish_public_bgm.py
    python tools/audio/publish_public_bgm.py --src client/dev-assets/bgm

Never copies .flac/.wav. Requires each manifest track to have matching .ogg + .json.
"""
from __future__ import annotations

import argparse
import json
import shutil
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
DEFAULT_SRC = ROOT / "client" / "dev-assets" / "bgm"
DEFAULT_DST = ROOT / "client" / "public" / "audio" / "bgm"
BANNED_SUFFIX = {".flac", ".wav", ".mp3", ".aiff", ".aif"}


def publish(src: Path, dst: Path) -> int:
    manifest_path = src / "manifest.json"
    if not manifest_path.is_file():
        print(f"missing manifest: {manifest_path}", file=sys.stderr)
        return 1
    manifest = json.loads(manifest_path.read_text(encoding="utf-8"))
    ids = [manifest["title"], *manifest.get("base", []), *manifest.get("riichi", [])]
    dst.mkdir(parents=True, exist_ok=True)
    for track_id in ids:
        ogg = src / f"{track_id}.ogg"
        meta = src / f"{track_id}.json"
        if not ogg.is_file() or not meta.is_file():
            print(f"missing pair for {track_id}: need .ogg and .json", file=sys.stderr)
            return 1
        if ogg.suffix.lower() in BANNED_SUFFIX:
            print(f"refusing non-ogg source: {ogg}", file=sys.stderr)
            return 1
        shutil.copy2(ogg, dst / ogg.name)
        shutil.copy2(meta, dst / meta.name)
        print(f"copied {track_id}.ogg ({ogg.stat().st_size} bytes)")
    credits = manifest.get("credits") or {
        "ko": "배경음악은 비공식 팬 편곡·창작입니다. 원작 BGM이 아닙니다. (트릭컬 리바이브 OST / Warak는 영감만)",
        "en": "Fan remix/original BGM only — not official Trickcal Revive soundtrack (Warak inspiration only).",
    }
    out_manifest = {
        "title": manifest["title"],
        "base": list(manifest.get("base", [])),
        "riichi": list(manifest.get("riichi", [])),
        "credits": credits,
    }
    (dst / "manifest.json").write_text(json.dumps(out_manifest, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    for path in dst.rglob("*"):
        if path.is_file() and path.suffix.lower() in BANNED_SUFFIX:
            print(f"banned suffix in public BGM tree: {path}", file=sys.stderr)
            return 1
    print(f"OK: published {len(ids)} tracks to {dst.relative_to(ROOT)}")
    return 0


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--src", type=Path, default=DEFAULT_SRC)
    ap.add_argument("--dst", type=Path, default=DEFAULT_DST)
    args = ap.parse_args()
    return publish(args.src, args.dst)


if __name__ == "__main__":
    raise SystemExit(main())
