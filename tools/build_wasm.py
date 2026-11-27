"""Build engine-wasm and generate JS bindings into client/src/wasm/."""
import os
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent


def main() -> int:
    manifest = (ROOT / "engine-wasm" / "Cargo.toml").read_text(encoding="utf-8")
    m = re.search(r'wasm-bindgen\s*=\s*"=([^"]+)"', manifest)
    if not m:
        print("cannot find pinned wasm-bindgen version in engine-wasm/Cargo.toml")
        return 1
    want = m.group(1)
    hint = f"wasm-bindgen-cli {want} required: cargo install wasm-bindgen-cli --version {want} --locked"
    try:
        out = subprocess.run(["wasm-bindgen", "--version"], capture_output=True, text=True).stdout
    except FileNotFoundError:
        print(hint)
        return 1
    if out.split()[-1:] != [want]:
        print(hint)
        return 1
    target_dir = ROOT / os.environ.get("CARGO_TARGET_DIR", "target")
    steps = [
        ["cargo", "build", "-p", "engine-wasm", "--target", "wasm32-unknown-unknown", "--release"],
        ["wasm-bindgen", "--target", "web", "--out-dir", str(ROOT / "client" / "src" / "wasm"),
         str(target_dir / "wasm32-unknown-unknown" / "release" / "engine_wasm.wasm")],
    ]
    for cmd in steps:
        code = subprocess.run(cmd, cwd=ROOT).returncode
        if code:
            return code
    return 0


if __name__ == "__main__":
    sys.exit(main())
