import collections
import json
from pathlib import Path
import random
import statistics

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[3]
cfg = json.loads((ROOT / "data" / "economy.json").read_text(encoding="utf8"))
stages = cfg["ranks"]
games = json.loads((HERE / "rank-games.json").read_text(encoding="utf8"))


def settle(stage_id, points, place, hanchan, human):
    stage = stages[stage_id]
    if not human and not stage["bot_allowed"]:
        return stage_id, points
    key = "rank_deltas_hanchan" if hanchan else "rank_deltas"
    override = "deltas_hanchan" if hanchan else "deltas_tonpu"
    delta = stage.get(override, cfg[key])[place - 1]
    points += delta if stage["demote_allowed"] else max(0, delta)
    promo = stage["promo_points"]
    if promo is not None and points >= promo:
        return stage_id + 1, stages[stage_id + 1]["start_points"]
    if stage["demote_allowed"] and points < 0:
        return stage_id - 1, stages[stage_id - 1]["start_points"]
    return stage_id, points


def replay(pool_seed, human):
    randomizer = random.Random(pool_seed)
    pool = [(0, 0)] * 200
    first_reached = [{} for _ in pool]
    placements = [[0] * 4 for _ in pool]
    snapshots = {}
    for round_index in range(60):
        players = list(range(200))
        randomizer.shuffle(players)
        for table in range(50):
            _, hanchan, ranks, _ = games[round_index * 50 + table]
            assert sorted(ranks) == [1, 2, 3, 4]
            for player, place in zip(players[table * 4:table * 4 + 4], ranks):
                pool[player] = settle(*pool[player], place, hanchan, human)
                first_reached[player].setdefault(pool[player][0], round_index + 1)
                placements[player][place - 1] += 1
        if (round_index + 1) in [10, 20, 40, 60]:
            snapshots[round_index + 1] = dict(sorted(collections.Counter(stage for stage, _ in pool).items()))
    assert all(sum(row) == 60 for row in placements)
    assert [sum(row[i] for row in placements) for i in range(4)] == [3000] * 4
    reached = {i: [r[i] for r in first_reached if i in r] for i in range(1, len(stages))}
    top = sorted(range(200), key=lambda i: (pool[i], i), reverse=True)[:5]
    return {
        "snapshots": snapshots,
        "reached": {i: {"count": len(rs), "earliest": min(rs), "median": statistics.median(rs)}
                    for i, rs in reached.items() if rs},
        "mean_stage_ordinal": statistics.mean(stage + 1 for stage, _ in pool),
        "median_stage": statistics.median(stage for stage, _ in pool),
        "top": [{"stage": pool[i][0], "points": pool[i][1], "placements": placements[i]} for i in top],
    }


assert len(games) == 3000
assert sum(x[1] for x in games) == 1500
assert settle(5, 470, 1, False, True) == (6, 250)
assert settle(6, 0, 4, False, True) == (5, 250)
assert settle(5, 470, 1, False, False) == (5, 470)
scenarios = {str(seed): replay(seed, True) for seed in [20261203, 20261204, 20261205]}
report = {
    "human_proxy": scenarios,
    "bot_rules": replay(20261203, False),
    "hands": {label: statistics.mean(row[3] for row in games if row[1] == flag)
              for label, flag in [("east", False), ("south", True)]},
}
for flag in [False, True]:
    step = (45 if flag else 30)
    deltas = "deltas_hanchan" if flag else "deltas_tonpu"
    step_by_stage = [x.get(deltas, [step])[0] for x in stages[:-1]]
    wins = [(x["promo_points"] - x["start_points"] + win - 1) // win for x, win in zip(stages, step_by_stage)]
    report["all_wins_south" if flag else "all_wins_east"] = {"leader": sum(wins[:5]), "first_dan": sum(wins[:6]), "ninth_dan": sum(wins)}
out = json.dumps(report, ensure_ascii=False, indent=2)
(HERE / "rank-analysis-early-boost.json").write_text(out, encoding="utf8")
print(out)
