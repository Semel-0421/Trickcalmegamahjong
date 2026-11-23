import { createReadStream, existsSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { defineConfig, type Plugin } from "vitest/config";

const clientRoot = dirname(fileURLToPath(import.meta.url));
/**
 * Base for the gitignored assets-private/ and dev-assets/ folders. Deploy worktrees and fresh checkouts
 * do not have them, so the launchers point this at the main checkout's client dir.
 */
const privateRoot = resolve(process.env.TRICKCAL_PRIVATE_CLIENT_DIR || clientRoot);

/** The Hungeul atlas stays out of git and out of the production bundle (dev server only). */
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

/** Remixed BGM (docs/plans/12_bgm-riichi-remix.md) stays out of git and out of the production bundle (dev server only). */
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

/**
 * Tunnel mode (alpha testers): private alpha, user decision 2026-11-24. Testers get the full dev version,
 * including the private tile atlas and the remixed BGM. Only the two middleware routes
 * (/tiles/private-atlas.png and /dev-bgm/...) expose files; the raw folders, secrets and .git stay blocked.
 */
function blockRawPrivatePaths(): Plugin {
  return {
    name: "block-raw-private-paths",
    configureServer(server) {
      server.middlewares.use((req, res, next) => {
        let path: string;
        try { path = decodeURIComponent((req.url ?? "").split("?")[0]).replace(/\\/g, "/"); }
        catch { res.statusCode = 400; res.end(); return; }
        if (/assets-private|dev-assets|(^|\/)\.env|\.(pem|key)$|(^|\/)\.git(\/|$)/i.test(path)) {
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
  plugins: tunnel ? [blockRawPrivatePaths(), privateAtlas(), devBgm()] : [privateAtlas(), devBgm()],
  test: { environment: "jsdom" },
  server: { ...(tunnel ? { allowedHosts: [".trycloudflare.com"], fs: { deny: ["**/assets-private/**", "**/dev-assets/**", ".env", ".env.*", "*.pem", "*.key", "**/.git/**"] } } : {}), proxy: { "/ws": { target: process.env.TRICKCAL_WS ?? "ws://127.0.0.1:8787", ws: true } } },
});
