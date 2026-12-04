import collections, json, math, re, statistics
from pathlib import Path

p = Path(__file__).resolve().parent
root = p.parents[3]
def load(path):
    return json.loads(path.read_text(encoding='utf8'))

cfg = load(root/'data/economy.json')
stages = cfg['ranks']
names = re.findall(r'"([^"]+)"',(root/'engine/src/ability/v2.rs').read_text(encoding='utf8').split('pub const PILOT:',1)[1].split('];',1)[0])
schedule = load(p/'uma-schedule.json')
games = load(p/'uma-fixed-games.json')
recorded = load(p/'uma-fixed-wins.json')
assert len(schedule) == len(games) == len(recorded) == 3000
assert all(len(set(t[2])) == 4 for t in schedule)
for offset in range(0,3000,50):
    assert sorted(i for t in schedule[offset:offset+50] for i in t[2]) == list(range(200))

def bonus(score):
    margin = score - 25_000_000
    magnitude = min(3, (1 + abs(margin)//25_000_000).bit_length()-1)
    return magnitude if margin >= 0 else -magnitude

assert [bonus(25_000_000+x) for x in [0,25_000_000,-75_000_000,175_000_000,2**65]] == [0,1,-2,3,3]

pool = [[(0,0)]*200 for _ in range(2)]
reached = [[{} for _ in range(200)] for _ in range(2)]
affinity = {}
placing = [[0]*4 for _ in names]
bonuses = [[] for _ in names]
wins = [[] for _ in names]
fixed_deltas = [[[] for _ in names] for _ in range(2)]
game_net_bonus = []
for i, ((_, hanchan, seats, lineup), (places, scores), (replay_places, replay_scores, win_points)) in enumerate(zip(schedule,games,recorded,strict=True)):
    assert (places,scores) == (replay_places,replay_scores)
    assert sorted(places) == [1,2,3,4]
    delta_key = 'rank_deltas_hanchan' if hanchan else 'rank_deltas'
    by_stage = 'deltas_hanchan' if hanchan else 'deltas_tonpu'
    match_bonuses = []
    for pid, character, place, score, amounts in zip(seats,lineup,places,scores,win_points,strict=True):
        assert affinity.setdefault(pid,character) == character
        adjustment = bonus(int(score))
        match_bonuses.append(adjustment)
        placing[character][place-1] += 1
        bonuses[character].append(adjustment)
        wins[character].extend(map(int,amounts))
        for variant in (0,1):
            fixed_deltas[variant][character].append(cfg[delta_key][place-1]+variant*adjustment)
            sid,points = pool[variant][pid]
            rule = stages[sid]
            delta = rule.get(by_stage,cfg[delta_key])[place-1]+variant*adjustment
            points += delta if rule['demote_allowed'] else max(0,delta)
            if rule['promo_points'] is not None and points >= rule['promo_points']:
                sid += 1
                points = stages[sid]['start_points']
            elif points < 0:
                sid -= 1
                points = stages[sid]['start_points']
            pool[variant][pid]=(sid,points)
            reached[variant][pid].setdefault(sid,i//50+1)
    game_net_bonus.append(sum(match_bonuses))

rows=[]
for idx,name in enumerate(names):
    c=placing[idx]
    players=[pid for pid in affinity if affinity[pid]==idx]
    row={
        'name':name, 'players':len(players), 'seat_games':sum(c),
        'rank':sum(n*place for place,n in enumerate(c,1))/sum(c),
        'win_mean':statistics.mean(wins[idx]), 'win_median':statistics.median(wins[idx]),
        'wins':len(wins[idx]), 'bonus':statistics.mean(bonuses[idx]),
        'standard_delta':[statistics.mean(fixed_deltas[v][idx]) for v in range(2)],
        'final_stage_ordinal':[statistics.mean(pool[v][pid][0]+1 for pid in players) for v in range(2)],
        'priest_reached':[sum(3 in reached[v][pid] for pid in players) for v in range(2)],
    }
    rows.append(row)
summaries=[]
for variant in (0,1):
    summaries.append({
        'mean':statistics.mean(sid+1 for sid,_ in pool[variant]),
        'distribution':dict(sorted(collections.Counter(sid for sid,_ in pool[variant]).items())),
        'reached':{sid:{'count':len(times),'median':statistics.median(times)}
            for sid in range(1,15) if (times:=[r[sid] for r in reached[variant] if sid in r])},
        'delta_gap':max(r['standard_delta'][variant] for r in rows)-min(r['standard_delta'][variant] for r in rows),
        'stage_gap':max(r['final_stage_ordinal'][variant] for r in rows)-min(r['final_stage_ordinal'][variant] for r in rows),
    })
result={'summaries':summaries, 'match_adjustment_mean':statistics.mean(game_net_bonus),
        'bonus_counts':dict(sorted(collections.Counter(n for values in bonuses for n in values).items())),
        'characters':rows}
(p/'uma-fixed-analysis.json').write_text(json.dumps(result,ensure_ascii=False,indent=2),encoding='utf8')
print(json.dumps({k:v for k,v in result.items() if k!='characters'},ensure_ascii=False))
for row in sorted(rows,key=lambda r:r['standard_delta'][0],reverse=True):
    print(row)
