// Loads every screen at every size, with and without the fullscreen toggle clicked,
// and asserts that the page itself never scrolls. Needs `npm run dev` and the game server.
// Use a private game server with TRICKCAL_BOT_MS=0 for this check; the default paced bots
// can take longer than the per-match deadline. Set BASE_URL to that server's Vite client.
import { mkdirSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { chromium } from "playwright";

const BASE_URL = process.env.BASE_URL ?? "http://localhost:5173";
const root = dirname(fileURLToPath(import.meta.url));
const OUT = resolve(process.env.SCROLL_SCREENSHOTS ?? resolve(root, "../../.superpowers/sdd/ui-home"));
mkdirSync(OUT, { recursive: true });
const ALL_SIZES = [[1280, 720], [1366, 768], [1920, 1080], [812, 375], [667, 375]];
const SIZES = process.env.SIZE ? ALL_SIZES.filter(([w, h]) => `${w}x${h}` === process.env.SIZE) : ALL_SIZES;
const PASSES = process.env.FS ? [process.env.FS === "1"] : [false, true];
const WAIT_MS = 120_000;
const SETTINGS = JSON.stringify({ autoWin: true, noCalls: true, autoDiscard: true, soundOff: true });
const gone = () => new Promise(r => setTimeout(r, 400));

async function launch() {
  const args = ["--use-angle=swiftshader", "--enable-unsafe-swiftshader", "--ignore-gpu-blocklist"];
  try { return await chromium.launch({ args }); } catch { return chromium.launch({ channel: "msedge", args }); }
}

let failures = 0;
function report(ok, screen, w, h, m, tag) {
  if (!ok) failures++;
  console.log(`${ok ? "PASS" : "FAIL"} ${screen}${tag} ${w}x${h} scrollH=${m.scrollH} innerH=${m.innerH}${m.note ? " " + m.note : ""}`);
}

async function measure(page, extra) {
  return page.evaluate(([withTable]) => {
    const se = document.scrollingElement;
    const footer = document.querySelector("footer");
    const fr = footer?.getBoundingClientRect();
    const box = s => [...document.querySelectorAll(s)].filter(e => e.getClientRects().length).map(e => e.getBoundingClientRect());
    const hit = (a, b) => a.left < b.right && a.right > b.left && a.top < b.bottom && a.bottom > b.top;
    const notes = [];
    const onTable = !!document.querySelector(".table-screen");
    const footerClipped = !fr || fr.height <= 0 || fr.bottom > innerHeight + 0.5 || fr.top < 0;
    // The table (and the hand-result overlay on it) intentionally has no footer.
    // Lobby, room and game over still keep a visible footer.
    if (onTable) {
      if (fr && footerClipped) notes.push("footer-not-visible");
    } else if (footerClipped) notes.push("footer-not-visible");
    const main = document.querySelector("main");
    if (main && (main.scrollHeight > main.clientHeight + 1 || main.scrollWidth > main.clientWidth + 1)) notes.push("main-clipped");
    if (se.scrollWidth > innerWidth) notes.push("page-wider");
    const panel = document.querySelector(".hand-result")?.getBoundingClientRect();
    if (panel && (panel.top < 0 || panel.bottom > innerHeight + 0.5)) notes.push("result-outside");
    const fs = document.querySelector(".fullscreen-toggle");
    if (fs && withTable) {
      const f = fs.getBoundingClientRect();
      for (const r of box(".seat-card, .quick-settings, .quick-toggle")) if (hit(f, r)) { notes.push("fullscreen-overlap"); break; }
    }
    return { scrollH: se.scrollHeight, innerH: innerHeight, scrollW: se.scrollWidth, innerW: innerWidth, notes, hasToggle: !!fs };
  }, [extra === "table"]);
}

async function check(page, screen, w, h, fsPass) {
  await gone();
  const m = await measure(page, screen);
  const tag = fsPass ? "+fs" : "";
  m.note = m.notes.join(",");
  const ok = m.scrollH <= m.innerH && !m.notes.length;
  report(ok, screen, w, h, m, tag);
  await page.screenshot({ path: resolve(OUT, `fix-8-${screen}${tag}-${w}x${h}.png`) });
}

async function enterNickname(page) {
  await page.fill("#nickname", "점검봇");
}

async function pickApostle(page) {
  await page.waitForSelector(".apostle-grid button[data-apostle]", { timeout: 15000 });
  const buttons = page.locator(".apostle-grid button[data-apostle]");
  const n = await buttons.count();
  for (let i = 0; i < n; i++) {
    await buttons.nth(i).click();
    const select = page.locator('select[name="personality"]');
    if (await select.count()) continue;
    return;
  }
}

async function runSize(browser, w, h, fsPass) {
  const context = await browser.newContext({ viewport: { width: w, height: h }, hasTouch: w < 900, isMobile: false });
  await context.addInitScript(s => {
    try {
      localStorage.setItem("trickcal.quickSettings", s);
      localStorage.setItem("trickcal.notice.v1", "1");
      localStorage.setItem("trickcal.nickname", "점검봇");
    } catch {}
  }, SETTINGS);
  try {
    const page = await context.newPage();
    page.on("dialog", d => d.accept());
    const goto = async () => {
      await page.goto(BASE_URL, { waitUntil: "domcontentloaded" });
      await page.waitForSelector(".lobby", { timeout: 20000 });
      const notice = page.locator("dialog.notice-modal[open] button").first();
      if (await notice.count()) await notice.click();
      const nick = page.locator("dialog.nickname-modal[open] input").first();
      if (await nick.count()) {
        await nick.fill("점검봇");
        await page.locator("dialog.nickname-modal[open] button").first().click();
      }
      if (fsPass) {
        await page.locator(".lobby [data-open-options]").click({ timeout: 3000 }).catch(() => {});
        await page.getByRole("button", { name: "전체화면", exact: true }).click({ timeout: 3000 }).catch(() => {});
        await page.getByRole("button", { name: "설정 닫기" }).click({ timeout: 3000 }).catch(() => {});
      }
      await page.waitForFunction(() => document.querySelector("#nickname") && !document.querySelector("dialog[open]"), null, { timeout: 5000 }).catch(() => {});
    };
    // Lobby, then a room (picker before and after choosing an apostle).
    await goto();
    await check(page, "lobby", w, h, fsPass);
    await enterNickname(page);
    await page.waitForFunction(() => !document.querySelector("[data-create]").disabled, null, { timeout: 15000 });
    await page.click("[data-create]");
    await page.waitForSelector("[data-open-room-apostle]", { timeout: 15000 });
    await check(page, "room-picker-closed", w, h, fsPass);
    await page.locator("[data-room-settings]").click();
    await page.locator('.room-settings-dialog input[name="public"]').evaluate(input => { input.checked = false; });
    await page.locator('.room-settings-dialog input[name="대국 길이"][value="Tonpuu"]').evaluate(input => { input.checked = true; });
    await page.locator("[data-room-settings-ok]").click();
    await page.waitForFunction(() => document.querySelector(".room-settings")?.textContent.includes("비공개 방"));
    await page.locator("[data-open-room-apostle]").click();
    await pickApostle(page);
    await check(page, "room-picker-open", w, h, fsPass);
    await page.locator(".room [data-select-apostle]:not([disabled])").click();
    await page.locator("[data-start]:not([disabled])").click();
    await page.waitForSelector(".table-screen", { timeout: 30000 });
    await check(page, "table", w, h, fsPass);
    const want = { "hand-result": false, gameover: false };
    if (process.env.QUICK) return;
    const deadline = Date.now() + WAIT_MS * 2;
    while (!(want["hand-result"] && want.gameover) && Date.now() < deadline) {
      if (!want["hand-result"] && await page.locator(".hand-result").count()) {
        await check(page, "hand-result", w, h, fsPass);
        want["hand-result"] = true;
      }
      await page.locator(".hand-result > button").click({ timeout: 300 }).catch(() => {});
      if (await page.locator(".game-over").count()) {
        await check(page, "gameover", w, h, fsPass);
        want.gameover = true;
        break;
      }
      // unblock auto play when it stops (riichi/kan choices, call prompts)
      await page.locator('.action-bar button[data-action="Pass"]').first().click({ timeout: 300 }).catch(() => {});
      await page.locator("button.hand-tile:not([disabled]):not([data-inspect])").last().click({ timeout: 300 }).catch(() => {});
      await page.waitForTimeout(500);
    }
    for (const [screen, ok] of Object.entries(want)) {
      if (!ok) {
        failures++;
        console.log(`FAIL ${screen}${fsPass ? "+fs" : ""} ${w}x${h} scrollH=? innerH=? not reached within ${WAIT_MS * 2 / 1000}s; verify the local server uses TRICKCAL_BOT_MS=0`);
      }
    }
  } finally {
    await context.close();
  }
}

const browser = await launch();
for (const fsPass of PASSES) {
  for (const [w, h] of SIZES) {
    try { await runSize(browser, w, h, fsPass); } catch (error) {
      failures++;
      console.log(`FAIL setup${fsPass ? "+fs" : ""} ${w}x${h} scrollH=? innerH=? ${String(error)}`);
    }
  }
}
await browser.close();
console.log(failures ? `${failures} failing case(s)` : "all cases pass");
process.exit(failures ? 1 : 0);
