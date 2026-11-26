/**
 * Layout check for the in-game sidebar and seat nicknames.
 * Uses a private Vite + game server. Does not touch the public 8787/5173 listeners.
 *
 *   node .superpowers/sdd/hud-sidebar/check.mjs http://127.0.0.1:15221
 */
import { mkdirSync } from "node:fs";
import { createRequire } from "node:module";
import { dirname, join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const repo = join(here, "../../..");
const { chromium } = createRequire(pathToFileURL(join(repo, "client/package.json")))("playwright");

const base = process.argv[2] ?? "http://127.0.0.1:15221";
const outDir = here;
mkdirSync(outDir, { recursive: true });
const nickname = "가나다라마바사아자차카타";
const viewports = [[568, 320], [667, 375]];

function overlaps(a, b) {
  const w = Math.min(a.right, b.right) - Math.max(a.left, b.left);
  const h = Math.min(a.bottom, b.bottom) - Math.max(a.top, b.top);
  return w > 1 && h > 1;
}

const browser = await chromium.launch({ args: ["--use-angle=swiftshader", "--enable-unsafe-swiftshader"] });
const failures = [];

for (const [width, height] of viewports) {
  const page = await browser.newPage({ viewport: { width, height }, hasTouch: true });
  await page.addInitScript(name => {
    localStorage.setItem("trickcal.notice.v1", "1");
    localStorage.setItem("trickcal.nickname", name);
    localStorage.setItem("trickcal.apostle", JSON.stringify({ apostle: "클로에", personality: null }));
    if (!sessionStorage.getItem("trickcal.sidebar.boot")) {
      sessionStorage.removeItem("trickcal.sidebar.open");
      sessionStorage.setItem("trickcal.sidebar.boot", "1");
    }
  }, nickname);
  await page.goto(base);
  await page.locator("[data-practice]:not([disabled])").click({ timeout: 20000 });
  await page.locator("button.hand-tile:not([disabled])").first().waitFor({ timeout: 60000 });
  await page.locator("[data-sidebar-toggle]").click();
  await page.locator(".quick-sidebar [data-setting='noCalls']").click();
  const pressed = await page.locator(".quick-sidebar [data-setting='noCalls']").getAttribute("aria-pressed");
  if (pressed !== "true") failures.push(`${width}x${height} noCalls did not toggle`);

  const stored = await page.evaluate(() => sessionStorage.getItem("trickcal.sidebar.open"));
  if (stored !== "1") failures.push(`${width}x${height} sessionStorage was ${stored}`);
  const report = await page.evaluate(name => {
    for (const el of document.querySelectorAll(".seat-nickname")) el.textContent = name;
    const rect = el => {
      const r = el.getBoundingClientRect();
      return { left: r.left, top: r.top, right: r.right, bottom: r.bottom, width: r.width, height: r.height };
    };
    const nicknames = [...document.querySelectorAll(".seat-nickname")].map(el => ({
      text: el.textContent,
      slot: el.closest(".seat-card")?.dataset.slot,
      rect: rect(el),
      clipped: el.scrollWidth > el.clientWidth + 1 || el.scrollHeight > el.clientHeight + 1,
    }));
    const targets = [...document.querySelectorAll(".quick-sidebar > button, .quick-sidebar .quick-toggle")].map(el => ({
      text: el.textContent,
      rect: rect(el),
    }));
    const seats = [...document.querySelectorAll(".seat-card")].map(el => ({ slot: el.dataset.slot, rect: rect(el) }));
    const dora = document.querySelector(".hud-info");
    const hand = [...document.querySelectorAll("button.hand-tile")].map(rect);
    const hint = document.querySelector(".table-hint");
    const stage = document.querySelector(".table-stage");
    return {
      nicknames,
      targets,
      seats,
      dora: dora ? rect(dora) : null,
      hand,
      hint: hint ? rect(hint) : null,
      stage: stage ? rect(stage) : null,
      expanded: document.querySelector("[data-sidebar-toggle]")?.getAttribute("aria-expanded"),
    };
  }, nickname);

  const problems = [];
  if (report.nicknames.length !== 4) problems.push(`nicknames ${report.nicknames.length}`);
  for (const nick of report.nicknames) {
    if (nick.text !== nickname) problems.push(`${nick.slot} nickname text`);
    if (nick.clipped) problems.push(`${nick.slot} nickname clipped`);
    if (nick.rect.left < -1 || nick.rect.top < -1 || nick.rect.right > width + 1 || nick.rect.bottom > height + 1) {
      problems.push(`${nick.slot} nickname outside viewport`);
    }
  }
  if (!report.dora || report.dora.left > 24) problems.push(`dora not top-left (${report.dora?.left})`);
  const left = report.seats.find(seat => seat.slot === "left");
  const right = report.seats.find(seat => seat.slot === "right");
  if (report.stage && left) {
    const mid = report.stage.top + report.stage.height * 0.5;
    if (Math.abs(left.rect.top + left.rect.height / 2 - mid) > report.stage.height * 0.18) problems.push("left seat not mid-edge");
  }
  if (report.stage && right) {
    const mid = report.stage.top + report.stage.height * 0.5;
    if (Math.abs(right.rect.top + right.rect.height / 2 - mid) > report.stage.height * 0.18) problems.push("right seat not mid-edge");
  }
  // The centre score and the right-wall remainder are drawn on the canvas, so DOM overlap checks miss them.
  if (report.stage) {
    const centre = {
      left: report.stage.left + report.stage.width * 0.42,
      right: report.stage.left + report.stage.width * 0.70,
      top: report.stage.top + report.stage.height * 0.28,
      bottom: report.stage.top + report.stage.height * 0.62,
    };
    for (const nick of report.nicknames) {
      if (nick.slot === "bottom") continue;
      if (overlaps(nick.rect, centre)) problems.push(`${nick.slot} nickname covers centre score`);
    }
  }
  const rightNick = report.nicknames.find(nick => nick.slot === "right");
  if (right && rightNick && rightNick.rect.top + 1 >= right.rect.top + right.rect.height * 0.45) {
    problems.push("right nickname covers wall count");
  }
  for (const target of report.targets) {
    if (target.rect.width < 43.5 || target.rect.height < 43.5) problems.push(`${target.text} ${Math.round(target.rect.width)}x${Math.round(target.rect.height)}`);
    if (target.rect.left < -1 || target.rect.right > width + 1 || target.rect.bottom > height + 1) problems.push(`${target.text} outside`);
  }
  const obstacles = [
    ["dora", report.dora],
    ["hint", report.hint],
    ...report.hand.map((rect, i) => [`hand${i}`, rect]),
    ...report.targets.map(target => [`btn:${target.text}`, target.rect]),
    ...report.seats.map(seat => [`seat:${seat.slot}`, seat.rect]),
  ].filter(entry => entry[1]);
  for (const nick of report.nicknames) {
    for (const [label, rect] of obstacles) {
      if (label === `seat:${nick.slot}`) continue;
      if (overlaps(nick.rect, rect)) problems.push(`${nick.slot} nickname covers ${label}`);
    }
  }
  for (const target of report.targets) {
    if (report.dora && overlaps(target.rect, report.dora)) problems.push(`${target.text} covers dora`);
    if (report.hint && overlaps(target.rect, report.hint)) problems.push(`${target.text} covers hint`);
    report.hand.forEach((rect, i) => {
      if (overlaps(target.rect, rect)) problems.push(`${target.text} covers hand${i}`);
    });
    for (const seat of report.seats) {
      if (overlaps(target.rect, seat.rect)) problems.push(`${target.text} covers seat ${seat.slot}`);
    }
  }
  if (report.expanded !== "true") problems.push("sidebar not open");
  await page.screenshot({ path: join(outDir, `open-${width}x${height}.png`) });
  await page.reload();
  await page.locator("button.hand-tile").first().waitFor({ timeout: 60000 });
  const kept = await page.locator("[data-sidebar-toggle]").getAttribute("aria-expanded");
  if (kept !== "true") problems.push(`refresh did not keep sidebar open (${kept}, stored ${await page.evaluate(() => sessionStorage.getItem("trickcal.sidebar.open"))})`);
  await page.keyboard.press("Escape");
  if (problems.length) failures.push(`${width}x${height}: ${problems.join("; ")}`);
  else console.log(`${width}x${height} ok`);
  console.log(JSON.stringify({ width, height, problems, stage: report.stage, nicknames: report.nicknames, dora: report.dora }));
  await page.close();
}

await browser.close();
if (failures.length) {
  console.error(failures.join("\n"));
  process.exit(1);
}
