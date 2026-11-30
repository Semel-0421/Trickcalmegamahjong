import { describe, expect, it } from "vitest";
import type { RiverTile } from "../protocol/RiverTile";
import { sidewaysFlags } from "./riverSideways";

const rt = (tile: number, riichi_declare: boolean, called_by: number | null): RiverTile => ({ tile, tsumogiri: false, riichi_declare, called_by });

describe("sidewaysFlags", () => {
  it("uncalled riichi tile is its own sideways tile", () => {
    expect(sidewaysFlags([rt(1, false, null), rt(2, true, null), rt(3, false, null)])).toEqual([false, true, false]);
  });
  it("called riichi tile carries to the next uncalled tile", () => {
    expect(sidewaysFlags([rt(1, true, 2), rt(2, false, null), rt(3, false, null)])).toEqual([false, true, false]);
  });
  it("called with no later tile shows none", () => {
    expect(sidewaysFlags([rt(1, false, null), rt(2, true, 3)])).toEqual([false, false]);
  });
  it("consecutive called tiles carry to the first uncalled", () => {
    expect(sidewaysFlags([rt(1, true, 2), rt(2, false, 1), rt(3, false, null), rt(4, false, null)])).toEqual([false, false, true, false]);
  });
});
