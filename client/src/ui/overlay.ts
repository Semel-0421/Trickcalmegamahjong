import type { Seat } from "../protocol/Seat";
import type { OverlaySink } from "../scene/director";
import { makeCutIn, type ResolveApostle } from "../overlay/cutin";
import { makeCallPopup } from "../overlay/popup";

export function domOverlay(
  host: () => HTMLElement | null,
  resolveApostle: ResolveApostle = () => undefined,
  mySeat: () => Seat = () => 0,
): OverlaySink {
  return {
    cutIn: makeCutIn(host, resolveApostle, mySeat),
    callPopup: makeCallPopup(host),
    winScreen: async () => {},
  };
}
