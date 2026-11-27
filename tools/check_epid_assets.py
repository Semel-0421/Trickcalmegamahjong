"""Fail when cropped original face icons enter the public client.

Epid Q7 forbids reusing a cropped standing-art face. Runtime portraits and
poses are fan WebP files named by client/src/apostle-portraits.json.
Generated placeholders under client/public/art/placeholder/ are allowed and
are not a substitute for a missing fan file.
"""
import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
BANNED_NAME_PART = "epid-eldain-icon"
SOURCE_SUFFIXES = {".ts", ".tsx", ".js", ".css", ".html", ".json", ".svg"}
# Font files and lossless original-audio containers stay out of the public tree.
# Fan remix `.ogg` under client/public/audio/bgm/ is allowed (plan 17 task 4).
BANNED_PUBLIC_SUFFIXES = {".otf", ".ttf", ".flac", ".wav"}
# Original soundtrack filenames from the Trickcal Revive OST must never appear as public BGM ids.
BANNED_BGM_NAME_PARTS = (
    "elias_candyfloss",
    "trickal_main_title",
    "winner_s_jwopaemteo",
    "the_time_paradox",
    "brave_new_world",
    "alpha_and_omega",
)

def audit(root: Path) -> list[str]:
    public = root / "client" / "public"
    src = root / "client" / "src"
    errors: list[str] = []
    errors.extend(_banned_public_files(public))
    errors.extend(_fan_portrait_files(public, src / "apostle-portraits.json"))
    errors.extend(_source_references(src))
    return errors


def _banned_public_files(public: Path) -> list[str]:
    if not public.is_dir():
        return [f"missing public dir: {public}"]
    found: list[str] = []
    for path in public.rglob("*"):
        if not path.is_file():
            continue
        relative = path.relative_to(public.parent.parent)
        if BANNED_NAME_PART in path.name.lower():
            found.append(f"ripped face icon in public tree: {relative}")
        if path.suffix.lower() in BANNED_PUBLIC_SUFFIXES:
            found.append(f"undistributable public file: {relative}")
        if "audio/bgm" in relative.as_posix().replace("\\", "/") and path.suffix.lower() == ".ogg":
            stem = path.stem.lower()
            if any(part in stem for part in BANNED_BGM_NAME_PARTS):
                found.append(f"original-OST-like BGM id in public tree: {relative}")
    return found


def _fan_portrait_files(public: Path, manifest_path: Path) -> list[str]:
    if not manifest_path.is_file():
        return [f"missing portrait manifest: {manifest_path}"]
    manifest = json.loads(manifest_path.read_text(encoding="utf-8"))
    if not isinstance(manifest, dict):
        return [f"portrait manifest must be an object: {manifest_path}"]
    errors: list[str] = []
    for name, slug in manifest.items():
        if not isinstance(slug, str) or not slug or "/" in slug or "\\" in slug or slug.startswith("."):
            errors.append(f"portrait slug for {name!r} must be a fan filename stem, got {slug!r}")
            continue
        for folder in ("portraits", "poses"):
            relative = Path("apostles") / folder / f"{slug}.webp"
            if not (public / relative).is_file():
                errors.append(f"missing fan file {relative.as_posix()} for {name}")
    return errors


def _source_references(src: Path) -> list[str]:
    if not src.is_dir():
        return [f"missing client source dir: {src}"]
    errors: list[str] = []
    for path in src.rglob("*"):
        if not path.is_file() or path.suffix.lower() not in SOURCE_SUFFIXES:
            continue
        text = path.read_text(encoding="utf-8", errors="replace")
        lowered = text.lower()
        if "asset-work/" in lowered or "asset-work\\" in lowered:
            errors.append(f"client source loads asset-work samples: {path.relative_to(src.parent.parent)}")
        if BANNED_NAME_PART in lowered:
            errors.append(f"client source names a ripped face icon: {path.relative_to(src.parent.parent)}")
    return errors


def main() -> int:
    errors = audit(ROOT)
    if errors:
        for error in errors:
            print(error)
        print(f"FAILED: {len(errors)} epid asset error(s)")
        return 1
    manifest = json.loads((ROOT / "client" / "src" / "apostle-portraits.json").read_text(encoding="utf-8"))
    print(
        f"OK: {len(manifest)} fan portraits, {len(manifest)} fan poses, "
        "0 ripped icons under client/public"
    )
    return 0


if __name__ == "__main__":
    sys.exit(main())
