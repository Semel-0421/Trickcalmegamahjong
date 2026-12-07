# 프로필 · 전적 분석 구현 계획 (계획 31)

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** 판마다 계정별 기록을 저장하고, 로비에서 들어가는 프로필 화면(커리어·데이터·업적)으로 실력 지표를 보여 준다.

**Architecture:** 서버가 대국 이벤트를 자리별 카운터로 모아 판 종료 시 `match_records`에 한 줄씩 저장하고, `GET /me/profile/stats`가 필터 조건으로 합산해 돌려준다. 클라이언트는 새 프로필 화면에서 이를 SVG/CSS로 그린다. 계정 요약 숫자도 같은 출처로 바꾼다.

**Tech Stack:** Rust (axum, rusqlite, serde_json), TypeScript + Vite, vitest.

**Spec:** [docs/design/30_프로필_전적분석.md](../design/30_프로필_전적분석.md) — 지표 정의(§7)와 경계 사례(§9a)는 반드시 함께 읽는다.

## Global Constraints

- 저장 대상: 로그인한 사람 자리만. 게스트·봇은 저장하지 않는다. `GameOver`로 끝난 판만.
- 중도 이탈 줄: `left_early = 1`, `place = 4`. 판 단위 지표에는 포함, 국 단위 지표 합산에서는 제외.
- 비율 = 합산 분자 ÷ 합산 분모. 분모 0이면 `null`(화면에 「—」).
- 화료점 = `deltas[winner] − deposits`. 방총점 = `−deltas[from]`. 다중 론은 방총 국 1회, 점수 합산.
- 판수 구간 키(고정): `"1" "2" "3" "4" "mangan" "haneman" "baiman" "sanbaiman" "han13" "yakuman" "double_yakuman"`. 역만 역 없는 13판 이상은 `han13`(헤아림 역만 아님). 역만 배수 2 이상은 `double_yakuman`.
- 13판 이상 비역만 화료는 `high_han_wins` 로그 테이블에도 남긴다(Task 2·3), `GET /admin/high-han-wins`로 조회(Task 4).
- 역 카운터 키 = 엔진 `Yaku`의 serde 이름. 도라·뒷도라·적도라 키는 `"dora" "ura" "red"`, 값은 장수 합계.
- 필터 값: `opponents=all|human`, `length=all|tonpuu|hanchan`, `recent` 기본 10, 5~50으로 clamp.
- 새 차트 라이브러리 금지. 초록색은 테이블 펠트 외 금지(DESIGN.md).
- 사용자에게 보이는 문구는 한국어.
- 기록 이용: 플레이어에게는 본인 기록만 노출. 나머지는 운영자 수집·이용(spec §13). 개인정보 안내 갱신은 Task 4에 포함.

## Review Focus

1. 기록 0판 계정이 프로필을 열 때 — 모든 비율 「—」, 그래프는 빈 상태 문구, 오류 없음. (Task 4 `profile_stats_empty_user`, Task 6 빈 상태 테스트)
2. 「사람 대국만」 필터에 해당 판이 0판인데 전체에는 있는 경우 — 빈 상태로 보여야 하고 전체 수치가 새면 안 됨. (Task 4 `profile_stats_human_filter_excludes_bot_games`)
3. 중도 이탈 판만 있는 계정 — 대국 수·4위는 늘고 화료율 분모(국)는 0. (Task 4 `left_early_rows_skip_round_metrics`)
4. 한 국에 `Win` 두 번(다중 론) — 방총자는 방총 국 1, 점수 합산. (Task 1 `double_ron_counts_one_deal_in`)
5. 비로그인 요청 — 401, 클라이언트는 로그인 안내. (Task 4 `profile_stats_requires_login`, Task 6)

---

### Task 1: 자리별 통계 추적기

**Files:**
- Create: `server/src/match_stats.rs`
- Modify: `server/src/lib.rs` (mod 선언)

**Interfaces:**
- Produces:
  - `#[derive(Default, Clone, Debug, Serialize, Deserialize, PartialEq)] pub struct SeatCounters` — 필드(모두 `i64`): `rounds, riichi, call_rounds, wins, wins_ron, wins_tsumo, wins_riichi, wins_dama, wins_open, ron_riichi, ron_dama, ron_open, tsumo_riichi, tsumo_dama, tsumo_open, riichi_won, ippatsu_wins, draw_rounds, win_points, deal_ins, deal_in_points, max_deal_in, max_renchan, win_draw_turns`; `han_buckets: BTreeMap<String, i64>`, `yaku: BTreeMap<String, i64>`.
  - `pub struct MatchStatsTracker` with `pub fn observe_events(&mut self, events: &[Event])`, `pub fn counters(&self, seat: usize) -> &SeatCounters`, `pub fn reset(&mut self)`.
  - `pub fn han_bucket(result: &WinResult) -> &'static str`.
  - `pub struct HighHanWin { pub seat: usize, pub han: u32, pub fu: u32, pub points: i64, pub yaku: Vec<(String, u32)>, pub hand: Vec<TileId>, pub melds: Vec<Meld> }` 와 `pub fn high_han_wins(&self) -> &[HighHanWin]` — 그 판에서 `han13` 구간에 든 화료 목록.
  - 테스트 추가: `high_han_win_is_logged` — 13판 비역만 화료 1회 → `high_han_wins().len()==1`, 역만 화료는 목록에 없음.

규칙은 spec §7·§9a 그대로: 국 = `Dealt`마다 1; 후로 국 = 그 국에 본인 `Called`(안깡 제외)가 1회 이상; 리치 상태 = 그 국 `RiichiAccepted`; 화료순 = 화료 시점까지 본인 `Drew` 횟수(합계를 `win_draw_turns`에 누적); 최대 연장 = 친 연속 국 수 − 1의 최댓값.

- [ ] **Step 1: 실패하는 테스트 작성** (`match_stats.rs` 안 `#[cfg(test)]`, 기존 `progression.rs` 테스트의 이벤트 생성 헬퍼 `win_result` 방식을 참고)
  - `riichi_ron_win_counts`: 자리0 리치 후 자리2에게 론 8000 → 자리0 `rounds=1, riichi=1, wins=1, wins_ron=1, wins_riichi=1, ron_riichi=1, riichi_won=1, win_points=8000`; 자리2 `deal_ins=1, deal_in_points=8000, max_deal_in=8000`.
  - `dama_and_open_classification`: 멘젠 비리치 쯔모 → `wins_dama=1, tsumo_dama=1`; 퐁 후 론 → `call_rounds=1, wins_open=1, ron_open=1`; 안깡만 한 국 → `call_rounds=0`.
  - `deposits_excluded_from_win_points`: `deltas[winner]=9300, deposits=1000` → `win_points=8300`.
  - `double_ron_counts_one_deal_in`: 같은 국 `Win` 2개, `from=Some(3)`, deltas −3900, −2000 → 자리3 `deal_ins=1, deal_in_points=5900, max_deal_in=5900`.
  - `exhaustive_draw_counts`: `Draw` → 네 자리 모두 `draw_rounds=1`.
  - `ippatsu_and_dora_counts`: 리치·일발 화료, dora=2, red=1, ura=1 → `ippatsu_wins=1`, `yaku["dora"]=2, yaku["red"]=1, yaku["ura"]=1`, `yaku["Riichi"]=1`.
  - `han_bucket_edges`: 4판30부 → `"4"`; 만관 기본점 → `"mangan"`; 6·8·11·12판 → `haneman/baiman/sanbaiman/sanbaiman`; 13판·20판 비역만 → `"han13"`; 역만 1배 → `"yakuman"`; 더블 역만 → `"double_yakuman"`.
  - `max_renchan_tracks_dealer_streak`: 같은 친으로 3국 연속 → 그 자리 `max_renchan=2`.
- [ ] **Step 2: 실행해서 실패 확인** — `cargo test -p server match_stats` → 컴파일 실패(모듈 없음).
- [ ] **Step 3: `MatchStatsTracker` 구현** — `Event` 매치 한 번으로 처리. 역만 판정은 `WinResult.yaku`에 역만 역이 있는지(엔진의 기존 역만 판정 헬퍼가 있으면 재사용).
- [ ] **Step 4: 실행해서 통과 확인** — `cargo test -p server match_stats` → PASS.
- [ ] **Step 5: 커밋** — `git commit -m "Count per-seat profile stats from match events"`

### Task 2: `match_records` 저장소

**Files:**
- Create: `server/src/db/migrations/0007_match_records.sql`, `server/src/db/match_records.rs`
- Modify: `server/src/db/mod.rs` (마이그레이션 목록에 `(7, ...)`, mod 선언)

**Interfaces:**
- Consumes: `SeatCounters` (Task 1).
- Produces:
  - 테이블: `match_records(id INTEGER PRIMARY KEY, user_id INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE, ended_at INTEGER NOT NULL, hanchan INTEGER NOT NULL, human_only INTEGER NOT NULL, apostle TEXT, place INTEGER NOT NULL, final_score INTEGER NOT NULL, left_early INTEGER NOT NULL, counters_json TEXT NOT NULL)` + `CREATE INDEX match_records_user_time ON match_records(user_id, ended_at)`.
  - `pub struct NewMatchRecord<'a> { user_id: i64, ended_at: i64, hanchan: bool, human_only: bool, apostle: Option<&'a str>, place: u8, final_score: i64, left_early: bool, counters: &'a SeatCounters }`
  - `impl Db { pub fn insert_match_record(&self, rec: &NewMatchRecord) -> Result<()>; pub fn match_records(&self, user_id: i64, filter: &RecordFilter) -> Result<Vec<StoredRecord>> }`
  - `pub struct RecordFilter { pub human_only: bool, pub length: Option<bool> /* Some(true)=반장 */ }`
  - 로그 테이블: `high_han_wins(id INTEGER PRIMARY KEY, user_id INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE, won_at INTEGER NOT NULL, apostle TEXT, han INTEGER NOT NULL, fu INTEGER NOT NULL, points INTEGER NOT NULL, detail_json TEXT NOT NULL)` (detail = 역 목록·손패·멜드). 같은 0007 마이그레이션에 넣는다.
  - `impl Db { pub fn insert_high_han_win(&self, user_id: i64, won_at: i64, apostle: Option<&str>, win: &HighHanWin) -> Result<()>; pub fn recent_high_han_wins(&self, limit: usize) -> Result<Vec<serde_json::Value>> }` — 최신순.
  - `pub struct StoredRecord { pub ended_at: i64, pub hanchan: bool, pub human_only: bool, pub apostle: Option<String>, pub place: u8, pub final_score: i64, pub left_early: bool, pub counters: SeatCounters }` — 결과는 `ended_at` 오름차순.

- [ ] **Step 1: 실패하는 테스트** — `insert_and_filter_records`: 기록 3줄(반장·봇 / 동풍·사람 / 반장·사람) 저장 후 필터 4조합의 줄 수가 3/2/2/1, 카운터 JSON 왕복 동일.
- [ ] **Step 2: 실패 확인** — `cargo test -p server match_records` → FAIL.
- [ ] **Step 3: 마이그레이션·구현** — 기존 `stats` 테이블은 건드리지 않는다.
- [ ] **Step 4: 통과 확인** — `cargo test -p server` 전체 PASS(기존 마이그레이션 테스트 포함).
- [ ] **Step 5: 커밋** — `git commit -m "Store one match record per account seat"`

### Task 3: 판 종료 시 기록 저장

**Files:**
- Modify: `server/src/room.rs` (`MatchTracker` 옆에 `MatchStatsTracker` 보관, 이벤트 관찰 지점 `self.tracker.observe_events(events)` 옆에서 함께 호출, 판 시작 시 reset, `record_results`에서 저장)
- Test: `server/tests/progression.rs` (기존 대국 통합 테스트 방식)

**Interfaces:**
- Consumes: Task 1 `MatchStatsTracker`, Task 2 `insert_match_record`.
- `human_only` = 4자리 모두 `SeatKind::Human`. `apostle` = 그 자리 사도 이름. `final_score` = 마지막 점수. `left_early` = 기존 `self.players[seat_idx].is_none()` 판정과 같음.

- 판 종료 시 로그인 자리의 `high_han_wins()` 항목도 `insert_high_han_win`으로 저장(게스트·봇 제외).

- [ ] **Step 1: 실패하는 테스트** — `finished_game_writes_match_record`: 로그인 1명 + 봇 3명 판을 끝까지 진행 → 그 계정 `match_records` 1줄, `human_only=false`, `place`가 결과 화면 순위와 같음, `counters.rounds ≥ 1`. 게스트 자리는 줄이 없음.
- [ ] **Step 2: 실패 확인** — `cargo test -p server --test progression finished_game_writes_match_record` → FAIL.
- [ ] **Step 3: 구현** — 저장 실패는 기존 `record_game`처럼 무시(대국 진행을 막지 않음).
- [ ] **Step 4: 통과 확인** — `cargo test -p server` PASS.
- [ ] **Step 5: 커밋** — `git commit -m "Write match records when a game ends"`

### Task 4: 합산 API와 계정 요약 교체

**Files:**
- Create: `server/src/profile.rs` (합산 + 라우트)
- Modify: `client/public/privacy.html` (「저장하는 정보」에 「판마다의 대국 기록: 순위·최종 점수·사용 사도·국별 리치/후로/화료/방총 횟수와 점수·역」, 「역만 없이 13판 이상 나온 화료의 패와 역」 추가. 이용 목적 문단: 「본인 전적 표시와, 운영자의 밸런스 점검·규칙 개선에만 씁니다. 외부에 제공하지 않습니다.」 기존 「분석 도구 미사용」 문장은 외부 도구 기준이므로 유지)
- Modify: `server/src/lib.rs` (`.merge(profile::routes())`), `server/src/auth.rs:567-575` (`/me`의 `stats`를 `match_records` 기준으로)
- Test: `server/tests/progression.rs` 또는 새 `server/tests/profile.rs`

**Interfaces:**
- Consumes: Task 2 `match_records`.
- Produces — `GET /me/profile/stats` JSON (camelCase 아님, 기존 API처럼 snake_case):
  ```
  { "nickname", "title", "rank": <full_progress의 랭크 필드 그대로>,
    "games", "places": [n1,n2,n3,n4], "avg_place", "top2_rate", "tobi_rate",
    "rounds", "rates": { "win","deal_in","riichi","call","tsumo","ron",
       "win_riichi","win_dama","win_open","ron_riichi","ron_dama","ron_open",
       "tsumo_riichi","tsumo_dama","tsumo_open","riichi_success","ippatsu","draw","dama" },
    "avg_win_points", "avg_deal_in_points", "max_deal_in", "max_renchan", "avg_win_turn",
    "han_buckets": {..}, "yaku": {..}, "recent_places": [..], "top_apostle" }
  ```
  비율·평균은 분모 0이면 `null`. `top_apostle` = 필터 결과에서 가장 많이 쓴 사도(동률이면 최근에 쓴 쪽), 없으면 `null`.
- `/me`의 `stats` 필드 형태(`games, firsts, rank_sum`)는 유지하고 값만 `match_records`(left_early 포함)에서 계산.

- [ ] **Step 1: 실패하는 테스트**
  - `profile_stats_requires_login` → 401.
  - `profile_stats_empty_user` → `games=0`, 모든 `rates.*`가 `null`, `recent_places=[]`.
  - `profile_stats_aggregates_ratios`: 줄 2개(국 4·화료 1 / 국 6·화료 2) → `rates.win = 0.3`(평균 0.29 아님).
  - `profile_stats_human_filter_excludes_bot_games`: 봇 판만 있는 계정에 `opponents=human` → `games=0`.
  - `left_early_rows_skip_round_metrics`: 이탈 줄 1개만 → `games=1, places=[0,0,0,1], rounds=0, rates.win=null`.
  - `recent_clamped`: `recent=500` → 최대 50개, 오래된→최신 순.
  - `admin_high_han_wins_lists_latest`: 로그 2건 저장 → `GET /admin/high-han-wins` 최신순 2건, 닉네임 없이 `user_id`만. 라우트는 `server/src/lib.rs`의 `/admin/stats`와 같은 방식으로 등록.
  - `me_stats_come_from_match_records`: 기록 2줄 후 `/me`의 `stats.games=2`.
- [ ] **Step 2: 실패 확인** — `cargo test -p server profile` → FAIL.
- [ ] **Step 3: 구현** — 합산은 Rust에서 `StoredRecord` 목록을 접어서. `left_early` 줄은 판 단위 항목에만 넣는다.
- [ ] **Step 4: 통과 확인** — `cargo test -p server` PASS, `cargo clippy -p server -- -D warnings` 통과.
- [ ] **Step 5: 커밋** — `git commit -m "Serve aggregated profile stats and source account totals from match records"`

### Task 5: 클라이언트 데이터 계층

**Files:**
- Create: `client/src/profile/api.ts`, `client/src/profile/format.ts`, `client/src/profile/format.test.ts`

**Interfaces:**
- Consumes: Task 4 응답.
- Produces:
  - `export type ProfileFilter = { opponents: "all" | "human"; length: "all" | "tonpuu" | "hanchan"; recent: number }`
  - `export type ProfileStats` (Task 4 JSON 그대로, `null` 허용)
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

### Task 6: 프로필 화면

**Files:**
- Create: `client/src/ui/profile/profileScreen.ts`, `client/src/ui/profile/charts.ts`, `client/src/styles/profile.css`, `client/src/ui/profile/profileScreen.test.ts`
- Modify: `client/src/ui/account.ts` (`accountPanel`의 아이콘 메뉴에 `profileMenu` 추가 — 기존 `achievementsMenu` 등과 같은 방식), `client/src/ui/codex/codexDialog.ts` (로컬 통계 영역 → 「프로필에서 전적 보기」 버튼), `client/src/main.ts` (로컬 `recordGame`/`recordHand` 호출 제거), `client/src/stats.ts`·`client/src/stats.test.ts` (더 쓰이지 않으면 삭제)

**Interfaces:**
- Consumes: Task 5 전부, `openAchievementsDialog`(`client/src/ui/progressionDialogs.ts:205`)의 내용 렌더링.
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

- `cargo test --workspace`, `cd client && npm test`, `npx tsc --noEmit` 모두 통과.
- 실제 봇 대국 1판 후 프로필에 대국 1, 순위·국 수·지표가 표시되고, 「내 계정」 요약의 판 수와 일치.
- spec §11 검증 항목 충족.
