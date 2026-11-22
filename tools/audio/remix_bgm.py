"""Riichi-mahjong style remix of BGM tracks (dev build only).

Spec: docs/plans/12_bgm-riichi-remix.md, Task 2.
Run with the venv in tools/audio/.venv (see requirements.txt):

    tools/audio/.venv/Scripts/python tools/audio/remix_bgm.py --src <flac> --out client/dev-assets/bgm/<id>.ogg
    tools/audio/.venv/Scripts/python tools/audio/remix_bgm.py --all      # every track in TRACKS + manifest.json

Outputs never go to git: client/dev-assets/ and tools/audio/out/ are git-ignored.
"""
from __future__ import annotations

import argparse
import hashlib
import json
import os
import shutil
import subprocess
import sys
from dataclasses import dataclass
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
OUT_CACHE = ROOT / "tools" / "audio" / "out"
MODELS = ROOT / "tools" / "audio" / "models"
BGM_DIR = ROOT / "client" / "dev-assets" / "bgm"
DOWNLOADS = Path.home() / "Downloads"
SR = 44100

# id -> (source file name in Downloads, preset, role)
TRACKS = {
    "title": ("01. Trickal Main Title.flac", "base", "title"),
    "furry_forest": ("31. Furry Forest.flac", "base", "base"),
    "candyfloss": ("30. Elias Candyfloss.flac", "base", "base"),
    "riichi_jwopaemteo": ("39. Winner's Jwopaemteo.flac", "riichi", "riichi"),
    "riichi_time_paradox": ("43. The Time Paradox.flac", "riichi", "riichi"),
    "riichi_brave_new_world": ("44. Brave New World.flac", "riichi", "riichi"),
    "riichi_alpha_omega": ("45. Alpha And Omega.flac", "riichi", "riichi"),
}


@dataclass
class Preset:
    tempo: float  # 1.06 = +6%
    shaker: bool  # soft shaker on 8ths
    block_beats: tuple[int, ...]  # beats in the bar (0..3) that get a woodblock click
    rhythm_db: float  # rhythm layer RMS relative to the music RMS
    warmth_db: float  # peaking EQ around 250 Hz
    air_db: float  # high shelf above 8 kHz


PRESETS = {
    "base": Preset(tempo=1.06, shaker=True, block_beats=(1, 3), rhythm_db=-18.0, warmth_db=1.5, air_db=-2.0),
    "riichi": Preset(tempo=1.04, shaker=False, block_beats=(0, 1, 2, 3), rhythm_db=-20.0, warmth_db=0.0, air_db=-2.0),
}


def find_ffmpeg() -> str:
    exe = shutil.which("ffmpeg")
    if exe:
        return exe
    pkgs = Path(os.environ.get("LOCALAPPDATA", "")) / "Microsoft" / "WinGet" / "Packages"
    for p in pkgs.glob("Gyan.FFmpeg*/**/bin/ffmpeg.exe"):
        return str(p)
    sys.exit("ffmpeg not found. Install it: winget install Gyan.FFmpeg")


def run(cmd: list[str]) -> None:
    subprocess.run(cmd, check=True)


def decode_tempo(ffmpeg: str, src: Path, tempo: float, pitch: float, dst: Path) -> None:
    """Decode to 44.1 kHz stereo wav, tempo change without pitch change, optional pitch shift."""
    filters = []
    if pitch:
        ratio = 2 ** (pitch / 12)
        filters += [f"asetrate={SR * ratio:.3f}", f"aresample={SR}", f"atempo={1 / ratio:.6f}"]
    if tempo != 1.0:
        filters.append(f"atempo={tempo:.6f}")
    af = ["-af", ",".join(filters)] if filters else []
    run([ffmpeg, "-v", "error", "-y", "-i", str(src), *af, "-ar", str(SR), "-ac", "2", "-c:a", "pcm_f32le", str(dst)])


def separate(wav: Path, cache: Path):
    """Demucs htdemucs stems, cached per input hash."""
    import soundfile as sf

    stem_dir = cache / "htdemucs" / wav.stem
    names = ["drums", "bass", "other", "vocals"]
    if not all((stem_dir / f"{n}.wav").exists() for n in names):
        env = dict(os.environ, TORCH_HOME=str(MODELS))
        run_env = [sys.executable, "-m", "demucs", "-n", "htdemucs", "-o", str(cache), str(wav)]
        subprocess.run(run_env, check=True, env=env)
    return {n: sf.read(stem_dir / f"{n}.wav", dtype="float32", always_2d=True)[0] for n in names}


def biquad(kind: str, f0: float, gain_db: float, q: float = 0.707):
    """RBJ cookbook peaking / high-shelf coefficients (b, a)."""
    import numpy as np

    A = 10 ** (gain_db / 40)
    w0 = 2 * np.pi * f0 / SR
    alpha = np.sin(w0) / (2 * q)
    c = np.cos(w0)
    if kind == "peak":
        b = [1 + alpha * A, -2 * c, 1 - alpha * A]
        a = [1 + alpha / A, -2 * c, 1 - alpha / A]
    else:  # high shelf
        s = 2 * np.sqrt(A) * alpha
        b = [A * ((A + 1) + (A - 1) * c + s), -2 * A * ((A - 1) + (A + 1) * c), A * ((A + 1) + (A - 1) * c - s)]
        a = [(A + 1) - (A - 1) * c + s, 2 * ((A - 1) - (A + 1) * c), (A + 1) - (A - 1) * c - s]
    return np.array(b) / a[0], np.array(a) / a[0]


def eq(x, p: Preset):
    from scipy.signal import lfilter

    if p.warmth_db:
        b, a = biquad("peak", 250, p.warmth_db, q=0.9)
        x = lfilter(b, a, x, axis=0)
    if p.air_db:
        b, a = biquad("shelf", 8000, p.air_db)
        x = lfilter(b, a, x, axis=0)
    return x.astype("float32")


def beat_grid(x):
    """Beat times (s), bpm, and the index of the first downbeat (4/4 assumed)."""
    import librosa
    import numpy as np

    mono = librosa.resample(x.mean(axis=1), orig_sr=SR, target_sr=22050)
    tempo, frames = librosa.beat.beat_track(y=mono, sr=22050, units="frames")
    beats = librosa.frames_to_time(frames, sr=22050)
    # downbeat phase: the phase whose beats carry the most low-frequency onset energy
    onset = librosa.onset.onset_strength(y=mono, sr=22050, fmax=200)
    strength = onset[np.minimum(frames, len(onset) - 1)]
    phase = int(np.argmax([strength[i::4].mean() if len(strength[i::4]) else 0 for i in range(4)]))
    return beats, float(np.atleast_1d(tempo)[0]), phase


def synth_hits(n: int, beats, phase: int, p: Preset):
    """Rhythm layer, all synthesized: shaker (filtered noise) and woodblock 'tile click'."""
    import numpy as np
    from scipy.signal import butter, lfilter

    rng = np.random.default_rng(7)
    layer = np.zeros(n, dtype="float32")

    def place(t: float, hit):
        i = int(t * SR)
        if 0 <= i < n:
            m = min(len(hit), n - i)
            layer[i : i + m] += hit[:m]

    sl = int(0.045 * SR)
    env = np.exp(-np.linspace(0, 6, sl))
    bh, ah = butter(2, 6000 / (SR / 2), "high")
    bl = int(0.07 * SR)
    t = np.arange(bl) / SR
    block = (np.sin(2 * np.pi * 1250 * t) + 0.4 * np.sin(2 * np.pi * 2730 * t)) * np.exp(-t * 70)
    block[:40] += np.linspace(0.8, 0, 40)  # the click of the tile
    for k, b in enumerate(beats):
        pos = (k - phase) % 4
        if pos in p.block_beats:
            place(b, block * 1.0)
        if p.shaker:
            nxt = beats[k + 1] if k + 1 < len(beats) else b + (b - beats[k - 1])
            for tt in (b, (b + nxt) / 2):
                noise = lfilter(bh, ah, rng.standard_normal(sl)) * env
                place(tt, noise * (0.55 if tt == b else 0.4))
    return layer


def rms(x) -> float:
    import numpy as np

    return float(np.sqrt(np.mean(np.square(x)) + 1e-12))


def true_peak_db(x) -> float:
    import numpy as np
    from scipy.signal import resample_poly

    up = resample_poly(x, 4, 1, axis=0)
    return float(20 * np.log10(np.max(np.abs(up)) + 1e-12))


def remix(src: Path, out: Path, preset_name: str, args) -> dict:
    import numpy as np
    import pyloudnorm as pyln
    import soundfile as sf

    p = PRESETS[preset_name]
    tempo = args.tempo if args.tempo is not None else p.tempo
    ffmpeg = find_ffmpeg()
    OUT_CACHE.mkdir(parents=True, exist_ok=True)
    key = hashlib.sha1(f"{src.name}|{src.stat().st_size}|{tempo}|{args.pitch}".encode()).hexdigest()[:10]
    wav = OUT_CACHE / f"{out.stem}_{key}.wav"
    if not wav.exists():
        decode_tempo(ffmpeg, src, tempo, args.pitch, wav)

    if args.no_stems:
        x, _ = sf.read(wav, dtype="float32", always_2d=True)
    else:
        stems = separate(wav, OUT_CACHE / "stems")
        g = 10 ** (args.orig_drums_db / 20)
        x = stems["drums"] * g + stems["bass"] + stems["other"] + stems["vocals"]

    x = eq(x, p)
    beats, bpm, phase = beat_grid(x)
    rhythm_db = args.rhythm_db if args.rhythm_db is not None else p.rhythm_db
    layer = synth_hits(len(x), beats, phase, p)
    layer *= rms(x) * 10 ** (rhythm_db / 20) / max(rms(layer), 1e-9)
    x = x + layer[:, None]

    # loop on bar lines: try the first few downbeats at/after --loop-min as start and the downbeats in the
    # last 30% as end; keep the pair whose 0.5 s around the seam matches best (level + spectrum).
    downs = beats[phase::4]
    h = int(0.5 * SR)
    starts = [d for d in downs if d >= args.loop_min][:6] or [0.0]
    ends = [d for d in downs if d >= downs[-1] * 0.7]

    def seam_cost(st: float, en: float) -> float:
        si, ei = int(st * SR), int(en * SR)
        if ei - h < 0 or si + h > len(x):
            return 1e9
        a, b = x[ei - h : ei].mean(axis=1), x[si : si + h].mean(axis=1)
        lvl = abs(20 * np.log10(np.max(np.abs(a)) / max(np.max(np.abs(b)), 1e-9)))
        fa, fb = np.abs(np.fft.rfft(a)), np.abs(np.fft.rfft(b))
        spec = 1 - float(fa @ fb / (np.linalg.norm(fa) * np.linalg.norm(fb) + 1e-9))
        return lvl + 10 * spec

    pairs = [(seam_cost(st, en), st, en) for st in starts for en in ends if en - st >= 30]
    if pairs:
        _, loop_start, loop_end = min(pairs)
        loop_start, loop_end = float(loop_start), float(loop_end)
    else:  # too short for a bar loop: loop the whole file
        loop_start, loop_end = 0.0, len(x) / SR
    s, e = int(loop_start * SR), int(loop_end * SR)
    fade = int(args.xfade_ms / 1000 * SR)
    x = x[:e].copy()
    if s >= fade:
        f = np.linspace(0, 1, fade, dtype="float32")[:, None]
        x[e - fade : e] = x[e - fade : e] * (1 - f) + x[s - fade : s] * f

    meter = pyln.Meter(SR)
    x = pyln.normalize.loudness(x, meter.integrated_loudness(x), args.lufs).astype("float32")
    tp = true_peak_db(x)
    if tp > -1.0:
        x *= 10 ** ((-1.0 - tp) / 20)
    lufs = float(meter.integrated_loudness(x))
    tp = true_peak_db(x)

    # seam check: level of the last 0.5 s before loopEnd vs the first 0.5 s after loopStart
    h = int(0.5 * SR)
    a, b = x[e - h : e], x[s : s + h]
    seam_jump_db = abs(20 * np.log10(np.max(np.abs(a)) / max(np.max(np.abs(b)), 1e-9)))
    sample_jump = float(np.max(np.abs(x[e - 1] - x[s])))

    out.parent.mkdir(parents=True, exist_ok=True)
    tmp = OUT_CACHE / f"{out.stem}_final.wav"
    sf.write(tmp, x, SR, subtype="FLOAT")
    run([ffmpeg, "-v", "error", "-y", "-i", str(tmp), "-c:a", "libvorbis", "-q:a", "5", str(out)])
    info = {
        "id": out.stem,
        "source": src.name,
        "preset": preset_name,
        "tempo": tempo,
        "bpm": round(bpm, 2),
        "loopStart": round(loop_start, 4),
        "loopEnd": round(loop_end, 4),
        "lufs": round(lufs, 2),
        "truePeakDb": round(tp, 2),
        "seamPeakJumpDb": round(float(seam_jump_db), 2),
        "seamSampleJump": round(sample_jump, 4),
    }
    out.with_suffix(".json").write_text(json.dumps(info, indent=2), encoding="utf-8")
    return info


def main() -> None:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--src", type=Path, help="source audio (flac)")
    ap.add_argument("--out", type=Path, help="output .ogg; a .json with loop points is written next to it")
    ap.add_argument("--preset", choices=sorted(PRESETS), default="base")
    ap.add_argument("--all", action="store_true", help="remix every track in TRACKS from ~/Downloads and write manifest.json")
    ap.add_argument("--tempo", type=float, help="tempo ratio (default: preset; base 1.06, riichi 1.04)")
    ap.add_argument("--pitch", type=float, default=0.0, help="pitch shift in semitones")
    ap.add_argument("--orig-drums-db", type=float, default=-6.0, help="gain of the original drum stem")
    ap.add_argument("--rhythm-db", type=float, help="rhythm layer RMS vs music (default: preset)")
    ap.add_argument("--no-stems", action="store_true", help="skip Demucs separation")
    ap.add_argument("--loop-min", type=float, default=0.0, help="earliest loop start in seconds (skip an intro)")
    ap.add_argument("--xfade-ms", type=float, default=30.0)
    ap.add_argument("--lufs", type=float, default=-16.0)
    args = ap.parse_args()

    if args.all:
        manifest = {"title": None, "base": [], "riichi": []}
        for tid, (name, preset, role) in TRACKS.items():
            info = remix(DOWNLOADS / name, BGM_DIR / f"{tid}.ogg", preset, args)
            print(json.dumps(info))
            if role == "title":
                manifest["title"] = tid
            else:
                manifest[role].append(tid)
        (BGM_DIR / "manifest.json").write_text(json.dumps(manifest, indent=2), encoding="utf-8")
        return
    if not args.src or not args.out:
        ap.error("--src and --out are required (or use --all)")
    print(json.dumps(remix(args.src, args.out, args.preset, args)))


if __name__ == "__main__":
    main()
