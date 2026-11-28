from playwright.sync_api import sync_playwright
from pathlib import Path
out = Path(r"D:/Trickcalmegamahjong/.superpowers/sdd/ui-3d-table/daya-motion-preview.png")
logs = []
with sync_playwright() as p:
    browser = p.chromium.launch(headless=True)
    page = browser.new_page(viewport={"width": 1100, "height": 640})
    page.on("pageerror", lambda e: logs.append(str(e)))
    page.goto("http://127.0.0.1:8765/tools/blender/daya_preview.html", wait_until="networkidle")
    page.wait_for_timeout(800)
    page.get_by_role("button", name="타패").click()
    page.wait_for_timeout(400)
    page.screenshot(path=str(out))
    print(page.locator("#caption").inner_text())
    browser.close()
print("\n".join(logs) or "ok")
