"""Draft data/apostle_quests.csv from sim quest statistics (docs/design/27).

Usage: python tools/build_apostle_quests.py <sim quest json>
Difficulty is reversed from the original star grade: 3성 easy, 2성 hard, 1성 hardest.
A quest is "condition N times (cumulative)"; N is chosen so the expected number of
games matches the grade target, using the bot occurrence rate per seat-game.
"""
import csv
import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
TARGET_GAMES = {"3": 2, "2": 10, "1": 40}
# (keywords in the ability trigger/effect, condition, Korean phrase)
RULES = [
    (("최하위", "꼴찌", "4위"), "win_while_last", "4위일 때 화료"),
    (("1위",), "ron_off_leader", "점수 1위에게서 론"),
    (("핑후",), "yaku:Pinfu", "핑후로 화료"),
    (("탕야오", "중장패"), "yaku:Tanyao", "탕야오로 화료"),
    (("칠대자", "치또이"), "yaku:Chiitoitsu", "치또이츠로 화료"),
    (("백", "발", "중", "역패", "자패"), "yaku:Haku|yaku:Hatsu|yaku:Chun", "삼원패 역으로 화료"),
    (("도라",), "win_dora_ge_3", "도라 3장 이상으로 화료"),
    (("리치",), "win_riichi", "리치 후 화료"),
    (("쯔모",), "win_tsumo", "쯔모로 화료"),
    (("론",), "win_ron", "론으로 화료"),
    (("울", "후로", "퐁", "치 "), "win_open", "울어서 화료"),
    (("멘젠",), "win_menzen", "멘젠으로 화료"),
    (("SP",), "ability_used", "능력 사용"),
    (("방총", "후리텐", "봉인", "막"), "no_dealin_game", "방총 없이 대국 완주"),
    (("유국", "텐파이"), "tenpai_at_draw", "유국 때 텐파이"),
    (("판",), "win_han_ge_5", "5판 이상으로 화료"),
]
DEFAULT = ("win", "화료")


def rate(quest: dict, games: int, condition: str) -> float:
    return sum(quest[c]["occurrences"] for c in condition.split("|") if c in quest) / games


def main() -> int:
    stats = json.loads(Path(sys.argv[1]).read_text(encoding="utf-8"))
    quest, games = stats["quest"], stats["quest_seat_games"]
    abilities = {r["사도"]: r for r in csv.DictReader(open(ROOT / "data/abilities.csv", encoding="utf-8"))}
    grades = list(csv.DictReader(open(ROOT / "data/apostle_grades.csv", encoding="utf-8")))
    out = ROOT / "data/apostle_quests.csv"
    with open(out, "w", encoding="utf-8", newline="") as f:
        w = csv.writer(f)
        w.writerow(["사도", "원작성급", "난이도", "조건", "목표횟수", "예상게임수", "문장"])
        for g in grades:
            if g["선택가능"] == "Y":
                continue
            a = abilities[g["사도"]]
            text = a["발동시점"] + " " + a["효과"]
            cond, phrase = next(((c, p) for keys, c, p in RULES if any(k in text for k in keys)), DEFAULT)
            target = TARGET_GAMES[g["원작성급"]]
            per_game = rate(quest, games, cond)
            if 1 / per_game > target * 2:  # too rare even once: fall back to any win
                cond, phrase = DEFAULT
                per_game = rate(quest, games, cond)
            count = max(1, round(target * per_game))
            expected = count / per_game
            stars = {"3": "★", "2": "★★", "1": "★★★"}[g["원작성급"]]
            w.writerow([g["사도"], g["원작성급"], stars, cond, count, f"{expected:.1f}", f"{phrase} 누적 {count}회"])
    print(f"wrote {out}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
