import { lowSpecOn, reducedMotionOn } from "../ui/settings";
import { ABILITY_NOTICE_MS } from "../profile-motion";
import type { Seat } from "../protocol/Seat";
import type { OverlaySink } from "../scene/director";
import { portraitFile } from "../ui/apostle";
import { artFor } from "./art";
import { clipFor, type ClipAction } from "./clips";
import { apostleLine, type LineSituation } from "../lines";

/** Cut-in action -> line situation (doc 16). Calls and other clips have no line. */
const LINE_FOR: Partial<Record<ClipAction, LineSituation>> = {
  riichi: "riichi", ron: "ron", tsumo_win: "tsumo", ability: "ability", exhaustive: "draw",
};

export type ResolveApostle = (seat: Seat) => { name: string; ability?: string; kind?: string } | undefined;
export const CUTIN_MS = { riichi: 900, ability: 1400, win: 900 };
export const clipLabels: Record<ClipAction, string> = {
  idle: "대기", draw: "쯔모", discard: "타패", chi: "치", pon: "퐁", kan: "깡",
  riichi: "리치", ron: "론", tsumo_win: "쯔모", victory: "승리", exhaustive: "유국",
  loss: "패배", ability: "능력 발동",
};
const calls = new Set<ClipAction>(["chi", "pon", "kan"]);

const motifs = {
  moon: ["#ffe29b", "M19 17A9 9 0 0 1 9 4A9 9 0 1 0 19 17ZM16 3L17 7L21 8L17 9L16 13L15 9L11 8L15 7Z"],
  gem: ["#89eafa", "M2 9L7 4H17L22 9L12 21ZM2 9H22M12 21L8 9L12 4L16 9Z"],
  shine: ["#fff5ad", "M10 3Q11 11 19 12Q11 13 10 21Q9 13 2 12Q9 11 10 3ZM18 2V8M15 5H21"],
  shield: ["#9ce7cf", "M12 2L21 6V11Q21 17 12 22Q3 17 3 11V6ZM8 11L11 14L16 9"],
  lock: ["#e3baff", "M5 10H19V21H5ZM8 10V7A4 4 0 0 1 16 7V10M12 14V17"],
  eye: ["#b6ddff", "M2 12Q12 -2 22 12Q12 26 2 12ZM15 12A3 3 0 1 1 9 12A3 3 0 1 1 15 12"],
  clock: ["#cbceff", "M21 12A9 9 0 1 1 3 12A9 9 0 1 1 21 12M12 6V12L16 15"],
  snow: ["#c4f5ff", "M12 2V22M3 7L21 17M3 17L21 7M9 4L12 7L15 4M9 20L12 17L15 20M4 11L7 9L7 5M17 19V15L20 13M4 13L7 15V19M17 5V9L20 11"],
  flame: ["#ffab79", "M12 22Q1 20 5 9L9 12Q8 7 13 2Q14 6 18 10Q25 19 12 22ZM12 22Q7 20 13 14Q17 20 12 22Z"],
  spark: ["#ffe576", "M14 2L4 14H11L9 22L20 9H13Z"],
  wave: ["#87dfff", "M3 8Q10 3 15 8T21 7M3 13Q10 8 15 13T21 12M3 18Q10 13 15 18T21 17"],
  leaf: ["#b9ec82", "M5 19Q-1 5 21 3Q19 24 5 19ZM3 22L15 9M10 15V10M10 15H15"],
  heart: ["#ffa7c0", "M12 21L4 13C-3 4 8 0 12 8C16 0 27 4 20 13Z"],
  tiles: ["#ffce87", "M3 5H11V18H3ZM13 5H21V18H13ZM7 10V13M17 10V13"],
  swap: ["#ddb7ff", "M3 8H20L15 3M21 16H4L9 21"],
  dice: ["#ffbbdd", "M4 4H20V20H4ZM8 8H9M15 16H16M11.5 12H12.5"],
  orbit: ["#d4baff", "M19 12A7 7 0 1 1 5 12A7 7 0 1 1 19 12M5 11C-8 24 32 6 19 9"],
  paw: ["#ffbc85", "M5 17Q12 4 19 17Q21 23 12 20Q3 23 5 17ZM4 9V11M9 4V7M15 4V7M20 9V11"],
} as const;

// Named imagery takes precedence over the catalog's broader ability type.
const namedMotifs = new Map<string, keyof typeof motifs>([
  ["요미", "moon"], ["다야", "gem"], ["다야(퓨어샤인)", "shine"], ["아야", "snow"],
  ["리뉴아", "clock"], ["이드", "orbit"], ["란", "paw"], ["티그(영웅)", "paw"],
  ["이프리트", "flame"], ["아일라", "flame"], ["바롱", "flame"], ["아이리스", "spark"],
  ["샤샤", "wave"], ["아라그니아", "wave"], ["나이아", "wave"], ["제이드", "leaf"],
  ["키샤", "heart"], ["로네(시장)", "heart"], ["디아나", "heart"], ["머피", "shield"],
]);
const typeMotifs = new Map<string, keyof typeof motifs>([
  ["방어", "shield"], ["반격", "shield"], ["봉인", "lock"], ["정보", "eye"], ["예측", "eye"],
  ["교란", "swap"], ["후리텐", "swap"], ["치환", "swap"], ["해제", "swap"], ["역전", "swap"],
  ["랜덤", "dice"], ["도라", "gem"], ["점수", "gem"], ["지연", "clock"], ["SP", "spark"],
  ["확률", "tiles"], ["패산", "tiles"], ["완화", "leaf"], ["가산", "shine"],
]);

function addAbilityMotif(frame: HTMLElement, name: string, kind?: string) {
  const symbol = namedMotifs.get(name) ?? typeMotifs.get(kind ?? "") ?? "tiles";
  const [color, path] = motifs[symbol];
  frame.dataset.motif = symbol;
  frame.style.setProperty("--motif", color);
  const badge = document.createElementNS("http://www.w3.org/2000/svg", "svg");
  badge.setAttribute("aria-hidden", "true");
  badge.setAttribute("viewBox", "0 0 24 24");
  badge.innerHTML = `<path d="${path}"/>`;
  frame.append(badge, badge.cloneNode(true), badge.cloneNode(true));
}

export function makeCutIn(
  host: () => HTMLElement | null,
  resolveApostle: ResolveApostle,
  mySeat: () => Seat,
): OverlaySink["cutIn"] {
  return async (seat, kind, tier, action = kind === "win" ? "ron" : kind, notice, yakumanLayer = false, signal) => {
    const seated = resolveApostle(seat);
    const apostle = notice ? { name: notice.apostle, ability: notice.ability } : seated;
    if (kind === "win" && (!tier || (tier < 2 && action !== "exhaustive"))) return;
    const art = artFor(seat, apostle?.name);
    const rel = (seat - mySeat() + 4) % 4;
    const play = (clipAction: ClipAction): Promise<void> => {
      if (signal?.aborted) return Promise.resolve();
      const stage = host();
      const clip = clipFor(apostle?.name, clipAction);
      if (!stage || (!clip && (calls.has(clipAction) || clipAction === "exhaustive"))) return Promise.resolve();
      const rect = stage.getBoundingClientRect();
      const reduced = reducedMotionOn();
      const duration = reduced ? 200 : clip?.ms ?? CUTIN_MS[kind];
      const ms = kind === "ability"
        ? Math.min(duration, notice ? notice.expires - Date.now() : ABILITY_NOTICE_MS)
        : duration;
      if (ms <= 0) return Promise.resolve();
      const node = document.createElement("div");
      node.className = "table-cutin";
      node.dataset.action = clipAction;
      if (lowSpecOn()) node.classList.add("compact-cutin");
      if (clipAction === "riichi" || clipAction === "ability") node.classList.add("cutin-notice");
      if (clipAction === "ability") node.setAttribute("role", "status");
      node.dataset.side = ["bottom", "right", "top", "left"][rel];
      node.style.left = `${rect.left}px`;
      node.style.top = `${rect.top}px`;
      node.style.width = `${rect.width}px`;
      node.style.height = `${rect.height}px`;
      node.style.setProperty("--cutin-ms", `${ms}ms`);
      const frame = document.createElement("div");
      frame.className = "cutin-frame";
      const image = new Image(352, 352);
      image.alt = "";
      image.decoding = "async";
      const portrait = apostle && portraitFile(apostle.name);
      const still = portrait ? `${import.meta.env.BASE_URL}apostles/portraits/${portrait}.webp` : art.still;
      image.onerror = () => {
        if (image.getAttribute("src") === art.still) {
          image.onerror = null;
          return;
        }
        image.src = image.getAttribute("src") === still ? art.still : still;
      };
      image.src = !reduced && clip ? clip.url : still;
      frame.append(image);
      if (clipAction === "ability" && apostle) {
        addAbilityMotif(frame, apostle.name, seated?.name === apostle.name ? seated.kind : undefined);
      }
      node.append(frame);
      if (!calls.has(clipAction)) {
        const caption = document.createElement("div");
        caption.className = "cutin-caption";
        const isAbility = clipAction === "ability";
        const label = isAbility ? apostle?.ability || clipLabels.ability
          : !clip && (clipAction === "ron" || clipAction === "tsumo_win") ? "화료"
          : clipLabels[clipAction];
        caption.textContent = label;
        if (isAbility && !clip && !portrait) {
          const icon = new Image(256, 256);
          icon.className = "cutin-icon";
          icon.src = art.icon;
          icon.alt = "";
          caption.prepend(icon);
        }
        const situation = LINE_FOR[clipAction];
        const line = situation ? apostleLine(apostle?.name, situation) : null;
        if (line) {
          const dialogue = document.createElement("small");
          dialogue.className = "cutin-line";
          dialogue.textContent = line;
          caption.append(dialogue);
        }
        node.append(caption);
      }
      document.body.append(node);
      return new Promise(resolve => {
        const timer = setTimeout(finish, ms);
        function finish() {
          clearTimeout(timer);
          signal?.removeEventListener("abort", finish);
          node.remove();
          resolve();
        }
        signal?.addEventListener("abort", finish, { once: true });
      });
    };
    await play(action);
    if (kind === "win" && tier === 5 && !yakumanLayer && (action === "ron" || action === "tsumo_win")) {
      await play("victory");
    }
  };
}
