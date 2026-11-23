"""Plan 12 task 10: home apostle button, popup with 확인/닫기, pre-applied to a bot game."""
from pathlib import Path
from playwright.sync_api import sync_playwright, expect

root = Path(__file__).parent / "shots"
with sync_playwright() as tools:
    browser = tools.chromium.launch(channel="msedge", headless=True, args=["--use-angle=swiftshader", "--enable-unsafe-swiftshader"])
    for width, height in ((1920, 1080), (1366, 768), (390, 844)):
        page = browser.new_page(viewport={"width": width, "height": height})
        page.add_init_script('localStorage.setItem("trickcal.notice.v1", "1")')
        page.add_init_script('localStorage.setItem("trickcal.nickname", "검수")')
        page.goto("http://localhost:5191/")
        button = page.locator("[data-home-apostle]")
        expect(button).to_be_enabled(timeout=10000)
        name_box = page.locator('input[name="nickname"]').bounding_box()
        box = button.bounding_box()
        assert box["y"] >= name_box["y"] + name_box["height"] - 1 and box["y"] - (name_box["y"] + name_box["height"]) < 16, (box, name_box)
        page.screenshot(path=root / f"t10-home-{width}x{height}.png")
        button.click()
        dialog = page.locator("dialog.apostle-dialog")
        expect(dialog).to_be_visible()
        page.locator('.apostle-dialog [data-apostle="요미"]').click()
        expect(dialog.locator("[data-apostle-ok]")).to_be_visible()
        expect(dialog.locator("[data-apostle-close]")).to_be_visible()
        page.screenshot(path=root / f"t10-popup-{width}x{height}.png")
        dialog.locator("[data-apostle-ok]").click()
        expect(dialog).to_be_hidden()
        expect(button).to_have_text("사도: 요미")
        page.locator("[data-practice]").click()
        expect(page.locator(".practice-picker[open]")).to_have_count(0)
        expect(page.locator(".table-screen .own-hand")).to_be_attached(timeout=20000)
        expect(page.locator(".table-stage .seat-card.me .seat-ability")).to_be_attached()
        print(f"{width}x{height}: button under nickname, popup 확인/닫기, practice started with the home apostle")
        page.close()
    browser.close()
