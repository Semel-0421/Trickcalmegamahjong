# Task 4 report
Added tools/check.py (8 steps, [n/8] prefixes, stops at first failure with its exit code, prints OK) and README "개발 환경" section.
Failure check: temporarily added a badly formatted line to engine/src/lib.rs; check.py stopped at [1/8] with exit 1; file restored (git diff engine empty).
Clean run: python tools/check.py exits 0 and prints OK. Step 5 (npm ci) was skipped because node_modules is newer than package-lock.json.
