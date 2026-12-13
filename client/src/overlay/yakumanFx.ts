import { lowSpecOn } from "../ui/settings";
import { yakumanMultiple } from "../scene/winFxTier";
import type { WinResult } from "../protocol/WinResult";
import type { Yaku } from "../protocol/Yaku";
import { loadShots, playShots, shotTimeline, yakumanMode, type LoadedShots, type Shot, type ShotPalette } from "./yakumanShots";

export type ThemeId = "T01" | "T02" | "T03" | "T04" | "T05" | "T06" | "T07" | "T08" | "T09" | "T10";
/** A themed clip. Muted, 10 s at most; files live under public/fx/yakuman/ (added with the clip in task 9b). */
export type ThemeClip = { webm: string; mp4: string; poster: string; ms: number };
export type TileZoneLayout = "row" | "arc" | "fan";
export type TileZoneEnter = "spread" | "rise" | "stars" | "float";
/** Placement of the real winning hand on top of the frozen final frame (docs/design/25_역만연출_AI제작_기획.md §4-5). */
export type TileZone = {
  x: number;
  y: number;
  w: number;
  angle?: number;
  layout: TileZoneLayout;
  enter: TileZoneEnter;
  reflect?: boolean;
};
/** `shots` is the hybrid (still image + 2D effects) variant; when present and loaded it plays instead of the clip. */
export type Theme = {
  id: ThemeId;
  cast: string;
  color: string;
  clip: ThemeClip | null;
  shots?: readonly Shot[];
  palette?: ShotPalette;
  tileZone?: TileZone;
};

const BASE = import.meta.env.BASE_URL;
const fxClip = (id: string, ms: number): ThemeClip => ({
  webm: `${BASE}fx/yakuman/${id}.webm`, mp4: `${BASE}fx/yakuman/${id}.mp4`, poster: `${BASE}fx/yakuman/${id}-poster.webp`, ms,
});

/** docs/design/20_역만테마_배정표.md & 25_역만연출_AI제작_기획.md §4. A theme without a clip plays the generic presentation. */
export const THEMES: readonly Theme[] = [
  { id: "T01", cast: "디아나(왕년) · 우로스(사악)", color: "#c9482f", clip: fxClip("T01", 10000), palette: { main: "#f2b33d", sub: "#c8321e" }, tileZone: { x: 50, y: 52, w: 86, angle: 0, layout: "row", enter: "spread" }, shots: [
    { img: "T01-A", ms: 2000, pan: { from: [0, 0, 1.0], to: [-0.03, 0, 1.1] }, particles: "embers" },
    { img: "T01-B", ms: 1600, pan: { from: [0, 0, 1.0], to: [0, 0, 1.15] }, glow: [{ at: [0.5, 0.42], color: "sub" }], particles: "embers", transitionIn: "flash" },
    { img: "T01-C", ms: 1400, panMs: 450, pan: { from: [0, 0, 1.4], to: [0, 0, 1.0] }, particles: "debris", shake: "hard", transitionIn: "invert" },
  ] },
  { id: "T02", cast: "이드", color: "#8a6bd1", clip: fxClip("T02", 10000), tileZone: { x: 50, y: 74, w: 84, angle: 0, layout: "row", enter: "rise" } },
  { id: "T03", cast: "다야 · 비비 · 실비아", color: "#e9c75a", clip: fxClip("T03", 10000) },
  { id: "T04", cast: "아야 · 시온 · 우이 · 클로에", color: "#7fc4e8", clip: fxClip("T04", 10000) },
  { id: "T05", cast: "요미", color: "#b9a2f2", clip: fxClip("T05", 10000), tileZone: { x: 50, y: 24, w: 84, angle: 0, layout: "arc", enter: "stars" } },
  { id: "T06", cast: "우이(기억)", color: "#5fcf80", clip: fxClip("T06", 10000) },
  { id: "T07", cast: "벨라", color: "#9aa7bd", clip: fxClip("T07", 10000), tileZone: { x: 50, y: 58, w: 88, angle: 0, layout: "fan", enter: "spread" } },
  { id: "T08", cast: "에르핀(왕도) · 네르(빡침) · 귀빈", color: "#e85a6e", clip: fxClip("T08", 10000) },
  { id: "T09", cast: "란 · 우로스 · 에다 · 에피카", color: "#4fb3c9", clip: fxClip("T09", 10000), tileZone: { x: 50, y: 50, w: 86, angle: 0, layout: "row", enter: "float", reflect: true } },
  { id: "T10", cast: "비비(신성) · 겨우살이", color: "#9bd86a", clip: fxClip("T10", 10000) },
];

// Centers and widths of the display bands painted into the 16:9 final frames.
const CLIP_PANELS: Record<ThemeId, readonly [y: number, width: number]> = {
  T01: [53, 54],
  T02: [85, 84],
  T03: [88, 94],
  T04: [88, 94],
  T05: [23, 72],
  T06: [23, 89],
  T07: [30, 76],
  T08: [16, 90],
  T09: [21, 64],
  T10: [80, 83],
};

/**
 * Presented yakuman in table order (the higher entry picks the theme when a hand has several).
 * Variants point at their base theme; only the title (the engine's yaku name) differs.
 * Excluded yakuman (other local ones and the Trickcal originals) are deliberately absent.
 */
export const YAKUMAN: readonly { yaku: Yaku; theme: ThemeId }[] = [
  { yaku: "Kokushi", theme: "T01" }, { yaku: "Kokushi13", theme: "T01" },
  { yaku: "Suuankou", theme: "T02" }, { yaku: "SuuankouTanki", theme: "T02" },
  { yaku: "Daisangen", theme: "T03" },
  { yaku: "Shousuushii", theme: "T04" }, { yaku: "Daisuushii", theme: "T04" },
  { yaku: "Tsuuiisou", theme: "T05" }, { yaku: "Daichisei", theme: "T05" },
  { yaku: "Ryuuiisou", theme: "T06" }, { yaku: "JunseiRyuuiisou", theme: "T06" },
  { yaku: "Chinroutou", theme: "T07" },
  { yaku: "Chuuren", theme: "T08" }, { yaku: "JunseiChuuren", theme: "T08" },
  { yaku: "Suukantsu", theme: "T09" },
  { yaku: "Tenhou", theme: "T10" }, { yaku: "Chiihou", theme: "T10" },
];

export const SKIP_AFTER_MS = 3000;
export const TITLE_MS = 3000;
export const POSTER_MS = 2000;
export const CLIP_WAIT_MS = 1000;
/** The win cut-in plays first (500 ms delay + 900 ms); the layer takes over after it. */
export const LEAD_MS = 1400;
/** Generic presentation: LEAD_MS + gold band + TITLE_MS = PRESENTATION_MS[5]. */
export const GENERIC_BAND_MS = 3600;

export type YakumanPlan = { theme: Theme; names: string[]; multiple: number };

/** Null when the win has no presented yakuman (today's win presentation then stays). */
export function resolveYakuman(result: WinResult, nameOf: (yaku: Yaku) => string): YakumanPlan | null {
  const counted = result.yaku.filter(([, han]) => han >= 13);
  const hits = YAKUMAN.filter(entry => counted.some(([yaku]) => yaku === entry.yaku));
  if (!hits.length) return null;
  // Every yakuman is named (excluded local ones too); presented ones come first and pick the theme.
  const shown = new Set(hits.map(entry => entry.yaku));
  const rest = counted.map(([yaku]) => yaku).filter(yaku => !shown.has(yaku));
  return {
    theme: THEMES.find(theme => theme.id === hits[0].theme)!,
    names: [...hits.map(entry => entry.yaku), ...rest].map(nameOf),
    multiple: yakumanMultiple(result),
  };
}

const wait = (ms: number) => new Promise<void>(resolve => setTimeout(resolve, ms));

/** Starts loading a clip when the win event arrives; null if it is not ready within CLIP_WAIT_MS. */
/** Hybrid counterpart of loadThemeClip: null in video mode, without shots, or if images are not ready in time. */
export function loadThemeShots(theme: Theme, search?: string): Promise<LoadedShots | null> {
  return yakumanMode(search) === "hybrid" ? loadShots(theme.shots, BASE) : Promise.resolve(null);
}

export function loadThemeClip(clip: ThemeClip | null): Promise<HTMLVideoElement | null> {
  if (!clip) return Promise.resolve(null);
  const video = document.createElement("video");
  video.muted = true;
  video.defaultMuted = true;
  video.playsInline = true;
  video.preload = "auto";
  // The low-spec video stays detached until ready. Avoid a competing poster
  // download during the one-second decoder startup window.
  const compact = lowSpecOn();
  if (!compact) video.poster = clip.poster;
  video.setAttribute("aria-hidden", "true");
  const sources = [[clip.webm, "video/webm"], [clip.mp4, "video/mp4"]];
  if (compact) sources.reverse();
  for (const [url, type] of sources) {
    const source = document.createElement("source");
    source.src = url;
    source.type = type;
    video.append(source);
  }
  return new Promise(resolve => {
    const finish = (ready: boolean) => {
      clearTimeout(timer);
      video.removeEventListener("canplay", success);
      video.removeEventListener("error", fail);
      if (!ready) releaseClip(video);
      resolve(ready ? video : null);
    };
    const success = () => finish(true);
    const fail = () => finish(false);
    const timer = setTimeout(fail, CLIP_WAIT_MS);
    video.addEventListener("canplay", success);
    video.addEventListener("error", fail);
    video.load();
  });
}

function releaseClip(video: HTMLVideoElement): void {
  video.pause();
  video.removeAttribute("src");
  video.replaceChildren();
  video.load();
}

export type FxOptions = {
  /** Resolves with the ready clip, or null for the generic presentation. */
  clip: Promise<HTMLVideoElement | null>;
  /** Preloaded hybrid shots (loadThemeShots); wins over the clip when ready. */
  hybrid?: Promise<LoadedShots | null>;
  /** Winner's art for the generic band. */
  art: () => HTMLElement;
  /** The real winning hand for the title card. */
  hand: () => HTMLElement;
  reducedMotion: boolean;
};

function applyTileZoneLayout(hand: HTMLElement, zone: TileZone): void {
  const tiles = [...hand.querySelectorAll<HTMLElement>(".tile")];
  const n = tiles.length;
  const mid = (n - 1) / 2;
  tiles.forEach((tile, i) => {
    const norm = n > 1 ? (i - mid) / mid : 0; // -1..1
    tile.style.setProperty("--tz-i", String(i));
    tile.style.setProperty("--tz-dist", String(Math.abs(i - mid)));
    if (zone.layout === "arc") {
      tile.style.setProperty("--tz-y", `${(norm * norm * 2.6).toFixed(2)}vh`);
      tile.style.setProperty("--tz-rot", `${(norm * 10).toFixed(1)}deg`);
    } else if (zone.layout === "fan") {
      tile.style.setProperty("--tz-y", `${(norm * norm * 3.4).toFixed(2)}vh`);
      tile.style.setProperty("--tz-rot", `${(norm * 18).toFixed(1)}deg`);
    } else {
      tile.style.setProperty("--tz-y", "0vh");
      tile.style.setProperty("--tz-rot", "0deg");
    }
  });
}

function buildTileZone(hand: HTMLElement, zone: TileZone): HTMLElement {
  const wrap = document.createElement("div");
  wrap.className = "yakuman-tile-zone";
  wrap.dataset.layout = zone.layout;
  wrap.dataset.enter = zone.enter;
  wrap.style.setProperty("--tz-x", `${zone.x}%`);
  wrap.style.setProperty("--tz-y", `${zone.y}%`);
  wrap.style.setProperty("--tz-w", `${zone.w}%`);
  wrap.style.setProperty("--tz-angle", `${zone.angle ?? 0}deg`);
  applyTileZoneLayout(hand, zone);
  wrap.append(hand);
  if (zone.reflect) {
    const reflect = hand.cloneNode(true) as HTMLElement;
    reflect.className = "yakuman-tile-reflect";
    reflect.setAttribute("aria-hidden", "true");
    wrap.append(reflect);
  }
  return wrap;
}

function titleCard(plan: YakumanPlan, hand: HTMLElement, zone?: TileZone): HTMLElement {
  const card = document.createElement("div");
  card.className = "yakuman-title";
  const stamp = document.createElement("strong");
  stamp.className = "yakuman-stamp";
  stamp.textContent = plan.multiple > 2 ? `${plan.multiple}배 역만` : plan.multiple === 2 ? "더블 역만" : "역만";
  const names = document.createElement("div");
  names.className = "yakuman-names";
  for (const name of plan.names) {
    const line = document.createElement("h3");
    line.className = "yakuman-name";
    line.textContent = name;
    names.append(line);
  }
  if (zone) {
    card.dataset.overlay = "tile-zone";
    const head = document.createElement("div");
    head.className = "yakuman-title-head";
    head.append(stamp, names);
    card.append(head, buildTileZone(hand, zone));
  } else {
    card.append(stamp, names, hand);
  }
  return card;
}

function clipTitle(plan: YakumanPlan, hand: HTMLElement): HTMLElement {
  const [y, width] = CLIP_PANELS[plan.theme.id];
  const card = titleCard(plan, hand);
  card.dataset.overlay = "clip-panel";
  card.style.setProperty("--panel-y", `${y}%`);
  card.style.setProperty("--panel-width", `${width}cqw`);
  card.style.setProperty("--panel-tiles", String(hand.querySelectorAll(".tile").length + 2));
  const header = document.createElement("div");
  header.className = "yakuman-clip-caption";
  const [stamp, names] = card.children;
  header.append(stamp, names);
  card.prepend(header);
  return card;
}

function clipPoster(clip: ThemeClip): HTMLImageElement {
  const poster = new Image();
  poster.className = "yakuman-poster";
  poster.alt = "";
  poster.src = clip.poster;
  return poster;
}

/**
 * Plays the yakuman layer inside `host`: theme clip (or generic band) then the 3 s title card.
 * Clip phase: tap/click/Enter skips to the title card once SKIP_AFTER_MS has passed. The title card
 * cannot be dismissed. Resolves when the title card ends and the layer is removed.
 */
export async function playYakuman(host: HTMLElement, plan: YakumanPlan, options: FxOptions): Promise<void> {
  const fx = document.createElement("div");
  fx.className = "yakuman-fx";
  fx.dataset.theme = plan.theme.id;
  fx.style.setProperty("--yakuman-color", plan.theme.color);
  host.append(fx);
  const loaded = options.reducedMotion || !plan.theme.shots ? null : await options.hybrid;
  const video = options.reducedMotion || loaded ? null : await options.clip;
  const clip = plan.theme.clip;
  let skip: () => void = () => {};
  const skipSignal = new Promise<void>(resolve => { skip = resolve; });
  const started = Date.now();
  const stage = document.createElement("div");
  stage.className = "yakuman-stage";
  let phaseMs: number;
  let stopShots = () => {};
  if (loaded && plan.theme.shots) {
    stage.dataset.mode = "hybrid";
    const shots = playShots(stage, plan.theme.shots, loaded, plan.theme.palette ?? { main: plan.theme.color, sub: plan.theme.color });
    stopShots = shots.stop;
    phaseMs = shotTimeline(plan.theme.shots).total;
  } else if (clip && video) {
    stage.dataset.mode = "clip";
    video.className = "yakuman-clip";
    stage.append(video);
    void video.play?.()?.catch(() => {});
    phaseMs = clip.ms;
  } else if (clip && options.reducedMotion) {
    stage.dataset.mode = "poster";
    stage.append(clipPoster(clip));
    phaseMs = POSTER_MS;
  } else {
    stage.dataset.mode = "generic";
    const band = document.createElement("div");
    band.className = "yakuman-band";
    band.textContent = plan.names.join(" · ");
    const hand = document.createElement("div");
    hand.className = "yakuman-band-hand";
    hand.append(options.hand());
    stage.append(options.art(), band, hand);
    phaseMs = options.reducedMotion ? POSTER_MS : GENERIC_BAND_MS;
  }
  fx.append(stage);
  const skippable = stage.dataset.mode === "clip" || stage.dataset.mode === "hybrid";
  const trySkip = () => { if (Date.now() - started >= SKIP_AFTER_MS) skip(); };
  const onKey = (event: KeyboardEvent) => { if (event.key === "Enter") trySkip(); };
  if (skippable) {
    fx.addEventListener("pointerdown", trySkip);
    fx.addEventListener("click", trySkip);
    document.addEventListener("keydown", onKey);
  }
  try {
    await Promise.race([wait(phaseMs), skipSignal]);
  } finally {
    document.removeEventListener("keydown", onKey);
    stopShots();
  }
  if (clip && (stage.dataset.mode === "clip" || stage.dataset.mode === "poster")) {
    if (video) releaseClip(video);
    stage.replaceChildren(clipPoster(clip), clipTitle(plan, options.hand()));
  } else if (loaded && plan.theme.tileZone) {
    stage.dataset.frozen = "true";
    fx.append(titleCard(plan, options.hand(), plan.theme.tileZone));
  } else {
    fx.replaceChildren(titleCard(plan, options.hand()));
  }
  fx.dataset.phase = "title";
  await wait(TITLE_MS);
  fx.remove();
}
