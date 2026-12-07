import { createReadStream, existsSync, readFileSync } from "node:fs";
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

const tunnel = process.env.TUNNEL === "1";
const wsTarget = process.env.TRICKCAL_WS ?? "ws://127.0.0.1:8787";
/** Login and account endpoints live on the same game server as the websocket (plan 21 task 5). */
const httpTarget = wsTarget.replace(/^ws/, "http");
const gameProxy = {
  "/ws": { target: wsTarget, ws: true },
  "^/auth/": httpTarget,
  "^/me(/|$)": httpTarget,
  "^/shop(/|$)": httpTarget,
  "^/matchmaking/": httpTarget,
  "^/download(/|$)": { target: httpTarget, timeout: 120_000, proxyTimeout: 120_000 },
};

/**
 * `/privacy` (no extension) must resolve to the static privacy page: Google's consent screen links to it.
 * Dev and preview rewrite it; the build also emits `privacy/index.html` for static hosts.
 */
function privacyPage(): Plugin {
  const rewrite = (req: { url?: string }, _res: unknown, next: () => void) => {
    if (/^\/privacy\/?(\?.*)?$/.test(req.url ?? "")) req.url = "/privacy.html";
    next();
  };
  return {
    name: "privacy-page",
    configureServer(server) { server.middlewares.use(rewrite); },
    configurePreviewServer(server) { server.middlewares.use(rewrite); },
    generateBundle() {
      const source = readFileSync(resolve(clientRoot, "public/privacy.html"), "utf8");
      this.emitFile({ type: "asset", fileName: "privacy/index.html", source });
    },
  };
}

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
  plugins: [...(tunnel ? [blockRawPrivatePaths(), devBgm()] : [privateAtlas(), devBgm()]), privacyPage()],
  test: { environment: "jsdom" },
  // three.js changes far less often than game code: a separate chunk stays cached across deploys.
  build: {
    chunkSizeWarningLimit: 700, // the three.js chunk alone is ~626 kB
    rollupOptions: {
      output: { manualChunks: (id: string) => (id.includes("node_modules/three/") ? "three" : undefined) },
    },
  },
  server: { ...(tunnel ? { allowedHosts: [".trycloudflare.com", ".ts.net"], fs: { deny: ["**/assets-private/**", "**/dev-assets/**", ".env", ".env.*", "*.pem", "*.key", "**/.git/**"] } } : {}), proxy: gameProxy },
  // Always-on server serves the static build through `vite preview` (same proxy and host rules).
  preview: { ...(tunnel ? { allowedHosts: [".trycloudflare.com", ".ts.net"] } : {}), proxy: gameProxy },
});
