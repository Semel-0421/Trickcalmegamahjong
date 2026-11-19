"""Plan 12 task 3: opponent profiles must not overlap any hand, river or meld tile.

python profile_overlap.py   (server + Vite on localhost:5191 must be running)
Checks 1366x768 and the landscape mobile size 844x390 (portrait 390x844 shows the rotate gate,
which covers the whole table, so it is checked for the gate instead).
"""
from playwright.sync_api import sync_playwright, expect

BASE = "http://localhost:5191/?debug=riichi"


def overlaps(a, b, pad=1):
    return not (a["x"] + a["width"] <= b["x"] + pad or b["x"] + b["width"] <= a["x"] + pad
                or a["y"] + a["height"] <= b["y"] + pad or b["y"] + b["height"] <= a["y"] + pad)


with sync_playwright() as tools:
    browser = tools.chromium.launch(channel="msedge", headless=True, args=["--use-angle=swiftshader", "--enable-unsafe-swiftshader"])
    failures = []
    for width, height in ((1366, 768), (844, 390), (390, 844)):
        page = browser.new_page(viewport={"width": width, "height": height})
        page.add_init_script('localStorage.setItem("trickcal.notice.v1", "1")')
        page.add_init_script('localStorage.setItem("trickcal.nickname", "검수")')
        page.goto(BASE)
        nick = page.locator('input[name="nickname"]')
        if nick.count() and nick.first.is_visible():
            nick.first.fill("검수")
        page.locator("[data-practice]").click()
        picker = page.locator('[data-apostle="요미"]')
        if picker.count():
            picker.click()
            page.locator("[data-select-apostle]").click()
        expect(page.locator(".table-screen .own-hand")).to_be_attached(timeout=20000)
        page.wait_for_timeout(3000)
        if height > width:
            expect(page.locator(".rotate-prompt")).to_be_visible()
            print(f"{width}x{height}: rotate gate covers the table")
            page.close()
            continue
        canvas = page.locator(".table-canvas").bounding_box()
        tiles = page.evaluate("window.__tableScene.tileRects()")
        tiles = [t for t in tiles if t["zone"] in ("hand", "draw", "river", "meld")]
        assert tiles, "no tile rectangles"
        for t in tiles:
            t["x"] += canvas["x"]
            t["y"] += canvas["y"]
        hand_tiles = page.locator(".own-hand button.hand-tile")
        dom_hand = [hand_tiles.nth(j).bounding_box() for j in range(hand_tiles.count())]
        cards = page.locator(".table-stage > .seat-card")
        others = [page.locator(sel).bounding_box() for sel in (".table-stage .dora-card", ".table-stage .table-hint")]
        boxes = [cards.nth(i).bounding_box() for i in range(cards.count())] + [b for b in others if b]
        for a in range(len(boxes)):
            for b in range(a + 1, len(boxes)):
                if overlaps(boxes[a], boxes[b]):
                    failures.append(f"{width}x{height}: overlay boxes {a} and {b} overlap")
        for i in range(cards.count()):
            card = cards.nth(i)
            box = card.bounding_box()
            slot = card.get_attribute("data-slot")
            hits = [t for t in tiles if overlaps(box, t)]
            hits += [{"zone": "own-hand(dom)", **b} for b in dom_hand if b and overlaps(box, b)]
            if hits:
                failures.append(f"{width}x{height} {slot}: {len(hits)} tiles, e.g. {hits[0]}")
        print(f"{width}x{height}: {cards.count()} cards checked against {len(tiles)} tiles")
        page.close()
    browser.close()
    assert not failures, "\n".join(failures)
    print("OK")
