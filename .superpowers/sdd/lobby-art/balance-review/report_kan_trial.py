from pathlib import Path
import json

root = Path(__file__).resolve().parent
pairs = json.loads((root/'kan-trial-10000.json').read_text())
assert len(pairs)==10_000 and all(len(pair)==2 and all(len(tally)==11 for tally in pair) for pair in pairs)
labels = ['국 수', '화료 수', '안깡 성립', '가깡 성립', '대명깡 성립', '영상개화', '창깡', '삼깡쯔', '사깡쯔', '예약', '가깡 시도']
indices = [0,1,2,10,3,4,5,6,7,8]
lines = ['# 깡 판단 정책 1만 대국 비교', '',
'동일한 시드 10,000개를 기존·실험 정책으로 각각 재생했다. 동풍전과 반장전은 각각 5,000대국이며 사도는 양쪽 모두 Pilot V2, 봇은 표준 프로필이다. 시드는 2026120700부터 연속이다. 두 정책에서 같은 시작 시드와 사도 배정을 사용했으며 행동 차이는 이후 진행에 반영됐다.', '',
'기존 화료·리치·능력 사용 판단을 유지했다. 실험에서는 일반 타패 후와 비교해 샹텐이 나빠지는 깡을 피하고, 텐파이에서는 공개 정보로 추산한 남은 화료패가 줄어드는 깡을 피했다. 상대 리치 때는 가깡·대명깡을 피하고 텐파이 안깡만 고려했다. 가깡은 텐파이 또는 도라 패의 1샹텐, 대명깡은 기존 봇도 같은 패를 퐁할 상황에서 텐파이를 유지하거나 만드는 경우에 검토했다.', '',
'깡 행동률은 국 1,000개당, 역 발생률은 화료 1,000건당이다.']
for title, sample in [('전체',pairs), ('반장전',pairs[1::2])]:
    a,b = [list(map(sum,zip(*column))) for column in zip(*sample)]
    assert a[3]==a[4]==a[6]==a[10]==0 and b[3]<=b[10]
    lines += ['', f'## {title} ({len(sample):,}대국씩)', '',
      '| 항목 | 기존 건수 | 실험 건수 | 기존 1,000건당 | 실험 1,000건당 |',
      '|---|---:|---:|---:|---:|']
    for i in indices:
        denom = 1 if 5<=i<=8 else 0
        rates = [f'{1000*x[i]/x[denom]:.3f}' if i>1 else '—' for x in [a,b]]
        lines.append(f'| {labels[i]} | {a[i]:,} | {b[i]:,} | {rates[0]} | {rates[1]} |')
    n0, n1 = sum(a[2:5]), sum(b[2:5])
    lines.append(f'| 성립 깡 합계 | {n0:,} | {n1:,} | {1000*n0/a[0]:.3f} | {1000*n1/b[0]:.3f} |')
lines += ['', 'Pilot V2 범위를 유지했으므로 마리·엘레나·아멜리아·루드의 전용 효과는 이번 실험에 포함되지 않았다. 정책의 임계값은 실험용 가정이며 사람의 깡 선언 로그로 보정하지 않았다. 0건은 이 표본에서 관측되지 않았음을 뜻한다.']
(root/'깡_정책_1만대국_비교.md').write_text('\n'.join(lines)+'\n', encoding='utf8')
