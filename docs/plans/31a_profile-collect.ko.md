# 프로필 31a — 기록 수집

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** 판이 끝날 때마다 로그인한 사람의 판별 기록과 13판 이상 화료 로그를 서버에 저장하고, 개인정보 안내를 갱신한다. 화면 변화 없음.

**Architecture:** `MatchStatsTracker`가 대국 이벤트를 자리별 카운터로 모으고, `record_results`에서 `match_records`·`high_han_wins`에 저장한다. 이 단계만 먼저 배포해도 데이터가 쌓이기 시작한다.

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

1. 한 국에 `Win` 두 번(다중 론) — 방총자는 방총 국 1, 점수 합산. (Task 1 `double_ron_counts_one_deal_in`)
2. 중도 이탈 자리 — 줄은 저장되고 `left_early=1`, `place=4`. (Task 3 테스트에 단언 추가)
3. 게스트·봇 자리 — 어떤 테이블에도 줄이 생기지 않음. (Task 3 `finished_game_writes_match_record`)
4. 저장 실패(DB 잠김) — 대국 종료 처리와 보상 정산은 그대로 진행. (Task 3 구현 규칙)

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
- Modify: `client/public/privacy.html` (「저장하는 정보」에 「판마다의 대국 기록: 순위·최종 점수·사용 사도·국별 리치/후로/화료/방총 횟수와 점수·역」, 「역만 없이 13판 이상 나온 화료의 패와 역」 추가. 이용 목적 문단: 「본인 전적 표시와, 운영자의 밸런스 점검·규칙 개선에만 씁니다. 외부에 제공하지 않습니다.」 기존 「분석 도구 미사용」 문장은 외부 도구 기준이므로 유지)
- Modify: `server/src/lib.rs` (`/admin/high-han-wins` 라우트 — `/admin/stats`와 같은 방식)
- Modify: `server/src/room.rs` (`MatchTracker` 옆에 `MatchStatsTracker` 보관, 이벤트 관찰 지점 `self.tracker.observe_events(events)` 옆에서 함께 호출, 판 시작 시 reset, `record_results`에서 저장)
- Test: `server/tests/progression.rs` (기존 대국 통합 테스트 방식)

**Interfaces:**
- Consumes: Task 1 `MatchStatsTracker`, Task 2 `insert_match_record`.
- `human_only` = 4자리 모두 `SeatKind::Human`. `apostle` = 그 자리 사도 이름. `final_score` = 마지막 점수. `left_early` = 기존 `self.players[seat_idx].is_none()` 판정과 같음.

- 판 종료 시 로그인 자리의 `high_han_wins()` 항목도 `insert_high_han_win`으로 저장(게스트·봇 제외).

- [ ] **Step 1: 실패하는 테스트** — `finished_game_writes_match_record`: 로그인 1명 + 봇 3명 판을 끝까지 진행 → 그 계정 `match_records` 1줄, `human_only=false`, `place`가 결과 화면 순위와 같음, `counters.rounds ≥ 1`. 게스트 자리는 줄이 없음.
  추가 테스트: `admin_high_han_wins_lists_latest` — 로그 2건 → `GET /admin/high-han-wins` 최신순 2건, 닉네임 없이 `user_id`만.
- [ ] **Step 2: 실패 확인** — `cargo test -p server --test progression finished_game_writes_match_record` → FAIL.
- [ ] **Step 3: 구현** — 저장 실패는 기존 `record_game`처럼 무시(대국 진행을 막지 않음).
- [ ] **Step 4: 통과 확인** — `cargo test -p server` PASS.
- [ ] **Step 5: 커밋** — `git commit -m "Write match records when a game ends and disclose the collected data"`


## 완료 기준

- `cargo test --workspace` 통과, `cargo clippy -p server -- -D warnings` 통과.
- 실제 봇 대국 1판 후 DB에 그 계정 `match_records` 1줄.
- `privacy.html` 갱신이 같은 배포에 포함.
