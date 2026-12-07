// Options window probe: gear + dialog control sizes and HUD overlap on the lobby, room and table.
//   node options-probe.mjs http://127.0.0.1:5188 [--out DIR]
import { chromium, devices } from "playwright";
import { mkdirSync, writeFileSync } from "node:fs";
import { resolve } from "node:path";
import { passOpening } from "../../client/scripts/pass-opening.mjs";

const argv = process.argv.slice(2);
const base = argv.find(a => /^https?:/.test(a));
const out = resolve(argv.includes("--out") ? argv[argv.indexOf("--out") + 1] : ".superpowers/sdd/options");
mkdirSync(out, { recursive: true });
const sleep = ms => new Promise(r => setTimeout(r, ms));
const VIEWS = [
  { name: "desktop-1280x720", ctx: { viewport: { width: 1280, height: 720 }, hasTouch: true } },
  { name: "phone-812x375", ctx: { viewport: { width: 812, height: 375 }, hasTouch: true, isMobile: true, deviceScaleFactor: 2 } },
  { name: "phone-667x375", ctx: { viewport: { width: 667, height: 375 }, hasTouch: true, isMobile: true, deviceScaleFactor: 2 } },
  { name: "iphone-se-landscape", ctx: { ...devices["iPhone SE landscape"] } },
  { name: "pixel-7-landscape", ctx: { ...devices["Pixel 7 landscape"] } },
];

const measure = (sel) => {
  const rect = e => { const r = e.getBoundingClientRect(); return { x: r.x, y: r.y, w: r.width, h: r.height }; };
  const vis = e => { const r = e.getBoundingClientRect(); const s = getComputedStyle(e); return r.width > 0 && r.height > 0 && s.visibility !== "hidden" && s.display !== "none"; };
  const root = document.querySelector(sel);
  if (!root) return null;
  return [...root.querySelectorAll("button, input")].filter(vis).map(e => ({ t: (e.getAttribute("aria-label") || e.textContent || e.type).trim().slice(0, 20), ...rect(e) }));
};
const small = list => list.filter(c => c.w < 43.5 || c.h < 43.5);
const hit = (a, b) => a.x < b.x + b.w && b.x < a.x + a.w && a.y < b.y + b.h && b.y < a.y + a.h;

const phase = argv.includes("--phase") ? argv[argv.indexOf("--phase") + 1] : "table";
const results = [];
const browser = await chromium.launch();
const only = argv.includes("--only") ? argv[argv.indexOf("--only") + 1] : "";
for (const v of VIEWS.filter(x => !only || x.name === only)) {
  let ctx = await browser.newContext(v.ctx);
  let page = await ctx.newPage();
  const note = (id, ok, text) => { results.push({ view: v.name, id, ok, text }); console.log(v.name, id, ok ? "pass" : "FAIL", text); };
  await page.addInitScript(() => { localStorage.setItem("trickcal.nickname", "tester"); localStorage.setItem("trickcal.notice.v1", "1"); });
  await page.goto(base);
  await passOpening(page);
  const modal = page.locator("dialog.nickname-modal[open]");
  if (await modal.count()) { await page.fill("#first-nickname", "tester"); await page.locator("dialog.nickname-modal button[type=submit]").click(); }
  // lobby gear + dialog
  const gear = page.locator(".lobby [data-open-options]");
  const gb = await gear.boundingBox();
  note("lobby-gear", gb && gb.width >= 43.5 && gb.height >= 43.5, `gear ${Math.round(gb?.width)}x${Math.round(gb?.height)}`);
  await gear.click();
  await page.waitForSelector("dialog.options-dialog[open]");
  const ctrls = await page.evaluate(measure, "dialog.options-dialog");
  note("dialog-controls", small(ctrls).length === 0, `${ctrls.length} controls${small(ctrls).length ? ", small: " + small(ctrls).map(c => `${c.t} ${c.w.toFixed(0)}x${c.h.toFixed(0)}`).join("|") : ""}`);
  const db = await page.locator("dialog.options-dialog").boundingBox();
  const vp = page.viewportSize();
  note("dialog-fits", db.x >= 0 && db.y >= 0 && db.x + db.width <= vp.width + 0.5 && db.y + db.height <= vp.height + 0.5, `dialog ${Math.round(db.width)}x${Math.round(db.height)} in ${vp.width}x${vp.height}`);
  if (/1280|812/.test(v.name)) await page.screenshot({ path: resolve(out, `options-dialog-${v.name}.png`) });
  // effects slider changes saved value, Escape returns focus
  await page.getByRole("button", { name: "소리", exact: true }).click();
  await page.locator(".opt-range").nth(1).fill("40");
  note("persist", (await page.evaluate(() => JSON.parse(localStorage.getItem("trickcal.options")).sfxVolume)) === 40, "sfxVolume saved 40");
  await page.keyboard.press("Escape");
  note("focus-return", await page.evaluate(() => document.activeElement?.matches("[data-open-options]")), "focus back on gear");
  // lobby gear vs the fullscreen toggle and other controls
  const overlapNow = (scope) => page.evaluate((sc) => {
    const g = document.querySelector(`${sc} [data-open-options]`).getBoundingClientRect();
    const hit = e => { const b = e.getBoundingClientRect(); return b.width > 0 && b.height > 0 && b.x < g.x + g.width && g.x < b.x + b.width && b.y < g.y + g.height && g.y < b.y + b.height; };
    return [...document.querySelectorAll(`${sc} button, ${sc} input, ${sc} a, .fullscreen-toggle`)].filter(e => !e.matches("[data-open-options]") && hit(e)).map(e => e.className || e.tagName);
  }, scope);
  const lh = await overlapNow(".lobby");
  note("lobby-gear-overlap", lh.length === 0, lh.join(",") || "clear");
  // room via create (run with --phase room after the table phase: open rooms would capture quick start)
  if (phase === "room") {
  await page.locator("[data-create]").click();
  await page.waitForSelector(".room", { timeout: 15000 });
  const rg = await page.locator(".room [data-open-options]").boundingBox();
  note("room-gear", rg && rg.width >= 43.5 && rg.height >= 43.5, `gear ${Math.round(rg?.width)}x${Math.round(rg?.height)}`);
  const rh = await overlapNow(".room");
  note("room-gear-overlap", rh.length === 0, rh.join(",") || "clear");
  await page.screenshot({ path: resolve(out, `room-${v.name}.png`) });
  await ctx.close();
  continue;
  }
  await ctx.close();
  ctx = await browser.newContext(v.ctx);
  page = await ctx.newPage();
  await page.addInitScript(() => { localStorage.setItem("trickcal.notice.v1", "1"); });
  await page.goto(base);
  await passOpening(page);
  if (await page.locator("dialog.nickname-modal[open]").count()) { await page.fill("#first-nickname", "tester"); await page.locator("dialog.nickname-modal button[type=submit]").click(); }
  await sleep(800);
  // table via practice
  await page.fill("#nickname", "tester");
  await page.locator("[data-home-apostle]").click();
  await page.locator(".apostle-dialog [data-apostle]").first().click();
  await page.locator(".apostle-dialog [data-apostle-ok]").click();
  await page.waitForSelector(".apostle-dialog:not([open])", { state: "attached", timeout: 15000 });
  await sleep(800);
  await page.locator("[data-public-rooms]").click();
  await page.locator("[data-practice]").click();
  await page.waitForSelector(".table-screen.is3d, .table-screen", { timeout: 20000 }).catch(async e => { await page.screenshot({ path: resolve(out, "probe-fail.png") }); throw e; });
  await sleep(4000);
  const tg = page.locator(".table-screen [data-open-options]");
  const tb = await tg.boundingBox();
  note("table-gear", tb && tb.width >= 43.5 && tb.height >= 43.5, `gear ${Math.round(tb?.width)}x${Math.round(tb?.height)}`);
  const hud = await page.evaluate(() => {
    const r = e => { const b = e.getBoundingClientRect(); return { x: b.x, y: b.y, w: b.width, h: b.height, t: e.className }; };
    const g = document.querySelector(".table-screen [data-open-options]").getBoundingClientRect();
    const sel = ".seat-card, .hud-info, .hand-row, .own-actions, .action-bar, .table-hint, .quick-toggle, .fullscreen-toggle";
    return { g: { x: g.x, y: g.y, w: g.width, h: g.height }, others: [...document.querySelectorAll(sel)].filter(e => { const b = e.getBoundingClientRect(); return b.width > 0 && b.height > 0 && getComputedStyle(e).visibility !== "hidden"; }).map(r) };
  });
  const hits = hud.others.filter(o => hit(hud.g, o));
  note("table-gear-overlap", hits.length === 0, hits.length ? hits.map(h => h.t).join(",") : `clear of ${hud.others.length} HUD elements`);
  await tg.click();
  await page.waitForSelector("dialog.options-dialog[open]");
  // survive re-render: wait for a server update (bots move), dialog must stay
  await page.locator(".opt-range").first().fill("55");
  await sleep(3500);
  const still = await page.evaluate(() => ({ n: document.querySelectorAll("dialog.options-dialog[open]").length, v: document.querySelector(".opt-range")?.value, inBody: document.querySelector("dialog.options-dialog")?.parentElement === document.body }));
  note("rerender", still.n === 1 && still.v === "55" && still.inBody, JSON.stringify(still));
  const tctrls = await page.evaluate(measure, "dialog.options-dialog");
  note("table-dialog-controls", small(tctrls).length === 0, `${tctrls.length} controls`);
  if (/1280|812/.test(v.name)) await page.screenshot({ path: resolve(out, `options-dialog-table-${v.name}.png`) });
  await page.keyboard.press("Escape");
  // quick bar still >= 44 and clear of HUD
  const qb = await page.evaluate(() => [...document.querySelectorAll(".quick-toggle, .stage-menu summary")].filter(e => e.getBoundingClientRect().width > 0).map(e => { const b = e.getBoundingClientRect(); return { t: e.textContent.trim(), w: b.width, h: b.height }; }));
  note("quickbar-size", qb.every(c => c.w >= 43.5 && c.h >= 43.5), qb.filter(c => c.w < 43.5 || c.h < 43.5).map(c => `${c.t} ${c.w.toFixed(0)}x${c.h.toFixed(0)}`).join("|") || `${qb.length} ok`);
  await page.screenshot({ path: resolve(out, `table-${v.name}.png`) });
  await ctx.close();
}
await browser.close();
writeFileSync(resolve(out, `options-probe-${phase}.json`), JSON.stringify(results, null, 2));
process.exit(results.some(r => !r.ok) ? 1 : 0);
