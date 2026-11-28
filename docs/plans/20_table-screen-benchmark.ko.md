# 2026-11-28 벤치마크에 따른 테이블 화면 개선
- Builder: Claude 서브에이전트 (소넷, 낮은 effort. Codex 주간 사용량 소진). 태스크마다 서브에이전트 하나, master에서 갈라진 각자의 worktree 브랜치.
- Model / effort: Sonnet, low (태스크 2 카메라 조정과 태스크 9 역만 연출은 낮은 effort로 두 번 수치를 못 맞추면 Sonnet medium으로 올림)
- Branch: 태스크별 `screen-benchmark/task-N-<slug>`. Planner가 검토하고 사용자 승인 뒤 master에 병합
- May touch: `client/src/scene/layout.ts`, `client/src/scene/table3d.ts`, `client/src/scene/winTier.ts`, `client/src/scene/*.test.ts`, `client/src/ui/actions.ts`, `client/src/ui/table.ts`, `client/src/ui/hud3d.ts`, `client/src/ui/profile.ts`, `client/src/ui/lobby.ts`, `client/src/ui/result.ts`, `client/src/overlay/winScreen.ts`, `client/src/overlay/cutin.ts`, `client/src/overlay/clips.ts`, `client/src/overlay/yakumanFx.ts`(새로 만듦), `client/public/fx/yakuman/`(새로 만듦, 태스크 9 영상만), `client/src/ui/*.test.ts`, `client/src/overlay/*.test.ts`, `client/src/styles/*.css`, `client/src/table-sidebar.css`, `client/src/table-layout-fix.css`, `tools/screen-capture/`(새로 만듦), `.superpowers/sdd/20-table-screen-benchmark/`
- Must not touch: 엔진, 서버, 봇, `data/abilities.csv`, `docs/design/`(Planner 전용), `client/public/fx/yakuman/` 외의 `client/public/` 자산, `client/src/style.css`의 `--clay-*` 토큰 블록, 관리 데몬·상시 가동 스크립트
- Design refs: [`docs/design/18_테이블화면_벤치마크.md`](../design/18_테이블화면_벤치마크.md)(측정·제안 9개·10단계 비교·구현 작업 8개), [`docs/design/17_후로패_배치.md`](../design/17_후로패_배치.md), [`docs/design/01_대국규칙.md`](../design/01_대국규칙.md) 3절(역만 1개 13판, 더블 26판, 헤아림 역만 없음), [`docs/design/05_결정기록.md`](../design/05_결정기록.md) 2026-11-28(가로 전용), `DESIGN.md`(터치 44px, 팔레트), [화면 디자인 메타분석](../../reports/온라인%20마작%20화면%20디자인%20메타분석.md), [게임 디자인 메타분석](../../reports/온라인%20마작%20게임%20디자인%20메타분석.md)

**상태:** 계획. 시작 전. 2026-11-29 예상 합성 이미지와 동방 환상마작 비교 뒤 수정(아래 "예상 이미지 점검").

## 목표

작혼·천봉·세가 MJ·동방 환상마작과 비교해 찾은 격차를 없앤다. 휴대폰 국 결과 표 잘림, PC 손패 높이 부족, 전용 능력 버튼 없음, 작은 초상, 작은 로비 시작 버튼, 밋밋한 결과 화면, 기본 선택이 표시되지 않는 울기 버튼. 역만 전용 연출을 추가한다. 그다음 첫 조사에서 못 찍은 단계를 다시 찍는다.

## 범위

- 포함: `18_테이블화면_벤치마크.md`의 구현 작업 8개(그 우선순위대로)와 역만 연출(태스크 9). PC(1920×1080)와 휴대폰 가로(812×375, 기존 phone-smoke 기기 포함).
- 제외: 세로 화면. 2026-11-28 결정대로 모든 화면은 가로이고, 터치 기기를 세로로 들면 회전 안내를 띄운다. 세로 규칙을 추가하지 않는다.
- 제외: 새 그림. 초상·컷인·결과 캐릭터·역만 그림은 기존 `client/public/apostles/` 팬아트나 플레이스홀더만 쓴다. 원작 자산 금지(`07_2차창작가이드라인.md`, 에피드 회신 7번).
- 제외: 리치·능력 컷인의 길이·스킵 설정(제안 5), 도라·리치봉 HUD 이동(제안 6, 이미 일치). 컷인 길이는 플레이 영상이 없어 아래 미확인 항목으로 남긴다. 태스크 9는 역만 연출 길이만 정한다.
- 제외: 패 모서리 숫자(제안 8). 이미 기본 켜짐(2026-11-20 결정).

## 예상 이미지 점검 (2026-11-29)

현재 캡처에 계획 크기를 붙인 합성 이미지와 동방 환상마작(`work/screen-study-20261128/ability-games/`의 `touhou-1.jpg`, `touhou-4.jpg`, git 제외) 비교로 첫 초안에서 세 가지를 바꿨다.

1. `18`의 "손패 14~16%"는 동방의 손패 **패널**(y84~100%) 높이였다. 동방의 패 자체 높이는 약 11%, 손패 폭은 67%다. 우리 패 비율로 패 높이를 15%로 하면 손패 폭이 83%가 되어 내 버림패 줄을 덮고 능력 버튼 자리가 없어진다. PC 목표를 **패 높이 11~12%, 손패 폭 60~67%**로 바꾼다.
2. PC에서 보이는 손패는 3D가 아니라 DOM 줄 `.is3d .own-hand`다. 패 폭이 `client/src/styles/table.css:47-48`의 `clamp(36px, …, 3rem)`로 막혀 있다. 태스크 2는 이 CSS를 먼저 고치고, `layout.ts`는 카메라만 다룬다.
3. 동방은 결과 화면의 "다음" 버튼을 캐릭터 아래 오른쪽에 두고 역 글씨를 크게 쓴다. 태스크 6도 그렇게 한다.

예상 이미지: `.superpowers/sdd/20-table-screen-benchmark/scratch/mockups/`(git 제외).

## 통과 기준

수치는 화면 대비 비율이다. 스크린샷과 요소 상자(DOM은 `getBoundingClientRect`, 3D는 꼭짓점 투영)로 잰다.

| # | 항목 | PC 1920×1080 | 휴대폰 812×375 |
|---|---|---|---|
| P1 | 국 결과 표 | — | 점수표 모든 줄과 "다음" 버튼이 겹치지 않고 다 보인다. 표가 공간보다 길면 표 영역 안에서만 스크롤하고 버튼은 그 영역 밖에 둔다 |
| P2 | 내 손패 패 높이(패 한 장 앞면 위~아래) | 화면 높이 11~12%(현재 5.5%) | 14% 이상(현재 14%) |
| P2 | 내 손패 폭(쯔모패 포함 14장) | 60~67%(현재 31%) | 70% 이상(현재 63%), 스테이지 밖으로 나가는 패 없음 |
| P2 | 카메라 경사 | 테이블 면에서 50~60°(현재 `TABLE_CAMERA` 위치 `[0,40,29]` → 시선 `[0,0,2]`로 약 56°). 최종값을 기록 | 같음 |
| P2 | 강 | 강 4개와 중앙판이 모두 화면 안. **내 강이 손패 줄에 가리지 않음** | 같음 |
| P3 | 능력 버튼 | 왼쪽 아래, **손패 줄의 첫 패 왼쪽**(같은 줄), 폭 화면의 10~12%, 44×44 CSS px 이상, 울기 버튼과 반대편 | 왼쪽 아래, 44×44px 이상. "메뉴" 안에만 있지 않음 |
| P4 | 초상 | 좌석 초상 폭이 화면 폭 5% 이상(현재 3.6%) | 7% 이상(현재 유지), 손패·강·능력 버튼과 겹치지 않음 |
| P4 | 능력 게이지 | 사도가 있는 좌석 초상마다 SP·횟수 게이지 | 같음 |
| P5 | 로비 "빠른 시작" | 버튼 폭 화면 15% 이상(현재 6.5%), 높이 6% 이상 | 15×14% 이상 유지, 스크롤 없음(`npm run check:no-scroll`) |
| P6 | 국 결과 구도 | 위쪽 테이블 띠(높이 30~40%), 왼쪽 역·점수(폭 약 65~70%), 오른쪽 화료자 캐릭터와 **그 아래 오른쪽 아래에 "다음" 버튼**. 역 글씨는 화면 높이 3%(약 32px) 이상 | 같은 구도. 역 글씨 14 CSS px 이상. P1 유지 |
| P7 | 울기 버튼 | 울기가 나오면 버튼 하나를 기본 선택으로 표시(패스 아닌 울기). "취소"(패스)는 항상 있음. 기본 버튼에 키보드 포커스 | 같음, 버튼 44×44px 이상 |
| P8 | 재캡처 | 07 컷인(절정 순간), 09 최종 순위, 10 로비 복귀, 역만 화료를 두 크기 모두 | 같음 |
| P9 | 역만 연출 | 태스크 9: 모든 역만이 테마 하나로 연결됨(테마 영상이 있으면 그것, 없으면 공통 연출). 국사무쌍은 테마 영상 재생. 모든 연출은 실제 화료패가 나오는 3초 제목 카드로 끝남. 역만 이름 글씨 화면 높이 10% 이상. 테마 영상 10초 이하. 3초부터 스킵하면 제목 카드로 넘어감. 4단계와 확실히 구분 | 같음, 이름 10% 이상, 탭으로 스킵, 영상 5MB 이하 |

항상: `python tools/check.py` 통과(플레이 서버가 기본 target을 잠그므로 `CARGO_TARGET_DIR=D:/trickcal-cargo-target/check`), `cd client && npx vitest run` 통과, `cd client && npm run check:no-scroll` 통과, `node tools/phone-smoke/smoke.mjs <baseUrl>` 통과(44px, 손패 크기, 겹침, 회전 안내). 포트 8787·5173·8790·3001은 쓰지 않는다. 미리보기는 5199(`npx vite --port 5199 --strictPort`)로 띄우고 끝나면 끈다.

## 순서와 의존관계

```
T0 캡처 스크립트 ──┬─> T1 결과 표 버그 ──> T6 결과 구도 ──> T9 역만 연출
                   ├─> T2 손패+카메라 ──┬─> T3 능력 버튼 ──> T4 초상+게이지
                   │                    └─> T7 울기 기본 선택
                   ├─> T5 로비 버튼(독립)
                   └─> T8 재캡처(마지막, T1~T7·T9 병합 뒤)
```

- T0이 먼저: 이후 모든 태스크가 이 스크립트로 수치를 증명한다.
- T1 다음 T6: T6이 같은 결과 패널을 다시 짜므로, 버그 수정은 따로 먼저 낸다.
- T6 다음 T9: 둘 다 `overlay/winScreen.ts`를 고친다. 역만 레이어는 T6 결과 패널 앞에 재생된다.
- T2 다음 T3·T4·T7: 손패 크기가 왼쪽 아래(능력), 모서리(초상), 오른쪽(울기)에 남는 자리를 정한다.
- T3 다음 T4: 게이지가 초상 옆으로 옮겨 가므로 능력 버튼과 겹치면 안 된다.
- T5는 로비만 건드리므로 T1~T4와 병렬 가능(파일이 다름).
- T7은 T3과 같은 `ui/actions.ts`를 고치므로 T3 병합 뒤에 한다.
- T8은 나머지가 모두 병합된 master에서 한다.

## 태스크

### 태스크 0: 캡처·측정 스크립트

`tools/screen-capture/capture.py`를 추가한다(Python Playwright. `tools/_shot.py`가 이미 씀. 프로젝트 스킬 `webapp-testing`에 방식이 있음).

- 입력: `--base-url`(기본 `http://127.0.0.1:5199`), `--out`(기본 `.superpowers/sdd/20-table-screen-benchmark/scratch/`), `--steps` 목록.
- 화면 크기마다(1920×1080, 812×375는 `isMobile`·`hasTouch`) 클라이언트를 열고 봇 대국("빠른 시작")을 시작해 02 로비, 05 대국 중, 06 울기 제안, 08 국 결과 PNG를 저장한다.
- `measure.json`도 쓴다: `.own-hand .hand-tile` 한 장과 `.own-hand` 줄 전체, 슬롯별 `.seat-card`, 능력 버튼, 울기 버튼, `.hand-result` 표와 "다음" 버튼, 로비 `[data-practice]`의 화면 대비 상자.
- `tools/screen-capture/README.md`(실행법, 포트 규칙).
- 완료: 5199 미리보기에 연속 두 번 돌려 같은 파일 묶음이 나온다. 스크립트 자체 테스트는 필요 없음.

### 태스크 1: 휴대폰 국 결과 표 잘림(버그)

위치: `client/src/overlay/winScreen.ts`(국 결과 생성), `client/src/styles/room.css`(`.hand-result`, `.hand-result-content`, `.hand-result > button`), `client/src/styles/hud.css`(264행 근처 `.hand-result` 최대 높이, 341행 근처 낮은 가로 블록).

- `.hand-result`를 스테이지 높이로 제한한 세로 flex로 두고, `.hand-result-content`만 스크롤 영역(`min-height: 0; overflow: auto`)으로 한다. "다음" 버튼은 그 영역 밖에 `flex: none`, 위에 겹치지 않음.
- `client/src/ui/result.test.ts` 또는 `overlay/winScreen.test.ts`에 버튼이 스크롤 영역 안에 있지 않고 절대 위치로 덮지 않음을 확인하는 vitest.
- 통과: 역이 많은 fixture로 812×375·667×375 스크린샷에서 P1.

### 태스크 2: 손패 확대와 카메라 확인

위치(이 순서로):
1. `client/src/styles/table.css` 38~57행: `.is3d .own-hand`, `.is3d .hand-tile > .tile-face`(`width: calc(.85 * clamp(36px, (100cqi - 13 * var(--hand-gap) - .42rem) / 14, 3rem))`). PC 손패가 5.5%에서 멈추는 원인이 `3rem` 상한이다. 넓은 화면에서 상한을 올려 패 한 장이 화면 높이 11~12%가 되게 한다. 휴대폰 규칙은 유지.
2. `client/src/scene/layout.ts`(`TABLE_CAMERA` 위치/시선/`fovWide` 33/`fovNarrow` 50/`narrowBelow` 1.5)와 `client/src/scene/table3d.ts`(카메라 설정·리사이즈): 높아진 손패 줄 위로 내 강이 보이게 시야를 옮긴다. 카메라는 경사 50~60° 안에서만 움직인다. `MY_HAND_SCALE`/`MY_HAND_Z`(3D 손패)는 DOM 줄 뒤로 3D 손패가 보일 때만 고친다.
3. 테스트: `client/src/scene/layout.test.ts`, `client/src/scene/tableFit.test.ts`, `client/src/scene/table3d.test.ts`. `tableFit.test.ts` 기대값은 지우지 말고 고친다.

- 휴대폰은 폭 70% 이상. 스테이지 안에 둔다.
- 후로패 배치 규칙(`17_후로패_배치.md`)을 지킨다.
- 프로젝트 스킬 `threejs-fundamentals`에 FOV·리사이즈 내용이 있다.
- 통과: 두 크기에서 P2 행 전부, 수치는 `measure.json`.

### 태스크 3: 전용 능력 버튼

위치: `client/src/ui/actions.ts`(`UseAbility` 버튼과 `abilityMeter`가 340~363행 근처에서 `.action-bar`에 붙음), `client/src/ui/table.ts`(649행 근처 휴대폰 "메뉴" `stage-menu`에 토글 줄), `client/src/styles/table.css`, `client/src/table-sidebar.css`.

- 액티브 능력 버튼을 `.action-bar`에서 빼서 `.table-stage` 왼쪽 아래(세이프 에어리어 고려), **손패 줄 안 첫 패 왼쪽**(동방 배치)에 별도 요소로 둔다. 폭 화면의 10~12%, 최소 44×44px. 비활성 상태와 `title` 사유는 유지.
- 휴대폰에서도 "메뉴" 안이 아니라 테이블 위에 보인다. 메뉴에는 도감·토글을 남겨도 된다. 휴대폰 손패(폭 70% 이상) 왼쪽에 44px가 안 남으면 버튼을 44px 밑으로 줄이지 말고 손패를 오른쪽으로 민다.
- 손패, 빠른 사이드바, 왼쪽 아래 초상과 겹치지 않게 한다. 초상과 부딪히면 버튼이 아니라 초상을 옮긴다(T4).
- 버튼을 `.action-bar` 안에서 찾던 `ui/abilityPrompt.test.ts`, `ui/table.test.ts`, `client/src/touchTargets.test.ts`를 고친다.
- 통과: 두 크기에서 P3, phone-smoke 44px 통과.

### 태스크 4: 초상 확대와 능력 게이지

위치: `client/src/styles/table.css`(`.table-screen.is3d`의 `--portrait: clamp(44px, 7vh, 4.4rem)`, 223행 근처 휴대폰 `clamp(44px, 9vh, 3.6rem)`), `client/src/ui/hud3d.ts`(좌석 카드), `client/src/ui/profile.ts`, `client/src/ui/actions.ts`(`abilityMeter`).

- PC 초상 폭을 화면의 5% 이상(1920에서 약 96px)으로. 휴대폰은 7% 이상 유지.
- 내 초상은 손패 줄 위 왼쪽, 능력 버튼 옆에 둔다(동방은 이름 띠와 POW 게이지를 그 자리에 둠).
- 사도가 있는 좌석 카드마다 SP·횟수 게이지. 내 게이지는 울기 줄에서 내 초상으로 옮긴다. 상대 게이지는 `PlayerView`에 이미 공개된 정보(SP, 횟수)만 쓴다. 숨은 정보 노출 금지.
- 통과: P4, phone-smoke 겹침 없음, `hud3d.test.ts`가 네 좌석 게이지를 확인.

### 태스크 5: 로비 시작 버튼

위치: `client/src/ui/lobby.ts`(59행 근처 `.home-practice` 카드의 `button[data-practice]`), `client/src/styles/lobby.css`(83~96행 근처 `.home-practice`, `.home-practice button`), `client/src/ui/lobby.test.ts`.

- "빠른 시작"을 로비에서 가장 큰 버튼으로: PC 폭 화면 15% 이상, 높이 6% 이상. 색은 그대로.
- 통과: PC P5. 휴대폰은 15×14% 이상, 스크롤 없음 유지.

### 태스크 6: 국 결과 구도

위치: 태스크 1과 같은 파일. 최종 순위 화면이 같은 스타일을 쓰면 `client/src/ui/result.ts`도.

- 구도(동방 `touhou-4.jpg`): 위쪽에 테이블과 화료패 띠를 남기고(스테이지 전체를 덮지 않음), 왼쪽에 역·판·부·점수를 한 줄에 역 하나씩, 오른쪽에 화료자 사도 그림(`client/public/apostles/`, 없으면 플레이스홀더)과 그 아래 이름판·"다음" 버튼(오른쪽 아래). 유국은 캐릭터 없이 왼쪽에 텐파이 목록, "다음"은 오른쪽 아래 그대로.
- 왼쪽 칸 안에서 P1을 지킨다: 역·점수 목록만 스크롤.
- 역 글씨: PC 화면 높이 3% 이상, 휴대폰 14 CSS px 이상.
- 통과: 두 크기에서 P6·P1, `winScreen.test.ts`가 화료와 유국을 확인.

### 태스크 7: 울기 기본 선택 강조

위치: `client/src/ui/actions.ts`(364~382행 근처 버튼 순서: 쯔모, 론, 리치, 퐁/치/깡, 마지막 "취소"(Pass)), `client/src/styles/table.css`(울기 줄).

- 먼저 확인: 2026-11-28 휴대폰 캡처에서 이미 "치"는 노란색, "취소"는 회색이다. 이것이 기본 표시라면 보고서에 적고 테스트와 포커스만 추가.
- 아니면 버튼 하나에 클래스(예: `is-default`)를 붙이고 줄이 나타날 때 포커스를 준다. 론·쯔모가 있으면 그것, 아니면 첫 울기. 패스는 기본이 되지 않고 항상 줄에 남는다.
- 통과: P7. `ui/table.test.ts` 또는 새 `ui/actions.test.ts`에서 클래스와 포커스 확인.

### 태스크 9: 역만별 전용 연출

사용자는 작혼·마작일번가처럼 역만마다 전용 연출을 원한다(천봉은 결과 상자만 있음). 사용자가 안티그라비티로 10초 예시를 만들었다: **국사무쌍**, **디아나(왕년)** 대 사악한 모습의 **우로스**, 전투 장면. 참고 분석: [`docs/design/19_역만연출_분석.md`](../design/19_역만연출_분석.md)(마작일번가: 역만 한 번 약 20초 중 역만마다 다른 부분은 전환·테마 영상·제목 카드 약 10초, 역만 15종이 영상 10편을 나눠 씀, 테마 영상 출연자는 역만에 고정이고 화료자는 화료 컷인과 결과에 나옴). 이 태스크는 틀(등록표), 공통 역만 연출, 첫 전용 연출(국사무쌍)을 만든다. 나머지 역만의 전용 연출은 같은 등록표에 끼우는 콘텐츠 작업으로, 다음 계획에서 한다.

현재: `client/src/scene/winTier.ts`는 13판 이상인 역이 하나라도 있으면 5단계로 둔다(`PRESENTATION_MS[5]` = 8000ms). `client/src/overlay/cutin.ts`는 5단계에서 화료 클립 뒤 `"victory"` 클립을 한 번 더 틀고, `client/src/styles/table.css` 406행 근처 `.round-presentation[data-tier="5"]::before` 레이어가 붙는다(449행 근처 모션 줄이기 대체). 역만 전용 화면은 없다. 역만 이름이 크게 나오지 않고, 더블 역만도 일반 역만과 똑같다.

위치: `client/src/overlay/winScreen.ts`, `client/src/overlay/cutin.ts`, `client/src/overlay/clips.ts`, `client/src/scene/winTier.ts`, `client/src/styles/table.css`(5단계 블록), 테스트 `client/src/overlay/winScreen.test.ts`, `client/src/scene/winTier.test.ts`.

새로 만듦: `client/src/overlay/yakumanFx.ts`(등록표와 재생기)와 그 테스트, 영상은 `client/public/fx/yakuman/`(이 계획에서 `client/public/`에 추가해도 되는 유일한 경로).

틀:
- 표 두 개. 테마: id, 고정 출연자, 영상 파일(webm, mp4 대체) 또는 없음, 포스터, 영상 길이, 색. 역만: 엔진이 `WinResult.yaku`로 주는 이름(`01_대국규칙.md` 3절의 일반·로컬·트릭컬 오리지널 역만) → 테마 id + 제목 글. 변형(국사무쌍 13면, 사암각 단기, 순정구련보등, 대사희, 대칠성)은 기본 테마를 가리키고 제목만 바꾼다(사용자 결정 2026-11-29). 테마·출연자 표는 [`docs/design/20_역만테마_배정표.md`](../design/20_역만테마_배정표.md)이고, 출연자는 사용자가 채운다.
- 찾기: 화료 역만 중 테마 영상이 있으면 그것, 없으면 공통 연출. 역만이 둘 이상이면 표에서 위에 있는 쪽의 테마를 틀고 이름은 제목 카드에 모두 표시.
- 순서(사용자 결정 2026-11-29): 기존 화료 컷인 → 테마 영상 → **마지막 3초 제목 카드** → T6 결과 패널. 제목 카드는 영상에 굽지 않고 클라이언트가 그린다: 역만 이름, "역만" 도장, **실제 화료패**(화료패 장면은 공통 연출을 포함한 모든 역만 연출에 필수).
- 스킵(사용자 결정 2026-11-29): 테마 영상 3초부터 탭·클릭·Enter. 스킵하면 제목 카드로 넘어가고 그 뒤로는 건너뛰지 않아 화료패 장면은 항상 보인다. 제목 카드는 1초 보인 뒤에만 닫을 수 있다. `prefers-reduced-motion`이면 영상 대신 포스터 2초, 그다음 움직임 없는 제목 카드.
- 불러오기: 페이지를 열 때가 아니라 역만 화료 이벤트가 올 때 영상을 미리 불러온다. 1초 안에 준비되지 않으면 공통 연출을 튼다. 영상 때문에 결과가 멈추지 않는다.
- 소리: 영상 자체 소리는 끄고 기존 효과음·BGM 규칙을 따른다.

공통 연출(Planner 기본안):
- 화료자 사도 그림 크게(기존 팬아트)와 금색 띠 최대 4초, 그다음 같은 3초 제목 카드(이름 화면 높이 10% 이상, "역만" 도장, 실제 화료패). 더블 역만(26판 또는 역만 2개)은 "더블 역만"과 두 이름. 8초 이하(`PRESENTATION_MS[5]` 유지).

첫 전용 연출: 국사무쌍
- 원본: 사용자의 안티그라비티 10초 예시(디아나(왕년) 대 사악한 모습의 우로스, 전투). webm(VP9)과 mp4(H.264), 1280×720, 소리 트랙 없음, 파일당 5MB 이하(저장소 규칙), 포스터 PNG. 예시 끝에 자체 제목이 있으면 잘라 낸다. 클라이언트 제목 카드가 대신한다.
- 테마 영상 10초 이하, 이어서 3초 제목 카드(역만 레이어 전체 13초 이하). `PRESENTATION_MS[5]`는 공통 연출 값이 되고 테마마다 자기 영상 길이를 가진다.

유지할 규칙:
- 4단계(배만·삼배만, 11판 이상)는 지금 연출 그대로 두고, 5단계와 확실히 다르게 보여야 한다.
- 능력 판만으로 13판에 닿은 경우(13판 역 없음)는 4단계로 남는다. 헤아림 역만이 없기 때문이다(`01_대국규칙.md` 3절). `winTier.test.ts`에 이 경우를 추가.
- 봇·상대의 역만도 테이블의 모두에게 같은 레이어를 보여 준다.

통과: 국사무쌍, 전용 항목이 없는 역만 하나, 더블 역만 fixture(`client/src/scene/fixtures.ts`)로 두 크기에서 P9. 테스트는 찾기, 변형 → 기본 테마 + 자기 제목, 영상이 늦을 때 공통 연출로 대체, 3초 전 스킵 불가, 스킵하면 화료패가 있는 제목 카드로 감, 모션 줄이기를 확인.

### 태스크 8: 빠진 단계 재캡처

위치: `tools/screen-capture/capture.py` 확장, 출력은 `.superpowers/sdd/20-table-screen-benchmark/scratch/`.

- 07 컷인: 사라진 뒤가 아니라 컷인 요소가 나타나는 순간을 기다렸다가 찍는다.
- 09 최종 순위, 10 로비 복귀: 가장 짧은 대국 길이(동풍전 또는 연습 길이 선택)로 몇 분 안에 끝낸다.
- 역만: fixture로 T9 레이어의 절정 순간을 찍는다.
- 보고서에 `measure.json`과 `18_테이블화면_벤치마크.md` 수치를 비교한 전후 표를 쓴다.
- 01 오프닝, 04 대국 시작은 경쟁작 자료가 없어 우리 쪽만 찍는다.

## 검증

1. 태스크마다 Builder가 "항상" 명령과 해당 단계의 `capture.py`를 돌리고, 목표 옆에 측정값을 적은 `.superpowers/sdd/20-table-screen-benchmark/task-N-report.md`를 쓰고, 태스크당 커밋 하나를 경로 지정으로 한다. push 안 함.
2. Planner가 보고서와 스크린샷을 통과 기준과 대조하고, 병합 전 `git merge-base --is-ancestor master <branch>`를 확인하고, 사용자 승인 뒤에만 병합한다.
3. T8 뒤 Planner가 `docs/design/18_테이블화면_벤치마크.md`를 새 수치로 갱신한다.

## 위험과 미확인 항목

- **리치·능력 컷인 길이(초) 미확인.** 스토어 스틸로는 알 수 없다. 제안 5(길이 상한, 스킵·줄이기)는 플레이 영상이나 사용자 결정을 기다린다. 이 계획은 그 시간을 바꾸지 않는다.
- **역만 연출 결정(2026-11-29, `05_결정기록.md`):** 테마마다 출연자 고정, 변형은 제목만 바꿈, 3초부터 스킵, 마지막 3초는 제목 카드, 화료패 장면 필수. 아직 Planner 기본안인 것: 공통 8초 이하, 능력 판만의 13판은 4단계, 테이블의 모두에게 표시.
- **테마별 출연자 미정:** [`20_역만테마_배정표.md`](../design/20_역만테마_배정표.md). 출연자와 영상이 있는 테마는 국사무쌍뿐이고, 나머지는 T9에서 공통 연출로 나간다.
- **예시 영상 파일과 출처가 아직 저장소에 없음.** T9 전에 Planner가 길이, 해상도, 인코딩 뒤 크기, 원작 그림을 바탕으로 생성했는지 확인한다. 에피드 회신 6~7번은 재해석 2D 팬아트는 허용, 원작 일러스트를 잘라 쓴 것은 금지다. 원작 일러스트를 따라 그린 AI 영상이나 원작 BGM을 쓴 영상은 공개 빌드에 넣지 않는다.
- **휴대폰·터널에서 영상 용량.** 화료 순간 5MB를 받으면 모바일 데이터에서 멈출 수 있다. 1초 뒤 공통 연출로 대체하는 규칙이 이를 막는다.
- **나머지 테마의 영상**은 이 계획 밖이다.
- **01·04단계 경쟁작 자료 없음.** 판단 보류. T8은 우리 쪽만 찍는다.
- **PC 손패 크기 대 내 강.** 패 높이 11~12% 줄도 여백까지 하면 아래 약 15%를 차지한다. 카메라가 테이블을 올려 내 강이 보이게 해야 한다. 50~60° 안에서 강 4개를 다 보이게 못 하면 Builder는 멈추고 최선 수치를 보고하고, Planner가 사용자에게 묻는다.
- **휴대폰의 능력 버튼·왼쪽 아래 초상·빠른 사이드바.** 셋 다 왼쪽 가장자리를 원한다. T3·T4는 667×375와 812×375에서 함께 확인한다.
- **상대 게이지**는 `PlayerView`에 공개된 정보만.
- **실물 휴대폰 확인 없음.** 에뮬레이션만. 실기기 확인은 인수인계의 별도 항목.
- **서브에이전트 기준점 어긋남.** 소넷 서브에이전트가 오래된 기준점에서 갈라질 수 있어 merge-base 확인이 필수.
- `18`의 수치는 눈대중 추정이다. T0의 `measure.json`이 새 기준이 되고 "현재" 수치가 바뀔 수 있다.
