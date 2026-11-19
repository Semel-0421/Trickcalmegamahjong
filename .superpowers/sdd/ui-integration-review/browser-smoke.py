from pathlib import Path
from playwright.sync_api import sync_playwright, expect
root = Path(".superpowers/sdd/ui-integration-review")
root.mkdir(exist_ok=True)
with sync_playwright() as tools:
    browser = tools.chromium.launch(channel="msedge", headless=True, args=["--use-angle=swiftshader", "--enable-unsafe-swiftshader"])
    for width, height in ((1280, 720), (812, 375)):
        page = browser.new_page(viewport={"width": width, "height": height})
        errors = []
        page.on("pageerror", lambda error: errors.append(str(error)))
        page.add_init_script('localStorage.setItem("trickcal.notice.v1", "1")')
        page.add_init_script('localStorage.setItem("trickcal.lowSpec", "0")')
        page.goto("http://127.0.0.1:5177/?debug=win1")
        practice = page.locator("[data-practice]")
        expect(practice).to_be_disabled()
        page.locator('input[name="nickname"]').fill("통합검수")
        expect(practice).to_be_enabled()
        page.screenshot(path=root / f"lobby-{width}.png")
        practice.click()
        expect(page.get_by_role("dialog", name="사도 선택")).to_be_visible()
        page.keyboard.press("Escape")
        expect(practice).to_be_focused()
        practice.click()
        page.locator('[data-apostle="요미"]').click()
        page.locator("[data-select-apostle]").click()
        expect(page.locator(".table-screen.is3d .own-hand")).to_be_visible(timeout=20000)
        stage = page.locator(".table-stage")
        stage_width = stage.bounding_box()["width"]
        assert stage_width >= min(width, 976) * 0.9, f"table width {stage_width}px at {width}x{height}"
        profile = page.locator(".table-stage .seat-card.me")
        expect(profile).to_be_visible()
        hand = page.locator(".own-hand")
        tile = hand.locator("button.hand-tile").first
        tile.click()
        expect(tile).to_have_class("hand-tile is-chosen")
        profile_box = profile.bounding_box()
        tile_box = tile.bounding_box()
        assert profile_box["y"] + profile_box["height"] <= tile_box["y"], (
            f"own profile is not above the selected hand tile at {width}x{height}: {profile_box}, {tile_box}"
        )
        settings = page.get_by_role("group", name="대국 자동 설정")
        expect(settings).to_be_visible()
        for name, default in (("쯔모기리", "false"), ("후로없음", "false"), ("자동화료", "false"), ("자동정리", "true")):
            control = settings.get_by_role("button", name=name, exact=True)
            expect(control).to_be_visible()
            expect(control).to_have_attribute("aria-pressed", default)
            if height <= 520:
                rect = control.bounding_box()
                assert rect["height"] >= 44 and rect["y"] + rect["height"] <= height + 1, rect
            if name != "쯔모기리":
                control.click()
                expect(control).to_have_attribute("aria-pressed", "false" if default == "true" else "true")
        menu = page.locator(".stage-menu summary")
        if height <= 520:
            hand_box = page.locator(".own-hand").bounding_box()
            assert hand_box["y"] + hand_box["height"] <= height + 1, f"hand below {height}px viewport: {hand_box}"
            hint_box = page.locator(".table-hint").bounding_box()
            menu_box = menu.bounding_box()
            assert hint_box["x"] + hint_box["width"] <= menu_box["x"], "hint overlaps menu"
        if menu.is_visible():
            menu.click()
        low_spec = page.get_by_role("button", name="저사양 모드")
        expect(low_spec).to_be_visible()
        pressed = low_spec.get_attribute("aria-pressed")
        low_spec.click()
        expect(low_spec).to_have_attribute("aria-pressed", "false" if pressed == "true" else "true")
        if menu.is_visible() and menu.locator("..").get_attribute("open") is not None:
            menu.click()
        page.screenshot(path=root / f"table-{width}.png")
        page.locator(".presentation-debug").click()
        presentation = page.locator(".round-presentation")
        expect(presentation).to_be_visible(timeout=12000)
        expect(presentation).to_have_attribute("data-tier", "1")
        page.screenshot(path=root / f"presentation-{width}.png")
        expect(presentation).to_be_hidden(timeout=12000)
        assert not errors, errors
        print(f"{width}x{height}: lobby/modal/focus, practice WebSocket, 3D table, own profile above selected tile, direct play toggles, low-spec toggle, debug win presentation passed")
        page.close()
    browser.close()
