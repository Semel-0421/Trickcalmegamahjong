# Task 2 report: remix script
Builder: Claude Code.
- `tools/audio/remix_bgm.py`: ffmpeg tempo (atempo, no pitch change) → Demucs htdemucs stems, original drums -6 dB → EQ (base: +1.5 dB @250 Hz, -2 dB shelf @8 kHz; riichi: shelf only) → librosa beat grid, downbeat phase by low-band onset energy → synthesized rhythm layer (base: shaker 8ths + woodblock beats 2/4 at -18 dB; riichi: woodblock every beat at -20 dB) → bar-line loop with 30 ms crossfade → -16 LUFS, true peak ≤ -1 dBTP → Ogg Vorbis q5 + json.
- `--all` remixes the 7 tracks from ~/Downloads into git-ignored `client/dev-assets/bgm/` and writes `manifest.json`.
- Loop choice: first try (start = first downbeat, end = last downbeat) failed the seam check on 6 of 7 tracks (3.0–7.4 dB). Fixed by scoring start candidates (first 6 downbeats) × end candidates (downbeats in the last 30%), cost = peak-level dB difference + 10 × spectral distance of the 0.5 s on each side; loops ≥ 30 s.
- CPU time: about 25 min for all 7 (Demucs); reruns use cached stems in `tools/audio/out/stems`.

| id | preset | BPM | loop | LUFS | true peak dB | seam peak jump dB |
|---|---|---|---|---|---|---|
| candyfloss | base | 123.05 | 3.8777-57.6087 s | -16.0 | -1.0 | 1.03 |
| furry_forest | base | 117.45 | 0.5805-66.7109 s | -16.0 | -2.41 | 0.57 |
| riichi_alpha_omega | riichi | 83.35 | 16.2772-84.451 s | -16.0 | -4.21 | 1.11 |
| riichi_brave_new_world | riichi | 107.67 | 14.9072-74.2342 s | -16.0 | -4.45 | 0.17 |
| riichi_jwopaemteo | riichi | 129.2 | 0.5341-98.8938 s | -16.0 | -4.47 | 2.01 |
| riichi_time_paradox | riichi | 92.29 | 10.9598-57.0979 s | -16.0 | -4.47 | 1.6 |
| title | base | 112.35 | 7.8251-119.6756 s | -16.0 | -1.41 | 0.37 |

All seam jumps < 3 dB; all LUFS -16.0; all true peaks ≤ -1.0 dBTP.
- Note: some loops are shorter than the source (e.g. time_paradox 46 s, candyfloss 54 s) because the best-matching seam was earlier. Use `--loop-min` or edit end candidates if the user wants longer loops.
- Not verified: listening (user ear check). Riichi BPM for time_paradox (92) and alpha_omega (83) may be half-time detections; the woodblock then lands on every other beat.

## Revision 2 (2026-11-23): MusicGen-melody generation
User direction: shaker removed; lobby/table prompt "Chinese traditional instruments, Guzheng, Erhu, upbeat, lo-fi jazz, playful, game lobby BGM, mahjong"; riichi prompt "Fast-paced, intense, oriental electronic, Guzheng, Taiko drums, anime battle BGM, suspenseful, mahjong"; original mixed back at 5%; woodblock 5 dB lower (base -23, riichi -25 dB); per-track nuance words for a mahjong-arcade feel.
- Model: `facebook/musicgen-melody` (weights CC-BY-NC 4.0: fine for the dev build, re-check before any release). Conditioned on the source stems without drums; 30 s windows, 5 s equal-power crossfades; output mono 32 kHz, upsampled to 44.1 kHz stereo.
- Venv now has CUDA torch 2.14.1+cu126 (GTX 1070, sm_61) and transformers 5.24. Speed: about 26 s per audio second in fp32 (fp16 slower on Pascal). All 7 tracks: 15,300 s.
- Per-track prompt words come from `nuance()`: key/mode (Krumhansl), tempo, spectral centroid, energy swing, plus role words. The exact prompt per track is stored in its json.
- Bug found and fixed: the first 40 s trial lost its output because the gen cache folder was not created. Gen cache key now uses the source id, not stem bytes.

| id | key | loop | LUFS | true peak dB | seam jump dB |
|---|---|---|---|---|---|| candyfloss | D# major | 4.4582-72.4695 s | -16.0 | -3.56 | 0.34 |
| furry_forest | C minor | 11.1224-72.9571 s | -16.0 | -4.32 | 0.5 |
| riichi_alpha_omega | C# minor | 10.7741-97.3613 s | -16.0 | -1.45 | 0.82 |
| riichi_brave_new_world | C major | 10.4954-100.4495 s | -17.15 | -1.0 | 0.04 |
| riichi_jwopaemteo | C minor | 8.4288-103.5146 s | -16.0 | -2.63 | 0.42 |
| riichi_time_paradox | C minor | 2.3917-76.1382 s | -16.68 | -1.0 | 0.4 |
| title | C# minor | 5.6657-119.397 s | -16.0 | -3.96 | 1.47 |
All seams < 3 dB. brave_new_world (-17.15) and time_paradox (-16.68) end below -16 LUFS because the -1 dBTP ceiling won; about 1 dB quieter in game.
- Not verified: listening (user ear check).

## Revision 3 (2026-11-23): no woodblock, original 15%
User direction: remove the woodblock rhythm, raise the original to 15%, keep the prompts. The rhythm layer is now off by default (`block_beats=()`); `--orig-mix` default 0.15. Rebuilt from the cached MusicGen output (0 new windows, 113 s).

| id | loop | LUFS | true peak dB | seam jump dB |
|---|---|---|---|---|
| title | 4.95-118.63 s | -16.0 | -4.95 | 1.98 |
| furry_forest | 11.12-69.80 s | -16.0 | -4.09 | 1.50 |
| candyfloss | 4.85-66.76 s | -16.0 | -5.11 | 0.47 |
| riichi_jwopaemteo | 11.70-89.93 s | -16.0 | -2.91 | 1.43 |
| riichi_time_paradox | 6.18-73.75 s | -16.76 | -1.0 | 0.21 |
| riichi_brave_new_world | 4.20-96.20 s | -17.03 | -1.0 | 0.19 |
| riichi_alpha_omega | 10.77-97.36 s | -16.0 | -1.3 | 1.10 |

All seams < 3 dB. Not verified: listening.

## Revision 4 (2026-11-23): prompts v2, stereo large model, run on Colab T4
- Model `facebook/musicgen-stereo-melody-large` (3.3B, stereo), fp16 on T4; prompts v2 (instrumentation + mix-quality words); original 15%; no rhythm layer; Ogg q8.
- Fixed before the run: fp16 input conversion reused the window loop variable `k` (would have broken seeds and crossfades on T4).
- Run on the user's Colab (T4, Drive mode). Sources uploaded as 9 MB parts and checked by SHA-256 (all 7 ok). Results downloaded from Drive `trickcal_bgm/bgm`.
- Verified locally: all 7 files stereo 44.1 kHz (side/mid RMS 0.63-0.72, so real stereo), LUFS -16.0 (jwopaemteo -16.28), true peak <= -1.0 dBTP, seam jumps 0.20-1.51 dB.
- Loops: title 6.99-89.98, furry_forest 0.98-64.18, candyfloss 2.21-53.73, jwopaemteo 6.57-81.59, time_paradox 12.86-80.83, brave_new_world 12.79-97.80, alpha_omega 10.47-96.32 s.
- Previous mono set kept in tools/audio/out/bgm_backup_v3_mono (git-ignored).
- Not verified: listening.

## Revision 5 (2026-11-23): back to original-based arrangement
User verdict on revision 4 (MusicGen stereo large): all 7 rejected. Reasons: smeared audio, too far from the original, wrong mood, loose structure. Chosen direction: arrangement on the original audio.
- Command: `remix_bgm.py --all --no-gen --orig-drums-db 0` (Demucs stems remixed at unity, tempo base +6% / riichi +4%, EQ, bar-line loop, -16 LUFS, Ogg q8; no rhythm layer, no AI generation).
- All 7: stereo 44.1 kHz, LUFS -16.0, true peak -5.7 to -8.2 dBTP, seam jumps 0.12-1.53 dB.
- Revision 4 set backed up in tools/audio/out/bgm_backup_v4_stereo_gen (git-ignored).
- Not verified: listening.

## Revision 6 (2026-11-23): user's own finished tracks, mastering only
The user finished 7 BGM tracks (WAV). They replace the revision 5 set in `client/dev-assets/bgm/`; no tempo, pitch, EQ, stems, generation or rhythm layer.
- Script: `tools/audio/remix_bgm.py --master-only --src-dir <folder>` (new `master()` and `MASTER_FILES` filename-to-id table; without the flag behaviour is unchanged). Loop search reuses bar-line candidates and seam cost, with the end window widened from the last 30% to the last 50% and a small bonus for ends near the track end; the whole file is preferred if it loops cleanly (seam cost < 3). Then -16 LUFS, true peak <= -1 dBTP, Ogg q8, `<id>.json`, `manifest.json`.
- Previous set backed up in tools/audio/out/bgm_backup_v5_orig_arr (git-ignored). Old riichi files (jwopaemteo, time_paradox, brave_new_world, alpha_omega) removed from dev-assets after the backup.
- No change needed in `client/src/audio/bgm.ts`: ids title, furry_forest, candyfloss are kept; riichi ids come only from manifest.json.

| id | source | file s | loop s | LUFS | true peak dBTP | seam jump dB |
|---|---|---|---|---|---|---|
| title | Loby_Shibuya Tile Lounge | 118.9 | 9.24-109.06 | -16.0 | -3.87 | 0.58 |
| furry_forest | Gamemain_Forest Tile Swing | 242.7 | 8.71-237.01 | -16.0 | -3.65 | 1.34 |
| candyfloss | Gamemain_Candyfloss Parlour Swing | 260.0 | 7.62-251.89 | -16.0 | -2.94 | 1.38 |
| riichi_brave_tile_frontier | Riichi_Brave Tile Frontier | 206.4 | 9.26-204.03 | -16.0 | -3.85 | 0.11 |
| riichi_paradox_standoff | Riichi_Paradox Standoff | 182.9 | 0.00-173.80 | -16.0 | -4.14 | 0.67 |
| riichi_ignition | Riichi_Riichi Ignition | 105.3 | 4.32-101.77 | -16.0 | -4.24 | 0.20 |
| riichi_table_roar | Riichi_Table Roar | 205.0 | 10.38-194.54 | -16.0 | -3.66 | 0.40 |

All stereo 44.1 kHz; every seam jump < 3 dB on the first pick (no fallback needed).
Checks: manifest lists exactly 7 ids, each with .ogg and .json; `npx vitest run` 17 files / 127 tests pass; `npx tsc --noEmit` ok; `npx vite build` ok, dist has no .ogg/.wav and no `dev-bgm` / `dev-assets` string in dist/assets/*.js. Not verified: listening.
