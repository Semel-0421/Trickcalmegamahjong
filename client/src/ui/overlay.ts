import type { Seat } from "../protocol/Seat";
import type { OverlaySink } from "../scene/director";
import { makeCutIn, type ResolveApostle } from "../overlay/cutin";
import { makeCallPopup } from "../overlay/popup";
import { makeWinScreen } from "../overlay/winScreen";

export function domOverlay(
  host: () => HTMLElement | null,
  resolveApostle: ResolveApostle = () => undefined,
  mySeat: () => Seat = () => 0,
  nameFor?: (seat: Seat) => string,
): OverlaySink {
  const cutIn = makeCutIn(host, resolveApostle, mySeat);
  return {
    cutIn,
    callPopup: makeCallPopup(host),
    winScreen: makeWinScreen(host, cutIn, mySeat, nameFor),
  };
}
