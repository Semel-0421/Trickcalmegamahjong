"""Print a Markdown skeleton from data/abilities.csv.

Usage: python tools/classify_abilities.py
"""
import csv

from gen_ability_doc import SRC, esc

COLUMNS = ("종족", "사도", "엘다인", "발동시점", "제한", "유형")


def main() -> None:
    print("| " + " | ".join((*COLUMNS, "발동 방식")) + " |")
    print("|" + "---|" * (len(COLUMNS) + 1))
    with SRC.open(encoding="utf-8", newline="") as source:
        for row in csv.DictReader(source):
            trigger = row["발동시점"]
            mode = "Active" if "임의" in trigger or trigger.startswith("내 차례") else "Reactive"
            fields = [esc(row[column]) for column in COLUMNS]
            print("| " + " | ".join([*fields, mode]) + " |")


if __name__ == "__main__":
    main()
