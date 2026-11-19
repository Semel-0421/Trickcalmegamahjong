import { describe, expect, it } from "vitest";
import { MeshStandardMaterial, Texture } from "three";
import { atlasCell, loadFaceAtlas, TileFactory } from "./tileMesh";

describe("face atlas", () => {
  it("maps kinds and the three red fives onto the 38-cell atlas", () => {
    expect(atlasCell(0)).toBe(0);
    expect(atlasCell(35)).toBe(8);
    expect(atlasCell(16)).toBe(34);
    expect(atlasCell(52)).toBe(35);
    expect(atlasCell(88)).toBe(36);
  });

  it("tries the private atlas, then the public atlas", async () => {
    const urls: string[] = [];
    const painted = new Texture();
    const loaded = await loadFaceAtlas("/", async url => {
      urls.push(url);
      if (url.endsWith("private-atlas.png")) throw new Error("404");
      return painted;
    });
    expect(urls).toEqual(["/tiles/private-atlas.png", "/tiles/atlas.png"]);
    expect(loaded).toBe(painted);
    expect(loaded?.colorSpace).toBe("srgb");
  });

  it("returns null when neither atlas image loads", async () => {
    const loaded = await loadFaceAtlas("/", () => Promise.reject(new Error("404")));
    expect(loaded).toBeNull();
  });

  it("prints one atlas cell on the tile face", () => {
    const factory = new TileFactory(new Texture());
    const mesh = factory.create(16, false);
    const face = (mesh.material as MeshStandardMaterial[])[4];
    expect(face.map?.repeat.x).toBeCloseTo(1 / 8);
    expect(face.map?.repeat.y).toBeCloseTo(1 / 5);
    expect(face.map?.offset.x).toBeCloseTo(2 / 8);
    expect(face.map?.offset.y).toBeCloseTo(0);
    const hidden = (factory.create(null, false).material as MeshStandardMaterial[])[4];
    expect(hidden.map).toBeNull();
    factory.dispose();
  });
});
