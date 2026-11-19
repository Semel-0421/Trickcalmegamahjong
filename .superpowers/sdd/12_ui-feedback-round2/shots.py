"""Screenshots for plan 12 reports: python shots.py <task-tag> [?query]

Takes the lobby and a practice table at 1920x1080, 1366x768 and portrait 390x844.
Needs the server and Vite running (see task reports for the ports used).
"""
import sys
from pathlib import Path
from playwright.sync_api import sync_playwright, expect

tag = sys.argv[1]
base = "http://localhost:5191"
query = sys.argv[2] if len(sys.argv) > 2 else ""
root = Path(__file__).parent / "shots"
root.mkdir(exist_ok=True)
SIZES = ((1920, 1080), (1366, 768), (390, 844))

with sync_playwright() as tools:
    browser = tools.chromium.launch(channel="msedge", headless=True, args=["--use-angle=swiftshader", "--enable-unsafe-swiftshader"])
    for width, height in SIZES:
        page = browser.new_page(viewport={"width": width, "height": height})
        errors = []
        page.on("pageerror", lambda error: errors.append(str(error)))
        page.add_init_script('localStorage.setItem("trickcal.notice.v1", "1")')
        page.add_init_script('localStorage.setItem("trickcal.nickname", "검수")')
        page.goto(base + "/" + query)
        nick = page.locator('input[name="nickname"]')
        if nick.count() and nick.first.is_visible():
            nick.first.fill("검수")
        page.screenshot(path=root / f"{tag}-lobby-{width}x{height}.png")
        page.locator("[data-practice]").click()
        picker = page.locator('[data-apostle="요미"]')
        if picker.count():
            picker.click()
            page.locator("[data-select-apostle]").click()
        expect(page.locator(".table-screen .own-hand")).to_be_visible(timeout=20000)
        page.wait_for_timeout(2500)
        tile = page.locator(".own-hand button.hand-tile").first
        if tile.count() and width > height:
            tile.click()
        page.wait_for_timeout(800)
        page.screenshot(path=root / f"{tag}-table-{width}x{height}.png")
        print(f"{width}x{height} ok", "errors:" if errors else "", errors or "")
        page.close()
    browser.close()
