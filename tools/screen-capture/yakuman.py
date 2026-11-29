"""Capture the yakuman layer (generic band peak and title card) from fixtures (plan 20 task 9a).

Usage: python tools/screen-capture/yakuman.py [--base-url http://127.0.0.1:5313] [--out DIR]
Needs only the Vite dev server (the page imports src modules directly; no game server).
Never point this at the always-on public ports (8787, 5173, 8790, 3001).
"""
import argparse
import json
from pathlib import Path

from playwright.sync_api import sync_playwright

ROOT = Path(__file__).resolve().parent.parent.parent
VIEWPORTS = [
    ("pc", {"width": 1920, "height": 1080}, {}),
    ("phone", {"width": 812, "height": 375}, {"is_mobile": True, "has_touch": True, "device_scale_factor": 2}),
]
# (label, fixture export). Band peak ~3 s after the event, title card ~5.5 s after.
CASES = [("daisangen", "daisangenWin"), ("double", "doubleYakumanWin"), ("kokushi13", "kokushiWin"), ("daichisei", "daichiseiWin"), ("double-local", "doubleWithLocalWin")]
# Cases with a theme clip are shot ~5 s into the clip (stage appears after the 1.4 s lead-in).
CLIP_CASES = {"kokushi13"}

SETUP_JS = """
async (fixture) => {
  const win = await import('/src/overlay/winScreen.ts');
  const fx = await import('/src/scene/fixtures.ts');
  document.querySelector('#yk-host')?.remove();
  const hide = document.createElement('style');
  hide.textContent = 'body > *:not(#yk-host):not(.round-presentation) { display: none !important; }';
  document.head.append(hide);
  const host = document.createElement('div');
  host.id = 'yk-host';
  host.style.cssText = 'position:fixed;inset:0;z-index:0;background:#10201c';
  document.body.append(host);
  const screen = win.makeWinScreen(() => host, async () => {}, () => 0, undefined, () => fx.yakumanFixtureApostle[fixture]);
  window.__ykDone = screen(fx[fixture], 5, 0).then(() => { window.__ykEnded = true; });
  window.__ykEnded = false;
}
"""
MEASURE_JS = """
() => {
  const vh = innerHeight, vw = innerWidth;
  const box = el => { if (!el) return null; const r = el.getBoundingClientRect();
    return { w_px: Math.round(r.width), h_px: Math.round(r.height), h_vh: +(r.height / vh).toFixed(3), right: Math.round(r.right), bottom: Math.round(r.bottom) }; };
  const names = [...document.querySelectorAll('.yakuman-name')].map(el => ({ text: el.textContent, ...box(el), font_vh: +(parseFloat(getComputedStyle(el).fontSize) / vh).toFixed(3) }));
  return { vw, vh, names, stamp: document.querySelector('.yakuman-stamp')?.textContent ?? null,
    tiles: document.querySelectorAll('.yakuman-title .tile').length, tile: box(document.querySelector('.yakuman-title .tile')), hand: box(document.querySelector('.yakuman-title .presentation-hand')),
    bandBox: box(document.querySelector('.yakuman-band')), bandTop_vh: document.querySelector('.yakuman-band') ? +(document.querySelector('.yakuman-band').getBoundingClientRect().top / vh).toFixed(3) : null, bandHand: box(document.querySelector('.yakuman-band-hand .tile')), bandHandRow: box(document.querySelector('.yakuman-band-hand')), title: box(document.querySelector('.yakuman-title')), mode: document.querySelector('.yakuman-stage')?.dataset.mode ?? null };
}
"""


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--base-url", default="http://127.0.0.1:5313")
    ap.add_argument("--out", default=str(ROOT / ".superpowers/sdd/20-table-screen-benchmark/scratch/t9b"))
    args = ap.parse_args()
    out = Path(args.out)
    out.mkdir(parents=True, exist_ok=True)
    report = {}
    with sync_playwright() as p:
        browser = p.chromium.launch()
        for vp, size, extra in VIEWPORTS:
            context = browser.new_context(viewport=size, **extra)
            page = context.new_page()
            for label, fixture in CASES:
                page.goto(args.base_url)
                # warm the HTTP cache so the clip is ready inside the 1 s wait (as on a real preloaded page)
                page.evaluate("Promise.all(['webm','mp4'].map(e => fetch(`/fx/yakuman/T01.${e}`).then(r => r.blob())))")
                page.wait_for_timeout(800)
                page.evaluate(SETUP_JS, fixture)
                page.wait_for_selector(".yakuman-stage", timeout=4000)
                page.wait_for_timeout(5000 if label in CLIP_CASES else 1500)  # clip ~5 s in / band peak
                page.screenshot(path=str(out / f"{label}-band-{vp}.png"))
                band = page.evaluate(MEASURE_JS)
                page.wait_for_selector(".yakuman-title", timeout=12000)
                page.wait_for_timeout(700)
                page.screenshot(path=str(out / f"{label}-title-{vp}.png"))
                report[f"{vp}/{label}"] = {"band": band, "title": page.evaluate(MEASURE_JS)}
                page.wait_for_function("window.__ykEnded === true", timeout=8000)
            context.close()
        browser.close()
    (out / "yakuman-measure.json").write_text(json.dumps(report, indent=2, ensure_ascii=False), encoding="utf-8")
    print(json.dumps(report, indent=2, ensure_ascii=False))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
