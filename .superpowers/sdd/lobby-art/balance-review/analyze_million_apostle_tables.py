from pathlib import Path
from collections import Counter
import csv, json, re

root = Path(__file__).resolve().parent
names = re.findall(r'"([^"]+)"', (root.parents[3]/'engine/src/ability/v2.rs').read_text(encoding='utf8').split('pub const PILOT:',1)[1].split('];',1)[0])
assert len(names) == 21
mask = (1 << 64) - 1
def pilot(seed, seat):
    x = (seed * 0x9e3779b97f4a7c15 + (seat+1) * 0xbf58476d1ce4e5b9) & mask
    x = ((x ^ (x >> 30)) * 0xbf58476d1ce4e5b9) & mask
    x = ((x ^ (x >> 27)) * 0x94d049bb133111eb) & mask
    return (x ^ (x >> 31)) % 21

fields = ['대국', '국', '화료', '쯔모', '총판', '13판 이상', '이름 있는 역만', '영상개화']
tables = [[Counter() for _ in range(22)] for _ in range(2)]
seats = [[0]*21 for _ in range(2)]
seed_expected = 2026120700
paths = sorted(root.glob('yakuman-[0-9]*.json'))
assert len(paths) == 500
for path in paths:
    games = json.loads(path.read_text(encoding='utf8'))
    assert len(games) == 2000
    for seed, long, rounds, wins in games:
        assert seed == seed_expected and isinstance(wins,list)
        seed_expected += 1
        lineup = [pilot(seed,s) for s in range(4)]
        for s in lineup:
            seats[long][s] += 1
        values = [1,rounds,len(wins),0,0,0,0,0]
        for entries, han, tsumo in wins:
            values[3] += tsumo
            values[4] += han
            values[5] += han >= 13
            values[6] += any(h >= 13 for _,h in entries)
            values[7] += any(k=='Rinshan' for k,_ in entries)
        for s in {*lineup,21}:
            tables[long][s].update(dict(zip(fields,values)))
assert seed_expected == 2027120700
total = tables[0][21]+tables[1][21]
assert (total['대국'],total['국'],total['화료'],total['이름 있는 역만'],total['영상개화'])==(1000000,8377837,7818924,7529,1295)
assert all(sum(s) == 2_000_000 for s in seats)

def metrics(c):
    wins = c['화료']
    return [100*c['화료']/c['국'],100*c['쯔모']/wins,c['총판']/wins,10000*c['13판 이상']/wins,10000*c['이름 있는 역만']/wins,10000*c['영상개화']/wins]
metrics_names=['100국당 화료','쯔모 비중 %','평균 판','화료 1만건당 13판 이상','화료 1만건당 역만','화료 1만건당 영상개화']
headers=['전형','사도','배정 좌석','포함 대국','국','화료',*metrics_names]
rows=[]
lines=['# 100만 대국 사도별 동탁 통계', '',
'원본 500개 배치의 시드 및 좌석 해시로 Pilot V2 배정을 복원했다. 같은 사도가 한 탁에 여러 명이면 좌석은 각각 세고 포함 대국은 한 번 센다. 모든 지표는 해당 사도가 한 명 이상 있던 탁의 네 좌석 전체 결과다. 서로 다른 사도 행에 같은 대국이 들어갈 수 있다.', '',
'원본에는 승자 좌석·최종 순위·실제 점수가 없다. 따라서 개인 화료율·평균 화료점·1위율은 이 표에서 산출할 수 없다. 평균 판은 화료 이벤트에 기록된 총판이며, 높은 값에는 역만이 포함된다.', '']
for title, table, seat_counts in [('전체',[a+b for a,b in zip(*tables)],list(map(sum,zip(*seats)))),('동풍전',tables[0],seats[0]),('반장전',tables[1],seats[1])]:
    lines.extend(['',f'## {title}', '', '| '+' | '.join(headers[1:])+' |', '| '+' | '.join(['---','---:','---:','---:','---:']+['---:']*6)+' |'])
    for i in [21,*range(21)]:
        c=table[i]
        row=[title,names[i] if i<21 else '전체 기준',seat_counts[i] if i<21 else sum(seat_counts),c['대국'],c['국'],c['화료'],*metrics(c)]
        rows.append(row)
        lines.append('| '+' | '.join(f'{v:,}' if isinstance(v,int) else f'{v:.3f}' if isinstance(v,float) else v for v in row[1:])+' |')
    print(title, dict(table[21]), 'baseline',metrics(table[21]))
    for p,label in enumerate(metrics_names):
        sorted_rows=sorted((metrics(table[i])[p],names[i]) for i in range(21))
        print(label,sorted_rows[:2],sorted_rows[-2:])
stem=root/'100만대국_사도별_동탁_통계'
stem.with_suffix('.md').write_text('\n'.join(lines)+'\n', encoding='utf8')
with stem.with_suffix('.csv').open('w',encoding='utf-8-sig',newline='') as out:
    csv.writer(out).writerows([headers,*rows])
assert len(rows)==66
