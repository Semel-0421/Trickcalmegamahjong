"""Plan 12 task 9 screenshots: notice -> nickname modal on a first visit, at three sizes."""
from pathlib import Path
from playwright.sync_api import sync_playwright, expect

root = Path(__file__).parent / "shots"
with sync_playwright() as tools:
    browser = tools.chromium.launch(channel="msedge", headless=True)
    for width, height in ((1920, 1080), (1366, 768), (390, 844)):
        page = browser.new_page(viewport={"width": width, "height": height})
        page.goto("http://localhost:5191/")
        page.locator("dialog.notice-modal button").click()
        modal = page.locator("dialog.nickname-modal")
        expect(modal).to_be_visible()
        page.keyboard.press("Escape")
        expect(modal).to_be_visible()
        page.screenshot(path=root / f"t9-nickname-{width}x{height}.png")
        modal.locator("input").fill("첫방문")
        modal.locator("button").click()
        expect(modal).to_be_hidden()
        expect(page.locator('input[name="nickname"]')).to_have_value("첫방문")
        page.reload()
        expect(page.locator("dialog.nickname-modal")).to_have_count(0)
        expect(page.locator('input[name="nickname"]')).to_have_value("첫방문")
        page.screenshot(path=root / f"t9-lobby-{width}x{height}.png")
        print(f"{width}x{height}: modal blocks Escape, saves, reused after reload")
        page.close()
    browser.close()
