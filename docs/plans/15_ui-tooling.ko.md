# UI 개선 도구 활용 계획

상태: 계획 (2026-11-24). 이 세션에서 쓸 수 있는 UI 관련 플러그인·스킬·도구의 장단점과, 작업 단계별로 무엇을 쓸지 정합니다. 구현은 서브에이전트(Sonnet/Haiku)가 맡고, Claude Code는 계획·검토를 맡는다는 원칙(AGENTS.md)은 그대로입니다.

## 1. 도구별 장단점

| 도구 | 잘하는 것 | 약한 점 / 주의 |
|---|---|---|
| **impeccable** `critique` | 휴리스틱 점수, 문제 목록, 우선순위(P1/P2). 테스트 플레이 기반 검토에 강함 | 판단이 주관적. 숫자 측정은 안 함. 토큰을 많이 씀 |
| impeccable `audit` | 접근성·성능·반응형 기술 점검 | 게임 연출(3D 캔버스) 내부는 못 봄 |
| impeccable `adapt` | 폰·태블릿 화면 대응 설계 | 실제 기기 성능은 모름 |
| impeccable `layout` / `typeset` / `colorize` / `animate` | 한 가지 측면을 깊게 개선 | 범위가 좁아 여러 번 돌려야 함 |
| impeccable `polish` / `harden` | 출시 전 마무리, 예외 상황 | 큰 구조 문제는 못 고침 |
| impeccable `shape` / `init` / `document` | 기획 단계 UX 정리, PRODUCT.md·DESIGN.md 작성 | 문서가 없으면 먼저 만들어야 함(이 프로젝트는 아직 없음) |
| impeccable `live` / `generate` | 브라우저에서 요소별 시안 여러 개 비교 | 사람이 직접 골라야 함. 개발 서버 필요 |
| impeccable 감지 훅 | UI 파일 수정 뒤 자동 경고(예: 빈 img src) | 오탐이 있음. 끄고 켤 수 있음 |
| **ui-ux-pro-max** | 가이드라인 119개·팔레트·글꼴 조합 데이터 검색, 기준표가 명확 | 일반 웹·앱 기준이라 게임 특유의 연출에는 맞지 않는 권고가 섞임 |
| ui-ux-pro-max `design-system` / `ui-styling` | 색·간격·글자 토큰 정리 | 기존 CSS가 크면 이관 비용 큼 |
| ui-ux-pro-max `brand` / `banner-design` | 홍보 이미지, 게시물 배너 | 원작 잘라낸 얼굴 금지·재해석만 ([08_에피드_회신_요약](../design/08_에피드_회신_요약.md), 플랜 17) |
| **Mobbin류 화면 검색 MCP** (`search_screens`, `search_flows`) | 실제 앱 화면 사례 검색(로비, 설정, 결과창) | 게임 화면 사례가 적음. 저작권상 참고만 |
| **UI 패턴 검색 MCP** (`search_ui_patterns`, `filter_by_app`) | 앱별 패턴·컴포넌트 비교 | 위와 같음 |
| **Figma MCP** | 시안 작성, 디자인 토큰, 코드↔디자인 연결 | Figma 파일이 없음. 지금 흐름(코드 우선)과 이중 작업이 됨 |
| **dataviz** | 결과창 점수표·통계 그래프 규칙 | 게임 화면 대부분과는 무관 |
| **artifact-design** | 검수 보고서·패치노트를 보기 좋은 페이지로 공유 | 게임 코드에는 쓰지 않음 |
| impeccable `asset-producer` 에이전트 | 승인된 시안에서 깨끗한 이미지 자산 추출 | 원작 그림 사용 금지 규칙 적용 |
| perfectpixel / Meshy / Blender MCP | 스프라이트·3D 모델 생성 | 비용(크레딧)·저작권 확인 필요. 현재 3D 자산은 Blender 스크립트로 충분 |
| superpowers `brainstorming` / `writing-plans` | 큰 변경 전에 방향과 계획을 확정 | 작은 수정에는 과함 |
| superpowers `test-driven-development` / `verification-before-completion` | 구현 서브에이전트가 테스트 먼저, 완료 전 검증 | 화면 미감은 테스트로 못 잡음 |
| `code-review` / `simplify` / feature-dev `code-reviewer` | 병합 전 버그·중복 검토 | 화면 디자인은 안 봄 |
| **tools/phone-smoke** (자체) | 기기 5종 숫자 측정: 버튼 44px, 손패 크기, 겹침, 세로 안내, fps | 이 PC는 소프트웨어 렌더링이라 fps는 참고용. 안전 영역은 가정값 |
| `npm run check:no-scroll` (자체) | 화면 잘림·스크롤 검사 | 무페이싱 봇 기준 스탠딩은 [release-validation.ko.md](../../.superpowers/sdd/integration-nov26/release-validation.ko.md). 예전 14건 기록은 쓰지 않는다 |
| Playwright / 앱 내 브라우저 | 캡처, 프레임 단위 연출 확인 | 사람 눈 판단은 별도로 필요 |

## 2. 단계별 활용 계획

| 단계 | 목적 | 쓰는 도구 | 결과물 |
|---|---|---|---|
| 0. 기준 문서 | 제품·디자인 기준을 한 번 정리 | impeccable `init` → `document` (현재 코드에서 DESIGN.md 추출) | `PRODUCT.md`, `DESIGN.md` (한 번만) |
| 1. 문제 찾기 | 무엇이 불편한지 | impeccable `critique`(테스트 플레이) + phone-smoke 기준선 + 사용자 피드백 | 우선순위 목록 `docs/feedback/` |
| 2. 참고 사례 | 비슷한 화면 해결법 | Mobbin류·UI 패턴 MCP, 작혼·천봉·이능마작 분석 문서(`docs/design/11_이능마작분석.md`) | 참고 화면 목록(배치만 참고, 그림 복제 금지) |
| 3. 방향 정하기 | 큰 변경의 방향 | superpowers `brainstorming` → impeccable `shape`, 필요하면 `live`/`generate` 시안 비교 | 승인된 방향 문서 + 통과 기준(숫자) |
| 4. 디자인 규칙 | 색·글자·간격 일관성 | ui-ux-pro-max `design-system` 또는 impeccable `extract`(기존 CSS에서 토큰 뽑기) | CSS 변수 정리 |
| 5. 구현 | 코드 변경 | 서브에이전트 + superpowers TDD, impeccable 하위 명령(`layout`·`typeset`·`animate`·`adapt`)을 작업 성격에 맞게 하나씩 | 브랜치, 테스트 |
| 6. 자동 검증 | 숫자 기준 통과 | phone-smoke(기기 5종, 세로·가로), `check:no-scroll`, vitest/typecheck/build, `tools/check.py` | 보고서의 전후 비교표 |
| 7. 사람 눈 검수 | 미감·연출 | Playwright 캡처(PC·폰 가로), impeccable `audit`(접근성) → `critique` 재점수 | 캡처 + 점수 변화 |
| 8. 마무리 | 출시 전 | impeccable `polish`·`harden`·`clarify`, `code-review` | 병합 → GitHub → main PR(자동 배포) |
| 9. 공유 | 알파 테스터 안내 | 패치노트 템플릿(`docs/patchnotes/template-upcoming.md`), 필요하면 artifact 페이지 | 게시물 |

## 3. 운영 원칙
- 작은 버그 수정은 5→6→8만. 화면 구조를 바꾸는 작업만 0~9 전체.
- 모든 지시에는 **숫자로 된 통과 기준**을 넣는다(44px, 36×50px, 겹침 0, 글자 12px 등). 눈으로만 판단하지 않는다.
- 같은 파일을 고치는 작업은 동시에 맡기지 않는다(`ui/table.ts`, `ui/hud3d.ts`, `scene/panel.ts`, `style.css`).
- impeccable `critique`·`live`는 토큰이 많이 들어 큰 변경 전후에만 쓴다.
- 원작 그림·폰트·음원 규칙은 [08_에피드_회신_요약](../design/08_에피드_회신_요약.md)을 따른다. 편곡 BGM의 허용 범위·청취·인게임 크레딧은 아직 확정되지 않았다.

## 4. 바로 적용할 순서 (다음 작업)
1. 단계 0: `impeccable init` + `document`로 PRODUCT.md·DESIGN.md 작성 (Haiku/Sonnet 서브에이전트, 1회).
2. M8 A2 능력 카드 화면 + "참가 사도와 능력" 닫기 버그: 단계 3(방향, `shape`) → 5 → 6 → 7.
3. `check:no-scroll` 스탠딩은 무페이싱 봇(`TRICKCAL_BOT_MS=0`)으로 확인했다. 남은 화면 작업은 휴대폰 HUD·성능(Codex)이다.
4. 다음 큰 정리 시점에 `critique` 재점수(지난 22/40 대비).
