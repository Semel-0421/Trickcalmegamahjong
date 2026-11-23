// Background music, developer build only (docs/plans/12_bgm-riichi-remix.md, Task 3).
// The tracks are copyrighted remixes kept in git-ignored client/dev-assets/bgm/ and served by a
// dev-only Vite middleware; in a production build every export here is a no-op and nothing is fetched.
import type { Event } from "../protocol/Event";
import type { PlayerView } from "../protocol/PlayerView";
import { currentOptions, liveOptions, subscribeSettings } from "../ui/settings";

export type Screen = "lobby" | "room" | "table" | "gameover";
export interface Manifest { title: string; base: string[]; riichi: string[] }
export interface TrackInfo { id: string; loopStart: number; loopEnd: number }

export const FADE_SCENE = 1.5;
export const FADE_RIICHI_RESTART = 0.3;

export interface Play { track: string; fade: number; restart: boolean }

/** Pure decision logic: which track should play after an input. No audio here, so it is testable. */
export class BgmDirector {
  current: string | null = null;
  mode: "none" | "title" | "base" | "riichi" = "none";
  constructor(private manifest: Manifest, private random: () => number = Math.random) {}

  /** Random game track per hand start; avoids repeating the previous one when there is a choice. */
  baseFor(_view: PlayerView): string {
    const list = this.manifest.base;
    const pool = list.filter(t => t !== this.current);
    const from = pool.length ? pool : list;
    return from[Math.floor(this.random() * from.length) % from.length];
  }

  /** Screen changed or redrawn. */
  screen(screen: Screen): Play | null {
    if (screen === "table") return null; // table music follows game updates
    if (this.mode === "title") return null;
    return this.set("title", this.manifest.title, FADE_SCENE, false);
  }

  /** One game update (view after the events). */
  update(view: PlayerView, events: Event[]): Play | null {
    let play: Play | null = null;
    const dealt = events.some(e => typeof e === "object" && "Dealt" in e);
    if (dealt || this.mode === "none" || this.mode === "title") {
      const base = this.baseFor(view);
      play = this.set("base", base, FADE_SCENE, false);
      // joined mid-hand after someone already declared riichi
      if (!dealt && view.riichi.some(Boolean)) play = this.riichi() ?? play;
    }
    for (const e of events) {
      if (typeof e === "object" && "RiichiAccepted" in e) play = this.riichi() ?? play;
    }
    return play;
  }

  private riichi(): Play | null {
    const pool = this.manifest.riichi.filter(t => t !== this.current);
    const list = pool.length ? pool : this.manifest.riichi;
    if (!list.length) return null;
    const pick = list[Math.floor(this.random() * list.length) % list.length];
    const fade = this.mode === "riichi" ? FADE_RIICHI_RESTART : FADE_SCENE;
    return this.set("riichi", pick, fade, true);
  }

  private set(mode: BgmDirector["mode"], track: string, fade: number, restart: boolean): Play {
    this.mode = mode;
    this.current = track;
    return { track, fade, restart };
  }
}

export function clampVolume(v: number): number {
  return Number.isFinite(v) ? Math.min(1, Math.max(0, v)) : 1;
}

/** Master gain from the options window: 0-100 percent, silent while muted. */
export function masterGainFor(percent: number, muted: boolean): number {
  return muted ? 0 : clampVolume(percent / 100);
}

const BASE_URL = "/dev-bgm/";

/** Web Audio player: track gain → master gain → destination. */
class Player {
  private ctx = new AudioContext();
  private master = this.ctx.createGain();
  private buffers = new Map<string, Promise<{ buf: AudioBuffer; info: TrackInfo } | null>>();
  private playing: { id: string; src: AudioBufferSourceNode; gain: GainNode } | null = null;
  private warned = new Set<string>();

  constructor() {
    this.master.connect(this.ctx.destination);
    const resume = () => { if (this.ctx.state === "suspended") void this.ctx.resume(); };
    for (const ev of ["pointerdown", "keydown"]) addEventListener(ev, resume, { capture: true });
  }

  setVolume(v: number): void { this.master.gain.value = clampVolume(v); }

  private load(id: string) {
    let p = this.buffers.get(id);
    if (!p) {
      p = (async () => {
        try {
          const [audio, info] = await Promise.all([
            fetch(`${BASE_URL}${id}.ogg`).then(r => { if (!r.ok) throw new Error(String(r.status)); return r.arrayBuffer(); }),
            fetch(`${BASE_URL}${id}.json`).then(r => r.json() as Promise<TrackInfo>),
          ]);
          return { buf: await this.ctx.decodeAudioData(audio), info };
        } catch (err) {
          if (!this.warned.has(id)) { this.warned.add(id); console.warn(`[bgm] track ${id} unavailable`, err); }
          return null;
        }
      })();
      this.buffers.set(id, p);
    }
    return p;
  }

  async play(p: Play): Promise<void> {
    const loaded = await this.load(p.track);
    if (!loaded) return; // missing file: keep what is playing
    if (this.playing?.id === p.track && !p.restart) return;
    const now = this.ctx.currentTime;
    const old = this.playing;
    if (old) {
      old.gain.gain.cancelScheduledValues(now);
      old.gain.gain.setValueAtTime(old.gain.gain.value, now);
      old.gain.gain.linearRampToValueAtTime(0, now + p.fade);
      old.src.stop(now + p.fade + 0.05);
    }
    const src = this.ctx.createBufferSource();
    src.buffer = loaded.buf;
    src.loop = true;
    src.loopStart = loaded.info.loopStart;
    src.loopEnd = Math.min(loaded.info.loopEnd, loaded.buf.duration);
    const gain = this.ctx.createGain();
    gain.gain.setValueAtTime(old ? 0 : 1, now);
    if (old) gain.gain.linearRampToValueAtTime(1, now + p.fade);
    src.connect(gain).connect(this.master);
    src.start(now);
    this.playing = { id: p.track, src, gain };
  }
}

export interface Bgm {
  screen(screen: Screen): void;
  update(view: PlayerView, events: Event[]): void;
  setMasterVolume(v: number): void;
}

const noop: Bgm = { screen() {}, update() {}, setMasterVolume() {} };

/** Dev build: real player once the manifest loads. Production: no-op, no fetch. */
export function createBgm(dev: boolean = import.meta.env.DEV): Bgm {
  // `import.meta.env.DEV` is a build-time constant, so the bundler drops the player from production.
  if (!import.meta.env.DEV || !dev || typeof AudioContext === "undefined") return noop;
  let director: BgmDirector | null = null;
  let player: Player | null = null;
  const wanted = () => { const o = liveOptions(); return masterGainFor(o.bgmVolume, o.bgmMuted); };
  currentOptions(); // read the saved options once at start
  let volume = wanted();
  subscribeSettings(change => {
    if (change !== "options" && change !== "reset") return;
    volume = wanted();
    player?.setVolume(volume);
  });
  const queued: Array<(d: BgmDirector) => Play | null> = [];
  const run = (f: (d: BgmDirector) => Play | null) => {
    if (!director || !player) { queued.push(f); return; }
    const p = f(director);
    if (p) void player.play(p);
  };
  fetch(`${BASE_URL}manifest.json`)
    .then(r => { if (!r.ok) throw new Error(String(r.status)); return r.json() as Promise<Manifest>; })
    .then(m => {
      director = new BgmDirector(m);
      player = new Player();
      player.setVolume(volume);
      for (const f of queued.splice(0)) run(f);
    })
    .catch(err => console.warn("[bgm] no dev BGM (run tools/audio/install_bgm.py or remix_bgm.py --all)", err));
  return {
    screen: s => run(d => d.screen(s)),
    update: (v, e) => run(d => d.update(v, e)),
    setMasterVolume: v => { volume = clampVolume(v); player?.setVolume(volume); },
  };
}
