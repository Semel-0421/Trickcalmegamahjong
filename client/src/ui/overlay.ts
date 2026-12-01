import type { Seat } from "../protocol/Seat";
import { showBreakDice, showDice } from "../overlay/dice";
import type { OverlaySink } from "../scene/director";
import { makeCutIn, type ResolveApostle } from "../overlay/cutin";
import { makeCallPopup } from "../overlay/popup";
import { makeWinScreen, type WinTileLocator } from "../overlay/winScreen";

export function domOverlay(
  host: () => HTMLElement | null,
  resolveApostle: ResolveApostle = () => undefined,
  mySeat: () => Seat = () => 0,
  nameFor?: (seat: Seat) => string,
  locateWinTile?: WinTileLocator,
): OverlaySink {
  const cutIn = makeCutIn(host, resolveApostle, mySeat);
  return {
    cutIn,
    callPopup: makeCallPopup(host, mySeat),
    dice: (dice, seat) => showDice(host, dice, seat),
    breakDice: (dice, seat) => showBreakDice(host, dice, seat),
    winScreen: makeWinScreen(host, cutIn, mySeat, nameFor, seat => resolveApostle(seat)?.name, locateWinTile),
  };
}
