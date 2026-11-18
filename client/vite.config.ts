import { defineConfig } from "vitest/config";

export default defineConfig({
  test: { environment: "jsdom" },
  server: { proxy: { "/ws": { target: "ws://127.0.0.1:8787", ws: true } } },
});
