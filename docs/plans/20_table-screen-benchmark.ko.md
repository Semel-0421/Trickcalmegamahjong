# 2026-11-28 벤치마크에 따른 테이블 화면 개선
- Builder: Claude 서브에이전트 (소넷, 낮은 effort. Codex 주간 사용량 소진). 태스크마다 서브에이전트 하나, master에서 갈라진 각자의 worktree 브랜치.
- Model / effort: Sonnet, low (태스크 2 카메라 조정은 낮은 effort로 두 번 수치를 못 맞추면 Sonnet medium으로 올림)
- Branch: 태스크별 `screen-benchmark/task-N-<slug>`. Planner가 검토하고 사용자 승인 뒤 master에 병합
- May touch: `client/src/scene/layout.ts`, `client/src/scene/table3d.ts`, `client/src/scene/*.test.ts`, `client/src/ui/actions.ts`, `client/src/ui/table.ts`, `client/src/ui/hud3d.ts`, `client/src/ui/profile.ts`, `client/src/ui/lobby.ts`, `client/src/ui/result.ts`, `client/src/overlay/winScreen.ts`, `client/src/ui/*.test.ts`, `client/src/overlay/*.test.ts`, `client/src/styles/*.css`, `client/src/table-sidebar.css`, `client/src/table-layout-fix.css`, `tools/screen-capture/`(새로 만듦), `.superpowers/sdd/20-table-screen-benchmark/`
- Must not touch: 엔진, 서버, 봇, `data/abilities.csv`, `docs/design/`(Planner 전용), `client/public/` 자산, `client/src/style.css`의 `--clay-*` 토큰 블록, 관리 데몬·상시 가동 스크립트
- Design refs: [`docs/design/18_테이블화면_벤치마크.md`](../design/18_테이블화면_벤치마크.md)(측정·제안 9개·10단계 비교·구현 작업 8개), [`docs/design/17_후로패_배치.md`](../design/17_후로패_배치.md), [`docs/design/05_결정기록.md`](../design/05_결정기록.md) 2026-11-28(가로 전용), `DESIGN.md`(터치 44px, 팔레트), [화면 디자인 메타분석](../../reports/온라인%20마작%20화면%20디자인%20메타분석.md), [게임 디자인 메타분석](../../reports/온라인%20마작%20게임%20디자인%20메타분석.md)

**상태:** 계획. 시작 전.

## 목표

작혼·천봉·세가 MJ·동방 환상마작과 비교해 찾은 격차를 없앤다. 휴대폰 국 결과 표 잘림, PC 손패 높이 부족, 전용 능력 버튼 없음, 작은 초상, 작은 로비 시작 버튼, 밋밋한 결과 화면, 기본 선택이 표시되지 않는 울기 버튼. 그다음 첫 조사에서 못 찍은 단계를 다시 찍는다.

## 범위

- 포함: `18_테이블화면_벤치마크.md`의 구현 작업 8개, 그 우선순위대로. PC(1920×1080)와 휴대폰 가로(812×375, 기존 phone-smoke 기기 포함).
- 제외: 세로 화면. 2026-11-28 결정대로 모든 화면은 가로이고, 터치 기기를 세로로 들면 회전 안내를 띄운다. 세로 규칙을 추가하지 않는다.
- 제외: 새 그림. 초상·컷인·결과 캐릭터는 기존 `client/public/apostles/` 팬아트나 플레이스홀더만 쓴다. 원작 자산 금지(`07_2차창작가이드라인.md`, 에피드 회신 7번).
- 제외: 컷인 길이·스킵 설정(제안 5), 도라·리치봉 HUD 이동(제안 6, 이미 일치). 컷인 길이는 플레이 영상이 없어 아래 미확인 항목으로 남긴다.
- 제외: 패 모서리 숫자(제안 8). 이미 기본 켜짐(2026-11-20 결정).

## 통과 기준

수치는 화면 대비 비율이다. 스크린샷과 요소 상자(DOM은 `getBoundingClientRect`, 3D 손패는 패 꼭짓점 투영)로 잰다.

| # | 항목 | PC 1920×1080 | 휴대폰 812×375 |
|---|---|---|---|
| P1 | 국 결과 표 | — | 점수표 모든 줄과 "다음" 버튼이 겹치지 않고 다 보인다. 표가 공간보다 길면 표 영역 안에서만 스크롤하고 버튼은 그 아래에 둔다 |
| P2 | 내 손패 높이(가장 높은 패 위 끝 ~ 손패 줄 아래 끝) | 화면 높이 14~16%(현재 5.5%) | 14% 이상 유지(현재 14%) |
| P2 | 내 손패 폭(쯔모패 포함 14장) | 현재(31%)보다 좁아지지 않음 | 화면 폭 70% 이상(현재 63%), 스테이지 밖으로 나가는 패 없음 |
| P2 | 카메라 경사 | 테이블 면에서 50~60°(현재 `TABLE_CAMERA` 위치 `[0,40,29]` → 시선 `[0,0,2]`로 약 56°). 최종값을 기록 | 같음 |
| P2 | 맞은편 강 | 강 4개와 중앙판이 모두 화면 안 | 같음 |
| P3 | 능력 버튼 | 왼쪽 아래 고정 전용 버튼, 폭 화면의 약 10%(9~12%), 44×44 CSS px 이상, 울기 버튼과 반대편 | 같은 위치, 44×44px 이상. "메뉴" 안에만 있지 않음 |
| P4 | 초상 | 좌석 초상 폭이 화면 폭 5% 이상(현재 3.6%) | 7% 이상(현재 유지), 손패·강과 겹치지 않음 |
| P4 | 능력 게이지 | 사도가 있는 좌석 초상마다 SP·횟수 게이지 | 같음 |
| P5 | 로비 "빠른 시작" | 버튼 폭 화면 15% 이상(현재 6.5%), 높이 6% 이상 | 15×14% 이상 유지, 스크롤 없음(`npm run check:no-scroll`) |
| P6 | 국 결과 구도 | 위쪽에 테이블 띠(높이 약 30~40%), 왼쪽 역·점수, 오른쪽 화료자 캐릭터 | 같은 구도 또는 P1을 지키는 세로 쌓기 변형 |
| P7 | 울기 버튼 | 울기가 나오면 버튼 하나를 기본 선택으로 표시(패스 아닌 울기). "취소"(패스)는 항상 있음. 기본 버튼에 키보드 포커스 | 같음, 버튼 44×44px 이상 |
| P8 | 재캡처 | 07 컷인(절정 순간), 09 최종 순위, 10 로비 복귀를 두 크기 모두 | 같음 |

항상: `python tools/check.py` 통과(플레이 서버가 기본 target을 잠그므로 `CARGO_TARGET_DIR=D:/trickcal-cargo-target/check`), `cd client && npx vitest run` 통과, `cd client && npm run check:no-scroll` 통과, `node tools/phone-smoke/smoke.mjs <baseUrl>` 통과(44px, 손패 크기, 겹침, 회전 안내). 포트 8787·5173·8790·3001은 쓰지 않는다. 미리보기는 5199(`npx vite --port 5199 --strictPort`)로 띄우고 끝나면 끈다.

## 순서와 의존관계

```
T0 캡처 스크립트 ──┬─> T1 결과 표 버그 ──> T6 결과 구도
                   ├─> T2 손패+카메라 ──┬─> T3 능력 버튼 ──> T4 초상+게이지
                   │                    └─> T7 울기 기본 선택
                   ├─> T5 로비 버튼(독립)
                   └─> T8 재캡처(마지막, T1~T7 병합 뒤)
```

- T0이 먼저: 이후 모든 태스크가 이 스크립트로 수치를 증명한다.
- T1 다음 T6: T6이 같은 결과 패널을 다시 짜므로, 버그 수정은 따로 먼저 낸다.
- T2 다음 T3·T4·T7: 카메라와 손패 크기가 왼쪽 아래(능력), 모서리(초상), 오른쪽(울기)에 남는 자리를 정한다.
- T3 다음 T4: 게이지가 초상 옆으로 옮겨 가므로 능력 버튼과 겹치면 안 된다.
- T5는 로비만 건드리므로 T1~T4와 병렬 가능(파일이 다름).
- T7은 T3과 같은 `ui/actions.ts`를 고치므로 T3 병합 뒤에 한다.
- T8은 나머지가 모두 병합된 master에서 한다.

## 태스크

### 태스크 0: 캡처·측정 스크립트

`tools/screen-capture/capture.py`를 추가한다(Python Playwright. `tools/_shot.py`가 이미 씀. 프로젝트 스킬 `webapp-testing`에 방식이 있음).

- 입력: `--base-url`(기본 `http://127.0.0.1:5199`), `--out`(기본 `.superpowers/sdd/20-table-screen-benchmark/scratch/`), `--steps` 목록.
- 화면 크기마다(1920×1080, 812×375는 `isMobile`·`hasTouch`) 클라이언트를 열고 봇 대국("빠른 시작")을 시작해 02 로비, 05 대국 중, 06 울기 제안, 08 국 결과 PNG를 저장한다.
- `measure.json`도 쓴다: `.own-hand`(3D는 투영한 손패), 슬롯별 `.seat-card`, 능력 버튼, 울기 버튼, `.hand-result` 표와 "다음" 버튼, 로비 `[data-practice]`의 화면 대비 상자.
- `tools/screen-capture/README.md`(실행법, 포트 규칙).
- 완료: 5199 미리보기에 연속 두 번 돌려 같은 파일 묶음이 나온다. 스크립트 자체 테스트는 필요 없음.

### 태스크 1: 휴대폰 국 결과 표 잘림(버그)

위치: `client/src/overlay/winScreen.ts`(국 결과 생성), `client/src/styles/room.css`(`.hand-result`, `.hand-result-content`, `.hand-result > button`), `client/src/styles/hud.css`(264행 근처 `.hand-result` 최대 높이, 341행 근처 낮은 가로 블록).

- `.hand-result`를 스테이지 높이로 제한한 세로 flex로 두고, `.hand-result-content`만 스크롤 영역(`min-height: 0; overflow: auto`)으로 한다. "다음" 버튼은 그 뒤에 `flex: none`, 위에 겹치지 않음.
- `client/src/ui/result.test.ts` 또는 `overlay/winScreen.test.ts`에 버튼이 DOM 순서상 내용 뒤에 있고 절대 위치로 덮지 않음을 확인하는 vitest.
- 통과: 역이 많은 fixture로 812×375·667×375 스크린샷에서 P1.

### 태스크 2: 손패 확대와 카메라 확인

위치: `client/src/scene/layout.ts`(`MY_HAND_SCALE` 1.3, `MY_HAND_Z` 17.2, `HAND_X0`, `TABLE_CAMERA` 위치/시선/`fovWide` 33/`fovNarrow` 50/`narrowBelow` 1.5), `client/src/scene/table3d.ts`(카메라 설정·리사이즈), 테스트 `client/src/scene/layout.test.ts`, `client/src/scene/tableFit.test.ts`, `client/src/scene/table3d.test.ts`.

- PC 손패가 낮은 건 넓은 FOV가 테이블 전체를 담기 때문이다. 손패 배율을 올리거나 내 손패 줄을 카메라 쪽으로 당긴다. 카메라는 경사 50~60° 안에서만 움직인다.
- 휴대폰은 배율이나 `HAND_X0` 간격으로 폭 70% 이상. 스테이지 안에 둔다.
- 후로패 배치 규칙(`17_후로패_배치.md`)과 맞은편 강 시야를 지킨다. `tableFit.test.ts` 기대값은 지우지 말고 고친다.
- 프로젝트 스킬 `threejs-fundamentals`에 FOV·리사이즈 내용이 있다.
- 통과: 두 크기에서 P2 행 전부, 수치는 `measure.json`.

### 태스크 3: 전용 능력 버튼

위치: `client/src/ui/actions.ts`(`UseAbility` 버튼과 `abilityMeter`가 340~363행 근처에서 `.action-bar`에 붙음), `client/src/ui/table.ts`(649행 근처 휴대폰 "메뉴" `stage-menu`에 토글 줄), `client/src/styles/table.css`, `client/src/table-sidebar.css`.

- 액티브 능력 버튼을 `.action-bar`에서 빼서 `.table-stage` 왼쪽 아래(세이프 에어리어 고려)에 고정한 별도 요소로 둔다. 폭 화면의 약 10%, 최소 44×44px. 비활성 상태와 `title` 사유는 유지.
- 휴대폰에서도 "메뉴" 안이 아니라 테이블 위에 보인다. 메뉴에는 도감·토글을 남겨도 된다.
- 손패, 빠른 사이드바, 왼쪽 아래 초상과 겹치지 않게 한다. 초상과 부딪히면 버튼이 아니라 초상을 옮긴다(T4).
- 버튼을 `.action-bar` 안에서 찾던 `ui/abilityPrompt.test.ts`, `ui/table.test.ts`, `client/src/touchTargets.test.ts`를 고친다.
- 통과: 두 크기에서 P3, phone-smoke 44px 통과.

### 태스크 4: 초상 확대와 능력 게이지

위치: `client/src/styles/table.css`(`.table-screen.is3d`의 `--portrait: clamp(44px, 7vh, 4.4rem)`, 223행 근처 휴대폰 `clamp(44px, 9vh, 3.6rem)`), `client/src/ui/hud3d.ts`(좌석 카드), `client/src/ui/profile.ts`, `client/src/ui/actions.ts`(`abilityMeter`).

- PC 초상 폭을 화면의 5% 이상(1920에서 약 96px)으로. 휴대폰은 7% 이상 유지.
- 사도가 있는 좌석 카드마다 SP·횟수 게이지. 내 게이지는 울기 줄에서 내 초상으로 옮긴다. 상대 게이지는 `PlayerView`에 이미 공개된 정보(SP, 횟수)만 쓴다. 숨은 정보 노출 금지.
- 통과: P4, phone-smoke 겹침 없음, `hud3d.test.ts`가 네 좌석 게이지를 확인.

### 태스크 5: 로비 시작 버튼

위치: `client/src/ui/lobby.ts`(59행 근처 `.home-practice` 카드의 `button[data-practice]`), `client/src/styles/lobby.css`(83~96행 근처 `.home-practice`, `.home-practice button`), `client/src/ui/lobby.test.ts`.

- "빠른 시작"을 로비에서 가장 큰 버튼으로: PC 폭 화면 15% 이상, 높이 6% 이상. 색은 그대로.
- 통과: PC P5. 휴대폰은 15×14% 이상, 스크롤 없음 유지.

### 태스크 6: 국 결과 구도

위치: 태스크 1과 같은 파일. 최종 순위 화면이 같은 스타일을 쓰면 `client/src/ui/result.ts`도.

- 구도: 위쪽에 테이블 띠를 남기고(스테이지 전체를 덮지 않음), 왼쪽 역·판·부·점수, 오른쪽 화료자 사도 그림(`client/public/apostles/`, 없으면 플레이스홀더). 유국은 캐릭터 없이 왼쪽에 텐파이 목록.
- 왼쪽 칸 안에서 P1(스크롤 영역 + 아래 버튼)을 지킨다.
- 통과: 두 크기에서 P6·P1, `winScreen.test.ts`가 화료와 유국을 확인.

### 태스크 7: 울기 기본 선택 강조

위치: `client/src/ui/actions.ts`(364~382행 근처 버튼 순서: 쯔모, 론, 리치, 퐁/치/깡, 마지막 "취소"(Pass)), `client/src/styles/table.css`(울기 줄).

- 먼저 확인: 이미 기본 표시가 있으면 보고서에 적고 테스트만 추가.
- 없으면 버튼 하나에 클래스(예: `is-default`)를 붙이고 줄이 나타날 때 포커스를 준다. 론·쯔모가 있으면 그것, 아니면 첫 울기. 패스는 기본이 되지 않고 항상 줄에 남는다.
- 통과: P7. `ui/table.test.ts` 또는 새 `ui/actions.test.ts`에서 클래스와 포커스 확인.

### 태스크 8: 빠진 단계 재캡처

위치: `tools/screen-capture/capture.py` 확장, 출력은 `.superpowers/sdd/20-table-screen-benchmark/scratch/`.

- 07 컷인: 사라진 뒤가 아니라 컷인 요소가 나타나는 순간을 기다렸다가 찍는다.
- 09 최종 순위, 10 로비 복귀: 가장 짧은 대국 길이(동풍전 또는 연습 길이 선택)로 몇 분 안에 끝낸다.
- 보고서에 `measure.json`과 `18_테이블화면_벤치마크.md` 수치를 비교한 전후 표를 쓴다.
- 01 오프닝, 04 대국 시작은 경쟁작 자료가 없어 우리 쪽만 찍는다.

## 검증

1. 태스크마다 Builder가 "항상" 명령과 해당 단계의 `capture.py`를 돌리고, 목표 옆에 측정값을 적은 `.superpowers/sdd/20-table-screen-benchmark/task-N-report.md`를 쓰고, 태스크당 커밋 하나를 경로 지정으로 한다. push 안 함.
2. Planner가 보고서와 스크린샷을 통과 기준과 대조하고, 병합 전 `git merge-base --is-ancestor master <branch>`를 확인하고, 사용자 승인 뒤에만 병합한다.
3. T8 뒤 Planner가 `docs/design/18_테이블화면_벤치마크.md`를 새 수치로 갱신한다.

## 위험과 미확인 항목

- **컷인 길이(초) 미확인.** 스토어 스틸로는 알 수 없다. 제안 5(길이 상한, 스킵·줄이기)는 플레이 영상이나 사용자 결정을 기다린다. 이 계획은 컷인 시간을 바꾸지 않는다.
- **01·04단계 경쟁작 자료 없음.** 판단 보류. T8은 우리 쪽만 찍는다.
- **PC 손패 크기 대 테이블 시야.** 테이블 전체를 보이면서 손패 14~16%를 만들려면 경사를 더 주거나 FOV를 줄여야 할 수 있다. 50~60° 안에서 14%에 못 미치면 Builder는 멈추고 최선 수치를 보고하고, Planner가 사용자에게 묻는다.
- **능력 버튼·왼쪽 아래 초상·빠른 사이드바.** 휴대폰에서 셋 다 왼쪽 가장자리를 원한다. T3·T4는 667×375와 812×375에서 함께 확인한다.
- **상대 게이지**는 `PlayerView`에 공개된 정보만.
- **실물 휴대폰 확인 없음.** 에뮬레이션만. 실기기 확인은 인수인계의 별도 항목.
- **서브에이전트 기준점 어긋남.** 소넷 서브에이전트가 오래된 기준점에서 갈라질 수 있어 merge-base 확인이 필수.
- `18`의 수치는 눈대중 추정이다. T0의 `measure.json`이 새 기준이 되고 "현재" 수치가 바뀔 수 있다.
