import type { Seat } from "../protocol/Seat";
import type { OverlaySink } from "../scene/director";

/** Seat as seen from me: index 0 is me (bottom), then right, across, left. */
export const SIDES = ["bottom", "right", "top", "left"] as const;
export type Side = (typeof SIDES)[number];

export const sideOf = (seat: Seat, mySeat: Seat): Side => SIDES[(seat - mySeat + 4) % 4];

/** Where a seat's call shows, as fractions of the table stage. Clear of my hand, which sits below the stage. */
export const SIDE_ANCHOR: Record<Side, { x: number; y: number }> = {
  bottom: { x: 0.5, y: 0.6 },
  right: { x: 0.8, y: 0.38 },
  top: { x: 0.5, y: 0.14 },
  left: { x: 0.2, y: 0.38 },
};

export function makeCallPopup(host: () => HTMLElement | null, mySeat: () => Seat = () => 0): OverlaySink["callPopup"] {
  return (seat, text) => {
    const stage = host();
    if (!stage) return Promise.resolve();
    const rect = stage.getBoundingClientRect();
    const side = sideOf(seat, mySeat());
    const anchor = SIDE_ANCHOR[side];
    const node = document.createElement("div");
    node.className = "table-popup popup-call";
    node.dataset.call = text;
    node.dataset.side = side;
    node.textContent = text;
    node.style.setProperty("--popup-scale", text === "깡" ? "1.3" : "1");
    node.style.left = `${rect.left + rect.width * anchor.x}px`;
    node.style.top = `${rect.top + rect.height * anchor.y}px`;
    document.body.append(node);
    return new Promise(resolve => setTimeout(() => { node.remove(); resolve(); }, 600));
  };
}
