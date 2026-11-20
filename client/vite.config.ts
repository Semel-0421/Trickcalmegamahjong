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

export default defineConfig({
  plugins: [privateAtlas()],
  test: { environment: "jsdom" },
  server: { proxy: { "/ws": { target: process.env.TRICKCAL_WS ?? "ws://127.0.0.1:8787", ws: true } } },
});
