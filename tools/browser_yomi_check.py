from playwright.sync_api import sync_playwright
import time, json
from pathlib import Path

ROOT = Path(r"C:/Users/Administrator/orca/workspaces/Trickcalmegamahjong/m6-ability-core")
SHOT = ROOT / ".superpowers/sdd/07_m6-ability-core/task-6-browser-yomi.png"

PICK_DISCARD_JS = """
() => {
  const btns = [...document.querySelectorAll('.own-hand button.hand-tile:not([disabled])')];
  if (!btns.length) return null;
  const score = (el) => {
    const id = Number(el.dataset.tile);
    const k = Math.floor(id / 4);
    if (k >= 27) return 100;
    return 0;
  };
  btns.sort((a,b) => score(b) - score(a));
  btns[0].click();
  return btns[0].dataset.tile;
}
"""

def sp_value(page):
    bar = page.locator('.table-scores li:has-text("(나)") progress.sp-bar')
    return int(bar.get_attribute("value") or "0") if bar.count() else 0

def lobby_to_yomi(page):
    page.locator('input[name="nickname"]').fill("브라우저체크")
    page.locator('input[name="length"][value="Hanchan"]').check()
    page.locator("[data-practice]").click()
    page.wait_for_selector('[data-apostle="요미"]')
    page.locator('[data-apostle="요미"]').click()
    page.locator("[data-select-apostle]").click()
    page.wait_for_selector(".own-hand", timeout=30000)

def dismiss_overlays(page):
    if page.locator(".hand-result button").count():
        page.locator(".hand-result button").first.click(force=True)
        page.wait_for_timeout(250)

def go_lobby(page):
    dismiss_overlays(page)
    page.evaluate("""() => {
      const go = [...document.querySelectorAll('button')].find(b => b.textContent === '로비로');
      if (go) { document.querySelector('main')?.removeAttribute('inert'); go.click(); }
    }""")
    page.wait_for_selector("[data-practice]", timeout=15000)

result = {"ok": False, "cutin": None, "games": 0, "steps": 0, "max_sp": 0, "notes": []}
deadline = time.time() + 900

with sync_playwright() as p:
    browser = p.chromium.launch(headless=True)
    page = browser.new_page(viewport={"width": 1400, "height": 900})
    page.goto("http://localhost:5173/")
    page.evaluate('localStorage.setItem("trickcal.notice.v1", "1")')
    page.reload()
    lobby_to_yomi(page)

    while time.time() < deadline and not result["ok"]:
        sp = sp_value(page)
        result["max_sp"] = max(result["max_sp"], sp)
        if page.locator(".ability-cutin").count():
            text = page.locator(".ability-cutin").first.inner_text()
            if "요미" in text:
                result["ok"] = True
                result["cutin"] = text
                page.screenshot(path=str(SHOT), full_page=True)
                break
        if page.locator(".game-over").count():
            result["games"] += 1
            go_lobby(page)
            lobby_to_yomi(page)
            result["notes"].append(f"restart game {result['games']}")
            continue
        dismiss_overlays(page)
        result["steps"] += 1
        if page.locator('[data-action="Pass"]:not([disabled])').count():
            page.locator('[data-action="Pass"]').first.click()
        elif page.locator('[data-action="UseAbility"]:not([disabled])').count():
            page.locator('[data-action="UseAbility"]').first.click()
        elif page.locator('[data-choice]:not([disabled])').count():
            page.locator('[data-choice]').first.click()
        elif sp >= 100 and page.locator('[data-action="Riichi"]:not([disabled])').count():
            page.locator('[data-action="Riichi"]').click()
            page.wait_for_timeout(200)
            page.evaluate(PICK_DISCARD_JS)
        elif page.locator('[data-action="Tsumo"]:not([disabled])').count():
            page.locator('[data-action="Tsumo"]').click()
        elif page.locator('[data-action="Ron"]:not([disabled])').count():
            page.locator('[data-action="Ron"]').click()
        elif page.locator('.own-hand button.hand-tile:not([disabled])').count():
            page.evaluate(PICK_DISCARD_JS)
        page.wait_for_timeout(100)

    if not result["ok"] and page.locator(".table-scores").count():
        page.screenshot(path=str(ROOT / ".superpowers/sdd/07_m6-ability-core/task-6-browser-last.png"), full_page=True)
    browser.close()

print(json.dumps(result, ensure_ascii=False, indent=2))
