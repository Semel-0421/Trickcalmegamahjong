"""Capture lobby / in-game / call / result screenshots and measure UI boxes (plan 20 task 0).

Usage: python tools/screen-capture/capture.py [--base-url URL] [--out DIR] [--steps 01,02,...,12]
Never point this at the always-on public ports (8787, 5173, 8790, 3001); see README.md.
"""
import argparse
import json
import sys
import time
from pathlib import Path

from playwright.sync_api import sync_playwright

ROOT = Path(__file__).resolve().parent.parent.parent
VIEWPORTS = [
    ("pc", {"width": 1920, "height": 1080}, {}),
    ("phone", {"width": 812, "height": 375}, {"is_mobile": True, "has_touch": True, "device_scale_factor": 2}),
]
STEP_NAMES = {
    "01": "opening", "02": "lobby", "04": "gamestart", "05": "ingame", "06": "call", "07": "cutin",
    "08": "result", "09": "ranking", "10": "backlobby", "11": "winresult", "12": "river18",
}
GAME_STEPS = ("04", "05", "06", "07", "08", "09", "10", "11", "12")
CALL_ACTIONS = ["Chi", "Pon", "Kan", "Ron", "Tsumo"]

# Runs in the page. Returns viewport-relative boxes (fractions) or null per element.
MEASURE_JS = """
() => {
  const vw = innerWidth, vh = innerHeight;
  const vis = el => {
    if (!el) return false;
    const r = el.getBoundingClientRect();
    if (r.width <= 0 || r.height <= 0) return false;
    const s = getComputedStyle(el);
    return s.display !== 'none' && s.visibility !== 'hidden';
  };
  const box = el => {
    if (!vis(el)) return null;
    const r = el.getBoundingClientRect();
    return { x: r.x / vw, y: r.y / vh, w: r.width / vw, h: r.height / vh,
             px: { x: r.x, y: r.y, w: r.width, h: r.height } };
  };
  const first = sel => [...document.querySelectorAll(sel)].find(vis) || null;
  const all = sel => [...document.querySelectorAll(sel)].filter(vis);
  const bar = [...document.querySelectorAll('.action-bar button')].filter(vis);
  const abilityBtn = first('.ability-slot button') || bar.find(b => /능력/.test(b.textContent) || b.dataset.action === 'UseAbility')
    || first('button[class*="ability" i]') || first('[class*="ability-btn" i], [class*="ability-button" i]');
  const calls = bar.filter(b => b !== abilityBtn).map(b => ({ action: b.dataset.action || null, text: b.textContent.trim(), box: box(b) }));
  const result = first('.hand-result');
  const resultBtns = result ? [...result.querySelectorAll('button')].filter(vis) : [];
  const next = resultBtns.length ? resultBtns[resultBtns.length - 1] : null;
  const table = result ? result.querySelector('table, .score-table, .result-table') : null;
  const nbox = box(next), tbox = box(table);
  // The table may sit inside a scroll region: only its part visible in .hand-result-content can be covered.
  const scroller = result ? result.querySelector('.hand-result-content') : null;
  let overlap = null, visibleRows = null;
  if (nbox && tbox) {
    const a = nbox.px, b = { ...tbox.px };
    if (scroller) {
      const s = scroller.getBoundingClientRect();
      const x0 = Math.max(b.x, s.left), y0 = Math.max(b.y, s.top);
      const x1 = Math.min(b.x + b.w, s.right), y1 = Math.min(b.y + b.h, s.bottom);
      b.x = x0; b.y = y0; b.w = Math.max(0, x1 - x0); b.h = Math.max(0, y1 - y0);
    }
    overlap = b.w > 0 && b.h > 0 &&
      Math.min(a.x + a.w, b.x + b.w) > Math.max(a.x, b.x) && Math.min(a.y + a.h, b.y + b.h) > Math.max(a.y, b.y);
  }
  if (table) {
    const s = (scroller || result).getBoundingClientRect();
    visibleRows = [...table.querySelectorAll('tbody tr')].filter(tr => {
      const r = tr.getBoundingClientRect();
      return r.top >= s.top - 0.5 && r.bottom <= s.bottom + 0.5 && r.left >= s.left - 0.5 && r.right <= s.right + 0.5;
    }).length;
  }
  const tiles = all('.own-hand button.hand-tile').map(t => t.getBoundingClientRect());
  let span = null;
  if (tiles.length) {
    const x0 = Math.min(...tiles.map(r => r.left)), y0 = Math.min(...tiles.map(r => r.top));
    const x1 = Math.max(...tiles.map(r => r.right)), y1 = Math.max(...tiles.map(r => r.bottom));
    span = { x: x0 / vw, y: y0 / vh, w: (x1 - x0) / vw, h: (y1 - y0) / vh, count: tiles.length,
             px: { x: x0, y: y0, w: x1 - x0, h: y1 - y0 } };
  }
  return {
    hand_tiles_span: span,
    viewport: { w: vw, h: vh },
    hand_tile: box(first('.own-hand .hand-tile')),
    own_hand: box(first('.own-hand')),
    seat_cards: all('.seat-card').map(c => ({ slot: c.dataset.slot || null, class: c.className, box: box(c) })),
    ability_button: abilityBtn ? { text: abilityBtn.textContent.trim(), box: box(abilityBtn) } : null,
    call_buttons: calls.length ? calls : null,
    hand_result: box(result),
    result_table: tbox,
    result_next_button: next ? { text: next.textContent.trim(), box: nbox } : null,
    next_overlaps_table: overlap,
    result_table_visible_rows: visibleRows,
    lobby_practice: box(first('[data-practice]')),
  };
}
"""

STATE_JS = """
() => {
  const vis = el => { const r = el.getBoundingClientRect(); return r.width > 0 && r.height > 0 && getComputedStyle(el).visibility !== 'hidden'; };
  const q = s => [...document.querySelectorAll(s)].filter(vis);
  return {
    result: q('.hand-result').length > 0,
    win: q('.hand-result .yaku-lines').length > 0,
    over: q('.game-over').length > 0,
    cutin: (q('.table-cutin')[0] || {dataset: {}}).dataset.action || null,
    river: Math.max(0, ...[...document.querySelectorAll('.river')].map(r => r.children.length)),
    dealing: !!document.querySelector('.table-screen.dealing'),
    actions: q('.action-bar button').map(b => ({ a: b.dataset.action || '', t: b.textContent.trim(), d: b.disabled })),
    tiles: q('.own-hand button.hand-tile:not([disabled]):not([data-inspect])').length,
  };
}
"""


def log(msg: str) -> None:
    print(msg, flush=True)


def tap(locator, touch: bool, timeout=8000):
    if touch:
        locator.tap(timeout=timeout)
    else:
        locator.click(timeout=timeout)


def run_viewport(browser, name, size, extra, args, steps, out: Path):
    ctx = browser.new_context(viewport=size, locale="ko-KR", **extra)
    page = ctx.new_page()
    touch = bool(extra.get("has_touch"))
    done, skipped, measure = [], {}, {}

    def shoot(step):
        path = out / f"{step}-{STEP_NAMES[step]}-{name}.png"
        page.screenshot(path=str(path))
        measure[step] = page.evaluate(MEASURE_JS)
        done.append(step)
        log(f"[{name}] captured {path.name}")

    try:
        page.goto(args.base_url, wait_until="domcontentloaded", timeout=60000)
        page.wait_for_selector(".lobby, dialog.nickname-modal[open]", timeout=60000)
        page.wait_for_timeout(1500)
        if "01" in steps:
            try:
                shoot("01")
            except Exception as e:  # noqa: BLE001
                skipped["01"] = f"{type(e).__name__}: {e}"
        modal = page.locator("dialog.nickname-modal[open]")
        if modal.count():
            modal.locator("input").fill("capture")
            tap(modal.locator("button").first, touch)
            page.wait_for_timeout(800)
        nick = page.locator("#nickname")
        if nick.count() and not nick.input_value():
            nick.fill("capture")
        page.wait_for_selector("[data-practice]", timeout=30000)
        page.wait_for_selector("[data-home-apostle]:not([disabled])", timeout=20000)
    except Exception as e:  # noqa: BLE001
        log(f"[{name}] lobby not reached: {e}")
        for s in steps:
            skipped[s] = f"lobby not reached: {type(e).__name__}"
        ctx.close()
        return done, skipped, measure

    page.wait_for_timeout(800)
    if "02" in steps:
        try:
            shoot("02")
        except Exception as e:  # noqa: BLE001
            skipped["02"] = f"{type(e).__name__}: {e}"

    need = [s for s in steps if s in GAME_STEPS]
    if not need:
        ctx.close()
        return done, skipped, measure

    try:
        start_east_only_room(page, touch)
        page.wait_for_selector(".table-screen", timeout=40000)
        if "04" in need:  # first frame of the table, while it is still dealing
            shoot("04")
            need = [s for s in need if s != "04"]
        page.wait_for_selector(".table-screen:not(.dealing)", timeout=60000)
    except Exception as e:  # noqa: BLE001
        for s in need:
            skipped[s] = f"game did not start: {type(e).__name__}: {e}"
        ctx.close()
        return done, skipped, measure

    pending = set(need)
    deadline = time.time() + args.game_seconds
    call_deadline = time.time() + args.call_seconds
    cutin_seen = set()
    max_river = 0
    while pending and time.time() < deadline:
        try:
            st = page.evaluate(STATE_JS)
        except Exception:  # noqa: BLE001
            page.wait_for_timeout(300)
            continue
        if st["cutin"]:
            cutin_seen.add(st["cutin"])
            if "07" in pending:
                page.wait_for_timeout(250)  # frame is at full size; clips run 900 ms or longer
                try:
                    if page.evaluate("() => !!document.querySelector('.table-cutin')"):
                        shoot("07")
                        measure["07"]["cutin_action"] = st["cutin"]
                        pending.discard("07")
                except Exception:  # noqa: BLE001
                    pass
            continue
        max_river = max(max_river, st["river"])
        if "12" in pending and st["river"] >= 18:
            shoot("12")
            measure["12"]["max_river"] = st["river"]
            pending.discard("12")
        if st["over"]:
            if "09" in pending:
                page.wait_for_timeout(800)
                shoot("09")
                pending.discard("09")
            if "10" in pending:
                try:
                    tap(page.locator(".game-over button", has_text="로비"), touch, 5000)
                    page.wait_for_selector(".lobby", timeout=15000)
                    page.wait_for_timeout(1000)
                    shoot("10")
                except Exception as e:  # noqa: BLE001
                    skipped["10"] = f"{type(e).__name__}: {e}"
                pending.discard("10")
            break
        if st["result"]:
            if st["win"] and "11" in pending:
                page.wait_for_timeout(1500)
                shoot("11")
                pending.discard("11")
            elif "08" in pending:
                page.wait_for_timeout(1500)
                shoot("08")
                pending.discard("08")
            try:
                page.locator(".hand-result > button").click(timeout=1500)
            except Exception:  # noqa: BLE001
                pass
            page.wait_for_timeout(300)
            continue
        if st["dealing"]:
            page.wait_for_timeout(300)
            continue
        acts = [a for a in st["actions"] if not a["d"]]
        keys = [a["a"] for a in acts]
        if "06" in pending and any(k in keys for k in CALL_ACTIONS):
            page.wait_for_timeout(400)
            shoot("06")
            pending.discard("06")
        if "05" in pending and st["tiles"] > 0:
            page.wait_for_timeout(600)
            shoot("05")
            pending.discard("05")
        if "06" in pending and "05" not in pending and time.time() > call_deadline:
            skipped["06"] = f"no call offered within {args.call_seconds}s"
            pending.discard("06")
        if not pending:
            break
        try:
            win = next((a for a in acts if a["a"] in ("Tsumo", "Ron")), None)
            # Once the result screens are captured, stop winning so hands run long enough for step 12.
            want_win = bool(pending & {"08", "11"}) or "12" not in pending
            if win and want_win:
                tap(page.locator(f'.action-bar button[data-action="{win["a"]}"]'), touch, 3000)
            elif st["tiles"] > 0:
                drawn = page.locator(".own-hand button.hand-tile.drawn-tile:not([disabled])")
                target = drawn if drawn.count() else page.locator(
                    ".own-hand button.hand-tile:not([disabled]):not([data-inspect])").last
                tap(target, touch, 3000)
            elif "Pass" in keys:
                tap(page.locator('.action-bar button[data-action="Pass"]'), touch, 3000)
        except Exception:  # noqa: BLE001
            pass
        page.wait_for_timeout(120)

    for s in pending:
        skipped.setdefault(s, f"did not appear within {args.game_seconds}s")
    measure["_cutin_actions_seen"] = sorted(cutin_seen)
    measure["_max_river_seen"] = max_river
    ctx.close()
    return done, skipped, measure


def start_east_only_room(page, touch: bool) -> None:
    """Create a private room, switch it to East-only (Tonpuu) and start; bots fill the table."""
    nick = page.locator("#nickname")
    if nick.count() and not nick.input_value():
        nick.fill("capture")
    page.wait_for_function("() => !document.querySelector('[data-create]').disabled", timeout=15000)
    tap(page.locator("[data-create]"), touch)
    page.wait_for_selector(".room .apostle-picker", timeout=15000)
    tap(page.locator("[data-room-settings]"), touch)
    page.locator('.room-settings-dialog input[name="public"]').evaluate("i => { i.checked = false; }")
    page.locator('.room-settings-dialog input[name="대국 길이"][value="Tonpuu"]').evaluate("i => { i.checked = true; }")
    tap(page.locator("[data-room-settings-ok]"), touch)
    page.wait_for_function("() => document.querySelector('.room-settings')?.textContent.includes('비공개')")
    page.wait_for_selector(".apostle-grid button[data-apostle]", timeout=15000)
    buttons = page.locator(".apostle-grid button[data-apostle]")
    for i in range(buttons.count()):
        tap(buttons.nth(i), touch)
        if not page.locator('select[name="personality"]').count():
            break
    tap(page.locator(".room [data-select-apostle]:not([disabled])"), touch)
    tap(page.locator("[data-start]:not([disabled])"), touch, 15000)


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--base-url", default="http://127.0.0.1:5199")
    ap.add_argument("--out", default=str(ROOT / ".superpowers/sdd/20-table-screen-benchmark/scratch"))
    ap.add_argument("--steps", default="01,02,04,05,06,07,08,09,10,11,12")
    ap.add_argument("--game-seconds", type=int, default=900)
    ap.add_argument("--viewports", default="pc,phone", help="comma list of viewports to run")
    ap.add_argument("--call-seconds", type=int, default=90)
    args = ap.parse_args()
    steps = [s.strip() for s in args.steps.split(",") if s.strip()]
    bad = [s for s in steps if s not in STEP_NAMES]
    if bad:
        print(f"unknown steps: {bad}; known: {sorted(STEP_NAMES)}")
        return 2
    out = Path(args.out)
    out.mkdir(parents=True, exist_ok=True)

    report = {"base_url": args.base_url, "viewports": {}}
    with sync_playwright() as p:
        browser = p.chromium.launch(headless=True)
        for name, size, extra in VIEWPORTS:
            if name not in args.viewports.split(","):
                continue
            done, skipped, measure = run_viewport(browser, name, size, extra, args, steps, out)
            report["viewports"][name] = {"size": size, "captured": done, "skipped": skipped, "steps": measure}
        browser.close()
    (out / "measure.json").write_text(json.dumps(report, indent=2, ensure_ascii=False), encoding="utf-8")
    log(f"wrote {out / 'measure.json'}")
    for name, v in report["viewports"].items():
        log(f"{name}: captured={v['captured']} skipped={v['skipped']}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
