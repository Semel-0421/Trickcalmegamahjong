import type { Event } from "../protocol/Event";
import type { Seat } from "../protocol/Seat";
import type { OverlaySink } from "../scene/director";
import type { WinTier } from "../scene/winTier";

const wait = (ms: number) => new Promise<void>(resolve => setTimeout(resolve, ms));

/**
 * Minimal DOM overlay for the Director: a short text popup for riichi and calls.
 * Cut-in art (Task 6) and win presentations (Task 7) replace the placeholders below.
 */
export function domOverlay(host: () => HTMLElement | null): OverlaySink {
  const popup = (text: string, className: string, ms: number, scale = 1): Promise<void> => {
    // The table screen is rebuilt on every server update, so the popup lives on <body> and is
    // placed over the stage's current position instead of inside it.
    const stage = host();
    if (stage) {
      const rect = stage.getBoundingClientRect();
      const node = document.createElement("div");
      node.className = `table-popup ${className}`;
      node.textContent = text;
      node.style.setProperty("--popup-ms", `${ms}ms`);
      node.style.setProperty("--popup-scale", String(scale));
      node.style.left = `${rect.left}px`;
      node.style.width = `${rect.width}px`;
      node.style.top = `${rect.top + rect.height * 0.36}px`;
      document.body.append(node);
      setTimeout(() => node.remove(), ms + 50);
    }
    return wait(ms);
  };
  return {
    cutIn: (_seat: Seat, kind, _tier?: WinTier) =>
      kind === "riichi" ? popup("리치", "popup-riichi", 900) : wait(0),
    callPopup: (_seat: Seat, text) => popup(text, "popup-call", 600, text === "깡" ? 1.3 : 1),
    winScreen: (_event: Event, _tier: WinTier, _index: number) => wait(0),
  };
}
