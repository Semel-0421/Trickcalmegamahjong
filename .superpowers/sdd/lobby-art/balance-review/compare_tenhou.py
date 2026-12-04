import collections
import json
import math
from pathlib import Path

root = Path(__file__).resolve().parent
real_total = 22_169_890
source = 'https://note.com/nifty_yak8361/n/n3b877ea87b8e'
real = {
    'Riichi': ('리치', 8_838_758), 'Tanyao': ('탕야오', 4_997_935),
    'Pinfu': ('핑후', 4_435_018), 'MenzenTsumo': ('멘젠 쯔모', 5_426_309),
    'Chiitoitsu': ('치또이츠', 609_171), 'Chinitsu': ('청일색', 117_831),
    'Kokushi': ('국사무쌍', 4504), 'Kokushi13': ('국사무쌍 13면', 74),
    'Suuankou': ('사암각', 7487), 'SuuankouTanki': ('사암각 단기', 1089),
    'Daisangen': ('대삼원', 3926), 'Shousuushii': ('소사희', 1401),
    'Daisuushii': ('대사희', 34), 'Tsuuiisou': ('자일색', 277),
    'Chinroutou': ('청노두', 159), 'Ryuuiisou': ('녹일색', 135),
    'Chuuren': ('구련보등', 100), 'JunseiChuuren': ('순정구련보등', 7),
    'Suukantsu': ('사깡쯔', 3), 'Tenhou': ('천화', 82), 'Chiihou': ('지화', 212),
}

def load(limit):
    overall = collections.Counter()
    south = collections.Counter()
    yaku = collections.Counter()
    named_yaku = collections.Counter()
    combos = collections.Counter()
    multiples = collections.Counter()
    errors = []
    seen = set()
    for path in sorted(root.glob('yakuman-[0-9]*.json'))[:limit]:
        try:
            rows = json.loads(path.read_text(encoding='utf8'))
        except json.JSONDecodeError:
            continue
        assert len(rows) == 2000, path
        for seed, hanchan, rounds, wins in rows:
            assert seed not in seen
            seen.add(seed)
            if isinstance(wins, str):
                errors.append((seed, wins))
                continue
            overall['games'] += 1
            overall['rounds'] += rounds
            overall['wins'] += len(wins)
            if hanchan:
                south['games'] += 1
                south['rounds'] += rounds
                south['wins'] += len(wins)
            for entries, total_han, tsumo in wins:
                if hanchan:
                    yaku.update(set(code for code, _ in entries))
                named = sorted((code, han) for code, han in entries if han >= 13)
                if not named:
                    overall['kazoe'] += total_han >= 13
                    continue
                overall['named'] += 1
                multiples[sum(han // 13 for _, han in named)] += 1
                named_yaku.update(code for code, _ in named)
                if len(named) > 1:
                    overall['stacked'] += 1
                    combos[tuple(code for code, _ in named)] += 1
    return overall, south, yaku, named_yaku, combos, multiples, errors

def write(limit, filename):
    overall, south, yaku, named_yaku, combos, multiples, errors = load(limit)
    wins = south['wins']
    lines = [
        f'# 봇 {overall["games"]:,}대국과 천봉 사람 대국 비교',
        '',
        f'봇 전체 {overall["rounds"]:,}국, 화료 {overall["wins"]:,}건, 좌석·국당 화료율 {overall["wins"]/(4*overall["rounds"]):.4%}. 완료 오류 {len(errors)}건.',
        f'동일 분모 비교에는 봇 반장전 {south["games"]:,}대국의 화료 {wins:,}건을 사용했다. 사람 기록은 [천봉 봉황탁 동남전 원시기록 집계]({source})에 실린 2009년~2025-10-16의 화료 {real_total:,}건이다.',
        '표의 발생률은 화료 1건당이다. 봉황탁 참가자와 파일럿 V2 표준 봇, 일반 리치와 아오텐조 및 특수능력은 서로 다른 조건이다. 보이는 차이로 개별 원인의 효과를 단정할 수 없다.',
        '',
        '| 역 | 봇 건수 | 봇 발생률 | 천봉 건수 | 천봉 발생률 | 관측률 배율 | 천봉률 적용 시 봇 표본 기대 건수 |',
        '|---|---:|---:|---:|---:|---:|---:|',
    ]
    for code,(name,n) in real.items():
        k=yaku[code]
        lines.append(f'| {name} | {k:,} | {k/wins:.6%} | {n:,} | {n/real_total:.6%} | {k/wins/(n/real_total):.2f}배 | {wins*n/real_total:,.2f} |')
    lines += [
        '',
        f'봇 전체 이름 있는 역만 {overall["named"]:,}건, 등장 {len(named_yaku)}/29종, 다른 역만과 중첩 {overall["stacked"]:,}건.',
        f'역만 배수별 건수: {", ".join(f"{m}배 {n:,}건" for m,n in sorted(multiples.items()))}.',
        f'이름 있는 역만 없이 총 13판 이상 {overall["kazoe"]:,}건.',
    ]
    if combos:
        lines.extend(f'- 중첩 {", ".join(pair)}: {n:,}건' for pair,n in combos.most_common())
    expected = wins * 3 / real_total
    lines.extend(['', f'사깡쯔는 천봉에서 화료 {real_total:,}건 중 3건이다. 그 관측률을 그대로 대입하면 이 봇 반장전 표본의 기대값은 {expected:.3f}건이다. 이 수치는 검출력의 척도이며 봇 규칙의 실제 확률을 추정한 값은 아니다.'])
    (root/filename).write_text('\n'.join(lines)+'\n',encoding='utf8')
    print(json.dumps({'overall':overall,'south':south,'yaku':{key:yaku[key] for key in real},'named_types':len(named_yaku),'combos':[[k,v] for k,v in combos.items()], 'errors':errors},ensure_ascii=False))

if __name__ == '__main__':
    import sys
    number = int(sys.argv[1])
    write(number, f'봇_{number*2000}대국_실제화료_비교.md')
