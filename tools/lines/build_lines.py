"""Build client/src/apostle-lines.json from docs/design/16_사도_대사_초안.md (main lines only, no 대안).

python tools/lines/build_lines.py
"""
import json
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
DOC = ROOT / "docs/design/16_사도_대사_초안.md"
OUT = ROOT / "client/src/apostle-lines.json"
SITUATIONS = {
    "홈 인사": "home", "리치": "riichi", "쯔모 화료": "tsumo", "론 화료": "ron",
    "방총": "dealin", "능력 발동": "ability", "유국": "draw",
}
LINE = re.compile(r"^- (홈 인사|리치|쯔모 화료|론 화료|방총|능력 발동|유국)(?: \d+)?(?: \(([^)]+)\))?: (.+)$")


def parse(text: str) -> dict:
    out: dict = {}
    name = None
    for raw in text.splitlines():
        if raw.startswith("### "):
            name = raw[4:].strip()
            continue
        if raw.startswith("## "):
            name = None
        match = LINE.match(raw)
        if not (name and match):
            continue
        situation, speaker, line = match.groups()
        line = line.strip()
        if "사용자 작성 예정" in line:
            continue
        # 이드's lines name the speaker; only 나타 is shown, 이드 is the default voice.
        if speaker and speaker != name and speaker != "이드":
            line = f"{speaker}: {line}"
        out.setdefault(name, {}).setdefault(SITUATIONS[situation], []).append(line)
    return out


def main() -> None:
    lines = parse(DOC.read_text(encoding="utf-8"))
    OUT.write_text(json.dumps(lines, ensure_ascii=False, indent=1) + "\n", encoding="utf-8", newline="\n")
    print(f"{len(lines)} apostles -> {OUT.relative_to(ROOT)}")


if __name__ == "__main__":
    main()
