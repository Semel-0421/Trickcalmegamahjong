# 프로필 31c — 프로필 화면

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** 로비에서 들어가는 프로필 화면(커리어·데이터·업적)을 만들고, 도감의 로컬 통계를 없앤다.

**Architecture:** 클라이언트가 31b API를 불러 SVG/CSS로 그린다. 31b가 먼저 배포되어 있어야 한다.

**Tech Stack:** Rust (axum, rusqlite, serde_json), TypeScript + Vite, vitest.

**Spec:** [docs/design/30_프로필_전적분석.md](../design/30_프로필_전적분석.md) — 지표 정의(§7)와 경계 사례(§9a)는 반드시 함께 읽는다. 전체 단계: [31 개요](31_profile-stats.ko.md).

## Global Constraints

- 저장 대상: 로그인한 사람 자리만. 게스트·봇은 저장하지 않는다. `GameOver`로 끝난 판만.
- 중도 이탈 줄: `left_early = 1`, `place = 4`. 판 단위 지표에는 포함, 국 단위 지표 합산에서는 제외.
- 비율 = 합산 분자 ÷ 합산 분모. 분모 0이면 `null`(화면에 「—」).
- 화료점 = `deltas[winner] − deposits`. 방총점 = `−deltas[from]`. 다중 론은 방총 국 1회, 점수 합산.
- 판수 구간 키(고정): `"1" "2" "3" "4" "mangan" "haneman" "baiman" "sanbaiman" "han13" "yakuman" "double_yakuman"`. 역만 역 없는 13판 이상은 `han13`(헤아림 역만 아님). 역만 배수 2 이상은 `double_yakuman`.
- 13판 이상 비역만 화료는 `high_han_wins` 로그 테이블에도 남긴다(31a Task 2·3), `GET /admin/high-han-wins`로 조회(31a Task 3).
- 역 카운터 키 = 엔진 `Yaku`의 serde 이름. 도라·뒷도라·적도라 키는 `"dora" "ura" "red"`, 값은 장수 합계.
- 필터 값: `opponents=all|human`, `length=all|tonpuu|hanchan`, `recent` 기본 10, 5~50으로 clamp.
- 새 차트 라이브러리 금지. 초록색은 테이블 펠트 외 금지(DESIGN.md).
- 사용자에게 보이는 문구는 한국어.
- 기록 이용: 플레이어에게는 본인 기록만 노출. 나머지는 운영자 수집·이용(spec §13). 개인정보 안내 갱신은 31a Task 3에 포함(수집 시작과 같은 배포).


## Review Focus

1. 기록 0판 — 빈 상태 문구, 「—」 표시. (Task 2 빈 상태 테스트)
2. 필터 전환 — 다시 불러오고 이전 값이 남지 않음. (Task 2 필터 테스트)
3. 비로그인 — 로그인 안내. (Task 2 `"login-required"` 테스트)
4. 휴대폰 가로 844×390에서 데이터 탭 스크롤과 필터 줄 고정. (Task 2 Step 5 스크린샷)

---

### Task 1: 클라이언트 데이터 계층

**Files:**
- Create: `client/src/profile/api.ts`, `client/src/profile/format.ts`, `client/src/profile/format.test.ts`

**Interfaces:**
- Consumes: 31b Task 1 응답 JSON.
- Produces:
  - `export type ProfileFilter = { opponents: "all" | "human"; length: "all" | "tonpuu" | "hanchan"; recent: number }`
  - `export type ProfileStats` (31b JSON 그대로, `null` 허용)
  - `export async function fetchProfileStats(filter: ProfileFilter): Promise<ProfileStats | "login-required">` — 기존 `client/src/progression.ts`의 `call()` 패턴 재사용.
  - `export function fmtRate(v: number | null): string` — `0.2344 → "23.44%"`, `null → "—"`.
  - `export function fmtAvg(v: number | null, digits = 2): string`
  - `export const HAN_BUCKET_LABELS: Record<string, string>` — `1판 2판 3판 4판 만관 하네만 배만 삼배만 13판 이상 역만 더블 역만`.
  - `export function yakuLabel(key: string): string` — `client/src/ui/codex/yakuList.ts`의 이름 사용, `dora/ura/red` → `도라/뒷도라/적도라`, 모르는 키는 그대로.
  - `export function sortedYaku(yaku: Record<string, number>): [string, number][]` — 많은 순, 동률은 라벨 가나다순.

- [ ] **Step 1: 실패하는 테스트** — `fmtRate(0.2344)==="23.44%"`, `fmtRate(null)==="—"`, `fmtAvg(2.5477)==="2.55"`, `yakuLabel("dora")==="도라"`, `sortedYaku({a:1,b:3})[0][0]==="b"`.
- [ ] **Step 2: 실패 확인** — `cd client && npx vitest run src/profile` → FAIL.
- [ ] **Step 3: 구현**
- [ ] **Step 4: 통과 확인** — 같은 명령 PASS.
- [ ] **Step 5: 커밋** — `git commit -m "Add profile stats client API and formatters"`


### Task 2: 프로필 화면

**Files:**
- Create: `client/src/ui/profile/profileScreen.ts`, `client/src/ui/profile/charts.ts`, `client/src/styles/profile.css`, `client/src/ui/profile/profileScreen.test.ts`
- Modify: `client/src/ui/account.ts` (`accountPanel`의 아이콘 메뉴에 `profileMenu` 추가 — 기존 `achievementsMenu` 등과 같은 방식), `client/src/ui/codex/codexDialog.ts` (로컬 통계 영역 → 「프로필에서 전적 보기」 버튼), `client/src/main.ts` (로컬 `recordGame`/`recordHand` 호출 제거), `client/src/stats.ts`·`client/src/stats.test.ts` (더 쓰이지 않으면 삭제)

**Interfaces:**
- Consumes: Task 1 전부, `openAchievementsDialog`(`client/src/ui/progressionDialogs.ts:205`)의 내용 렌더링.
- Produces: `export function openProfileScreen(): HTMLElement` — 전체 화면 오버레이, 닫으면 로비로.
- `charts.ts`: `donutSvg(places: number[]): string`, `lineSvg(places: number[]): string`(1위가 위), `barSvg(buckets: [label, count][]): string` — 순수 함수, SVG 문자열.

배치는 spec §9 그대로: 왼쪽 32% 대표 사도(`top_apostle`, 없으면 현재 선택 사도 초상화)·닉네임·칭호·랭크, 오른쪽 필터 줄 + 패널, 오른쪽 끝 세로 탭 「커리어 / 데이터 / 업적」. 데이터 탭은 세로 스크롤, 필터 줄 고정. 업적 탭은 기존 업적 목록 렌더링을 재사용(기존 업적 메뉴 진입로도 유지).

- [ ] **Step 1: 실패하는 테스트** (`profileScreen.test.ts`, jsdom + `fetchProfileStats` 모킹)
  - 빈 계정 → 「아직 기록이 없습니다」 문구, 화료율 칸 「—」.
  - 기록 있음 → 커리어 탭에 평균 순위 `2.55`, 도넛 SVG 존재.
  - 「사람 대국만」 클릭 → `fetchProfileStats`가 `opponents:"human"`으로 다시 호출.
  - `"login-required"` → 로그인 안내 문구.
  - `charts`: `donutSvg([0,0,0,0])`가 오류 없이 빈 원을 그림.
- [ ] **Step 2: 실패 확인** — `cd client && npx vitest run src/ui/profile` → FAIL.
- [ ] **Step 3: 구현** — DESIGN.md 색·여백 사용, 초록 버튼 금지.
- [ ] **Step 4: 통과 확인** — `cd client && npm test` 전체 PASS, `npx tsc --noEmit` 통과.
- [ ] **Step 5: 휴대폰 가로 확인** — 개발 서버에서 844×390 뷰포트로 빈 상태 / 기록 있음 / 데이터 탭 스크롤 스크린샷 3장을 `asset-work/profile-stats-<날짜>/`에 저장.
- [ ] **Step 6: 커밋** — `git commit -m "Add the profile screen with career, data and achievements tabs"`

---


## 완료 기준

- `cd client && npm test`, `npx tsc --noEmit` 통과.
- 실제 봇 대국 1판 후 프로필에 대국 1과 지표 표시, 「내 계정」 판 수와 일치.
- spec §11 검증 항목 충족.
