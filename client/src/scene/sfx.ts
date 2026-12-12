import type { WinTier } from "./winTier";

export type SfxKind = "deal" | "draw" | "discard" | "tsumogiri" | "riichi" | "stick" | "chi" | "pon" | "kan" | "dora" | "win";

type Ctx = AudioContext;

export type SfxTheme = "default" | "soft" | "retro";
export const SFX_THEMES: readonly SfxTheme[] = ["default", "soft", "retro"];

/** Per-theme synthesis parameters: pitch multiplier, tone waveform override, gain multiplier and attack time (s). */
const THEME_PARAMS: Record<SfxTheme, { pitch: number; wave: OscillatorType | null; gain: number; attack: number }> = {
  default: { pitch: 1, wave: null, gain: 1, attack: 0 },
  soft: { pitch: 0.8, wave: "sine", gain: 0.85, attack: 0.02 },
  retro: { pitch: 1.15, wave: "square", gain: 0.6, attack: 0 },
};

/** WebAudio-synthesized table sounds. No audio files. Silent where WebAudio is missing (tests, old browsers). */
export class Sfx {
  private ctx: Ctx | null | undefined;
  private noise: AudioBuffer | null = null;
  private master: GainNode | null = null;
  private level = 1;
  private theme: SfxTheme = "default";

  /** `muted` is read on every play, so a settings toggle takes effect at once. */
  constructor(private muted: () => boolean = () => false, private factory?: () => Ctx | null) {}

  private context(): Ctx | null {
    if (this.ctx === undefined) {
      try {
        this.ctx = this.factory ? this.factory() : typeof AudioContext !== "undefined" ? new AudioContext() : null;
      } catch {
        this.ctx = null;
      }
    }
    return this.ctx;
  }

  /** Effects volume, 0-1. Applies to sounds already playing and to the ones that follow. */
  setVolume(volume: number): void {
    this.level = Number.isFinite(volume) ? Math.min(1, Math.max(0, volume)) : 1;
    if (this.master) this.master.gain.value = this.level;
  }

  /** Sound theme. Applies to sounds played from now on. */
  setTheme(theme: SfxTheme): void {
    this.theme = SFX_THEMES.includes(theme) ? theme : "default";
  }

  /** Every sound goes through one master gain, so the volume slider needs no per-sound work. */
  private out(ctx: Ctx): AudioNode {
    if (!this.master) {
      this.master = ctx.createGain();
      this.master.gain.value = this.level;
      this.master.connect(ctx.destination);
    }
    return this.master;
  }

  /** Browsers start audio suspended until a user gesture; call this from a click handler. */
  resume(): void {
    void this.context()?.resume?.();
  }

  /** Win-tier effect sounds (synthesized): a rising shimmer at the start, a thump at the stamp (t4 adds a chime). */
  winFx(kind: "rise" | "impact", tier: "t1" | "t2" | "t3" | "t4", duration = 0.5): void {
    if (this.muted()) return;
    const ctx = this.context();
    if (!ctx || ctx.state === "closed") return;
    const t = ctx.currentTime;
    const n = ["t1", "t2", "t3", "t4"].indexOf(tier) + 1;
    if (kind === "rise") {
      this.tone(ctx, t, 500, 1400 + n * 300, duration, 0.04 + n * 0.012, "triangle");
      this.tone(ctx, t, 750, 2100 + n * 450, duration, 0.025 + n * 0.008, "sine");
      return;
    }
    this.tone(ctx, t, 110 - n * 10, 38, 0.18 + n * 0.07, 0.14 + n * 0.05, "sine");
    this.click(ctx, t, 900, 0.05 + n * 0.015, 0.06 + n * 0.03);
    if (tier === "t4") {
      this.tone(ctx, t + 0.04, 1568, 1568, 0.45, 0.07, "sine");
      this.tone(ctx, t + 0.1, 2093, 2093, 0.4, 0.05, "sine");
    }
  }

  play(kind: SfxKind, tier: WinTier = 1): void {
    if (this.muted()) return;
    const ctx = this.context();
    if (!ctx || ctx.state === "closed") return;
    const t = ctx.currentTime;
    switch (kind) {
      case "deal":
        for (let i = 0; i < 8; i++) this.click(ctx, t + i * 0.1, 2600, 0.05, 0.12);
        break;
      case "draw":
        this.click(ctx, t, 3300, 0.032, 0.1);
        this.tone(ctx, t, 1160, 940, 0.055, 0.045, "sine");
        break;
      case "tsumogiri":
        this.click(ctx, t, 2850, 0.038, 0.21);
        this.tone(ctx, t, 475, 240, 0.047, 0.085, "triangle");
        break;
      case "discard":
      case "riichi":
        this.click(ctx, t, 2100, 0.045, 0.3);
        this.tone(ctx, t, 245, 96, 0.09, 0.2, "sine");
        this.click(ctx, t + 0.06, 3200, 0.025, 0.065);
        if (kind === "riichi") {
          this.tone(ctx, t + 0.025, 523, 784, 0.18, 0.13, "triangle");
          this.tone(ctx, t + 0.12, 1047, 1047, 0.32, 0.09, "sine");
        }
        break;
      case "stick":
        this.click(ctx, t, 4200, 0.04, 0.17);
        this.click(ctx, t + 0.032, 3700, 0.04, 0.11);
        this.tone(ctx, t, 1568, 1568, 0.23, 0.055, "sine");
        break;
      case "chi":
      case "pon":
      case "kan": {
        const notes = kind === "chi" ? [659, 784, 988] : kind === "pon" ? [523, 523] : [392, 523, 784, 1047];
        this.click(ctx, t, 2400, 0.045, 0.18);
        notes.forEach((hz, i) => this.tone(ctx, t + i * 0.055, hz, hz, 0.13, 0.115, "triangle"));
        break;
      }
      case "dora":
        this.tone(ctx, t, 1200, 1200, 0.12, 0.14, "sine");
        break;
      case "win":
        this.click(ctx, t, 1800, 0.055, 0.18);
        this.tone(ctx, t, 262, 131, 0.18, 0.12, "sine");
        [523, 659, 784, 1047, 1319].slice(0, tier + 1).forEach((pitch, index) => {
          this.tone(ctx, t + index * 0.09, pitch, pitch, 0.34, 0.12, "triangle");
        });
        if (tier >= 3) this.click(ctx, t, 2800, 0.12, 0.15);
        if (tier === 5) {
          this.tone(ctx, t, 131, 98, 0.8, 0.18, "sine");
          this.tone(ctx, t + 1.75, 785, 1047, 0.75, 0.13, "triangle");
        }
        break;
    }
  }

  /** Prepare the first deal without starting any sound. */
  prepare(): void {
    if (this.muted()) return;
    const ctx = this.context();
    if (ctx && ctx.state !== "closed") this.noiseBuffer(ctx);
  }

  private noiseBuffer(ctx: Ctx): AudioBuffer {
    if (!this.noise) {
      const n = Math.floor(ctx.sampleRate * 0.1);
      this.noise = ctx.createBuffer(1, n, ctx.sampleRate);
      const data = this.noise.getChannelData(0);
      for (let i = 0; i < n; i++) data[i] = Math.random() * 2 - 1;
    }
    return this.noise;
  }

  private click(ctx: Ctx, at: number, freq: number, dur: number, vol: number): void {
    const th = THEME_PARAMS[this.theme];
    freq *= th.pitch;
    vol *= th.gain;
    const src = ctx.createBufferSource();
    src.buffer = this.noiseBuffer(ctx);
    const filter = ctx.createBiquadFilter();
    filter.type = "bandpass";
    filter.frequency.value = freq;
    filter.Q.value = 1.2;
    const gain = ctx.createGain();
    gain.gain.setValueAtTime(vol, at);
    gain.gain.exponentialRampToValueAtTime(0.001, at + dur);
    src.connect(filter).connect(gain).connect(this.out(ctx));
    src.start(at);
    src.stop(at + dur + 0.02);
  }

  private tone(ctx: Ctx, at: number, from: number, to: number, dur: number, vol: number, type: OscillatorType): void {
    const th = THEME_PARAMS[this.theme];
    const osc = ctx.createOscillator();
    osc.type = th.wave ?? type;
    osc.frequency.setValueAtTime(from * th.pitch, at);
    osc.frequency.exponentialRampToValueAtTime(Math.max(1, to * th.pitch), at + dur);
    vol *= th.gain;
    const gain = ctx.createGain();
    if (th.attack > 0) {
      gain.gain.setValueAtTime(0.001, at);
      gain.gain.linearRampToValueAtTime(vol, at + Math.min(th.attack, dur / 2));
    } else {
      gain.gain.setValueAtTime(vol, at);
    }
    gain.gain.exponentialRampToValueAtTime(0.001, at + dur);
    osc.connect(gain).connect(this.out(ctx));
    osc.start(at);
    osc.stop(at + dur + 0.02);
  }
}
