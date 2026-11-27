/**
 * Nickname-under-portrait check for a private Vite server.
 *   node .superpowers/sdd/cursor-nickname-nov26/check.mjs http://127.0.0.1:15241
 *
 * Asserts, at 568×320 and 667×375, that each nickname sits under its portrait
 * and misses the dora panel, score plate, wall tiles, hand, sidebar targets, and the other names.
 */
import { mkdirSync } from "node:fs";
import { createRequire } from "node:module";
import { dirname, join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const repo = join(here, "../../..");
const { chromium } = createRequire(pathToFileURL(join(repo, "client/package.json")))("playwright");

const base = process.argv[2] ?? "http://127.0.0.1:15241";
mkdirSync(here, { recursive: true });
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
    sessionStorage.removeItem("trickcal.sidebar.open");
  }, nickname);
  await page.goto(base);
  await page.locator("[data-practice]:not([disabled])").click({ timeout: 20000 });
  await page.locator("button.hand-tile:not([disabled])").first().waitFor({ timeout: 60000 });
  await page.locator("[data-sidebar-toggle]").click();
  await page.waitForTimeout(500);
  const report = await page.evaluate(name => {
    for (const el of document.querySelectorAll(".seat-nickname")) el.textContent = name;
    const rect = el => {
      const r = el.getBoundingClientRect();
      return { left: r.left, top: r.top, right: r.right, bottom: r.bottom, width: r.width, height: r.height };
    };
    const scene = window.__scene3d;
    const canvas = document.querySelector("canvas");
    const cr = canvas.getBoundingClientRect();
    const tiles = (scene?.tileRects?.() ?? [])
      .filter(t => t.zone === "wall" || t.zone === "dead")
      .map(t => ({ left: cr.x + t.x, top: cr.y + t.y, right: cr.x + t.x + t.width, bottom: cr.y + t.y + t.height }));
    let plate = null;
    const mesh = scene?.panelMesh;
    if (mesh && scene.project) {
      mesh.updateMatrixWorld(true);
      const half = 4.8;
      const pts = [[-half, 0, -half], [half, 0, -half], [half, 0, half], [-half, 0, half]].map(([x, y, z]) => {
        const v = mesh.position.clone().set(x, y, z).applyMatrix4(mesh.matrixWorld);
        const p = scene.project(v);
        return { x: cr.x + p.x, y: cr.y + p.y };
      });
      plate = {
        left: Math.min(...pts.map(p => p.x)),
        top: Math.min(...pts.map(p => p.y)),
        right: Math.max(...pts.map(p => p.x)),
        bottom: Math.max(...pts.map(p => p.y)),
      };
    }
    return {
      nicknames: [...document.querySelectorAll(".seat-nickname")].map(el => ({
        text: el.textContent,
        slot: el.closest(".seat-card")?.dataset.slot,
        rect: rect(el),
        clipped: el.scrollWidth > el.clientWidth + 1 || el.scrollHeight > el.clientHeight + 1,
      })),
      targets: [...document.querySelectorAll(".quick-sidebar > button, .quick-sidebar .quick-toggle")].map(el => ({
        text: (el.textContent ?? "").trim(),
        rect: rect(el),
      })),
      seats: [...document.querySelectorAll(".seat-card")].map(el => ({ slot: el.dataset.slot, rect: rect(el) })),
      dora: document.querySelector(".hud-info") ? rect(document.querySelector(".hud-info")) : null,
      hand: [...document.querySelectorAll("button.hand-tile")].map(rect),
      hint: document.querySelector(".table-hint") ? rect(document.querySelector(".table-hint")) : null,
      stage: document.querySelector(".table-stage") ? rect(document.querySelector(".table-stage")) : null,
      tiles,
      plate,
      expanded: document.querySelector("[data-sidebar-toggle]")?.getAttribute("aria-expanded"),
    };
  }, nickname);

  const round = r => r && ({
    l: Math.round(r.left), t: Math.round(r.top), r: Math.round(r.right), b: Math.round(r.bottom),
  });
  const problems = [];
  if (report.nicknames.length !== 4) problems.push(`nicknames ${report.nicknames.length}`);
  for (const nick of report.nicknames) {
    const seat = report.seats.find(s => s.slot === nick.slot);
    if (nick.text !== nickname) problems.push(`${nick.slot} nickname text`);
    if (nick.clipped) problems.push(`${nick.slot} nickname clipped`);
    if (nick.rect.left < -1 || nick.rect.top < -1 || nick.rect.right > width + 1 || nick.rect.bottom > height + 1) {
      problems.push(`${nick.slot} nickname outside viewport ${JSON.stringify(round(nick.rect))}`);
    }
    if (!seat) {
      problems.push(`${nick.slot} missing portrait`);
      continue;
    }
    if (nick.rect.top + 1 < seat.rect.bottom) {
      problems.push(`${nick.slot} nickname not under portrait nickTop=${Math.round(nick.rect.top)} portraitBottom=${Math.round(seat.rect.bottom)}`);
    }
    const overlapW = Math.min(nick.rect.right, seat.rect.right) - Math.max(nick.rect.left, seat.rect.left);
    if (overlapW < 8) problems.push(`${nick.slot} nickname not attached to portrait (overlap ${Math.round(overlapW)}px)`);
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
  for (const target of report.targets) {
    if (target.rect.width < 43.5 || target.rect.height < 43.5) problems.push(`${target.text} ${Math.round(target.rect.width)}x${Math.round(target.rect.height)}`);
    if (target.rect.left < -1 || target.rect.right > width + 1 || target.rect.bottom > height + 1) problems.push(`${target.text} outside`);
  }
  const obstacles = [
    ["dora", report.dora],
    ["hint", report.hint],
    ["plate", report.plate],
    ...report.hand.map((rect, i) => [`hand${i}`, rect]),
    ...report.tiles.map((rect, i) => [`wall${i}`, rect]),
    ...report.targets.map(target => [`btn:${target.text}`, target.rect]),
    ...report.seats.map(seat => [`seat:${seat.slot}`, seat.rect]),
  ].filter(entry => entry[1]);
  for (const nick of report.nicknames) {
    for (const [label, rect] of obstacles) {
      if (label === `seat:${nick.slot}`) continue;
      if (overlaps(nick.rect, rect)) problems.push(`${nick.slot} nickname covers ${label}`);
    }
    for (const other of report.nicknames) {
      if (other.slot <= nick.slot) continue;
      if (overlaps(nick.rect, other.rect)) problems.push(`${nick.slot} nickname covers ${other.slot} nickname`);
    }
  }
  for (const target of report.targets) {
    if (report.dora && overlaps(target.rect, report.dora)) problems.push(`${target.text} covers dora`);
    for (const seat of report.seats) {
      if (overlaps(target.rect, seat.rect)) problems.push(`${target.text} covers seat ${seat.slot}`);
    }
  }
  if (report.expanded !== "true") problems.push("sidebar not open");
  await page.screenshot({ path: join(here, `open-${width}x${height}.png`) });
  const coords = {
    width, height, problems,
    dora: round(report.dora),
    plate: round(report.plate),
    seats: Object.fromEntries(report.seats.map(s => [s.slot, round(s.rect)])),
    nicknames: Object.fromEntries(report.nicknames.map(n => [n.slot, round(n.rect)])),
    targets: report.targets.map(t => ({ text: t.text, ...round(t.rect), w: Math.round(t.rect.width), h: Math.round(t.rect.height) })),
    wallTiles: report.tiles.length,
  };
  console.log(JSON.stringify(coords));
  if (problems.length) failures.push(`${width}x${height}: ${problems.join("; ")}`);
  else console.log(`${width}x${height} ok`);
  await page.close();
}

await browser.close();
if (failures.length) {
  console.error(failures.join("\n"));
  process.exit(1);
}
