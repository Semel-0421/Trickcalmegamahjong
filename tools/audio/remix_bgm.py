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
# Paths can be moved with env vars (Colab: tools/audio/colab_bgm.ipynb points them at Google Drive).
OUT_CACHE = Path(os.environ.get("BGM_CACHE_DIR", ROOT / "tools" / "audio" / "out"))
MODELS = Path(os.environ.get("BGM_MODELS_DIR", ROOT / "tools" / "audio" / "models"))
BGM_DIR = Path(os.environ.get("BGM_OUT_DIR", ROOT / "client" / "dev-assets" / "bgm"))
DOWNLOADS = Path(os.environ.get("BGM_SRC_DIR", Path.home() / "Downloads"))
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


# Prompts v2 (2026-11-23): same direction as the user's v1 prompts, rewritten with explicit
# instrumentation, mix-quality words and a loopable game-BGM structure for the stereo large model.
PROMPT_BASE = ("high quality studio recording, wide stereo, crisp and clear mix, "
               "playful upbeat lo-fi jazz fused with Chinese traditional instruments, "
               "bright guzheng plucks, expressive erhu lead melody, soft jazz piano chords, "
               "warm upright bass, brushed jazz drums, cozy and charming, "
               "mahjong parlor game lobby background music, catchy and loopable")
PROMPT_RIICHI = ("high quality studio recording, wide stereo, punchy and clear mix, "
                 "fast-paced intense oriental electronic battle music, rapid guzheng runs, "
                 "powerful taiko drums, driving synth bass, tense erhu and string ostinato, "
                 "rising suspense, anime battle background music for a high-stakes mahjong showdown, loopable")
PROMPT_V1_BASE = ("Chinese traditional instruments, Guzheng, Erhu, upbeat, lo-fi jazz, playful, "
                  "game lobby BGM, mahjong")
PROMPT_V1_RIICHI = ("Fast-paced, intense, oriental electronic, Guzheng, Taiko drums, anime battle BGM, "
                    "suspenseful, mahjong")
# Stereo, 3.3B: best quality of the melody-conditioned MusicGen models (needs ~8 GB VRAM in fp16, e.g. Colab T4).
# The 8 GB GTX 1070 runs fp32 only, so use --model facebook/musicgen-melody there.
GEN_MODEL = "facebook/musicgen-stereo-melody-large"
GEN_SR = 32000


@dataclass
class Preset:
    tempo: float  # 1.06 = +6%
    prompt: str  # MusicGen-melody text prompt; the source melody (stems without drums) conditions it
    shaker: bool  # soft shaker on 8ths
    block_beats: tuple[int, ...]  # beats in the bar (0..3) that get a woodblock click
    rhythm_db: float  # rhythm layer RMS relative to the music RMS
    warmth_db: float  # peaking EQ around 250 Hz
    air_db: float  # high shelf above 8 kHz


PRESETS = {
    "base": Preset(tempo=1.06, prompt=PROMPT_BASE, shaker=False, block_beats=(), rhythm_db=-23.0, warmth_db=1.5, air_db=-2.0),
    "riichi": Preset(tempo=1.04, prompt=PROMPT_RIICHI, shaker=False, block_beats=(), rhythm_db=-25.0, warmth_db=0.0, air_db=-2.0),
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


KEYS = ["C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B"]
MAJOR = [6.35, 2.23, 3.48, 2.33, 4.38, 4.09, 2.52, 5.19, 2.39, 3.66, 2.29, 2.88]
MINOR = [6.33, 2.68, 3.52, 5.38, 2.60, 3.53, 2.54, 4.75, 3.98, 2.69, 3.34, 3.17]


def nuance(x, role: str) -> tuple[str, dict]:
    """Read the track's character and turn it into prompt words that push it toward a mahjong arcade feel.

    Key/mode (Krumhansl profiles on chroma), tempo, brightness (spectral centroid) and energy
    variation decide the words. Returns (prompt suffix, measured features).
    """
    import librosa
    import numpy as np

    y = librosa.resample(x.mean(axis=1), orig_sr=SR, target_sr=22050)
    chroma = librosa.feature.chroma_cqt(y=y, sr=22050).mean(axis=1)
    scores = [(np.corrcoef(np.roll(prof, k), chroma)[0, 1], k, mode)
              for prof, mode in ((MAJOR, "major"), (MINOR, "minor")) for k in range(12)]
    _, k, mode = max(scores)
    bpm = float(np.atleast_1d(librosa.beat.beat_track(y=y, sr=22050)[0])[0])
    centroid = float(librosa.feature.spectral_centroid(y=y, sr=22050).mean())
    frame = librosa.feature.rms(y=y)[0]
    swing = float(np.std(frame) / (np.mean(frame) + 1e-9))
    words = [f"{KEYS[k]} {mode}"]
    if role == "title":
        words += ["main menu theme", "welcoming", "grand opening fanfare feel", "arcade attract mode"]
    elif role == "riichi":
        words += ["high stakes", "tension building", "arcade showdown"]
        words += ["driving rhythm"] if bpm >= 110 else ["heavy taiko pulse", "slow-burn suspense"]
    else:
        words += ["arcade mahjong parlor", "light and bouncy"]
    words += ["cheerful" if mode == "major" else "mysterious oriental scale"]
    words += ["sparkling bright tone"] if centroid > 2500 else ["warm mellow tone"]
    words += ["dynamic builds and drops"] if swing > 0.45 else ["steady groove"]
    feats = {"key": f"{KEYS[k]} {mode}", "bpm": round(bpm, 1), "centroidHz": round(centroid), "energySwing": round(swing, 2)}
    return ", ".join(words), feats


def generate(melody, prompt: str, cache: Path, window: float, overlap: float, seed: int, cache_id: str = "",
             model_id: str = "", guidance: float = 3.0):
    """MusicGen-melody: re-perform the source melody in the prompt's style.

    The model makes at most 30 s at a time, so the track is generated in overlapping windows,
    each conditioned on its own slice of the melody, and joined with equal-power crossfades.
    Stereo checkpoints (musicgen-stereo-melody*) return 2 channels; mono ones are duplicated.
    Input: float32 (n, 2) at SR. Output: float32 (n, 2) at SR. Cached per input/prompt/model/seed.
    """
    import numpy as np
    import soundfile as sf
    from scipy.signal import resample_poly

    model_id = model_id or GEN_MODEL
    # cache by source id (not stem bytes: Demucs reruns differ slightly) + generation settings
    tag = f"{cache_id}|{len(melody)}|{prompt}|{window}|{overlap}|{seed}"
    if model_id != "facebook/musicgen-melody" or guidance != 3.0:  # keeps older cache keys valid
        tag += f"|{model_id}|{guidance}"
    key = hashlib.sha1(tag.encode()).hexdigest()[:12]
    cache.mkdir(parents=True, exist_ok=True)
    hit = cache / f"gen_{key}.wav"
    if hit.exists():
        return sf.read(hit, dtype="float32", always_2d=True)[0]

    os.environ.setdefault("HF_HOME", str(MODELS / "hf"))
    import torch
    from transformers import MusicgenMelodyForConditionalGeneration, MusicgenMelodyProcessor

    dev = "cuda" if torch.cuda.is_available() else "cpu"
    processor = MusicgenMelodyProcessor.from_pretrained(model_id)
    # fp16 only where it is fast (tensor cores, compute capability >= 7: T4, RTX); Pascal stays fp32
    half = dev == "cuda" and torch.cuda.get_device_capability()[0] >= 7
    dtype = torch.float16 if half else torch.float32
    model = MusicgenMelodyForConditionalGeneration.from_pretrained(model_id, torch_dtype=dtype).to(dev).eval()
    mono = resample_poly(melody.mean(axis=1), GEN_SR, SR).astype("float32")
    total = len(mono)
    win, hop = int(window * GEN_SR), int((window - overlap) * GEN_SR)
    ov = win - hop
    out = np.zeros((total + win, 2), dtype="float32")
    starts = list(range(0, max(total - ov, 1), hop))
    for w, st in enumerate(starts):
        chunk = mono[st : st + win]
        secs = len(chunk) / GEN_SR
        inputs = processor(audio=chunk, sampling_rate=GEN_SR, text=[prompt], padding=True, return_tensors="pt").to(dev)
        if half:
            inputs = {name: (v.half() if v.is_floating_point() else v) for name, v in inputs.items()}
        torch.manual_seed(seed + w)
        with torch.no_grad():
            audio = model.generate(**inputs, do_sample=True, guidance_scale=guidance,
                                   max_new_tokens=int(secs * 50) + 2)[0].float().cpu().numpy()
        audio = audio.T[: len(chunk)]  # (samples, channels)
        if audio.shape[1] == 1:
            audio = np.repeat(audio, 2, axis=1)
        if w and ov:
            n = min(ov, len(audio))
            t = np.linspace(0, np.pi / 2, n, dtype="float32")[:, None]
            out[st : st + n] = out[st : st + n] * np.cos(t) + audio[:n] * np.sin(t)
            out[st + n : st + len(audio)] = audio[n:]
        else:
            out[st : st + len(audio)] = audio
        print(f"  gen window {w + 1}/{len(starts)}", file=sys.stderr, flush=True)
    out = out[:total]
    y = resample_poly(out, SR, GEN_SR, axis=0).astype("float32")
    sf.write(hit, y, SR, subtype="FLOAT")
    return y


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


def remix(src: Path, out: Path, preset_name: str, args, role: str = "") -> dict:
    import numpy as np
    import pyloudnorm as pyln
    import soundfile as sf

    p = PRESETS[preset_name]
    role = role or ("riichi" if preset_name == "riichi" else "base")
    prompt, feats = None, {}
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
        if args.limit:
            stems = {k: v[: int(args.limit * SR)] for k, v in stems.items()}
        g = 10 ** (args.orig_drums_db / 20)
        if args.no_gen:
            x = stems["drums"] * g + stems["bass"] + stems["other"] + stems["vocals"]
        else:
            melody = stems["bass"] + stems["other"] + stems["vocals"]  # no drums: chroma follows the tune
            prompt = args.prompt or p.prompt
            if not args.no_nuance:
                suffix, feats = nuance(melody + stems["drums"], role)
                prompt = f"{prompt}, {suffix}"
            print(f"  prompt: {prompt}", file=sys.stderr, flush=True)
            x = generate(melody, prompt, OUT_CACHE / "gen", args.window, args.overlap, args.seed, f"{src.name}|{tempo}",
                         args.model, args.guidance)
            if args.orig_mix > 0:  # blend some of the original back in, both at equal RMS first
                orig = stems["drums"] * g + melody
                n = min(len(x), len(orig))
                x, orig = x[:n], orig[:n]
                orig = orig * (rms(x) / max(rms(orig), 1e-9))
                x = (1 - args.orig_mix) * x + args.orig_mix * orig

    x = eq(x, p)
    beats, bpm, phase = beat_grid(x)
    rhythm_db = args.rhythm_db if args.rhythm_db is not None else p.rhythm_db
    if p.shaker or p.block_beats:  # rhythm layer off by default since 2026-11-23 (user)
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

    min_loop = 15 if args.limit else 30
    pairs = [(seam_cost(st, en), st, en) for st in starts for en in ends if en - st >= min_loop]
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
    run([ffmpeg, "-v", "error", "-y", "-i", str(tmp), "-c:a", "libvorbis", "-q:a", str(args.ogg_q), str(out)])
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
        "origMix": 0 if args.no_gen else args.orig_mix,
        "prompt": prompt,
        "features": feats,
    }
    out.with_suffix(".json").write_text(json.dumps(info, indent=2), encoding="utf-8")
    return info


# Mastering-only batch (2026-11-23): the user's own finished tracks. file name -> (id, role).
MASTER_FILES = {
    "Loby_Shibuya Tile Lounge.wav": ("title", "title"),
    "Gamemain_Forest Tile Swing.wav": ("furry_forest", "base"),
    "Gamemain_Candyfloss Parlour Swing.wav": ("candyfloss", "base"),
    "Riichi_Brave Tile Frontier.wav": ("riichi_brave_tile_frontier", "riichi"),
    "Riichi_Paradox Standoff.wav": ("riichi_paradox_standoff", "riichi"),
    "Riichi_Riichi Ignition.wav": ("riichi_ignition", "riichi"),
    "Riichi_Table Roar.wav": ("riichi_table_roar", "riichi"),
}


def find_loop(x0, loop_min: float = 0.0):
    """Loop design (revision 7): loopStart on a downbeat after the intro, loop length a whole number of
    bars, loopEnd before the outro. Pairs are ranked by how alike the music is around both points
    (chroma + onset envelope, 2 bars before and 1 bar after), then loopEnd is fine-aligned to the sample
    by cross-correlation so the beat does not stumble at the jump. Returns (start, end, bpm, match 0..1)."""
    import librosa
    import numpy as np

    sr = 22050
    hop = 256
    mono = librosa.resample(x0.mean(axis=1), orig_sr=SR, target_sr=sr)
    total = len(mono) / sr
    onset = librosa.onset.onset_strength(y=mono, sr=sr, hop_length=hop)
    tempo, frames = librosa.beat.beat_track(onset_envelope=onset, sr=sr, hop_length=hop, units="frames")
    bpm = float(np.atleast_1d(tempo)[0])
    beats = librosa.frames_to_time(frames, sr=sr, hop_length=hop)
    lo = librosa.onset.onset_strength(y=mono, sr=sr, hop_length=hop, fmax=200)
    st = lo[np.minimum(frames, len(lo) - 1)]
    phase = int(np.argmax([st[i::4].mean() if len(st[i::4]) else 0 for i in range(4)]))
    downs = beats[phase::4]
    bar = 240.0 / bpm
    chroma = librosa.feature.chroma_cqt(y=mono, sr=sr, hop_length=hop)
    fps = sr / hop

    # playable region: skip the trailing fade/outro (frame RMS below -12 dB of the track median)
    rms = librosa.feature.rms(y=mono, hop_length=hop)[0]
    loud = np.where(rms > np.median(rms) * 10 ** (-12 / 20))[0]
    tail = (loud[-1] / fps) if len(loud) else total

    def win(t0: float, t1: float):
        a, b = int(t0 * fps), int(t1 * fps)
        if a < 0 or b > chroma.shape[1] or b <= a:
            return None
        return chroma[:, a:b], onset[a:b]

    def sim(t_end: float, t_start: float) -> float:
        score = 0.0
        for off0, off1, w in ((-2 * bar, 0.0, 0.7), (0.0, bar, 0.3)):
            A, B = win(t_end + off0, t_end + off1), win(t_start + off0, t_start + off1)
            if A is None or B is None:
                if off0 < 0:  # the lead-in must exist on both sides
                    return -1.0
                continue  # after loopEnd the file may stop: judge on the lead-in only
            m = min(A[0].shape[1], B[0].shape[1])
            ca, cb = A[0][:, :m].ravel(), B[0][:, :m].ravel()
            c = float(ca @ cb / (np.linalg.norm(ca) * np.linalg.norm(cb) + 1e-9))
            oa, ob = A[1][:m] - A[1][:m].mean(), B[1][:m] - B[1][:m].mean()
            o = float(oa @ ob / (np.linalg.norm(oa) * np.linalg.norm(ob) + 1e-9))
            score += w * (0.6 * c + 0.4 * max(o, 0.0))
        return score

    starts = [d for d in downs if d >= max(loop_min, 2 * bar)][:16]
    best = None
    for s0 in starts:
        k_max = int((tail - s0) / bar)
        for k in range(k_max, max(int(k_max * 0.6), 8) - 1, -1):  # >= 60% of the playable part, prefer long loops
            e0 = s0 + k * bar
            # snap to the tracked downbeat nearest to the bar-exact end
            near = downs[np.argmin(np.abs(downs - e0))] if len(downs) else e0
            if abs(near - e0) < 0.1 * bar:
                e0 = float(near)
            score = sim(e0, s0) + 0.3 * (k / max(k_max, 1))
            if best is None or score > best[0]:
                best = (score, float(s0), float(e0))
    if best is None:
        return 0.0, total, bpm, 0.0
    score, s0, e0 = best

    # sample-exact alignment of loopEnd: cross-correlate the 1 s before both points, lag within +-40 ms
    n = len(x0)
    m0 = x0.mean(axis=1)
    L, R = int(1.0 * SR), int(0.04 * SR)
    si, ei = int(round(s0 * SR)), int(round(e0 * SR))
    ref = m0[si - L : si] if si >= L else None
    if ref is not None and ei - L - R >= 0 and ei + R <= n:
        seg = m0[ei - L - R : ei + R]
        c = np.correlate(seg, ref, mode="valid")
        norm = np.sqrt(np.convolve(seg ** 2, np.ones(L), mode="valid")) * np.linalg.norm(ref) + 1e-9
        lag = int(np.argmax(c / norm)) - R
        ei += lag
    return s0, ei / SR, bpm, score


def master(src: Path, out: Path, preset_name: str, args) -> dict:
    """Mastering only: loop search + loudness + Ogg. No tempo/pitch/EQ/stems/generation/rhythm."""
    import numpy as np
    import pyloudnorm as pyln
    import soundfile as sf

    ffmpeg = find_ffmpeg()
    OUT_CACHE.mkdir(parents=True, exist_ok=True)
    wav = OUT_CACHE / f"{out.stem}_master_src.wav"
    decode_tempo(ffmpeg, src, 1.0, 0.0, wav)
    x0, _ = sf.read(wav, dtype="float32", always_2d=True)
    n = len(x0)
    h = int(0.5 * SR)
    total = n / SR
    loop_start, loop_end, bpm, score = find_loop(x0, args.loop_min)
    s, e = int(round(loop_start * SR)), int(round(loop_end * SR))
    x = x0[:e].copy()
    # baked equal-power crossfade, one beat long: the end of the loop blends into the audio that leads
    # into loopStart, so the jump lands on exactly what would have followed
    fade = min(int(60.0 / bpm * SR), s)
    if fade > 0:
        t = np.linspace(0, np.pi / 2, fade, dtype="float32")[:, None]
        x[e - fade : e] = x[e - fade : e] * np.cos(t) + x0[s - fade : s] * np.sin(t)
    meter = pyln.Meter(SR)
    x = pyln.normalize.loudness(x, meter.integrated_loudness(x), args.lufs).astype("float32")
    tp = true_peak_db(x)
    if tp > -1.0:
        x *= 10 ** ((-1.0 - tp) / 20)
    lufs = float(meter.integrated_loudness(x))
    tp = true_peak_db(x)
    a, b = x[e - h : e], x[s : s + h]
    seam_jump_db = abs(20 * np.log10(max(np.max(np.abs(a)), 1e-9) / max(np.max(np.abs(b)), 1e-9)))
    sample_jump = float(np.max(np.abs(x[e - 1] - x[s])))

    out.parent.mkdir(parents=True, exist_ok=True)
    tmp = OUT_CACHE / f"{out.stem}_final.wav"
    sf.write(tmp, x, SR, subtype="FLOAT")
    run([ffmpeg, "-v", "error", "-y", "-i", str(tmp), "-c:a", "libvorbis", "-q:a", str(args.ogg_q), str(out)])
    info = {
        "id": out.stem, "source": src.name, "preset": preset_name, "tempo": 1.0, "bpm": round(bpm, 2),
        "loopStart": round(loop_start, 4), "loopEnd": round(loop_end, 4), "lufs": round(lufs, 2),
        "truePeakDb": round(tp, 2), "seamPeakJumpDb": round(float(seam_jump_db), 2),
        "seamSampleJump": round(sample_jump, 4), "origMix": 0, "prompt": None, "features": {},
        "masterOnly": True, "fileSeconds": round(total, 3), "loopBars": round((loop_end - loop_start) * bpm / 240, 2),
        "loopMatch": round(score, 3),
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
    ap.add_argument("--no-stems", action="store_true", help="skip Demucs separation (also skips generation)")
    ap.add_argument("--no-gen", action="store_true", help="skip MusicGen; remix the original stems instead")
    ap.add_argument("--prompt", help="override the preset's MusicGen prompt")
    ap.add_argument("--no-nuance", action="store_true", help="do not add per-track prompt words from analysis")
    ap.add_argument("--window", type=float, default=30.0, help="MusicGen window seconds (max 30)")
    ap.add_argument("--overlap", type=float, default=5.0, help="crossfade between generated windows")
    ap.add_argument("--seed", type=int, default=1)
    ap.add_argument("--model", default=GEN_MODEL, help="MusicGen melody checkpoint (stereo large by default)")
    ap.add_argument("--guidance", type=float, default=3.0, help="classifier-free guidance; higher follows the prompt more")
    ap.add_argument("--orig-mix", type=float, default=0.15, help="share of the original stems mixed into the generated track (0..1)")
    ap.add_argument("--only", help="with --all: comma-separated track ids")
    ap.add_argument("--limit", type=float, help="trial run: use only the first N seconds of the source")
    ap.add_argument("--loop-min", type=float, default=0.0, help="earliest loop start in seconds (skip an intro)")
    ap.add_argument("--xfade-ms", type=float, default=30.0)
    ap.add_argument("--lufs", type=float, default=-16.0)
    ap.add_argument("--ogg-q", type=int, default=8, help="Ogg Vorbis quality 0-10 (8 = about 256 kbps)")
    ap.add_argument("--master-only", action="store_true",
                    help="finished tracks: only loop search + loudness + Ogg (no tempo/EQ/stems/generation/rhythm)")
    ap.add_argument("--src-dir", type=Path, help="with --master-only: folder holding the files of MASTER_FILES; writes all + manifest.json")
    args = ap.parse_args()

    if args.master_only:
        if args.src_dir:
            manifest = {"title": None, "base": [], "riichi": []}
            for fname, (tid, role) in MASTER_FILES.items():
                if role == "title":
                    manifest["title"] = tid
                else:
                    manifest[role].append(tid)
                info = master(args.src_dir / fname, BGM_DIR / f"{tid}.ogg", "riichi" if role == "riichi" else "base", args)
                print(json.dumps(info), flush=True)
            (BGM_DIR / "manifest.json").write_text(json.dumps(manifest, indent=2), encoding="utf-8")
            return
        if not args.src or not args.out:
            ap.error("--master-only needs --src-dir, or --src and --out")
        print(json.dumps(master(args.src, args.out, args.preset, args)))
        return
    if args.all:
        manifest = {"title": None, "base": [], "riichi": []}
        only = set(args.only.split(",")) if args.only else None
        for tid, (name, preset, role) in TRACKS.items():
            if role == "title":
                manifest["title"] = tid
            else:
                manifest[role].append(tid)
            if only and tid not in only:
                continue
            info = remix(DOWNLOADS / name, BGM_DIR / f"{tid}.ogg", preset, args, role)
            print(json.dumps(info), flush=True)
        (BGM_DIR / "manifest.json").write_text(json.dumps(manifest, indent=2), encoding="utf-8")
        return
    if not args.src or not args.out:
        ap.error("--src and --out are required (or use --all)")
    print(json.dumps(remix(args.src, args.out, args.preset, args)))


if __name__ == "__main__":
    main()
