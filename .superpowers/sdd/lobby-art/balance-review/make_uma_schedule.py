import json, random
from pathlib import Path
p=Path('.superpowers/sdd/lobby-art/scratch')
rng=random.Random(20261206)
apostles=[i%21 for i in range(200)]
rng.shuffle(apostles)
games=[]
for round_index in range(60):
    ids=list(range(200))
    rng.shuffle(ids)
    for pos in range(0,200,4):
        seats=ids[pos:pos+4]
        games.append([2026120600+len(games), bool(round_index%2), seats, [apostles[i] for i in seats]])
(p/'uma-schedule.json').write_text(json.dumps(games,separators=(',',':')),encoding='utf8')
