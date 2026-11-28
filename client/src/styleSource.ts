import { readFileSync } from "node:fs";
import { resolve } from "node:path";

/** Test helper: style.css is only @import lines, so read the imported files in order. */
export function readStyleCss(): string {
  const entry = resolve(__dirname, "style.css");
  const imports = [...readFileSync(entry, "utf8").matchAll(/@import\s+"([^"]+)";/g)];
  return imports.map(m => readFileSync(resolve(__dirname, m[1]!), "utf8")).join("\n");
}
