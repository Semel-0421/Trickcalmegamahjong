import { reducedMotionOn } from "../ui/settings";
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

export type ResolveApostle = (seat: Seat) => { name: string; ability?: string } | undefined;
export const CUTIN_MS = { riichi: 900, ability: 1400, win: 900 };
export const clipLabels: Record<ClipAction, string> = {
  idle: "대기", draw: "쯔모", discard: "타패", chi: "치", pon: "퐁", kan: "깡",
  riichi: "리치", ron: "론", tsumo_win: "쯔모", victory: "승리", exhaustive: "유국",
  loss: "패배", ability: "능력 발동",
};
const calls = new Set<ClipAction>(["chi", "pon", "kan"]);

export function makeCutIn(
  host: () => HTMLElement | null,
  resolveApostle: ResolveApostle,
  mySeat: () => Seat,
): OverlaySink["cutIn"] {
  return async (seat, kind, tier, action = kind === "win" ? "ron" : kind, notice, yakumanLayer = false, signal) => {
    const apostle = notice ? { name: notice.apostle, ability: notice.ability } : resolveApostle(seat);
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
