import type { Seat } from "../protocol/Seat";
import type { OverlaySink } from "../scene/director";
import { PRESENTATION_MS } from "../scene/winTier";
import { tileFace } from "../tiles";
import { meldTiles } from "../ui/meld";

const wait = (ms: number) => new Promise<void>(resolve => setTimeout(resolve, ms));

function handRow(ids: number[], title = ""): HTMLDivElement {
  const row = document.createElement("div");
  row.className = "presentation-hand";
  row.append(title, ...ids.map(id => tileFace(id)));
  return row;
}

export function makeWinScreen(
  host: () => HTMLElement | null,
  cutIn: OverlaySink["cutIn"],
  mySeat: () => Seat,
  nameFor: (seat: Seat) => string = seat => `${seat + 1}번 자리`,
): OverlaySink["winScreen"] {
  return async (event, tier) => {
    if (!("Win" in event) && !("Draw" in event)) return;
    const win = "Win" in event ? event.Win : undefined;
    const tsumo = win?.from === null;
    const layer = document.createElement("section");
    layer.className = "round-presentation";
    layer.dataset.tier = String(tier);
    layer.setAttribute("aria-live", "polite");
    layer.style.setProperty("--presentation-ms", `${PRESENTATION_MS[tier]}ms`);
    const title = document.createElement("h2");
    title.textContent = win ? (tsumo ? "쯔모" : "론") : "유국";
    const reveal = document.createElement("div");
    reveal.className = "presentation-reveal";
    if (win) {
      const hand = handRow(win.hand);
      const tile = hand.querySelectorAll(".tile")[win.hand.lastIndexOf(win.win_tile)];
      tile?.classList.add("winning-tile");
      hand.append(...win.melds.map(meld => meldTiles(meld, win.winner)));
      const score = document.createElement("strong");
      score.textContent = `${nameFor(win.winner)} · ${win.deltas[win.winner].toLocaleString("ko-KR")}점`;
      reveal.append(hand, score);
    } else if ("Draw" in event) {
      for (const [seat, tenpai] of event.Draw.tenpai.entries()) {
        if (!tenpai) continue;
        const hand = handRow(event.Draw.hands[seat], `${nameFor(seat)} · 텐파이`);
        hand.classList.add("tenpai-hand");
        reveal.append(hand);
      }
      if (!reveal.hasChildNodes()) reveal.textContent = "텐파이 없음";
    }
    layer.append(title, reveal);
    const stage = host();
    if (stage) {
      const rect = stage.getBoundingClientRect();
      Object.assign(layer.style, {
        top: `${rect.top}px`, left: `${rect.left}px`, width: `${rect.width}px`, height: `${rect.height}px`,
      });
      document.body.append(layer);
    }
    try {
      const duration = wait(PRESENTATION_MS[tier]);
      if (stage) {
        const clip = win
          ? tier >= 2 && wait(500).then(() => cutIn(win.winner, "win", tier, tsumo ? "tsumo_win" : "ron"))
          : cutIn(mySeat(), "win", tier, "exhaustive");
        await Promise.all([duration, clip]);
      } else {
        await duration;
      }
    } finally {
      layer.remove();
    }
  };
}
