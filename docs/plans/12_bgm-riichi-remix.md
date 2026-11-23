# BGM Riichi-Mahjong Remix (dev build only)
- Builder: Codex
- Model / effort: Codex default, medium
- Branch: bgm-riichi-remix
- May touch: `tools/audio/**` (new), `client/src/audio/**` (new), one marked section in `client/src/main.ts` (or the client entry file), `client/vite.config.*` (dev-only static path, if needed), `.gitignore`
- Must not touch: `engine/**`, `bot/**`, `server/**`, `protocol/**`, `client/src/scene/**`, `client/src/overlay/**`, `asset-work/**`, `client/public/**`
- Design refs: none yet (this plan is the spec)

**Goal:** Two source tracks are remixed into a riichi-mahjong game style and, in the developer build only, one of them loops as background music from game start until riichi. The audio module is built so a volume control can be added later without rework.

## Source tracks and rights

| Source (user's Downloads) | Length | Tags |
|---|---|---|
| `C:\Users\Administrator\Downloads\30. Elias Candyfloss.flac` | 77.3 s | Warak, *Trickcal Revive Soundtrack Collection* (2024), 44.1 kHz / 16 bit |
| `C:\Users\Administrator\Downloads\31. Furry Forest.flac` | 80.7 s | same album |

Main screen track: `01. Trickal Main Title.flac` [title], 135.1 s, same album.

Riichi tracks (same album, Warak, 44.1 kHz / 16 bit), output ids in brackets:
| `39. Winner's Jwopaemteo.flac` [riichi_jwopaemteo] | 110.2 s |
| `43. The Time Paradox.flac` [riichi_time_paradox] | 85.3 s |
| `44. Brave New World.flac` [riichi_brave_new_world] | 109.7 s |
| `45. Alpha And Omega.flac` [riichi_alpha_omega] | 119.0 s |

These are official tracks owned by others. Until Epid Games gives written permission (see `docs/plans/10_epid-inquiry.ko.md`):
- No source or remixed audio file is committed to git, uploaded, or placed in `client/public/` (it ships in builds).
- Audio files live only in the git-ignored folder `client/dev-assets/bgm/`, and the client loads them only when `import.meta.env.DEV` is true. A production build must contain no BGM file and no BGM request.

## Global Constraints

- Remix tooling is a script, rerunnable from the sources: `python tools/audio/remix_bgm.py --src <flac> --out client/dev-assets/bgm/<id>.ogg`. No hand-edited outputs.
- ffmpeg is not installed on this PC: Task 1 installs it (`winget install Gyan.FFmpeg`) and the script checks for it with a clear error. Python audio libs go in `tools/audio/requirements.txt`.
- Style target is a genre feel (light, bouncy table-game lounge: steady mid tempo, soft percussion, wooden clicks). Do not imitate any specific mahjong game's music.
- One commit per task, report at `.superpowers/sdd/12_bgm-riichi-remix/task-N-report.md`.

## Tasks

### Task 1: Tooling and ignore rules
- Add `client/dev-assets/`, `tools/audio/out/`, `tools/audio/models/`, `tools/audio/.venv/` to `.gitignore`; verify with `git check-ignore`.
- Install ffmpeg; `tools/audio/requirements.txt` (numpy, soundfile, pyloudnorm or ffmpeg `loudnorm`, librosa for beat tracking).
- Local model (user request 2026-11-22): install **Demucs** (Meta, open source; `pip install demucs` into `tools/audio/.venv`, model `htdemucs` downloaded by Demucs itself from its official source) for stem separation. Model cache goes under `tools/audio/models/` (git-ignored). No other model downloads without asking the Planner.
- Done when: `python tools/audio/remix_bgm.py --help` runs, ffmpeg is found, and `demucs` separates a 10 s clip into drums/bass/other/vocals.

### Task 2: Remix script
Steps applied in order, every value a CLI flag with the default below:
1. Decode FLAC, detect BPM and beat grid (librosa). Write them to the report.
2. Tempo +6% without pitch change (ffmpeg `atempo`), optional `--pitch` semitones (default 0).
3. Tone: gentle high-shelf cut above 8 kHz (-2 dB) and low-mid warmth (+1.5 dB around 250 Hz) for a "lounge" feel.
3b. Stems (Demucs): split into drums / bass / other / vocals; lower the original drums by `--orig-drums-db` (default -6 dB) so the new rhythm layer leads; remix the stems back. Stems are cached in `tools/audio/out/` (git-ignored).
4. Rhythm layer, synthesized (no sampled audio from other games): soft shaker on 8ths, woodblock/"tile click" on beats 2 and 4, mixed at -18 dB relative to the music; follows the detected beat grid after the tempo change.
5. Loop: pick a loop start/end on bar lines (default: first downbeat after the intro → last full bar), 30 ms crossfade at the seam. Write `loopStart`/`loopEnd` seconds into `<id>.json` next to the audio.
6. Loudness normalize to -16 LUFS integrated, true peak ≤ -1 dBTP; export Ogg Vorbis q5.
- Outputs: title `title` (default preset, same as base tracks); base `candyfloss`, `furry_forest`; riichi `riichi_jwopaemteo`, `riichi_time_paradox`, `riichi_brave_new_world`, `riichi_alpha_omega` (each `.ogg|json` in `client/dev-assets/bgm/`), plus `client/dev-assets/bgm/manifest.json` listing `{ title: "title", base: [...], riichi: [...] }`.
- Riichi tracks use a tenser preset (`--preset riichi`): tempo +4%, no shaker, woodblock on every beat at -20 dB, no warmth boost.
- Done when: both outputs exist, the report lists BPM, loop points and measured LUFS, and a seam check (last 0.5 s + first 0.5 s of the loop) shows no click (peak jump < 3 dB). The user ear-checks; feedback goes back to flag defaults, not hand edits.

### Task 3: Client BGM module (dev only)
- `client/src/audio/bgm.ts`: Web Audio. `AudioContext` → per-track `AudioBufferSourceNode` (`loop = true`, `loopStart/loopEnd` from the json) → track gain → **master gain** → destination. Expose `start(trackId)`, `stop(fadeMs)`, `setMasterVolume(0..1)` (already wired to the master gain, so the later volume UI only calls it), `onRiichi()`.
- Main screen (decided 2026-11-22): on page load (lobby / main screen, `client/src/ui/lobby.ts`) the `title` track loops. Browsers block sound before a user gesture, so `start("title")` is called on load and, if the context is suspended, it resumes on the first click or key press anywhere. Leaving to a game crossfades 1.5 s to the base track; returning to the lobby (game end, leave room) crossfades back to `title`. Wire this in the same marked entry section, not inside `lobby.ts` logic.
- Base track by round wind (decided 2026-11-22), read from `PlayerView.round[0]` (wind tile): East rounds → `furry_forest`, South rounds → `candyfloss`. Any other wind (West extension) → `candyfloss`. The mapping is one table in `bgm.ts` so it can be swapped. When the wind changes at a hand start, crossfade 1.5 s to the new base track; within the same wind the base track keeps looping across hands (no restart).
- Start on the first game-start event after a user gesture (browser autoplay rule); if the context is suspended, resume on the next click.
- Riichi (decided 2026-11-22): until the first `RiichiAccepted` in a hand (any seat) the base track loops. On every `RiichiAccepted` by any seat, `onRiichi()` picks a random riichi track from the manifest and starts it from the beginning, looping:
  - first riichi of the hand: crossfade 1.5 s from the base track;
  - a later riichi while a riichi track plays: stop the current riichi track (0.3 s fade) and start a newly picked one from the start. Pick from the other three when possible, so the change is audible.
  - Next hand start: back to a base track. Missing riichi files: log once in dev, keep the current track.
- Tests add: second riichi restarts with a different track; first riichi crossfades from base; hand start returns to base.
- Load only under `import.meta.env.DEV`; in production `bgm.ts` exports no-op functions and nothing under `dev-assets` is bundled. Serve the folder in dev via Vite (`server.fs.allow` / a dev middleware), not `publicDir`.
- Tests (vitest): loop points read from json; `setMasterVolume` clamps to 0..1; production mode makes no fetch.
- Wiring: one clearly marked section in the client entry that calls `start` on game start and `onRiichi` on `RiichiAccepted`.
- Done when: tests pass; `npm run build` output contains no `.ogg` and no `dev-assets` string; in `npm run dev` a game starts with music that loops seamlessly.

## Later (separate plan, after more tracks are edited)
- Volume control UI (BGM slider + mute, saved per viewer) calling `setMasterVolume`; possibly separate SFX volume.
- More tracks through the same script.

## Open questions for the user
1. (Answered 2026-11-22) Separate tense tracks: four, random; any seat's riichi; a later riichi restarts with a new pick.
2. (Answered 2026-11-22) Base track by round wind. East = Furry Forest, South = Candyfloss (confirmed by the user).

## 결정 메모 (2026-11-24, 한국어)
사용자 결정(비공개 알파 한정, 라이선스 위험 감수): Cloudflare 터널의 알파 테스터에게도 개발 버전의 리믹스 BGM을 제공합니다. 터널 모드에서도 `/dev-bgm/...` 미들웨어가 켜지며, 원본 폴더 직접 접근은 막습니다. 운영 빌드에는 계속 포함하지 않습니다. 자세한 내용은 `docs/auto-deploy.md` 참고.
