import csv, json, re
from collections import Counter
from compare_tenhou import root, load, real, real_total, source

extra = dict(DoubleRiichi=43234, Haitei=102462, Houtei=96270, Rinshan=54581, Chankan=4392,
 Iipeikou=859219, YakuhaiSeatWind=394089+424921+485617+534564, YakuhaiRoundWind=10587+796517+939025,
 Haku=1710438, Hatsu=1709306, Chun=1716238, SanshokuDoujun=836034, Ittsu=324476, Chanta=185888,
 SanshokuDoukou=6233, Sanankou=140526, Sankantsu=204, Toitoi=346228, Shousangen=17195,
 Honroutou=5971, Honitsu=987214, Junchan=63142, Ryanpeikou=7904)
human = {k: v[1] for k, v in real.items()} | extra
keys = json.loads((root/'yakuman-yaku-original-rules.json').read_text()) + ['JunseiRyuuiisou']
names = dict(re.findall(r'\b([A-Z][A-Za-z0-9]+):\s*"([^"]+)"', (root.parents[3]/'client/src/overlay/winScreen.ts').read_text(encoding='utf8')))
assert len(keys)==61 and len(human)==44 and set(keys)<=names.keys(), set(keys)-names.keys()
overall, south, half, _, _, _, errors = load(500)
full = Counter(half)
for path in sorted(root.glob('yakuman-[0-9]*.json'))[:500]:
    for _, hanchan, _, wins in json.loads(path.read_text(encoding='utf8')):
        if not hanchan and not isinstance(wins, str):
            for entries, _, _ in wins:
                full.update({code for code, _ in entries})
assert (overall['games'], overall['wins'], south['games'], south['wins'], len(errors)) == (1000000,7818924,500000,5218469,0)
assert set(full)<=set(keys)
header = ['역', '봇 전체 건수', '봇 전체 발생률', '봇 반장 건수', '봇 반장 발생률', '천봉 건수', '천봉 발생률', '봇 반장 ÷ 천봉', '비고']
rows = []
for k in keys:
    n = human.get(k)
    excluded = k == 'JunseiRyuuiisou'
    status = '시뮬레이션 후 추가·2배 역만' if excluded else ('천봉 원자료 미공개' if k == 'Ippatsu' else ('천봉 비교 항목 없음' if n is None else ''))
    bots = ['—']*4 if excluded else [full[k], f"{full[k]/overall['wins']:.8%}", half[k], f"{half[k]/south['wins']:.8%}"]
    refs = ['—']*3 if n is None else [n, f'{n/real_total:.8%}', f"{half[k]*real_total/(n*south['wins']):.4f}"]
    rows.append([names[k], *bots, *refs, status])
stem = root/'100만대국_전체역_봇_천봉_비교'
with stem.with_suffix('.csv').open('w', encoding='utf-8-sig', newline='') as out:
    csv.writer(out).writerows([header,*rows])
def md(row):
    return '| ' + ' | '.join(f'{v:,}' if isinstance(v,int) else str(v) for v in row) + ' |'
intro = f'# 100만 대국 전체 역 비교\n\n봇 전체 1,000,000대국의 화료 7,818,924건과 봇 반장전 500,000대국의 화료 5,218,469건을 집계했다. 사람 대조군은 천봉 봉황탁 동남전 화료 22,169,890건이다. [천봉 봉황탁 패보 분석]({source})\n\n발생률은 각 표본에서 해당 역이 나온 화료의 비율이다. 한 화료에 여러 역이 함께 나올 수 있다. 천봉의 자풍별·장풍별 값은 각각 합산했다. 관측률 배율은 반장전끼리 계산했다. 0은 미관측, —는 비교 자료 없음 또는 미적용이다. 특수능력 및 룰 차이가 포함된 관측 비교다.\n\n'
stem.with_suffix('.md').write_text(intro+md(header)+'\n'+md(['---']*len(header))+'\n'+'\n'.join(map(md, rows))+'\n',encoding='utf8')
assert sum(isinstance(r[5],int) for r in rows)==44
print(len(rows), len(human), stem)
