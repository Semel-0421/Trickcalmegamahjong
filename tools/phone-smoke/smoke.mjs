// Phone smoke test (plan 14 step 1). Starts nothing: pass the base URL of a running client.
//   node smoke.mjs http://127.0.0.1:5199 [--out DIR] [--devices "iPhone SE,Pixel 7"] [--play-s 90] [--fps-s 10]
// Writes screenshots, results.json and auto-report.md into DIR.
import { chromium, webkit, devices } from "playwright";
import { mkdirSync, writeFileSync } from "node:fs";
import { resolve } from "node:path";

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
  { name: "iPhone 14", insets: { l: 47, r: 47, t: 0, b: 21 } },
  { name: "Pixel 7", insets: { l: 0, r: 0, t: 0, b: 0 } },
  { name: "Galaxy S9+", insets: { l: 0, r: 0, t: 0, b: 0 } },
  { name: "iPad Mini", insets: { l: 0, r: 0, t: 0, b: 20 } },
];
const wanted = opt("devices", "").split(",").map(s => s.trim()).filter(Boolean);
const DEVICES = ALL.filter(d => !wanted.length || wanted.includes(d.name));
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
    table() {
      const hand = [...document.querySelectorAll(".own-hand .hand-tile")].filter(visible).map(rect);
      const buttons = [...document.querySelectorAll(".action-bar button")].filter(visible).map(e => ({ ...rect(e), t: e.textContent.trim() }));
      const groups = {
        seat: [...document.querySelectorAll(".seat-card")].filter(visible).map(rect),
        dora: [...document.querySelectorAll(".hud-info")].filter(visible).map(rect),
        hand: [...document.querySelectorAll(".hand-row")].filter(visible).map(rect),
        buttons,
        hint: [...document.querySelectorAll(".table-hint")].filter(visible).map(rect),
      };
      const other = [...document.querySelectorAll(".quick-toggle, .stage-menu summary")].filter(visible).map(e => ({ ...rect(e), t: e.textContent.trim() }));
      return {
        vw: innerWidth, vh: innerHeight,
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

/** Lobby checks A1-A4. Works in landscape, or in portrait with the gate bypassed. */
async function lobbyFlow(page, dir, tag, rec, notes, vp, startGame) {
  const R = rec.add;
  await page.waitForSelector(".lobby", { timeout: 20000 });
  await page.waitForSelector("[data-home-apostle]:not([disabled])", { timeout: 20000 }).catch(() => {});
  await sleep(500);
  await shot(page, dir, `${tag}-A0-lobby`, notes);

  // A1: first visit shows a nickname modal; check it fits, then fill it. Keyboard cannot be emulated, so check position.
  const modal = page.locator("dialog.nickname-modal[open]");
  if (await modal.count()) {
    const inp = modal.locator("input");
    const mb = await inp.boundingBox();
    const okb = await modal.locator("button").first().boundingBox();
    const fit = b => b && b.y >= 0 && b.y + b.height <= vp.h && b.x >= 0 && b.x + b.width <= vp.w;
    R("A1", fit(mb) && fit(okb) ? "pass" : "fail", `nickname modal input ${mb ? `${Math.round(mb.width)}x${Math.round(mb.height)}@y${Math.round(mb.y)}` : "missing"}, confirm in view=${!!fit(okb)}`);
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
  await shot(page, dir, `${tag}-A2-apostle-picked`, notes);
  await okBtn.tap();
  await sleep(600);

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

  // A4: touch targets >= 44 px
  const small = await page.evaluate(() => {
    const out = [];
    for (const e of document.querySelectorAll(".lobby button, .lobby input, .lobby [role=button]")) {
      const b = e.getBoundingClientRect();
      if (b.width <= 0 || b.height <= 0 || getComputedStyle(e).visibility === "hidden") continue;
      if (e.closest("dialog:not([open])")) continue;
      if (b.width < 44 || b.height < 44) out.push(`${(e.textContent || e.id || e.name || e.tagName).trim().slice(0, 12)} ${Math.round(b.width)}x${Math.round(b.height)}`);
    }
    return out;
  });
  R("A4", small.length ? "fail" : "pass", small.length ? `under 44px: ${small.join(" | ")}` : "all lobby buttons >= 44px");
  // room create / join / leave: open public list, check join controls
  await page.locator("[data-public-rooms]").tap();
  await sleep(500);
  await shot(page, dir, `${tag}-A4-public-rooms`, notes);
  const smallDlg = await page.evaluate(() => [...document.querySelectorAll(".public-dialog button, .public-dialog input")]
    .filter(e => e.getBoundingClientRect().width > 0)
    .map(e => ({ t: (e.textContent || e.id).trim().slice(0, 10), w: e.getBoundingClientRect().width, h: e.getBoundingClientRect().height }))
    .filter(x => x.w < 44 || x.h < 44).map(x => `${x.t} ${Math.round(x.w)}x${Math.round(x.h)}`));
  R("A4", smallDlg.length ? "fail" : "pass", smallDlg.length ? `public dialog under 44px: ${smallDlg.join(" | ")}` : "");
  await page.locator("[data-close-public]").tap();
  await sleep(300);
  if (startGame) {
    const btn = page.locator("[data-practice]");
    await btn.tap();
    return true;
  }
  return false;
}

async function tableChecks(page, dev, rec, notes, vp, sample) {
  const R = rec.add;
  const t = await page.evaluate(() => window.__smoke.table());
  if (!t.is3d) { notes.errors.push("table is not 3D (no .is3d); WebGL unavailable?"); }
  // hand tiles
  if (t.hand.length) {
    const minW = Math.min(...t.hand.map(h => h.w)), minH = Math.min(...t.hand.map(h => h.h));
    sample.handMin = sample.handMin ? { w: Math.min(sample.handMin.w, minW), h: Math.min(sample.handMin.h, minH) } : { w: minW, h: minH };
    // safe area (assumed insets)
    const i = dev.insets;
    const bad = t.hand.filter(h => h.x < i.l || h.x + h.w > vp.w - i.r || h.y + h.h > vp.h - i.b || h.y < i.t);
    sample.safeBad = (sample.safeBad ?? 0) + bad.length;
    sample.handCount = t.hand.length;
  }
  for (const b of t.groups.buttons) {
    const i = dev.insets;
    sample.btnMin = sample.btnMin ? { w: Math.min(sample.btnMin.w, b.w), h: Math.min(sample.btnMin.h, b.h) } : { w: b.w, h: b.h };
    if (b.x < i.l || b.x + b.w > vp.w - i.r || b.y + b.h > vp.h - i.b) sample.safeBad = (sample.safeBad ?? 0) + 1;
  }
  for (const o of t.other) {
    sample.otherMin = sample.otherMin ? { w: Math.min(sample.otherMin.w, o.w), h: Math.min(sample.otherMin.h, o.h) } : { w: o.w, h: o.h };
  }
  const hits = checkOverlaps(t.groups);
  for (const h of hits) sample.overlaps.add(h.replace(/#\d+/g, ""));
  sample.seen = (sample.seen ?? 0) + 1;
  sample.maxButtons = Math.max(sample.maxButtons ?? 0, t.groups.buttons.length);
  return t;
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

  // ---- B5: portrait gate and back ----
  const portrait = { width: vp.h, height: vp.w };
  await page.setViewportSize(portrait);
  await sleep(700);
  const gate = await page.evaluate(() => {
    const g = document.querySelector("#rotate-gate");
    const r = g.getBoundingClientRect();
    const s = getComputedStyle(g);
    return { shown: s.display !== "none" && r.width >= innerWidth - 1 && r.height >= innerHeight - 1, text: g.textContent.trim().replace(/\s+/g, " ").slice(0, 40), appHidden: getComputedStyle(document.querySelector("#app")).display === "none" };
  });
  await shot(page, dir, `${tag}-B5-portrait-gate`, notes);
  await page.setViewportSize(vp.size);
  await sleep(700);
  const back = await page.evaluate(() => {
    const g = document.querySelector("#rotate-gate");
    return { gateHidden: getComputedStyle(g).display === "none", tiles: window.__smoke.q(".own-hand .hand-tile").length };
  });
  R("B5", gate.shown && back.gateHidden && back.tiles > 0 ? "pass" : "fail",
    `gate in portrait=${gate.shown} ("${gate.text}"), gate hidden after rotating back=${back.gateHidden}, hand tiles visible=${back.tiles}`);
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
  const maxDiscards = 40;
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
      const r = await page.evaluate(() => {
        const p = document.querySelector(".hand-result, .game-over");
        const b = p.getBoundingClientRect();
        const btns = [...p.querySelectorAll("button")].map(x => { const r = x.getBoundingClientRect(); return { t: x.textContent.trim(), w: r.width, h: r.height, inView: r.bottom <= innerHeight && r.top >= 0 }; });
        return { fits: b.bottom <= innerHeight + 1 && b.right <= innerWidth + 1, scrollable: p.scrollHeight > p.clientHeight + 2, btns };
      });
      const small = r.btns.filter(b => b.w < 44 || b.h < 44).map(b => `${b.t} ${Math.round(b.w)}x${Math.round(b.h)}`);
      const unreachable = r.btns.filter(b => !b.inView).map(b => b.t);
      R("B12", r.fits && !small.length && !unreachable.length ? "pass" : "fail",
        `result panel fits=${r.fits}, scrollable=${r.scrollable}, buttons=${r.btns.length}${small.length ? ", under 44px: " + small.join("|") : ""}${unreachable.length ? ", off-screen: " + unreachable.join("|") : ""}`);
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
  if (!resultSeen) R("B12", "info", `no result screen within ${Math.round(PLAY_MS / 1000)}s / ${discards} discards (not reached)`);
  await shot(page, dir, `${tag}-B-after-play`, notes);

  // ---- aggregate measurable checks ----
  if (sample.handMin) {
    const ok = sample.handMin.w >= 36 && sample.handMin.h >= 50;
    R("B6", ok && !sample.safeBad ? "pass" : "fail",
      `min hand tile ${sample.handMin.w.toFixed(1)}x${sample.handMin.h.toFixed(1)}px (need 36x50); ${sample.safeBad ? `${sample.safeBad} elements inside assumed safe-area insets L${dev.insets.l}/R${dev.insets.r}/B${dev.insets.b}` : "clear of assumed safe-area insets"}; ${taps} taps, ${blocked} blocked by overlays`);
  } else R("B6", "info", "no visible hand tiles measured");
  R("B7", sample.overlaps.size ? "fail" : "pass", sample.overlaps.size ? `overlaps: ${[...sample.overlaps].join(", ")}` : `no overlap among seat cards/dora/hand/buttons/hint over ${sample.seen} samples`);
  if (sample.btnMin) {
    const ok = sample.btnMin.w >= 44 && sample.btnMin.h >= 44;
    R("B10", ok ? "pass" : "fail", `action buttons min ${sample.btnMin.w.toFixed(0)}x${sample.btnMin.h.toFixed(0)}px (need >=44); max ${sample.maxButtons} at once${sample.otherMin ? `; quick-settings controls min ${sample.otherMin.w.toFixed(0)}x${sample.otherMin.h.toFixed(0)}` : ""}`);
  } else R("B10", "info", "no action buttons appeared");
  if (!extraShots.UseAbility) R("B11", "n/a", "ability button never offered during the sampled turns");
  if (blocked) R("B6", "fail", `${blocked} hand-tile taps hit an overlay instead`);
  notes.discards = discards;
  notes.sample = { handMin: sample.handMin, btnMin: sample.btnMin, otherMin: sample.otherMin };
}

async function tryOneTap(page) {
  try {
    const menuSummary = page.locator(".stage-menu summary");
    if (await menuSummary.isVisible().catch(() => false)) {
      await menuSummary.tap();
      await sleep(300);
    }
    const toggle = page.locator('[data-setting="oneTapDiscard"]');
    await toggle.tap({ timeout: 5000 });
    await sleep(300);
    const pressed = await toggle.getAttribute("aria-pressed");
    // close the menu again
    if (await menuSummary.isVisible().catch(() => false)) await menuSummary.tap().catch(() => {});
    await sleep(300);
    return { ok: pressed === "true", note: `one-tap toggle reachable by touch, pressed=${pressed}; later discards are single taps` };
  } catch (e) {
    return { ok: false, note: `one-tap toggle not tappable: ${String(e.message).split("\n")[0]}` };
  }
}

async function runDevice(dev) {
  const spec = devices[dev.name];
  const type = spec.defaultBrowserType === "webkit" ? webkit : chromium;
  const browser = await type.launch();
  const out = { device: dev.name, browser: spec.defaultBrowserType, runs: {} };
  for (const orient of ["landscape", "portrait"]) {
    const desc = orient === "landscape" ? devices[`${dev.name} landscape`] : spec;
    const tag = `${slug(dev.name)}-${orient}`;
    const dir = resolve(OUT, "shots");
    mkdirSync(dir, { recursive: true });
    const rec = recorder();
    const notes = { shots: [], errors: [], console: [] };
    const ctx = await browser.newContext({ ...desc });
    const page = await ctx.newPage();
    const vp = { w: desc.viewport.width, h: desc.viewport.height, size: { ...desc.viewport } };
    notes.viewport = `${vp.w}x${vp.h}@${desc.deviceScaleFactor}`;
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
      if (orient === "landscape") {
        await acceptNotice(page, notes);
        const started = await lobbyFlow(page, dir, tag, rec, notes, vp, true);
        if (started) await playRun(page, dev, dir, tag, rec, notes, vp, cdp);
      } else {
        // portrait: the gate must cover the lobby on touch devices
        await page.waitForSelector("#rotate-gate", { state: "attached", timeout: 20000 });
        await sleep(1500);
        const g = await page.evaluate(() => {
          const el = document.querySelector("#rotate-gate");
          const r = el.getBoundingClientRect();
          return { shown: getComputedStyle(el).display !== "none" && r.width >= innerWidth - 1, lobbyHidden: !document.querySelector(".lobby") || getComputedStyle(document.querySelector("#app")).display === "none" };
        });
        await shot(page, dir, `${tag}-gate-over-lobby`, notes);
        rec.add("B5", g.shown ? "pass" : "fail", `portrait gate shown over app=${g.shown}`);
        rec.add("A0-portrait", g.lobbyHidden ? "info" : "pass",
          g.lobbyHidden ? "portrait lobby is fully hidden by the rotate gate (plan 14 says the lobby must work in portrait)" : "lobby visible in portrait");
        if (g.lobbyHidden) {
          // evaluate the lobby layout anyway by bypassing the gate
          await page.addStyleTag({ content: "body > :not(#rotate-gate) { display: revert !important; } #rotate-gate { display: none !important; }" });
          await sleep(500);
          await acceptNotice(page, notes);
          await lobbyFlow(page, dir, tag + "-gatebypass", rec, notes, vp, false);
          notes.errors.push("portrait lobby metrics measured with the rotate gate forcibly bypassed");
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
const ids = ["A1", "A2", "A3", "A4", "B5", "B6", "B7", "B8", "B9", "B10", "B11", "B12", "C16"];
const icon = s => ({ pass: "PASS", fail: "FAIL", "n/a": "n/a", info: "info" }[s] ?? "-");
let md = `# Phone smoke auto-report (plan 14 step 1)\n\n`;
md += `Run: ${new Date().toISOString()}, base ${base}. Chromium devices run with CPU 4x throttle; WebKit has none.\n`;
md += `Landscape = full lobby + bot game flow; portrait = rotate gate check, then lobby layout with the gate bypassed (info only).\n`;
md += `Safe-area is judged against assumed insets (Playwright cannot emulate env(safe-area-inset-*)). Virtual keyboard cannot be emulated (A1 checks position only).\n\n`;
md += `## Summary (landscape run; A rows also from portrait with gate bypassed)\n\n| Item | ${results.map(r => r.device).join(" | ")} |\n|---|${results.map(() => "---").join("|")}|\n`;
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
