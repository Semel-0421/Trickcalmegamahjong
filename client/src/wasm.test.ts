// @vitest-environment node
import { existsSync, readFileSync } from "node:fs";
import { expect, test } from "vitest";

test("wasm engine version", async () => {
  const p = new URL("./wasm/engine_wasm_bg.wasm", import.meta.url);
  expect(existsSync(p), "run: python tools/build_wasm.py").toBe(true);
  const wasm = await import("./wasm/engine_wasm.js");
  wasm.initSync({ module: readFileSync(p) });
  expect(wasm.engine_version()).toBe("0.1.0");
});
