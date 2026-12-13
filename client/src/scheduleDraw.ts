import type { AppState } from "./state";
import type { Event } from "./protocol/Event";

export function passiveUpdate(before: AppState, after: AppState, events: Event[]): boolean {
  return before.screen === "table" && after.screen === "table"
    && before.view?.legal_actions.length === 0 && after.view?.legal_actions.length === 0
    && !before.pending && !after.pending && !before.handResult && !after.handResult
    && events.length > 0 && !events.some(event => "Dealt" in event || "Win" in event || "Draw" in event);
}

export function scheduleDraw(render: () => void) {
  let frame: number | undefined;
  return (passive = false) => {
    if (passive) {
      frame ??= requestAnimationFrame(() => {
        frame = undefined;
        render();
      });
      return;
    }
    if (frame !== undefined) cancelAnimationFrame(frame);
    frame = undefined;
    render();
  };
}
