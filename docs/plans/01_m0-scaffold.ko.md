# M0 저장소 기본 구성 — 세부 계획 (한국어판)

**상태:** 완료 (`.superpowers/sdd/01_m0-scaffold/`).

원문: [01_m0-scaffold.md](01_m0-scaffold.md). 구현은 Codex가 작업 하나당 커밋 하나로 진행하고, `.superpowers/sdd/01_m0-scaffold/task-N-report.md`에 보고합니다.

**목표:** Rust 작업 공간과 TypeScript 웹 앱이 빌드되고, 명령 하나로 모든 테스트가 돌아가는 상태.

**구조:** Cargo 작업 공간에 `engine`(순수 규칙 라이브러리, 지금은 비어 있음)과 `engine-wasm`(wasm-bindgen 래퍼)을 둡니다. `client/`는 Vite + TypeScript 앱으로, wasm 빌드를 불러 엔진 버전과 비공식 팬게임 고지를 보여줍니다. `tools/check.py`가 모든 검사를 순서대로 실행합니다. `server/`, `bot/`, `sim/`은 M2·M3에서 만듭니다.

**기술:** Rust 1.99.1 (edition 2024), wasm-bindgen과 wasm-bindgen-cli(정확히 같은 버전), Node 24 + npm, Vite, TypeScript(strict), Vitest, 스크립트는 Python 3.

## 전체 제약

- 코드·식별자·커밋은 영어, 화면 문구는 한국어.
- 경로 지정 커밋만. 빌드 결과물·5MB 넘는 파일 금지.
- 원작 에셋 금지. 화면에 비공식 팬게임 고지 표시.
- `engine`은 입출력·스레드·시계 사용 금지(결정적 라이브러리), `unsafe` 금지.
- wasm 빌드 결과(`client/src/wasm/`)는 커밋하지 않음.
- 현재 이 컴퓨터: rustc 1.99.1, Node 24.20, npm 11.19, Python 3.15. **wasm32 타깃과 wasm-bindgen-cli는 아직 설치 안 됨.**

## 검토 중점

1. Windows에서 새로 클론한 뒤 README의 설치만 하면 `python tools/check.py`가 돌아가야 함.
2. wasm-bindgen 크레이트와 CLI 버전이 다르면 알아보기 힘든 오류가 남 → 둘 다 같은 버전으로 고정, 다르면 설치 명령을 알려주는 메시지 출력.
3. wasm을 빌드하기 전에 `npm test`를 돌리면 `python tools/build_wasm.py`를 실행하라는 메시지로 실패해야 함.
4. 줄바꿈: `.gitattributes`(`* text=auto eol=lf`)로 Windows에서도 rustfmt 검사 통과.
5. check.py는 첫 실패에서 멈추고 0이 아닌 코드로 종료.

## 작업

### 작업 1: 기존 문서 첫 커밋 + Rust 작업 공간과 `engine`
- 기존 파일(`.gitignore AGENTS.md CLAUDE.md README.md data docs tools`)을 `docs: initial design documents`로 커밋.
- `rust-toolchain.toml`(1.99.1, rustfmt·clippy, wasm32 타깃), 작업 공간 `Cargo.toml`(resolver 3, edition 2024, 버전 0.1.0), `.gitattributes`, `.gitignore`에 `client/src/wasm/` 추가.
- `engine::version() -> &'static str`가 `"0.1.0"`을 돌려주는지 테스트 먼저 → 구현 → fmt·clippy·test 통과 → 커밋.

### 작업 2: `engine-wasm`과 wasm 빌드 스크립트
- `engine-wasm`에 `#[wasm_bindgen] engine_version() -> String` (엔진 버전과 같은지 네이티브 테스트).
- wasm-bindgen은 구현 시점 최신 버전을 `=X.Y.Z`로 고정하고 보고서에 기록.
- `tools/build_wasm.py`: CLI 버전 확인(다르면 설치 명령 출력 후 종료) → wasm32 릴리스 빌드 → `wasm-bindgen --target web --out-dir client/src/wasm`. 어느 폴더에서 실행해도 동작.
- CLI 설치 후 빌드해 `client/src/wasm/engine_wasm.js` 생성 확인 → 커밋.

### 작업 3: 웹 클라이언트
- Vite(프레임워크 없음) + TypeScript strict + Vitest. `package-lock.json` 커밋.
- 테스트 먼저:
  - `FAN_NOTICE` 문구가 정확히 `비공식 팬게임입니다. 트릭컬 리바이브와 관련 권리는 에피드게임즈에 있습니다. 이 게임은 무료이며 상업적으로 이용하지 않습니다.`
  - wasm을 불러 `engine_version()`이 `"0.1.0"` (wasm이 없으면 빌드 명령을 알려주며 실패).
- 화면: 제목 `트릭컬 판타지 마작 대전`, `엔진 버전 0.1.0`, 하단에 고지 → 테스트·빌드 통과, 개발 서버 화면 확인 → 커밋.

### 작업 4: 한 번에 검사하는 스크립트와 README
- `python tools/check.py`: fmt → clippy → cargo test → wasm 빌드 → npm ci → typecheck → npm test → npm build. 단계마다 `[n/8]` 출력, 첫 실패에서 멈춤, 끝나면 `OK`.
- 일부러 포맷을 깨서 1단계에서 멈추는지 확인 후 되돌림.
- README에 `## 개발 환경` 절(설치할 것, 실행 명령) 추가 → 커밋.

## 완료 기준

깨끗하게 클론한 저장소에서 `python tools/check.py`가 `OK`를 출력.
