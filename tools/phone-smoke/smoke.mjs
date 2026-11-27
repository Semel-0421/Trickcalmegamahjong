// Phone smoke test (plan 14 step 1). Starts nothing: pass the base URL of a running client.
//   node smoke.mjs http://127.0.0.1:5199 [--out DIR] [--devices "iPhone SE,Pixel 7"] [--play-s 90] [--fps-s 10]
// Writes screenshots, results.json and auto-report.md into DIR.
import { mkdirSync, writeFileSync } from "node:fs";
import { createRequire } from "node:module";
import { resolve } from "node:path";

// Playwright is installed by the client package, whose lockfile owns the version.
const requireFromClient = createRequire(new URL("../../client/package.json", import.meta.url));
const { chromium, webkit, devices } = requireFromClient("playwright");

const argv = process.argv.slice(2);
const base = argv.find(a => /^https?:/.test(a));
const opt = (name, def) => {
  const i = argv.indexOf(`--${name}`);
  return i >= 0 ? argv[i + 1] : def;
};
if (!base) {
  console.error("usage: node smoke.mjs <baseUrl> [--out DIR] [--devices a,b] [--play-s 90] [--fps-s 10]");
  process.exit(2);
}
const OUT = resolve(opt("out", ".superpowers/sdd/14_phone"));
const PLAY_MS = Number(opt("play-s", "90")) * 1000;
const FPS_MS = Number(opt("fps-s", "10")) * 1000;
mkdirSync(OUT, { recursive: true });

// Assumed notch/home-bar insets in landscape (CSS px). Playwright cannot emulate env(safe-area-inset-*).
const ALL = [
  { name: "iPhone SE", insets: { l: 0, r: 0, t: 0, b: 0 } },
  { name: "iPhone 14", insets: { l: 44, r: 44, t: 0, b: 21 } },
  { name: "Pixel 7", insets: { l: 0, r: 0, t: 0, b: 0 } },
  { name: "Galaxy S9+", insets: { l: 0, r: 0, t: 0, b: 0 } },
  { name: "iPad Mini", insets: { l: 0, r: 0, t: 0, b: 20 } },
];
// Desktop sizes for the "zero overlap" check (P2.4); only run when named in --devices. Touch is on so the script can tap.
const DESKTOP = [
  { name: "Desktop 1280x720", insets: { l: 0, r: 0, t: 0, b: 0 }, desktop: { width: 1280, height: 720 } },
  { name: "Desktop 812x375", insets: { l: 0, r: 0, t: 0, b: 0 }, desktop: { width: 812, height: 375 } },
  { name: "Desktop 667x375", insets: { l: 0, r: 0, t: 0, b: 0 }, desktop: { width: 667, height: 375 } },
  { name: "Desktop 1000x640", insets: { l: 0, r: 0, t: 0, b: 0 }, desktop: { width: 1000, height: 640 } },
];
const wanted = opt("devices", "").split(",").map(s => s.trim()).filter(Boolean);
const DEVICES = [...ALL, ...DESKTOP].filter(d => (!wanted.length && !d.desktop) || wanted.includes(d.name));
const slug = s => s.toLowerCase().replace(/[^a-z0-9]+/g, "-").replace(/^-|-$/g, "");
const sleep = ms => new Promise(r => setTimeout(r, ms));

/** Result recorder: items keyed by checklist number. status: pass | fail | n/a | info */
function recorder() {
  const items = {};
  const add = (id, status, note = "") => {
    const prev = items[id];
    // fail wins over everything, pass over n/a/info
    const rank = { fail: 3, pass: 2, info: 1, "n/a": 0 };
    if (!prev || rank[status] > rank[prev.status]) items[id] = { status, note };
    else if (prev.status === status && note && !prev.note.includes(note)) prev.note += "; " + note;
  };
  return { items, add };
}

// ---- in-page helpers (serialised into the page) ----
const PAGE_HELPERS = () => {
  const visible = el => {
    const r = el.getBoundingClientRect();
    if (r.width <= 0 || r.height <= 0) return false;
    const s = getComputedStyle(el);
    return s.display !== "none" && s.visibility !== "hidden" && Number(s.opacity) > 0.05;
  };
  const rect = el => {
    const r = el.getBoundingClientRect();
    return { x: r.x, y: r.y, w: r.width, h: r.height };
  };
  window.__smoke = {
    visible,
    rect,
    q(sel) { return [...document.querySelectorAll(sel)].filter(visible).map(rect); },
    /** Interactive controls inside `scopeSel` (default whole page): size, in-viewport and elementFromPoint hit test. */
    controls(scopeSel) {
      const SEL = 'button, a[href], summary, select, [role="button"], [role="switch"], input, label';
      const scopes = scopeSel ? [...document.querySelectorAll(scopeSel)] : [document.body];
      const seen = new Set();
      const out = [];
      for (const sc of scopes) {
        for (const e of [sc, ...sc.querySelectorAll(SEL)]) {
          if (!e.matches(SEL) || seen.has(e)) continue;
          seen.add(e);
          if (e.matches(".hand-tile") || e.closest("#rotate-gate")) continue;
          if (e.tagName === "INPUT" && ["checkbox", "radio", "hidden"].includes(e.type)) continue; // measured through the label
          if (e.tagName === "LABEL" && !e.querySelector("input[type=checkbox], input[type=radio]")) continue;
          if (e.closest("dialog:not([open])") || !visible(e)) continue;
          let r = e.getBoundingClientRect();
          const fits = b => b.left >= -0.5 && b.top >= -0.5 && b.right <= innerWidth + 0.5 && b.bottom <= innerHeight + 0.5;
          const probe = () => document.elementFromPoint(r.x + r.width / 2, r.y + r.height / 2);
          let hit = probe();
          // Off-screen or covered (sticky sheet): the player scrolls it to the middle first.
          if (!fits(r) || !(hit && e.contains(hit))) { e.scrollIntoView({ block: "center", inline: "nearest" }); r = e.getBoundingClientRect(); hit = probe(); }
          const inView = fits(r);
          out.push({
            t: (e.getAttribute("aria-label") || e.textContent || e.id || e.getAttribute("name") || e.tagName).trim().replace(/\s+/g, " ").slice(0, 14),
            w: r.width, h: r.height, inView, tappable: inView && !!hit && e.contains(hit), why: `${Math.round(r.x)},${Math.round(r.y)} hit=${hit ? hit.tagName + "." + String(hit.className).slice(0, 24) : "none"}`,
          });
        }
      }
      return out;
    },
    /** Temporarily fills the action bar with realistic button sets and measures them (bots rarely offer calls). */
    synthBar() {
      const bar = document.querySelector(".action-bar");
      if (!bar) return null;
      const saved = bar.innerHTML;
      const sets = [["치", "퐁", "깡", "론", "통과"], ["리치", "쯔모", "능력", "취소"]];
      const out = [];
      for (const labels of sets) {
        bar.innerHTML = labels.map(l => `<button type="button" data-action="synthetic">${l}</button>`).join("");
        const t = window.__smoke.table();
        out.push({ labels, controls: window.__smoke.controls(".action-bar"), groups: t.groups, hand: t.hand });
      }
      bar.innerHTML = saved;
      return out;
    },
    gate() {
      const g = document.querySelector("#rotate-gate");
      const r = g.getBoundingClientRect();
      const s = getComputedStyle(g);
      const covers = s.display !== "none" && r.width >= innerWidth - 1 && r.height >= innerHeight - 1;
      return { shown: s.display !== "none", covers, text: g.textContent.trim().replace(/\s+/g, " ").slice(0, 40), appHidden: getComputedStyle(document.querySelector("#app")).display === "none", tiles: [...document.querySelectorAll(".own-hand .hand-tile")].filter(visible).length };
    },
    /** P1: seat portraits are square and clear of the 3D wall tiles. */
    portraits() {
      const cards = [...document.querySelectorAll(".seat-card")].filter(visible).map(rect);
      const canvas = document.querySelector(".table-canvas");
      const cr = canvas ? canvas.getBoundingClientRect() : { x: 0, y: 0 };
      const tiles = window.__scene3d?.tileRects?.() ?? [];
      const wall = tiles.filter(t => t.zone === "wall" || t.zone === "dead").map(t => ({ x: cr.x + t.x, y: cr.y + t.y, w: t.width, h: t.height }));
      const squares = cards.map(c => ({ w: c.w, h: c.h, ok: Math.abs(c.w - c.h) <= 1 }));
      const wallHits = [];
      for (const c of cards) for (const t of wall) {
        const w = Math.min(c.x + c.w, t.x + t.w) - Math.max(c.x, t.x), h = Math.min(c.y + c.h, t.y + t.h) - Math.max(c.y, t.y);
        if (w > 2 && h > 2) wallHits.push(Math.round(w * h));
      }
      const fs = [...document.querySelectorAll(".fullscreen-toggle")].filter(visible).map(rect);
      const fsHits = [];
      for (const c of cards) for (const f of fs) {
        const w = Math.min(c.x + c.w, f.x + f.w) - Math.max(c.x, f.x), h = Math.min(c.y + c.h, f.y + f.h) - Math.max(c.y, f.y);
        if (w > 0 && h > 0) fsHits.push(Math.round(w * h));
      }
      const meterEl = [...document.querySelectorAll(".ability-meter")].filter(visible)[0];
      let meter = null;
      if (meterEl && !document.querySelector(".toast")) {
        const r = meterEl.getBoundingClientRect();
        const top = document.elementFromPoint(r.x + r.width / 2, r.y + r.height / 2);
        const t = meterEl.querySelector(".ability-meter-text");
        const tr = t ? t.getBoundingClientRect() : r;
        meter = { inView: r.left >= 0 && r.top >= 0 && r.right <= innerWidth && r.bottom <= innerHeight, topmost: !!top && meterEl.contains(top), textClipped: !!t && t.scrollWidth > t.clientWidth + 1, text: t ? t.textContent : "", w: tr.width };
      }
      return { n: cards.length, squares, wallTiles: wall.length, wallHits, fsHits, meter };
    },
    table() {
      const hand =[...document.querySelectorAll(".own-hand .hand-tile")].filter(visible).map(e => {
        const r = rect(e);
        const hit = document.elementFromPoint(r.x + r.w / 2, r.y + r.h / 2);
        return { ...r, hit: !!hit && e.contains(hit), why: hit ? hit.tagName + "." + String(hit.className).slice(0, 30) : "none" };
      });
      const buttons = [...document.querySelectorAll(".action-bar button")].filter(visible).map(e => ({ ...rect(e), t: e.textContent.trim() }));
      const groups = {
        seat: [...document.querySelectorAll(".seat-card")].filter(visible).map(rect),
        dora: [...document.querySelectorAll(".hud-info")].filter(visible).map(rect),
        hand: [...document.querySelectorAll(".hand-row")].filter(visible).map(rect),
        buttons,
        hint: [...document.querySelectorAll(".table-hint")].filter(visible).map(rect),
        bar: [...document.querySelectorAll(".action-bar")].filter(visible).map(rect),
      };
      const other = [...document.querySelectorAll(".quick-toggle, .stage-menu summary")].filter(visible).map(e => ({ ...rect(e), t: e.textContent.trim() }));
      return {
        vw: innerWidth, vh: innerHeight,
        resultUp: !!document.querySelector(".result-layer"),
        dealing: !!document.querySelector(".table-screen.dealing"),
        is3d: !!document.querySelector(".table-screen.is3d"),
        hand, groups, other,
        handRowVisible: [...document.querySelectorAll(".hand-row, .own-hand")].some(visible),
        lowSpec: document.querySelector('[data-setting="lowSpec"]')?.getAttribute("aria-pressed") ?? null,
      };
    },
  };
};

function overlaps(a, b) {
  const w = Math.min(a.x + a.w, b.x + b.w) - Math.max(a.x, b.x);
  const h = Math.min(a.y + a.h, b.y + b.h) - Math.max(a.y, b.y);
  return w > 2 && h > 2 ? Math.round(w * h) : 0;
}

function checkOverlaps(groups) {
  const names = Object.keys(groups);
  const hits = [];
  for (let i = 0; i < names.length; i++) {
    for (let j = i; j < names.length; j++) {
      if ([names[i], names[j]].sort().join() === "bar,buttons") continue; // buttons sit inside their bar
      const A = groups[names[i]], B = groups[names[j]];
      for (let a = 0; a < A.length; a++) {
        for (let b = i === j ? a + 1 : 0; b < B.length; b++) {
          const area = overlaps(A[a], B[b]);
          if (area) hits.push(`${names[i]}#${a}/${names[j]}#${b}=${area}px2`);
        }
      }
    }
  }
  return hits;
}

async function shot(page, dir, name, notes) {
  const file = `${name}.png`;
  try {
    await page.waitForSelector(".toast", { state: "detached", timeout: 5000 }).catch(() => {}); // no error toast in screenshots
    await page.screenshot({ path: resolve(dir, file), timeout: 15000 });
    notes.shots.push(file);
  } catch (e) {
    notes.errors.push(`screenshot ${name}: ${String(e.message).split("\n")[0]}`);
  }
}

async function acceptNotice(page, notes) {
  const ok = page.locator("dialog.notice-modal button");
  try {
    await ok.waitFor({ state: "visible", timeout: 4000 });
    await ok.tap({ timeout: 5000 });
    await sleep(300);
  } catch { /* already accepted */ }
}

/** Measure every interactive control in `scope`: >= 44x44 CSS px and tappable (hit test at centre). */
async function ctl(page, rec, notes, id, screen, scope, menu = false) {
  const list = await page.evaluate(([s, m]) => {
    const details = m ? document.querySelector(".stage-menu") : null;
    const was = details?.open;
    if (details) details.open = true;
    const out = window.__smoke.controls(s).filter(c => !m || !c.t.endsWith("정보 보기"));
    if (details) details.open = was;
    return out;
  }, [scope, menu]);
  if (!list.length) { notes.errors.push(`${screen}: no controls found in ${scope ?? "page"}`); return list; }
  const small = list.filter(c => c.w < 43.95 || c.h < 43.95);
  const bad = list.filter(c => !c.tappable);
  const minW = Math.min(...list.map(c => c.w)), minH = Math.min(...list.map(c => c.h));
  notes.controls ??= {};
  const prev = notes.controls[screen];
  notes.controls[screen] = { n: (prev?.n ?? 0) + list.length, minW: Math.min(prev?.minW ?? 1e9, minW), minH: Math.min(prev?.minH ?? 1e9, minH) };
  const fmt = c => `${c.t} ${Math.round(c.w)}x${Math.round(c.h)}`;
  rec.add(id, small.length || bad.length ? "fail" : "pass",
    `${screen}: ${list.length} controls, min ${minW.toFixed(1)}x${minH.toFixed(1)}${small.length ? `; under 44px: ${small.map(fmt).join(" | ")}` : ""}${bad.length ? `; not tappable/in view: ${bad.map(c => `${fmt(c)} (${c.why})`).join(" | ")}` : ""}`);
  return list;
}

async function gateHidden(page) {
  return page.evaluate(() => getComputedStyle(document.querySelector("#rotate-gate")).display === "none");
}

/** Lobby, picker, public list, room, room settings: A1-A4 and (portrait) P1.1. Works in either orientation. */
async function lobbyFlow(page, dir, tag, rec, notes, vp, startGame, portrait) {
  const R = rec.add;
  const gateOff = async (where) => {
    if (!portrait) return;
    const ok = await gateHidden(page);
    R("P1.1", ok ? "pass" : "fail", `${where}: rotate gate ${ok ? "hidden" : "SHOWN"}`);
  };
  await page.waitForSelector(".lobby", { timeout: 20000 });
  await page.waitForSelector("[data-home-apostle]:not([disabled])", { timeout: 20000 }).catch(() => {});
  await sleep(500);
  await shot(page, dir, `${tag}-A0-lobby`, notes);
  await gateOff("lobby");

  // A1: first visit shows a nickname modal; check it fits, then fill it. Keyboard cannot be emulated, so check position.
  const modal = page.locator("dialog.nickname-modal[open]");
  if (await modal.count()) {
    const inp = modal.locator("input");
    const mb = await inp.boundingBox();
    const okb = await modal.locator("button").first().boundingBox();
    const fit = b => b && b.y >= 0 && b.y + b.height <= vp.h && b.x >= 0 && b.x + b.width <= vp.w;
    R("A1", fit(mb) && fit(okb) ? "pass" : "fail", `nickname modal input ${mb ? `${Math.round(mb.width)}x${Math.round(mb.height)}@y${Math.round(mb.y)}` : "missing"}, confirm in view=${!!fit(okb)}`);
    await ctl(page, rec, notes, "A4", "nickname dialog", "dialog.nickname-modal[open]");
    await shot(page, dir, `${tag}-A1-nickname-modal`, notes);
    await inp.tap();
    await inp.fill("스모크");
    await modal.locator("button").first().tap();
    await sleep(500);
  }
  const nick = page.locator("#nickname");
  if (!(await nick.inputValue())) { await nick.tap(); await nick.fill("스모크"); }
  await sleep(300);
  const nb = await nick.boundingBox();
  const inView = nb && nb.y >= 0 && nb.y + nb.height <= vp.h && nb.x >= 0 && nb.x + nb.width <= vp.w;
  const lowHalf = nb && nb.y + nb.height > vp.h * 0.5;
  R("A1", inView ? "pass" : "fail", `nickname box ${nb ? `${Math.round(nb.x)},${Math.round(nb.y)} ${Math.round(nb.width)}x${Math.round(nb.height)}` : "missing"}${lowHalf ? " (lower half: virtual keyboard may cover it; not emulatable)" : ""}`);
  await shot(page, dir, `${tag}-A1-nickname`, notes);

  // A2: apostle picker sheet
  await page.locator("[data-home-apostle]").tap();
  await page.waitForSelector(".apostle-dialog[open] [data-apostle]", { timeout: 10000 });
  await sleep(400);
  await shot(page, dir, `${tag}-A2-apostle-open`, notes);
  await gateOff("apostle picker");
  const first = page.locator(".apostle-dialog [data-apostle]").first();
  await first.scrollIntoViewIfNeeded().catch(() => {});
  await first.tap();
  await sleep(400);
  const okBtn = page.locator(".apostle-dialog [data-apostle-ok]");
  const closeBtn = page.locator(".apostle-dialog [data-apostle-close]");
  const ob = await okBtn.boundingBox();
  const cb = await closeBtn.boundingBox();
  const btnVisible = b => b && b.y >= 0 && b.y + b.height <= vp.h && b.x >= 0 && b.x + b.width <= vp.w;
  // scroll layers: count scrollable ancestors inside the dialog (plan: one layer only)
  const layers = await page.evaluate(() => {
    const d = document.querySelector(".apostle-dialog");
    let n = 0;
    for (const el of [d, ...d.querySelectorAll("*")]) {
      const s = getComputedStyle(el);
      if (/(auto|scroll)/.test(s.overflowY) && el.scrollHeight > el.clientHeight + 2) n++;
    }
    return n;
  });
  R("A2", btnVisible(ob) && btnVisible(cb) && layers <= 1 ? "pass" : "fail",
    `confirm ${ob ? `${Math.round(ob.width)}x${Math.round(ob.height)}@y${Math.round(ob.y)}` : "missing"} in view=${!!btnVisible(ob)}, close in view=${!!btnVisible(cb)}, scroll layers=${layers}`);
  const pickList = await ctl(page, rec, notes, "A4", "apostle picker", ".apostle-dialog[open]");
  if (portrait) R("P1.1", pickList.every(c => c.tappable) ? "pass" : "fail", `apostle picker: ${pickList.length} controls, all tappable=${pickList.every(c => c.tappable)}`);
  await shot(page, dir, `${tag}-A2-apostle-picked`, notes);
  await okBtn.tap();
  await page.waitForSelector(".apostle-dialog:not([open])", { state: "attached", timeout: 15000 }).catch(() => notes.errors.push("apostle dialog did not close after 확인"));
  await sleep(800);

  // A3: hero apostle and speech bubble must not overlap the action buttons
  const g = await page.evaluate(() => {
    const r = s => { const e = document.querySelector(s); if (!e) return null; const b = e.getBoundingClientRect(); return { x: b.x, y: b.y, w: b.width, h: b.height, vis: b.width > 0 && getComputedStyle(e).visibility !== "hidden" }; };
    return {
      hero: r(".home-apostle"), speech: r(".home-speech"),
      practice: r("[data-practice]"), create: r("[data-create]"), pub: r("[data-public-rooms]"),
      profile: r(".home-profile"),
    };
  });
  const hits = [];
  for (const a of ["hero", "speech"]) {
    for (const b of ["practice", "create", "pub", "profile"]) {
      if (g[a]?.vis && g[b] && overlaps(g[a], g[b])) hits.push(`${a}/${b}`);
    }
  }
  R("A3", hits.length ? "fail" : "pass", hits.length ? `overlap: ${hits.join(", ")}` : "hero/speech clear of buttons");
  await shot(page, dir, `${tag}-A3-home`, notes);

  // A4: touch targets >= 44 px on the home screen, public list; then the room screens
  const homeList = await ctl(page, rec, notes, "A4", "home", ".lobby");
  if (portrait) R("P1.1", homeList.every(c => c.tappable) ? "pass" : "fail", `home: ${homeList.length} controls, all tappable=${homeList.every(c => c.tappable)}`);
  await page.locator("[data-public-rooms]").tap();
  await sleep(500);
  await shot(page, dir, `${tag}-A4-public-rooms`, notes);
  await ctl(page, rec, notes, "A4", "public list", ".public-dialog[open]");
  await page.locator("[data-close-public]").tap();
  await sleep(300);

  // room: create, check, settings dialog, leave
  await page.locator("[data-create]").tap();
  await page.waitForSelector(".room", { timeout: 15000 });
  await sleep(800);
  await shot(page, dir, `${tag}-A4-room`, notes);
  await gateOff("room");
  const roomList = await ctl(page, rec, notes, "A4", "room", ".room");
  if (portrait) R("P1.1", roomList.every(c => c.tappable) ? "pass" : "fail", `room: ${roomList.length} controls, all tappable=${roomList.every(c => c.tappable)}`);
  const settingsBtn = page.locator("[data-room-settings]");
  if (await settingsBtn.count()) {
    await settingsBtn.scrollIntoViewIfNeeded().catch(() => {});
    await settingsBtn.tap();
    await sleep(500);
    await shot(page, dir, `${tag}-A4-room-settings`, notes);
    await ctl(page, rec, notes, "A4", "room settings", ".room-settings-dialog[open]");
    await page.locator("[data-room-settings-close]").tap();
    await sleep(300);
  }
  const leave = page.locator("[data-leave]");
  await leave.scrollIntoViewIfNeeded().catch(() => {});
  await leave.tap();
  await page.waitForSelector(".lobby", { timeout: 15000 });
  await page.waitForSelector("[data-home-apostle]:not([disabled])", { timeout: 15000 }).catch(() => {});
  await sleep(600);
  if (startGame) {
    await page.locator("[data-practice]").tap();
    return true;
  }
  return false;
}

async function tableChecks(page, dev, rec, notes, vp, sample) {
  const R = rec.add;
  const t = await page.evaluate(() => window.__smoke.table());
  if (t.resultUp) return t; // the result dialog legitimately covers the table
  if (!t.is3d) { notes.errors.push("table is not 3D (no .is3d); WebGL unavailable?"); }
  const i = dev.insets;
  if (t.is3d && !t.dealing) {
    const p = await page.evaluate(() => window.__smoke.portraits());
    sample.portrait ??= { samples: 0, cards: 0, notSquare: [], wallHits: 0, wallTiles: 0, minSide: 1e9 };
    const s = sample.portrait;
    s.samples++; s.cards = Math.max(s.cards, p.n); s.wallTiles = Math.max(s.wallTiles, p.wallTiles);
    for (const q of p.squares) { s.minSide = Math.min(s.minSide, q.w, q.h); if (!q.ok) s.notSquare.push(`${q.w.toFixed(1)}x${q.h.toFixed(1)}`); }
    s.wallHits += p.wallHits.length;
    s.fsHits = (s.fsHits ?? 0) + p.fsHits.length;
    if (p.meter) { s.meter ??= { seen: 0, bad: [] }; s.meter.seen++; if (!p.meter.inView || !p.meter.topmost || p.meter.textClipped) s.meter.bad.push(JSON.stringify(p.meter)); }
  }
  // hand tiles: size, inside viewport minus insets, topmost at centre
  if (t.hand.length) {
    const minW = Math.min(...t.hand.map(h => h.w)), minH = Math.min(...t.hand.map(h => h.h));
    sample.handMin = sample.handMin ? { w: Math.min(sample.handMin.w, minW), h: Math.min(sample.handMin.h, minH) } : { w: minW, h: minH };
    const bad = t.hand.filter(h => h.x < i.l - 0.5 || h.x + h.w > vp.w - i.r + 0.5 || h.y + h.h > vp.h - i.b + 0.5 || h.y < i.t - 0.5);
    sample.safeBad = (sample.safeBad ?? 0) + bad.length;
    sample.hitBad = (sample.hitBad ?? 0) + t.hand.filter(h => !h.hit).length;
    for (const h of t.hand) if (!h.hit) sample.hitWhy = (sample.hitWhy ?? new Set()).add(h.why);
    sample.handCount = Math.max(sample.handCount ?? 0, t.hand.length);
  }
  for (const b of t.groups.buttons) {
    sample.btnMin = sample.btnMin ? { w: Math.min(sample.btnMin.w, b.w), h: Math.min(sample.btnMin.h, b.h) } : { w: b.w, h: b.h };
    if (b.x < i.l || b.x + b.w > vp.w - i.r || b.y + b.h > vp.h - i.b) sample.safeBad = (sample.safeBad ?? 0) + 1;
  }
  const hits = checkOverlaps(t.groups);
  for (const h of hits) sample.overlaps.add(h.replace(/#\d+/g, ""));
  sample.seen = (sample.seen ?? 0) + 1;
  sample.maxButtons = Math.max(sample.maxButtons ?? 0, t.groups.buttons.length);
  if (!sample.ctlDone) {
    sample.ctlDone = true;
    // quick toggles, menu summary and its (opened) settings, everything else on the table screen
    await ctl(page, rec, notes, "B10", "table toggles/menu", ".table-screen", true);
    await ctl(page, rec, notes, "B10", "seat portraits", ".seat-card");
    const synth = await page.evaluate(() => window.__smoke.synthBar());
    for (const set of synth ?? []) {
      const label = set.labels.join("/");
      const small = set.controls.filter(c => c.w < 43.95 || c.h < 43.95).map(c => `${c.t} ${Math.round(c.w)}x${Math.round(c.h)}`);
      const bad = set.controls.filter(c => !c.tappable).map(c => c.t);
      notes.controls ??= {};
      const prev = notes.controls["table action bar"];
      const mw = Math.min(prev?.minW ?? 1e9, ...set.controls.map(c => c.w)), mh = Math.min(prev?.minH ?? 1e9, ...set.controls.map(c => c.h));
      notes.controls["table action bar"] = { n: (prev?.n ?? 0) + set.controls.length, minW: mw, minH: mh };
      R("B10", small.length || bad.length ? "fail" : "pass", `action bar [${label}] min ${mw.toFixed(1)}x${mh.toFixed(1)}${small.length ? `; under 44px: ${small.join(" | ")}` : ""}${bad.length ? `; not tappable: ${bad.join(",")}` : ""}`);
      for (const h of checkOverlaps(set.groups)) sample.overlaps.add(`[${label}] ` + h.replace(/#\d+/g, ""));
      const outside = set.hand.filter(h => h.x < i.l - 0.5 || h.x + h.w > vp.w - i.r + 0.5 || h.y + h.h > vp.h - i.b + 0.5 || !h.hit);
      if (outside.length) sample.overlaps.add(`[${label}] ${outside.length} hand tiles outside/covered while the action bar is shown`);
      for (const b of set.groups.buttons) if (b.x < i.l || b.x + b.w > vp.w - i.r || b.y + b.h > vp.h - i.b) sample.overlaps.add(`[${label}] action button outside safe area`);
    }
  }
  return t;
}

/** B12: the result dialog fits the viewport and its buttons ("다음"/confirm) are >= 44x44 and tappable. */
async function measureResult(page, rec, notes, source, scope = ".hand-result, .game-over") {
  const r = await page.evaluate(scope => {
    const p = document.querySelector(scope);
    const b = p.getBoundingClientRect();
    return { fits: b.bottom <= innerHeight + 1 && b.right <= innerWidth + 1 && b.top >= -1, scrollable: p.scrollHeight > p.clientHeight + 2 };
  }, scope);
  const list = await ctl(page, rec, notes, "B12", `result dialog (${source})`, scope);
  rec.add("B12", r.fits ? "pass" : "fail", `result panel fits viewport=${r.fits}, scrollable=${r.scrollable}, buttons=${list.length}`);
}

/** Worst-case result dialog built from the app's own module (8 han win, dora, ura): measured whether or not a real result was reached. */
async function synthResult(page, dir, tag, rec, notes) {
  try {
    await page.evaluate(async () => {
      const { buildResultDialog } = await import("/src/overlay/winScreen.ts");
      const hand = [0, 4, 8, 12, 16, 20, 36, 40, 44, 72, 76, 80, 108, 109];
      const event = { Win: {
        winner: 0, from: 1, win_tile: 109, hand, melds: [],
        result: { yaku: [["Riichi", 1], ["Tsumo", 1], ["Pinfu", 1], ["Tanyao", 1], ["Ippatsu", 1]], dora: 2, red: 1, ura: 1, honba_han: 0, han: 8, fu: 30, base: 2000 },
        ura_indicators: [1, 5], dealer: 0, honba: 0, deposits: 0, pao: [],
        deltas: [12000, -4000, -4000, -4000], scores_after: [37000, 21000, 21000, 21000],
      } };
      const el = buildResultDialog({ event, after: [37000, 21000, 21000, 21000] }, { room: undefined, catalog: [], profiles: { motions: [], abilities: [] }, view: { dora_indicators: [0, 4] } }, () => {});
      el.dataset.synthetic = "1";
      document.body.append(el);
    });
    await sleep(500);
    await shot(page, dir, `${tag}-B12-result-synthetic`, notes);
    await measureResult(page, rec, notes, "synthetic worst case", ".result-layer[data-synthetic] .hand-result");
    await page.evaluate(() => document.querySelector('.result-layer[data-synthetic]')?.remove());
  } catch (e) {
    notes.errors.push(`synthetic result failed: ${String(e.message).split("\n")[0]}`);
  }
}

/** Measures browser recovery from its orientation update separately from Playwright's viewport round trip. */
async function rotateBack(page, size) {
  await page.evaluate(() => {
    window.__rot = { ms: null };
    const landscape = matchMedia("(orientation: landscape)");
    const events = new AbortController();
    const start = () => {
      if (!landscape.matches) return;
      events.abort();
      const t0 = performance.now();
      const g = document.querySelector("#rotate-gate");
      const tick = () => { if (getComputedStyle(g).display === "none") window.__rot.ms = performance.now() - t0; else requestAnimationFrame(tick); };
      requestAnimationFrame(tick);
    };
    landscape.addEventListener("change", start, { signal: events.signal });
    addEventListener("resize", start, { signal: events.signal });
  });
  const t0 = Date.now();
  await page.setViewportSize(size);
  let ms = -1;
  while (Date.now() - t0 < 3000) {
    if (await gateHidden(page)) { ms = Date.now() - t0; break; }
    await sleep(15);
  }
  // The gate's computed style can change before the next animation frame.
  await page.waitForFunction(() => window.__rot?.ms != null, null, { timeout: 500 }).catch(() => {});
  const frameMs = await page.evaluate(() => window.__rot?.ms ?? null);
  return { ms: ms < 0 ? 99999 : ms, frameMs };
}

async function playRun(page, dev, dir, tag, rec, notes, vp, cdp) {
  const R = rec.add;
  const sample = { overlaps: new Set() };
  // ---- B8: dice -> deal -> hand hidden before deal ----
  await page.waitForSelector(".table-screen", { timeout: 30000 });
  const t0 = Date.now();
  let leak = 0, polls = 0, sawDealing = false, shots = 0;
  while (Date.now() - t0 < 30000) {
    const s = await page.evaluate(() => {
      const el = document.querySelector(".table-screen");
      if (!el) return null;
      return { dealing: el.classList.contains("dealing"), shown: [...document.querySelectorAll(".hand-row, .own-hand, .action-bar")].some(e => window.__smoke.visible(e)) };
    });
    if (!s) { await sleep(100); continue; }
    polls++;
    if (s.dealing) {
      sawDealing = true;
      if (s.shown) leak++;
      if (shots < 3 && polls % 6 === 1) { await shot(page, dir, `${tag}-B8-deal-${shots++}`, notes); }
    } else if (sawDealing || Date.now() - t0 > 8000) break;
    await sleep(120);
  }
  R("B8", sawDealing ? (leak ? "fail" : "pass") : "info", sawDealing ? `dealing seen, hand shown while dealing in ${leak}/${polls} polls` : "dealing phase not observed (too fast or skipped)");
  await page.waitForSelector(".table-screen:not(.dealing)", { timeout: 40000 }).catch(() => notes.errors.push("dealing never finished"));
  await sleep(800);
  await shot(page, dir, `${tag}-B-table`, notes);
  await tableChecks(page, dev, rec, notes, vp, sample);

  // ---- B5: portrait gate on the table and back (must disappear within 500 ms) ----
  const portrait = { width: vp.h, height: vp.w };
  await page.setViewportSize(portrait);
  await sleep(700);
  const gate = await page.evaluate(() => window.__smoke.gate());
  await shot(page, dir, `${tag}-B5-portrait-gate`, notes);
  const rot = await rotateBack(page, vp.size);
  const back = await page.evaluate(() => ({ gateHidden: getComputedStyle(document.querySelector("#rotate-gate")).display === "none", tiles: window.__smoke.q(".own-hand .hand-tile").length }));
  R("B5", gate.covers && gate.appHidden && (rot.frameMs ?? rot.ms) <= 500 && back.gateHidden && back.tiles > 0 ? "pass" : "fail",
    `gate on table in portrait=${gate.covers} ("${gate.text}"), app hidden=${gate.appHidden}, gate gone ${rot.ms} ms after rotating back (in-page frame ${rot.frameMs === null ? "n/a" : Math.round(rot.frameMs)} ms; limit 500), hand tiles visible=${back.tiles}`);
  await sleep(500);

  // ---- FPS (C16 info) ----
  const fps = await page.evaluate(ms => new Promise(res => {
    let n = 0; const start = performance.now();
    const loop = now => { n++; if (now - start < ms) requestAnimationFrame(loop); else res({ n, secs: (now - start) / 1000 }); };
    requestAnimationFrame(loop);
  }), FPS_MS);
  const fpsVal = fps.n / fps.secs;
  const lowSpec = (await page.evaluate(() => window.__smoke.table())).lowSpec;
  notes.fps = Math.round(fpsVal * 10) / 10;
  notes.lowSpec = lowSpec;
  R("C16", fpsVal >= 30 ? "pass" : "fail", `avg ${notes.fps} fps over ${(fps.secs).toFixed(1)}s${cdp ? " (CPU 4x throttle)" : " (no CPU throttle available on webkit)"}; lowSpec pressed=${lowSpec}`);

  // ---- play turns ----
  const start = Date.now();
  let discards = 0, oneTapDone = false, taps = 0, blocked = 0, resultSeen = false, extraShots = {};
  const maxDiscards = 80;
  while (Date.now() - start < PLAY_MS && discards < maxDiscards) {
    const state = await page.evaluate(() => {
      const q = s => [...document.querySelectorAll(s)].filter(e => window.__smoke.visible(e));
      return {
        result: q(".hand-result, .game-over").length > 0,
        dealing: !!document.querySelector(".table-screen.dealing"),
        actions: q(".action-bar button").map(b => ({ a: b.dataset.action, t: b.textContent.trim(), d: b.disabled })),
        tiles: q(".own-hand button.hand-tile:not([disabled])").length,
        popup: q(".table-popup").length,
      };
    });
    if (state.result && !resultSeen) {
      resultSeen = true;
      await sleep(1200);
      await shot(page, dir, `${tag}-B12-result`, notes);
      await measureResult(page, rec, notes, "real result");
      break;
    }
    if (state.dealing) { await sleep(300); continue; }
    const acts = state.actions.filter(a => !a.d);
    const find = (...names) => acts.find(a => names.includes(a.a));
    for (const [key, label] of [["Chi", "치"], ["Pon", "퐁"], ["Kan", "깡"], ["Riichi", "리치"], ["Tsumo", "쯔모"], ["Ron", "론"], ["UseAbility", "능력"]]) {
      if (state.actions.some(a => a.a === key) && !extraShots[key]) {
        extraShots[key] = 1;
        await shot(page, dir, `${tag}-B10-${key}`, notes);
        if (key === "UseAbility") await shot(page, dir, `${tag}-B11-ability`, notes);
        if (key === "Chi" || key === "Pon" || key === "Kan") R("B10", "info", `${label} button seen`);
      }
    }
    await tableChecks(page, dev, rec, notes, vp, sample);
    if (state.popup && !extraShots.popup) { extraShots.popup = 1; await shot(page, dir, `${tag}-B7-popup`, notes); }
    // priority: win, then discard, otherwise pass
    const win = find("Tsumo", "Ron");
    if (win) {
      await page.locator(`.action-bar button[data-action="${win.a}"]`).tap().catch(() => {});
      await sleep(600);
      continue;
    }
    if (state.tiles > 0) {
      // optional: capture a riichi/choice context is not forced; just discard the drawn tile when present
      const tile = page.locator(".own-hand button.hand-tile:not([disabled])").filter({ has: page.locator("*") });
      const drawn = page.locator(".own-hand button.hand-tile.drawn-tile:not([disabled])");
      const target = (await drawn.count()) ? drawn.first() : tile.last();
      const bb = await target.boundingBox();
      if (!bb) { await sleep(300); continue; }
      const cx = bb.x + bb.width / 2, cy = bb.y + bb.height / 2;
      // hit test: is the tile really the topmost element at its centre?
      const topmost = await page.evaluate(([x, y]) => {
        const e = document.elementFromPoint(x, y);
        return !!e?.closest("button.hand-tile");
      }, [cx, cy]);
      if (!topmost) { blocked++; notes.errors.push(`hand tile covered at ${Math.round(cx)},${Math.round(cy)}`); }
      // B9: two-tap discard first (default), then one-tap after toggling the setting
      if (discards === 2 && !oneTapDone) {
        oneTapDone = true;
        const one = await tryOneTap(page);
        R("B9", one.ok ? "pass" : "fail", one.note);
        await shot(page, dir, `${tag}-B9-onetap-setting`, notes);
        continue;
      }
      await page.touchscreen.tap(cx, cy); taps++;
      await sleep(250);
      const chosenNow = await page.evaluate(() => !!document.querySelector(".own-hand .hand-tile.is-chosen"));
      if (discards < 2) {
        if (discards === 0) {
          R("B9", chosenNow ? "pass" : "fail", `two-tap mode: first tap selects tile=${chosenNow}`);
          await shot(page, dir, `${tag}-B9-first-tap`, notes);
        }
        if (chosenNow) { await page.touchscreen.tap(cx, cy); taps++; }
      } else if (chosenNow) {
        await page.touchscreen.tap(cx, cy); taps++;
      }
      discards++;
      await sleep(900);
      continue;
    }
    const pass = find("Pass");
    if (pass) {
      await page.locator('.action-bar button[data-action="Pass"]').tap().catch(() => {});
      await sleep(500);
      continue;
    }
    await sleep(400);
  }
  if (!resultSeen) notes.errors.push(`no real result within ${Math.round(PLAY_MS / 1000)}s / ${discards} discards; only the synthetic dialog was measured`);
  await synthResult(page, dir, tag, rec, notes);
  await shot(page, dir, `${tag}-B-after-play`, notes);

  // ---- aggregate measurable checks ----
  if (sample.handMin) {
    const ok = sample.handMin.w >= 35.95 && sample.handMin.h >= 49.95;
    R("B6", ok && !sample.safeBad && !sample.hitBad ? "pass" : "fail",
      `min hand tile ${sample.handMin.w.toFixed(1)}x${sample.handMin.h.toFixed(1)}px (need 36x50), up to ${sample.handCount} tiles; ${sample.safeBad ? `${sample.safeBad} elements outside safe area L${dev.insets.l}/R${dev.insets.r}/B${dev.insets.b}` : `inside viewport minus insets L${dev.insets.l}/R${dev.insets.r}/B${dev.insets.b}`}; ${sample.hitBad ? `${sample.hitBad} tile centres covered by ${[...sample.hitWhy].join(",")}` : "every tile centre is topmost"}; ${taps} taps, ${blocked} blocked`);
  } else R("B6", "info", "no visible hand tiles measured");
  if (sample.portrait) {
    const s = sample.portrait;
    const seatOverlaps = [...sample.overlaps].filter(o => /seat/.test(o));
    const bad = s.notSquare.length > 0 || s.wallHits > 0 || (s.fsHits ?? 0) > 0 || (s.meter?.bad.length ?? 0) > 0 || seatOverlaps.length > 0 || s.cards < 4 || s.wallTiles === 0;
    R("P1", bad ? "fail" : "pass", `portraits: ${s.cards} per sample over ${s.samples} samples, min side ${s.minSide.toFixed(1)}px, non-square ${s.notSquare.length}${s.notSquare.length ? ` (${[...new Set(s.notSquare)].join(",")})` : ""}, wall-tile overlaps ${s.wallHits} (${s.wallTiles} wall tiles seen), fullscreen-toggle overlaps ${s.fsHits ?? 0}, SP label seen ${s.meter?.seen ?? 0}x bad ${s.meter?.bad.length ?? 0}${s.meter?.bad.length ? " " + s.meter.bad[0] : ""}, portrait overlaps with dora/hand/buttons/hint/bar ${seatOverlaps.length}${seatOverlaps.length ? ` (${seatOverlaps.join(",")})` : ""}`);
  }
  R("B7", sample.overlaps.size ? "fail" : "pass", sample.overlaps.size ? `overlaps: ${[...sample.overlaps].join(", ")}` : `no overlap among seat cards/dora/hand/buttons/hint over ${sample.seen} samples`);
  if (sample.btnMin) {
    const ok = sample.btnMin.w >= 43.95 && sample.btnMin.h >= 43.95;
    R("B10", ok ? "pass" : "fail", `real action buttons seen: min ${sample.btnMin.w.toFixed(1)}x${sample.btnMin.h.toFixed(1)}px (need >=44); max ${sample.maxButtons} at once`);
  } else R("B10", "info", "no real action buttons appeared (synthetic sets measured instead)");
  if (!extraShots.UseAbility) R("B11", "n/a", "ability button never offered during the sampled turns");
  if (blocked) R("B6", "fail", `${blocked} hand-tile taps hit an overlay instead`);
  notes.discards = discards;
  notes.sample = { handMin: sample.handMin, btnMin: sample.btnMin, handCount: sample.handCount };
}

async function tryOneTap(page) {
  try {
    // Prefer the always-reachable sidebar control; fall back to the stage menu.
    const sidebarToggle = page.locator("[data-sidebar-toggle]");
    const sidebarVisible = await sidebarToggle.isVisible().catch(() => false);
    if (sidebarVisible) {
      if ((await sidebarToggle.getAttribute("aria-expanded")) !== "true") {
        await sidebarToggle.tap();
        await sleep(300);
      }
    } else {
      const menuSummary = page.locator(".stage-menu summary");
      if (await menuSummary.isVisible().catch(() => false)) {
        await menuSummary.tap();
        await sleep(300);
      }
    }
    // Prefer a visible control — `.first()` on a combined locator can hit a hidden sidebar toggle.
    let toggle = page.locator('.quick-sidebar [data-setting="oneTapDiscard"]');
    if (!(await toggle.isVisible().catch(() => false))) {
      toggle = page.locator('.stage-menu [data-setting="oneTapDiscard"]');
    }
    await toggle.tap({ timeout: 5000 });
    await sleep(300);
    const pressed = await toggle.getAttribute("aria-pressed");
    if (sidebarVisible) {
      if ((await sidebarToggle.getAttribute("aria-expanded")) === "true") {
        await sidebarToggle.tap().catch(() => {});
      }
    } else {
      const menuSummary = page.locator(".stage-menu summary");
      if (await menuSummary.isVisible().catch(() => false)) await menuSummary.tap().catch(() => {});
    }
    await sleep(300);
    return { ok: pressed === "true", note: `one-tap toggle reachable by touch, pressed=${pressed}; later discards are single taps` };
  } catch (e) {
    return { ok: false, note: `one-tap toggle not tappable: ${String(e.message).split("\n")[0]}` };
  }
}

async function runDevice(dev) {
  const spec = dev.desktop
    ? { viewport: dev.desktop, deviceScaleFactor: 1, hasTouch: true, isMobile: false, defaultBrowserType: "chromium" }
    : devices[dev.name];
  const type = spec.defaultBrowserType === "webkit" ? webkit : chromium;
  const browser = await type.launch();
  const out = { device: dev.name, browser: spec.defaultBrowserType, runs: {} };
  for (const orient of dev.desktop ? ["landscape"] : ["landscape", "portrait"]) {
    const desc = orient === "landscape" ? (dev.desktop ? spec : devices[`${dev.name} landscape`]) : spec;
    const tag = `${slug(dev.name)}-${orient}`;
    const dir = resolve(OUT, "shots");
    mkdirSync(dir, { recursive: true });
    const rec = recorder();
    const notes = { shots: [], errors: [], console: [] };
    const ctx = await browser.newContext({ ...desc });
    const page = await ctx.newPage();
    if (process.env.SMOKE_TRACE) {
      for (const name of ["evaluate", "screenshot", "setViewportSize", "waitForSelector"]) {
        const orig = page[name].bind(page);
        page[name] = (...a) => { console.log(new Date().toISOString().slice(11, 19), name, String(a[0]).slice(0, 70).replace(/\s+/g, " ")); return orig(...a); };
      }
    }
    const vp ={ w: desc.viewport.width, h: desc.viewport.height, size: { ...desc.viewport } };
    notes.viewport = `${vp.w}x${vp.h}@${desc.deviceScaleFactor}`;
    page.on("dialog", d => d.accept().catch(() => {}));
    page.on("console", m => { if (m.type() === "error") notes.console.push(m.text().slice(0, 200)); });
    page.on("pageerror", e => notes.console.push("pageerror: " + String(e.message).slice(0, 200)));
    page.on("requestfailed", r => { if (!/\/ws/.test(r.url())) notes.console.push("requestfailed: " + r.url().slice(0, 100)); });
    let cdp = null;
    if (spec.defaultBrowserType === "chromium") {
      cdp = await ctx.newCDPSession(page);
      await cdp.send("Emulation.setCPUThrottlingRate", { rate: 4 });
    }
    await page.addInitScript(`(${PAGE_HELPERS.toString()})();`);
    // addInitScript runs before body exists for helpers; they only attach functions, so that is fine.
    console.log(`[${dev.name} ${orient}] start (${notes.viewport})`);
    const t0 = Date.now();
    try {
      await page.goto(base, { waitUntil: "domcontentloaded", timeout: 60000 });
      await acceptNotice(page, notes);
      if (orient === "landscape") {
        const started = await lobbyFlow(page, dir, tag, rec, notes, vp, true, false);
        if (started) await playRun(page, dev, dir, tag, rec, notes, vp, cdp);
      } else {
        // portrait: the lobby, picker and room must work with no gate; the gate comes only on the table screen
        const started = await lobbyFlow(page, dir, tag, rec, notes, vp, true, true);
        if (started) {
          await page.waitForSelector(".table-screen", { state: "attached", timeout: 30000 });
          await sleep(1200);
          const g = await page.evaluate(() => window.__smoke.gate());
          await shot(page, dir, `${tag}-B5-gate-on-table`, notes);
          const rot = await rotateBack(page, { width: vp.h, height: vp.w });
          await page.waitForSelector(".table-screen:not(.dealing)", { timeout: 60000 }).catch(() => notes.errors.push("deal not finished after rotating"));
          await sleep(1000);
          const after = await page.evaluate(() => ({ ...window.__smoke.gate(), canvas: (() => { const c = document.querySelector(".table-canvas"); return c ? c.getBoundingClientRect().width : 0; })() }));
          await shot(page, dir, `${tag}-B5-rotated-to-landscape`, notes);
          rec.add("B5", g.covers && g.appHidden && (rot.frameMs ?? rot.ms) <= 500 && after.tiles > 0 && after.canvas > 0 ? "pass" : "fail",
            `portrait table: gate covers=${g.covers}, app hidden=${g.appHidden}; after rotating to landscape gate gone in ${rot.ms} ms (in-page frame ${rot.frameMs === null ? "n/a" : Math.round(rot.frameMs)} ms; limit 500), hand tiles=${after.tiles}, canvas width=${Math.round(after.canvas)}`);
          rec.add("P1.2", g.covers && (rot.frameMs ?? rot.ms) <= 500 ? "pass" : "fail", `gate on table only: covers=${g.covers}, hides ${Math.round(rot.frameMs ?? rot.ms)} ms after rotation (harness-observed ${rot.ms} ms)`);
        }
      }
    } catch (e) {
      notes.errors.push(`run aborted: ${String(e.message).split("\n")[0]}`);
      await shot(page, dir, `${tag}-abort`, notes);
    }
    notes.seconds = Math.round((Date.now() - t0) / 1000);
    notes.console = [...new Set(notes.console)].slice(0, 12);
    out.runs[orient] = { items: rec.items, ...notes };
    await ctx.close();
    console.log(`[${dev.name} ${orient}] done in ${notes.seconds}s`);
  }
  await browser.close();
  return out;
}

// ---- main ----
const results = [];
for (const dev of DEVICES) results.push(await runDevice(dev));
writeFileSync(resolve(OUT, "results.json"), JSON.stringify({ base, date: new Date().toISOString(), results }, null, 2));

// ---- markdown ----
const ids = ["P1", "P1.1", "P1.2", "A1", "A2", "A3", "A4", "B5", "B6", "B7", "B8", "B9", "B10", "B11", "B12", "C16"];
const icon = s => ({ pass: "PASS", fail: "FAIL", "n/a": "n/a", info: "info" }[s] ?? "-");
let md = `# Phone smoke auto-report (plan 14 step 1)\n\n`;
md += `Run: ${new Date().toISOString()}, base ${base}. Chromium devices run with CPU 4x throttle; WebKit has none.\n`;
md += `Landscape = lobby, picker, room, bot game, result dialog. Portrait = lobby, picker, room with no gate bypass, then the table (gate must show) and rotating to landscape (gate must go within 500 ms; in-page frame time where available, else harness-observed).
`;
md += `Safe-area is judged against assumed insets (Playwright cannot emulate env(safe-area-inset-*)). Virtual keyboard cannot be emulated (A1 checks position only).\n\n`;
md += `## Summary (L = landscape run, P = portrait run)\n\n| Item | ${results.map(r => r.device).join(" | ")} |\n|---|${results.map(() => "---").join("|")}|\n`;
for (const id of ids) {
  md += `| ${id} | ${results.map(r => {
    const l = r.runs.landscape?.items[id], p = r.runs.portrait?.items[id];
    return [l && `L ${icon(l.status)}`, p && `P ${icon(p.status)}`].filter(Boolean).join(" / ") || "-";
  }).join(" | ")} |\n`;
}
md += `| fps (avg 10 s) | ${results.map(r => r.runs.landscape?.fps ?? "-").join(" | ")} |\n`;
md += `| console errors | ${results.map(r => `L${r.runs.landscape?.console.length ?? "-"}/P${r.runs.portrait?.console.length ?? "-"}`).join(" | ")} |\n\n`;
for (const r of results) {
  md += `## ${r.device} (${r.browser})\n`;
  for (const orient of ["landscape", "portrait"]) {
    const run = r.runs[orient];
    if (!run) continue;
    md += `\n### ${orient} ${run.viewport}, ${run.seconds}s\n\n`;
    for (const [id, v] of Object.entries(run.items).sort()) md += `- ${id} ${icon(v.status)}: ${v.note}\n`;
    if (run.errors.length) md += `- notes: ${[...new Set(run.errors)].join("; ")}\n`;
    if (run.console.length) md += `- console: ${run.console.join(" || ")}\n`;
    md += `- screenshots: ${run.shots.length}\n`;
  }
  md += "\n";
}
writeFileSync(resolve(OUT, "auto-report.md"), md);
console.log("wrote", resolve(OUT, "auto-report.md"));
