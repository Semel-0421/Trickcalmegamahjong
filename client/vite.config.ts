import { createReadStream, existsSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { defineConfig, type Plugin } from "vitest/config";

const clientRoot = dirname(fileURLToPath(import.meta.url));

/** Dev-only. The Hungeul atlas stays out of git and out of the production bundle. */
function privateAtlas(): Plugin {
  const file = resolve(clientRoot, "assets-private/tiles/atlas.png");
  return {
    name: "private-tile-atlas",
    configureServer(server) {
      server.middlewares.use("/tiles/private-atlas.png", (req, res, next) => {
        if (!existsSync(file)) return next();
        res.setHeader("Content-Type", "image/png");
        createReadStream(file).pipe(res);
      });
    },
  };
}

const tunnel = process.env.TUNNEL === "1";

export default defineConfig({
  plugins: tunnel ? [{
    name: "block-private-atlas",
    configureServer(server) {
      server.middlewares.use((req, res, next) => {
        let path: string;
        try { path = decodeURIComponent((req.url ?? "").split("?")[0]); }
        catch { res.statusCode = 400; res.end(); return; }
        if (path.includes("assets-private") || path === "/tiles/private-atlas.png") {
          res.statusCode = 404;
          res.end();
          return;
        }
        next();
      });
    },
  }] : [privateAtlas()],
  test: { environment: "jsdom" },
  server: { ...(tunnel ? { allowedHosts: [".trycloudflare.com"], fs: { deny: ["**/assets-private/**", ".env", ".env.*", "*.pem", "*.key", "**/.git/**"] } } : {}), proxy: { "/ws": { target: process.env.TRICKCAL_WS ?? "ws://127.0.0.1:8787", ws: true } } },
});
