import type { RiverTile } from "../protocol/RiverTile";

/**
 * Which river entries are drawn sideways. The riichi declaration tile is
 * sideways; if it was claimed, the flag carries to the declarer's next
 * uncalled discard. A called tile itself never shows sideways.
 */
export function sidewaysFlags(river: readonly RiverTile[]): boolean[] {
  let pending = false;
  return river.map(entry => {
    if (entry.called_by !== null) {
      if (entry.riichi_declare) pending = true;
      return false;
    }
    const sideways = entry.riichi_declare || pending;
    pending = false;
    return sideways;
  });
}
