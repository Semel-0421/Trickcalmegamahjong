# 대국 및 게임 UI 정밀 진단 및 개선안 초안 (2026-11-25)

> **도구 프레임워크:** Impeccable (Critique & UX Audit), UI-UX Pro Max (Design Intelligence), Design System (Tokens & Styling)  
> **진단 대상:** 웹/모바일 대국 화면 (`tableScreen`, `hud3d.ts`, `scene/panel.ts`), 로비 (`lobby.ts`), 종합 디자인 (`style.css`)  
> **평가 시점:** 2026-11-25 (최신 패치: 친 연장/첫 친 수정, 패널 닫기, 모바일 가로 로비 스크롤 해결 반영 후)

---

## Part 1. Impeccable UI/UX 정밀 진단 (Critique)

### 1. 종합 점수 비교 (Nielsen 10 Heuristics)

| # | 평가 휴리스틱 | 이전 점수 (11-22) | 현재 점수 (11-25) | 변동 | 주요 평가 및 현황 |
|---|---|:---:|:---:|:---:|---|
| **H1** | 시스템 상태 가시성 (Visibility of system status) | 2 / 4 | **3 / 4** | ▲ +1 | 3D 주사위, 패산 깨기, 중앙 3D 점수판, 턴 표시 빛 효과가 도입되어 상태 가시성이 대폭 향상됨. 단, 폰 가로에서 점수판 텍스트 해상도와 세부 수치 인지성은 여전히 타이트함. |
| **H2** | 시스템과 현실 세계의 일치 (Match real world) | 3 / 4 | **4 / 4** | ▲ +1 | 실제 리치 마작 작탁의 흐름(개국 주사위 2회 굴림, 패산 분리, 136패 배분)과 트릭컬 사도 세계관이 높은 몰입도로 결합됨. |
| **H3** | 사용자 제어 및 자유도 (User control & freedom) | 1 / 4 | **3 / 4** | ▲ +2 | **이번 패치로 "참가 사도와 능력" 패널이 4가지 방식(재클릭, 44px 닫기 버튼, Esc, 바깥 클릭)으로 완벽히 닫히도록 개선됨.** |
| **H4** | 일관성 및 표준 (Consistency & standards) | 2 / 4 | **2 / 4** | - | 로비의 밝고 화사한 파스텔 톤과 대국 작탁의 다크 그린/우드/골드 톤 사이에 디자인 토큰 연계가 다소 분절되어 있음. |
| **H5** | 오류 방지 (Error prevention) | 2 / 4 | **3 / 4** | ▲ +1 | 44px 모바일 터치 타깃 준수, 후리텐 경고 뱃지, 리치 대기패 프리뷰가 제공됨. 단, 폰 환경에서 실수로 패를 건드려 버리는 오타패 방지(2-Step Confirmation)가 없음. |
| **H6** | 회상보다는 재인 (Recognition over recall) | 2 / 4 | **2 / 4** | ▼ -1 | 버림패 하이라이트, 쯔모기리 구분, 도라 표시패 노출은 우수. **단, 삭수패(筒·索·萬 중 索/竹) 그래픽의 색상 대비와 문양 구분도가 낮아, 특히 모바일 소화면에서 1삭~9삭을 빠르게 판독하기 어렵다는 사용자 피드백이 접수됨 (재인 요소 훼손).** |
| **H7** | 사용의 유연성과 효율성 (Flexibility & efficiency) | 2 / 4 | **2 / 4** | ▼ -1 | 자동 타패, 자동 화료, 노콜 퀵 바는 양호. **그러나 봇 대국 시 봇의 타패 딜레이가 거의 0에 가깝게 느껴져 "게임이 혼자서 너무 빠르게 흘러간다"는 체감 속도 불쾌감이 보고됨. 봇 최소 대기 시간(Min Think Delay) 조정이 필요함.** |
| **H8** | 미학적이고 미니멀한 디자인 (Aesthetic & minimal) | 2 / 4 | **2 / 4** | ▼ -1 | 프로필 플레이트 단일화, 카드 정리로 노이즈 감소. **삭수패 문양의 세부 그래픽 가시성 저하가 전체 미학 완성도를 낮추고 있음. 패 크기·모양·색상 체계의 재점검 필요.** |
| **H9** | 오류 인식 및 복구 지원 (Help users with errors) | 3 / 4 | **3 / 4** | - | 부적절한 액션 방지 및 툴팁 사유 제공, 재접속(Reconnect) 시 핸드 및 결과 복원 안정성 확보. |
| **H10** | 도움말 및 문서화 (Help & documentation) | 2 / 4 | **2 / 4** | - | 대국 화면 내에서 마작 초심자가 기본 역이나 점수 체계를 빠르게 훑어볼 수 있는 Quick Reference 치트시트가 부재함. |
| **합계** | **총점 (40점 만점)** | **22 / 40** | **26 / 40** | **▲ +4** | **4점 상승. 삭수패 가시성 저하(H6·H8)와 봇 대국 체감 속도(H7) 신규 피드백 반영으로 이전 평가 대비 소폭 조정됨. 패 그래픽 및 봇 AI 딜레이 개선이 다음 우선 과제.** |

---

### 2. 인지 부하 (Cognitive Load) 분석

- **초당 정보 처리 압박**: 5초의 빠른 턴 제한 내에 `내 손패 형태` → `유효패/대기패` → `상대방 리치/버림패 위험도` → `남은 패 수/도라` → `내 사도 SP`를 동시에 연산해야 함.
- **시각적 시선 분산**:
  - 화면 상단: 퀵 설정 바, 참가 사도 버튼, 전체화면 버튼.
  - 화면 중앙: 3D 작탁, 중앙 점수판, 버림패 강.
  - 화면 하단: 내 손패, 액션 바, 능력 발동 버튼.
  - 화면 네 귀퉁이: 4인 프로필 사진 및 턴 타이머.
- **개선 포인트**: 중요한 판단 정보(타패 시 영향받는 대기패와 샹텐 수)를 손패 영역 근처에 "컨텍스트 기반 미니 오버레이"로 집중 배치하여 시선의 상하 이동 거리를 50% 이상 단축해야 함.

---

### 3. 감정 여정 (Emotional Journey)

```
[로비 접속] ──▶ [사도 선택/인사] ──▶ [대국 시작/주사위] ──▶ [치열한 타패] ──▶ [능력/리치 컷인] ──▶ [화료/점수 정산]
   (평온)           (친근/기대)            (긴장감 상승)          (집중/압박)         (카타르시스 피크)          (성취/만족)
```
- **감정의 골(Valley)**: 모바일 가로(667×375) 화면에서 패를 터치할 때, 손가락에 패가 가려져 실수로 잘못된 패를 버릴까 봐 느끼는 조바심.
- **감정의 정점(Peak)**: 사도 음성 및 보이스가 동반되는 컷인 연출. 이를 더욱 화려하고 매끄럽게 연결할 필요가 있음.

---

## Part 2. UI-UX Pro Max & Design 기반 개선안 초안

### 1. 디자인 컨셉: **"Trickcal Soft-Tactile Board"**
> 트릭컬 리바이브의 핵심 아이덴티티인 **'말랑말랑한 볼따구 감성(Claymorphism / Soft 3D)'** 과 **'격조 있는 리치 마작의 명확성'** 을 결합합니다.

- **비주얼 언어**: 날카로운 각진 모달 대신 **부드러운 라운딩(`rounded-2xl`, 16~20px)**, 이중 소프트 섀도우(Double Shadow), 터치 시 부드러운 눌림 피드백(Soft Press 150ms).
- **에너지 레벨**: 밝고 활기찬 파스텔 배경 + 시인성이 극대화된 앰버/골드 액센트.

---

### 2. 디자인 시스템 토큰 제안 (Design Tokens)

```css
:root {
  /* Brand Core (트릭컬 파스텔) */
  --tc-primary: #ec4899;           /* 발랄한 딸기 핑크 */
  --tc-primary-soft: #fdf2f8;      /* 은은한 핑크 배경 틴트 */
  --tc-secondary: #8b5cf6;         /* 사도 신비 바이올렛 */
  
  /* Mahjong Game Mechanics */
  --tc-gold-accent: #f59e0b;       /* 리치봉, 친(East), 화료 강조 골드 */
  --tc-riichi-red: #ef4444;        /* 리치 뱃지, 도라 하이라이트 */
  --tc-tactile-ivory: #fffdfa;     /* 마작패 및 다이얼로그 바디 */
  --tc-table-felt: #1a4731;        /* 고급 펠트 매트 딥그린 */
  
  /* Text & Contrast (WCAG 4.5:1 준수) */
  --tc-ink-high: #0f172a;          /* 본문 고대비 잉크 블랙 */
  --tc-ink-muted: #475569;         /* 보조 설명용 슬레이트 그레이 */
  
  /* Tactile Geometry */
  --tc-radius-sm: 8px;
  --tc-radius-md: 14px;
  --tc-radius-lg: 20px;
  --tc-shadow-clay: 0 4px 6px -1px rgba(0, 0, 0, 0.1), 0 2px 4px -2px rgba(0, 0, 0, 0.1), inset 0 1px 0 rgba(255, 255, 255, 0.6);
}
```

---

### 3. 영역별 구체적 개선안

#### ① 모바일 손패 인터랙션: 오타패 방지 2-Step 탭 시스템
- **현상**: 모바일에서 패를 누르면 즉시 버려져 오터치 위험이 큼.
- **개선안**:
  1. **1차 탭**: 패가 위로 8px 퐁 솟아오름(`transform: translateY(-8px)` + 부드러운 바운스 애니메이션).
  2. **프리뷰 오버레이**: 들어올려진 패 위에 작은 말풍선으로 **[타패 시 남은 대기패 및 샹텐 수]** 가 실시간 뱃지로 표시됨.
  3. **2차 탭 또는 위로 쓸어올리기(Flick)**: 확정 타패 실행. (다른 패를 탭하면 이전 패는 내려가고 새 패가 올라옴).

#### ② 사도 프로필 & SP 게이지 일체형 디자인
- **현상**: 정사각형 프로필 사진과 점수판, SP 바가 분리되어 시선이 분산됨.
- **개선안**:
  - 프로필 사진 테두리에 **원형 프로필 링(Circular Progress Ring)** 을 배치하여 현재 SP(0~100)를 충전식 게이지로 시각화.
  - 내 차례가 되면 링이 부드럽게 숨쉬듯 깜빡이며(Breathing Glow), 프로필을 탭하면 0.2초 슬라이드로 사도 능력 카드 팝오버가 직관적으로 열림.

#### ③ 3D 중앙 점수판의 시인성 2.0
- **현상**: 667×375 모바일 가로 뷰포트에서 바람, 점수, 공탁 표시가 작아서 판독 피로도가 있음.
- **개선안**:
  - **4방향 칩 레이아웃**: 점수판의 4변에 각 플레이어의 점수를 `32,000` 형태의 굵은 고대비 폰트로 렌더링.
  - **친(東) 마커**: 현재 친 좌석 옆에 따뜻한 레드/골드 캡슐 뱃지로 "친 (東)"을 선명하게 고정.
  - 캔버스 렌더러의 `devicePixelRatio`를 2배수로 고정하여 레티나/모바일 디스플레이에서 글자 번짐 완전 제거.

#### ④ 초심자 지원 "Quick Mahjong Cheat-Sheet" 도입
- 메뉴 옆에 작은 `[가이드]` 버튼 배치.
- 탭 시 대국을 가리지 않는 반투명 슬라이드 패널로 **'자주 나오는 1판/2판 역' (탕야오, 핑후, 역패, 치또이 등)** 일람표를 즉시 확인 가능하도록 지원.

#### ⑤ 삭수패(索子) 가시성 개선 (전통 배치 및 선 굵기 강화)
- **현상**: 삭수패의 그래픽 대비 및 얇은 선 굵기 때문에 소화면/모바일에서 1삭~9삭 판별 및 숫자 인지가 즉각적으로 되지 않음.
- **개선안**:
  - **전통 마작패 배치 준수**: 2삭~9삭의 대나무(마디) 기호 배치를 표준 리치 마작패의 전통적 그리드 형태로 정렬.
  - **스트로크 굵기 및 명도 강화**: 삭수의 대나무 마디 선 두께를 1.5배 키우고, 진한 딥그린/에메랄드 및 붉은색 포인트 대비를 강화하여 3D 텍스처 및 2D 아틀라스 상에서 즉각 식별 가능하도록 리마스터.

#### ⑥ 봇 턴 속도 조절 (최소 턴 대기 시간 / Min Think Delay 도입)
- **현상**: 봇이 의사결정을 내리자마자 0.05~0.1초 만에 타패하여 턴이 지나치게 빠르게 넘어가며, 유저가 상황(누가 뭘 버렸는지, 쯔모기리인지 테다시인지)을 파악할 여유가 없음.
- **개선안**:
  - 봇 턴에 `min_think_delay` (예: 600ms~1000ms 범위, 가변 지터 100~200ms)를 적용하여 인간과 두는 듯한 자연스러운 템포 형성.
  - 타패 직전 패를 살짝 보여주거나 포커스하는 딜레이를 주어 버림패 추적성 및 몰입감 대폭 개선.

---

### 4. 구현 로드맵 제안

| 단계 | 작업 내용 | 난이도 | 기대 효과 |
|---|---|:---:|---|
| **Phase 1** | 모바일 손패 2-Step 탭/리프트업 인터랙션 & 타패 프리뷰 | 보통 | 오타패 0건 달성, 플레이 안정감 대폭 증가 |
| **Phase 2** | 삭수패 전통 배치 정렬 및 굵기/명도 강화 (아틀라스 리마스터) | 쉬움 | 삭수패 오독 방지 및 시인성/재인도 극대화 |
| **Phase 3** | 봇 타패 최소 생각 시간(Min Think Delay) 및 페이싱 조절 | 쉬움 | 지나치게 빠른 봇 턴 완화, 대국 흐름 가독성 확보 |
| **Phase 4** | 중앙 점수판 캔버스 해상도 2배수 및 고대비 폰트 적용 | 쉬움 | 모바일 폰 가로 화면 시인성 극대화 |
| **Phase 5** | 원형 SP 링 게이지 및 프로필 터치 팝오버 통합 | 보통 | 트릭컬 볼따구 감성 강화, 화면 공간 절약 |
| **Phase 6** | 인게임 간이 역 일람표(Quick Sheet) 드로어 추가 | 쉬움 | 초심자 유입 장벽 완화 |

---

## Part 3. ui-styling 스킬 기반 보조 CSS 아이디어

> **스킬 출처**: ui-styling (shadcn/ui + Tailwind 패턴을 프로젝트의 순수 CSS Custom Properties 체계로 번역)  
> **목적**: Part 2 개선안의 CSS 구현 힌트 및 `client/src/style.css` 직접 반영 가능한 보조 아이디어 제공.

---

### A. Claymorphism 컴포넌트 토큰 체계

shadcn/ui의 `--radius`, `--shadow` 토큰 패턴을 Trickcal 프로젝트 CSS Custom Properties 방식으로 번역한다.

```css
/* client/src/style.css — :root 블록에 추가 */
:root {
  /* Claymorphism Core — 소프트 3D 감성 */
  --clay-radius:   18px;
  --clay-shadow:   0 6px 14px -2px rgba(0,0,0,.12),
                   0 2px 6px  -2px rgba(0,0,0,.08),
                   inset 0 1.5px 0 rgba(255,255,255,.65);
  --clay-shadow-hover:
                   0 10px 22px -4px rgba(0,0,0,.18),
                   inset 0 1.5px 0 rgba(255,255,255,.70);
  --clay-press-transform: translateY(2px) scale(0.975);
  --clay-transition: transform 120ms cubic-bezier(.34,1.56,.64,1),
                     box-shadow 120ms ease;

  /* 사도 프로필 링 (SP 게이지) */
  --sp-ring-size:   56px;
  --sp-ring-thick:  4px;
  --sp-ring-color:  #f59e0b;   /* --tc-gold-accent */
  --sp-ring-bg:     rgba(245,158,11,.18);

  /* 테마 레이어 — 로비(light) vs 대국(dark) */
  --surface:        #fffdfa;
  --surface-tint:   rgba(255,255,255,.85);
  --on-surface:     #0f172a;
  --overlay-blur:   blur(14px);
}

/* 대국 화면 — data-theme="table" 속성 적용 시 덮어쓰기 */
[data-theme="table"] {
  --surface:      #1a4731;        /* --tc-table-felt */
  --surface-tint: rgba(26,71,49,.82);
  --on-surface:   #f8fafc;
}
```

**적용 방법**: `client/src/main.ts`에서 대국 진입 시 `document.documentElement.dataset.theme = 'table'`, 로비 복귀 시 `delete document.documentElement.dataset.theme`으로 한 줄 전환.

---

### B. 손패 타일 버튼 인터랙션 CSS

shadcn/ui Button 컴포넌트의 hover/active 패턴을 마작패 버튼에 적용한다.

```css
/* 손패 타일 — 기본 상태 */
.tile-hand {
  border-radius: var(--clay-radius);
  box-shadow:    var(--clay-shadow);
  transition:    var(--clay-transition);
  cursor:        pointer;
  user-select:   none;
  -webkit-tap-highlight-color: transparent;  /* 모바일 반짝임 제거 */
}

/* 1차 선택 (Lift-up) — transform 기반으로 GPU 가속 */
.tile-hand.selected {
  transform:   translateY(-8px) scale(1.06);
  box-shadow:  var(--clay-shadow-hover);
  outline:     3px solid var(--tc-primary);
  outline-offset: 2px;
  z-index:     10;
}

/* 2차 확정 / 버리기 중 */
.tile-hand:active,
.tile-hand.discarding {
  transform:   var(--clay-press-transform);
  box-shadow:  0 2px 6px rgba(0,0,0,.12);
}

/* 포커스 접근성 (키보드 조작) */
.tile-hand:focus-visible {
  outline:        3px solid var(--tc-secondary);
  outline-offset: 3px;
}
```

---

### C. SP 원형 프로그레스 링 — 순수 CSS (conic-gradient)

React / shadcn Progress 컴포넌트의 진행 표시 패턴을 SVG 없이 CSS만으로 구현한다.

```css
/* 사용법: <div class="sp-ring" style="--sp: 72">...</div>  (--sp: 0~100) */
.sp-ring {
  --sp: 0;                               /* JS로 현재 SP 값 주입 */
  width:  var(--sp-ring-size);
  height: var(--sp-ring-size);
  border-radius: 50%;
  background:
    /* 위쪽 흰 원 (내부 사진 영역) */
    radial-gradient(
      circle at center,
      var(--surface-tint) calc(var(--sp-ring-size) / 2 - var(--sp-ring-thick) - 1px),
      transparent calc(var(--sp-ring-size) / 2 - var(--sp-ring-thick))
    ),
    /* SP 게이지 conic-gradient */
    conic-gradient(
      var(--sp-ring-color) calc(var(--sp) * 1%),
      var(--sp-ring-bg)    calc(var(--sp) * 1%)
    );
  transition: background 400ms ease;
}

/* 내 차례 — Breathing Glow 애니메이션 */
.sp-ring.my-turn {
  animation: breathing-glow 1.4s ease-in-out infinite;
}

@keyframes breathing-glow {
  0%, 100% { box-shadow: 0 0  8px 1px rgba(245,158,11,.35); }
  50%       { box-shadow: 0 0 20px 5px rgba(245,158,11,.65); }
}
```

**JS 연동**: SP 변경 시 `ringEl.style.setProperty('--sp', String(newSp))` 한 줄로 갱신.

---

### D. 반응형 손패 그리드 (CSS Grid 방식)

Tailwind의 `grid grid-cols-[auto-fill] min-w-[var]` 패턴을 CSS Grid로 번역한다.

```css
/* 손패 컨테이너 */
.hand-tiles {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(var(--tile-w, 44px), 1fr));
  gap: 4px;
  align-items: end;         /* 선택된 패가 위로 솟아도 아래 정렬 */
  padding-inline: 8px;
}

/* 뷰포트 별 타일 너비 조정 — 별도 breakpoint 없이 CSS 변수만 교체 */
@media (max-width: 480px)  { :root { --tile-w: 38px; } }
@media (min-width: 768px)  { :root { --tile-w: 52px; } }
@media (min-width: 1200px) { :root { --tile-w: 60px; } }
```

---

### E. 다크/라이트 테마 전환 — CSS `color-scheme` 연계

shadcn/ui의 dark-mode(`next-themes`, `data-theme` 토글) 패턴을 프로젝트 `data-theme` 방식으로 적용한다.

```css
/* 미디어 쿼리 fallback (OS 다크모드 감지) */
@media (prefers-color-scheme: dark) {
  :root:not([data-theme]) {
    --surface:    #1a4731;
    --on-surface: #f8fafc;
  }
}

/* 반투명 모달/드로어 글래스모피즘 */
.modal-glass {
  background:         var(--surface-tint);
  backdrop-filter:    var(--overlay-blur);
  -webkit-backdrop-filter: var(--overlay-blur);
  border:             1px solid rgba(255,255,255,.25);
  border-radius:      var(--clay-radius);
  box-shadow:         var(--clay-shadow);
}
```

**Quick Cheat-Sheet 패널**: `.modal-glass`에 `position: fixed; inset-block: 0; right: 0; width: min(340px, 90vw);`를 더하면 별도 JS 라이브러리 없이 슬라이드 패널을 구성할 수 있다.

---

### F. 구현 우선순위 요약

| 아이디어 | 대상 파일 | 구현 비용 | 효과 |
|---|---|:---:|---|
| **A. Clay 토큰 체계** | `style.css` `:root` 추가 | ⬛ 낮음 | 전체 디자인 일관성 토대 확립 |
| **B. 손패 타일 인터랙션** | `style.css` + `table.ts` 클래스 토글 | ⬛⬛ 보통 | 2-Step 타패 Phase 1 CSS 기반 |
| **C. SP 원형 링** | `style.css` + `hud3d.ts` DOM 추가 | ⬛⬛ 보통 | 프로필 디자인 Phase 3 CSS 기반 |
| **D. 반응형 손패 그리드** | `style.css` 그리드 교체 | ⬛ 낮음 | 모바일/태블릿/PC 패 크기 자동화 |
| **E. 테마 전환 연계** | `style.css` + `main.ts` 1줄 | ⬛ 낮음 | 로비↔대국 일관성(H4 휴리스틱 개선) |
