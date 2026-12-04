import collections, json, re
from pathlib import Path

p=Path(__file__).resolve().parent
root=p.parents[3]
names=json.loads((p/'yakuman-yaku-original-rules.json').read_text(encoding='utf8'))
named_types=names[names.index('Kokushi'):names.index('CultLeaderAdvent')]
assert len(named_types)==29
counts=collections.Counter()
multiples=collections.Counter()
combos=collections.Counter()
pairs=collections.Counter()
by_length=collections.defaultdict(collections.Counter)
first={}
failures=[]
games=hands=wins=tsumo=kazoe=stacked=named=0
seen=set()
for path in sorted(p.glob('yakuman-[0-9]*.json')):
    for seed,long,rounds,events in json.loads(path.read_text(encoding='utf8')):
        assert seed not in seen
        seen.add(seed)
        if isinstance(events,str):
            failures.append((seed,events))
            continue
        games+=1
        hands+=rounds
        assert len(events)<=rounds*3
        bucket=by_length['반장전' if long else '동풍전']
        bucket['games']+=1
        bucket['hands']+=rounds
        for yaku,han,was_tsumo in events:
            wins+=1
            tsumo+=was_tsumo
            bucket['wins']+=1
            these={y for y,_ in yaku}
            counts.update(these)
            actual=sorted((y,h) for y,h in yaku if h>=13)
            if not actual:
                kazoe+=han>=13
                continue
            named+=1
            bucket['named']+=1
            multiples[sum(h//13 for _,h in actual)]+=1
            for y,_ in actual:
                first.setdefault(y,seed)
            if len(actual)>1:
                stacked+=1
                ys=tuple(y for y,_ in actual)
                combos[ys]+=1
                import itertools
                pairs.update(itertools.combinations(ys,2))
assert set(first).issubset(named_types)
pct=lambda x,d: 100*x/d if d else 0
report={
    'completed':games,'errors':failures,'hands':hands,'wins':wins,'tsumo':tsumo,'kazoe':kazoe,
    'named':named,'stacked':stacked,'multiples':dict(sorted(multiples.items())),
    'combos':[[list(ys),n] for ys,n in combos.most_common()],
    'pairs':[[list(ys),n] for ys,n in pairs.most_common()],
    'first':first,'missing':[y for y in named_types if not counts[y]],
    'counts':{y:counts[y] for y in names},'by_length':by_length,
}
(p/'yakuman-summary.json').write_text(json.dumps(report,ensure_ascii=False,indent=2),encoding='utf8')
print(json.dumps({k:v for k,v in report.items() if k not in ('counts', 'first','pairs')},ensure_ascii=False))
print('named counts',[(y,counts[y]) for y in named_types if counts[y]])
lines=['# 무작위 패산 봇 대국 역별 발생률','','- 표준 봇 4인과 무작위 파일럿 V2 사도 21종, 로컬 역만 전체 켬. 동풍전과 반장전을 절반씩 배정했다.',
       f'- 완료 {games:,}대국 · {hands:,}국 · 화료 이벤트 {wins:,}건. 좌석·국 기준 화료율 {pct(wins,4*hands):.4f}%.',
       '- 한 화료에 여러 역이 동시에 포함될 수 있다. 역별 확률은 화료 1건당 발생률과 좌석·국당 발생률을 모두 표시한다.',
       '- 아래 0건은 무작위 표본에서 미관측이라는 뜻이다. 고정 재현 실험은 분모에서 제외했다.','',
       '| 역 | 건수 | 화료 1건당 | 좌석·국당 |','|---|---:|---:|---:|']
ko={
'Riichi':'리치','DoubleRiichi':'더블 리치','Ippatsu':'일발','MenzenTsumo':'멘젠 쯔모','Haitei':'해저로월','Houtei':'하저로어','Rinshan':'영상개화','Chankan':'창깡','Pinfu':'핑후','Tanyao':'탕야오','Iipeikou':'이페코','YakuhaiSeatWind':'자풍패','YakuhaiRoundWind':'장풍패','Haku':'백','Hatsu':'발','Chun':'중','Chiitoitsu':'치또이츠','SanshokuDoujun':'삼색동순','Ittsu':'일기통관','Chanta':'찬타','SanshokuDoukou':'삼색동각','Sanankou':'삼암각','Sankantsu':'삼깡쯔','Toitoi':'또이또이','Shousangen':'소삼원','Honroutou':'혼노두','Honitsu':'혼일색','Junchan':'준찬','Ryanpeikou':'량페코','Chinitsu':'청일색','Kokushi':'국사무쌍','Kokushi13':'국사무쌍 13면','Suuankou':'사암각','SuuankouTanki':'사암각 단기','Daisangen':'대삼원','Shousuushii':'소사희','Daisuushii':'대사희','Tsuuiisou':'자일색','Chinroutou':'청노두','Ryuuiisou':'녹일색','Chuuren':'구련보등','JunseiChuuren':'순정구련보등','Suukantsu':'사깡쯔','Tenhou':'천화','Chiihou':'지화','Renhou':'인화','SekijouSannen':'석상삼년','Daisharin':'대차륜','Daichikurin':'대죽림','Daisuurin':'대수린','Benikujaku':'홍공작','Hyakumangoku':'백만석','Kinmonkyou':'금문교','Suurenkou':'사련각','Kokuiisou':'흑일색','Daichisei':'대칠성','SevenSisters':'일곱 자매','WorldTreeEldr':'세계수','Bolttagu':'볼따구','CultLeaderAdvent':'교주님 강림'}
for y in names:
    n=counts[y]
    lines.append(f'| {ko[y]} | {n:,} | {pct(n,wins):.6f}% | {pct(n,4*hands):.6f}% |')
lines+=['','## 역만 중첩','',
        f'- 이름 있는 역만 {named:,}건. 서로 다른 역만 {stacked:,}건 · 전체 화료 중 {pct(stacked,wins):.6f}% · 이름 있는 역만 화료 중 {pct(stacked,named):.4f}%.',
        f'- 이름 있는 역만 없이 총판 13 이상 {kazoe:,}건.','',
        '| 배수 | 건수 |','|---|---:|']
for m,n in sorted(multiples.items()):
    lines.append(f'| {m}배 | {n:,} |')
lines+=['','| 중첩 조합(한 화료의 역만 전체) | 건수 |','|---|---:|']
for ys,n in combos.most_common():
    lines.append(f'| {" + ".join(ko[y] for y in ys)} | {n:,} |')
lines+=['','## 무작위 표본 미관측 역만','',' · '.join(ko[y] for y in report['missing']) or '없음.']
(p/'화료율_및_역별_달성확률.md').write_text('\n'.join(lines)+'\n',encoding='utf8')
