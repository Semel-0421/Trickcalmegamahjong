// @vitest-environment node
import { mkdir, mkdtemp, readdir, readFile, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { resolve, join } from "node:path";
import { build, createServer, preview } from "vite";
import { describe, expect, it, vi } from "vitest";
import { DataTexture, MeshStandardMaterial, Texture } from "three";
import { atlasCell, loadFaceAtlas, TileFactory } from "./tileMesh";

describe("face atlas", () => {
  it("serves the public raster in tunnel mode while blocking private atlases and fonts", async () => {
    const privateRoot = await mkdtemp(join(tmpdir(), "trickcal-private-tiles-"));
    let server: Awaited<ReturnType<typeof createServer>> | undefined;
    try {
      await mkdir(join(privateRoot, "assets-private/tiles"), { recursive: true });
      await writeFile(join(privateRoot, "assets-private/tiles/atlas.png"), "private fixture");
      vi.stubEnv("TUNNEL", "1");
      vi.stubEnv("TRICKCAL_PRIVATE_CLIENT_DIR", privateRoot);
      server = await createServer({ server: { host: "127.0.0.1", port: 0 }, logLevel: "error" });
      await server.listen();
      const base = server.resolvedUrls!.local[0];
      for (const path of ["tiles/private-atlas.png", "tiles/%70rivate-atlas.png", "assets-private/tiles/atlas.png", "fonts/Hungeul.otf", "fonts/Hungeul%2eotf"]) {
        expect((await fetch(base + path)).status, path).toBe(404);
      }
      const publicAtlas = await fetch(base + "tiles/atlas.png");
      expect(publicAtlas.headers.get("content-type")).toContain("image/png");
      expect(Buffer.from(await publicAtlas.arrayBuffer())).toEqual(await readFile("public/tiles/atlas.png"));
    } finally {
      vi.unstubAllEnvs();
      await server?.close();
      await rm(privateRoot, { recursive: true, force: true });
    }
  }, 60_000);

  it("ships only public tile rasters and loads them from a static production build", async () => {
    const outDir = await mkdtemp(join(tmpdir(), "trickcal-public-tiles-"));
    let server: Awaited<ReturnType<typeof preview>> | undefined;
    try {
      await build({ root: resolve("."), build: { outDir }, logLevel: "error" });
      const files = await readdir(outDir, { recursive: true });
      expect(files).toContain(join("tiles", "atlas.png"));
      const approvedOflFont = /(^|[\\/])(jua|gowun-dodum)-[^\\/]*\.woff2?$/i; // @fontsource, SIL OFL 1.1
      expect(files.filter(file => /private-atlas|assets-private|\.(otf|ttf|woff2?)$/i.test(file) && !approvedOflFont.test(file))).toEqual([]);
      const committed = await readFile(resolve("public/tiles/atlas.png"));
      expect(await readFile(join(outDir, "tiles/atlas.png"))).toEqual(committed);
      server = await preview({ build: { outDir }, preview: { host: "127.0.0.1", port: 0 }, logLevel: "error" });
      const base = server.resolvedUrls!.local[0];
      const loaded = await loadFaceAtlas(base, async url => {
        const response = await fetch(url);
        if (!response.headers.get("content-type")?.startsWith("image/png")) throw new Error("no atlas");
        expect(Buffer.from(await response.arrayBuffer())).toEqual(committed);
        return new Texture();
      });
      expect(loaded).toBeInstanceOf(Texture);
      loaded?.dispose();
    } finally {
      await new Promise<void>(done => server ? server.httpServer.close(() => done()) : done());
      await rm(outDir, { recursive: true, force: true });
    }
  }, 60_000);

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

  it("uses the painted back cell for the default and restores it after a custom color", () => {
    const atlas = new DataTexture();
    const factory = new TileFactory(atlas);
    const back = (factory.create(null, false).material as MeshStandardMaterial[])[5];
    const painted = back.map;
    expect(painted?.offset.x).toBeCloseTo(5 / 8);
    expect(painted?.offset.y).toBeCloseTo(0);
    expect(back.color.getHexString()).toBe("ffffff");
    factory.setBackColor("#c9962c");
    expect(back.map).toBeNull();
    factory.setBackColor(null);
    expect(back.map).toBe(painted);
    factory.dispose();
  });

  it("keeps the shared image version stable as new faces appear", () => {
    const atlas = new DataTexture();
    const factory = new TileFactory(atlas);
    const version = atlas.source.version;
    for (let id = 0; id < 136; id++) {
      const mesh = factory.create(id, false);
      expect(factory.printedFace(mesh)).toBe((mesh.material as MeshStandardMaterial[])[4]);
      expect(factory.printedFace(mesh)?.map?.source).toBe(atlas.source);
      factory.release(mesh);
    }
    expect(atlas.source.version).toBe(version);
    factory.dispose();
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
