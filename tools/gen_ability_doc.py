"""Generate docs/design/04_사도능력.md from data/abilities.csv.

Usage: python tools/gen_ability_doc.py
"""
import csv
from collections import defaultdict
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SRC = ROOT / "data" / "abilities.csv"
OUT = ROOT / "docs" / "design" / "04_사도능력.md"

RACE_ORDER = ["요정", "수인", "엘프", "정령", "유령", "용족", "마녀", "미스틱"]
RACE_THEME = {
    "요정": "커쯔·슌쯔 계열 역",
    "수인": "울기",
    "엘프": "화료 조건 (1판 조건 역을 4판으로)",
    "정령": "일색 계열 역",
    "유령": "강(버림패)",
    "용족": "도라",
    "마녀": "멘젠",
    "미스틱": "리치 패시브 (전원 엘다인)",
}


def esc(text: str) -> str:
    return text.replace("|", "\\|")


def main() -> None:
    with SRC.open(encoding="utf-8") as f:
        rows = list(csv.DictReader(f))

    by_race = defaultdict(lambda: {"Y": [], "N": []})
    for r in rows:
        by_race[r["종족"]][r["엘다인"]].append(r)

    lines = [
        "# 04. 사도 능력",
        "",
        "> 이 문서는 `data/abilities.csv`에서 자동 생성됩니다. 직접 고치지 말고 CSV를 고친 뒤 `python tools/gen_ability_doc.py`를 실행하세요.",
        "",
        f"전체 {len(rows)}명 (엘다인 {sum(1 for r in rows if r['엘다인'] == 'Y')}명, 일반 {sum(1 for r in rows if r['엘다인'] == 'N')}명). 모든 수치는 1차 초안이며 테스트로 조정합니다.",
        "",
        "표기: **제한**은 게임당 사용 횟수입니다. '잎 수', '마탄 수'처럼 적힌 것은 적립한 개수만큼 쓸 수 있다는 뜻입니다.",
        "",
    ]
    for race in RACE_ORDER:
        groups = by_race.get(race)
        if not groups:
            continue
        lines += [f"## {race} — {RACE_THEME[race]}", ""]
        for flag, title in (("Y", "엘다인 (패산 개입 가능)"), ("N", "일반 사도")):
            items = groups[flag]
            if not items:
                continue
            lines += [
                f"### {title} ({len(items)}명)",
                "",
                "| 사도 | 성격 | 능력 | 발동 시점 | 제한 | 효과 | 유형 |",
                "|---|---|---|---|---|---|---|",
            ]
            for r in items:
                lines.append(
                    "| " + " | ".join(esc(r[k]) for k in ("사도", "성격", "능력명", "발동시점", "제한", "효과", "유형")) + " |"
                )
            lines.append("")
    OUT.write_text("\n".join(lines), encoding="utf-8")
    print(f"wrote {OUT.relative_to(ROOT)} ({len(rows)} rows)")


if __name__ == "__main__":
    main()
