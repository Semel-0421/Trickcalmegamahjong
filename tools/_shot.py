from playwright.sync_api import sync_playwright
from pathlib import Path
out = Path(r"D:/Trickcalmegamahjong/.superpowers/sdd/ui-3d-table/daya-preview-browser.png")
logs = []
with sync_playwright() as p:
    browser = p.chromium.launch(headless=True)
    page = browser.new_page(viewport={"width": 1280, "height": 800})
    page.on("console", lambda m: logs.append(f"{m.type}: {m.text}"))
    page.on("pageerror", lambda e: logs.append(f"pageerror: {e}"))
    page.goto("http://127.0.0.1:8765/tools/blender/daya_preview.html", wait_until="networkidle")
    page.wait_for_timeout(2500)
    page.screenshot(path=str(out))
    browser.close()
print("\n".join(logs) or "no logs")
print("shot", out)
