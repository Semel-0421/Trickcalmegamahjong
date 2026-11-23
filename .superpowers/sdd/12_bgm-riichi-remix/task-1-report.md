# Task 1 report: tooling and ignore rules
Builder: Claude Code (Codex/Cursor out of quota; user asked Claude to implement, 2026-11-22).
- ffmpeg 9.1 installed with `winget install Gyan.FFmpeg` (not on PATH in old shells; the script finds it under WinGet Packages).
- Python on this PC is 3.15 (no torch wheels), so `tools/audio/.venv` is a uv venv on Python 3.12. Install line is in `tools/audio/requirements.txt`. torch 2.15.0+cpu.
- Demucs `htdemucs`, cache in `tools/audio/models/` (TORCH_HOME). 10 s clip of Candyfloss split into bass/drums/other/vocals in 23 s on CPU.
- `.gitignore`: client/dev-assets/, tools/audio/out/, tools/audio/models/, tools/audio/.venv/.
