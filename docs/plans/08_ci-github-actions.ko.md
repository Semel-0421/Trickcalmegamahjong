# GitHub Actions CI — 계획 (한국어판)

원문: [08_ci-github-actions.md](08_ci-github-actions.md). **구현: Codex** (M6·3D 작업과 병렬, `.github/`, `tools/check.py`, `tools/build_wasm.py`, README CI 절만 수정).

**상태:** 완료 (`.superpowers/sdd/08_ci-github-actions/` task 1–2). 호스팅 CI 첫 실행은 원격 푸시 후.

**목표:** GitHub에 푸시하거나 PR을 열면 Linux와 Windows에서 `python tools/check.py`가 자동으로 돌아, 로컬에서 돌리지 않아도 빌드가 깨졌는지 보입니다.

- 작업 1: 검사 스크립트를 Linux에서도 동작하게 수정(단계 목록은 그대로) + 스크립트 단위 테스트
- 작업 2: 워크플로 파일(캐시, 버전 고정, 읽기 권한만, 비밀값·배포 없음) + README `## CI`
- 실제 GitHub 실행은 사용자가 푸시한 뒤 처음 일어납니다.
