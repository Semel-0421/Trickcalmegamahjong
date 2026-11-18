# Task 2 - GitHub Actions workflow

- Added the Check workflow for pushes, pull requests, and manual dispatch. Each OS has a 45-minute timeout. A failing matrix job leaves the other OS running, and newer runs cancel superseded runs for the same ref.
- The workflow installs the repository Rust toolchain and wasm32 target, uses Node 24 and Python 3, and caches Cargo, npm, and the wasm-bindgen CLI. The binary cache is keyed by OS, architecture, and the exact version read from the manifest. A missing or malformed pin fails explicitly.
- Verified all action references against upstream Git tags and pinned their full commit SHAs. The workflow uses read-only repository permissions.
- actionlint 1.7.12 passed. The PowerShell version extraction returned 0.2.130, matching the installed CLI.
- The Python unittest suite passed. The full Windows run of python tools/check.py finished with OK before the commit. Windows emitted non-blocking jsdom canvas and Vite bundle-size warnings.
- Added the Korean CI section to README.md. The first hosted run will occur after the user pushes. The hosted OS matrix and cache behavior remain unverified.
