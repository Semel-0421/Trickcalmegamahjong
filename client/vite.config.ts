import { createReadStream, existsSync, statSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { defineConfig, type Plugin } from "vitest/config";

const clientRoot = dirname(fileURLToPath(import.meta.url));
/**
 * Base for the gitignored assets-private/ and dev-assets/ folders. Deploy worktrees and fresh checkouts
 * do not have them, so the launchers point this at the main checkout's client dir.
 */
const privateRoot = resolve(process.env.TRICKCAL_PRIVATE_CLIENT_DIR || clientRoot);

/** Local iteration override; public builds and tunnels use the committed Hungeul raster. */
function privateAtlas(): Plugin {
  const file = resolve(privateRoot, "assets-private/tiles/atlas.png");
  return {
    name: "private-tile-atlas",
    apply: "serve",
    configureServer(server) {
      server.middlewares.use("/tiles/private-atlas.png", (req, res, next) => {
        if (!existsSync(file)) return next();
        res.setHeader("Content-Type", "image/png");
        createReadStream(file).pipe(res);
      });
    },
  };
}

/**
 * Private/dev remix masters (git-ignored) for local iteration.
 * Production and tunnels use committed `client/public/audio/bgm/` instead.
 */
function devBgm(): Plugin {
  const dir = resolve(privateRoot, "dev-assets/bgm");
  const types: Record<string, string> = { ogg: "audio/ogg", json: "application/json" };
  return {
    name: "dev-bgm",
    apply: "serve",
    configureServer(server) {
      server.middlewares.use("/dev-bgm", (req, res, next) => {
        const name = (req.url ?? "").split("?")[0].replace(/^\//, "");
        const ext = name.split(".").pop() ?? "";
        if (!/^[a-z0-9_]+\.(ogg|json)$/.test(name)) return next();
        const file = resolve(dir, name);
        if (!existsSync(file)) return next();
        res.setHeader("Content-Type", types[ext]);
        createReadStream(file).pipe(res);
      });
    },
  };
}

/** Private opening video (git-ignored), dev server only. Supports Range requests. */
function devOpening(): Plugin {
  const file = resolve(privateRoot, "dev-assets/opening/opening.mp4");
  return {
    name: "dev-opening",
    apply: "serve",
    configureServer(server) {
      server.middlewares.use("/dev-opening/opening.mp4", (req, res, next) => {
        if (!existsSync(file)) return next();
        const size = statSync(file).size;
        res.setHeader("Content-Type", "video/mp4");
        res.setHeader("Accept-Ranges", "bytes");
        const m = /^bytes=(\d*)-(\d*)$/.exec(req.headers.range ?? "");
        if (!m || (!m[1] && !m[2])) {
          res.setHeader("Content-Length", size);
          if (req.method === "HEAD") return res.end();
          createReadStream(file).pipe(res);
          return;
        }
        let start = m[1] ? Number(m[1]) : Math.max(0, size - Number(m[2]));
        const end = m[1] && m[2] ? Math.min(Number(m[2]), size - 1) : size - 1;
        if (start > end) {
          res.statusCode = 416;
          res.setHeader("Content-Range", `bytes */${size}`);
          return res.end();
        }
        res.statusCode = 206;
        res.setHeader("Content-Range", `bytes ${start}-${end}/${size}`);
        res.setHeader("Content-Length", end - start + 1);
        if (req.method === "HEAD") return res.end();
        createReadStream(file, { start, end }).pipe(res);
      });
    },
  };
}

const tunnel = process.env.TUNNEL === "1";

/**
 * Tunnel testers use the public Hungeul raster (plan 17 task 1) and public remix BGM
 * under `/audio/bgm/`. Raw private folders, fonts, secrets and .git stay blocked.
 */
function blockRawPrivatePaths(): Plugin {
  return {
    name: "block-raw-private-paths",
    configureServer(server) {
      server.middlewares.use((req, res, next) => {
        let path: string;
        try { path = decodeURIComponent((req.url ?? "").split("?")[0]).replace(/\\/g, "/"); }
        catch { res.statusCode = 400; res.end(); return; }
        if (/private-atlas|assets-private|dev-assets|\.(otf|ttf|woff2?)$|(^|\/)\.env|\.(pem|key)$|(^|\/)\.git(\/|$)/i.test(path)) {
          res.statusCode = 404;
          res.end();
          return;
        }
        next();
      });
    },
  };
}

export default defineConfig({
  plugins: tunnel ? [blockRawPrivatePaths(), devBgm()] : [privateAtlas(), devBgm(), devOpening()],
  test: { environment: "jsdom" },
  // three.js changes far less often than game code: a separate chunk stays cached across deploys.
  build: {
    chunkSizeWarningLimit: 700, // the three.js chunk alone is ~626 kB
    rollupOptions: {
      output: { manualChunks: (id: string) => (id.includes("node_modules/three/") ? "three" : undefined) },
    },
  },
  server: { ...(tunnel ? { allowedHosts: [".trycloudflare.com", ".ts.net"], fs: { deny: ["**/assets-private/**", "**/dev-assets/**", ".env", ".env.*", "*.pem", "*.key", "**/.git/**"] } } : {}), proxy: { "/ws": { target: process.env.TRICKCAL_WS ?? "ws://127.0.0.1:8787", ws: true } } },
});
