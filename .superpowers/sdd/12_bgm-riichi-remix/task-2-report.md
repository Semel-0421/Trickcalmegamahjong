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
