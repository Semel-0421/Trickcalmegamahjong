"""Run against an isolated local Vite preview and a private bot server only."""
import argparse
import json
import math
import shutil
import subprocess
import time
import threading
from datetime import datetime, timezone
from pathlib import Path
from urllib.parse import urlsplit

from playwright.sync_api import sync_playwright

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("url")
parser.add_argument("out", type=Path)
parser.add_argument("--normal", type=int, default=120)
parser.add_argument("--limited", type=int, default=600)
parser.add_argument("--cycles", type=int, default=0, help="Run fast board resets instead of timed games")
args = parser.parse_args()
url = urlsplit(args.url)
if url.scheme != "http" or url.hostname != "127.0.0.1" or url.port in (None, 5173, 8787, 8790, 3001):
    parser.error("Use an isolated local port")
if args.cycles < 0 or args.normal <= 0 or args.limited <= 0:
    parser.error("Use positive phase durations and a nonnegative cycle count")
args.out.mkdir(parents=True, exist_ok=False)
probe = Path(__file__).with_suffix(".js").read_text(encoding="utf8")
start = time.monotonic()


def log(kind, **data):
    row = dict(kind=kind, t=round(time.monotonic()-start, 2),
               utc=datetime.now(timezone.utc).isoformat(), **data)
    with (args.out / "events.jsonl").open("a", encoding="utf8") as f:
        print(json.dumps(row, ensure_ascii=False), file=f)


def start_game(page):
    page.locator("#nickname").fill("벤치마크")
    page.locator("[data-create]").click()
    page.locator("[data-open-room-apostle]").click()
    buttons = page.locator(".apostle-grid button[data-apostle]")
    buttons.first.wait_for()
    for button in buttons.all():
        button.click()
        if not page.locator('select[name="personality"]').count():
            break
    page.locator(".room [data-select-apostle]:not([disabled])").click()
    page.locator("[data-start]:not([disabled])").click()
    page.locator(".table-screen").wait_for()
    page.evaluate(probe)


def run(browser):
    page = browser.new_page(viewport=dict(width=568, height=320), device_scale_factor=2, has_touch=True)
    page.set_default_timeout(45000)
    page.on("pageerror", lambda err: log("error", message=str(err)[:300]))
    page.on("dialog", lambda dialog: dialog.accept())
    page.add_init_script("""localStorage.setItem("trickcal.quickSettings",JSON.stringify({
      autoWin:true,noCalls:true,autoDiscard:true,soundOff:true}));
      localStorage.setItem("trickcal.notice.v1","1");
      localStorage.setItem("trickcal.nickname","벤치마크");
      localStorage.setItem("trickcal.lowSpec","1");""")
    cdp = page.context.new_cdp_session(page)
    cdp.send("Performance.enable")
    page.goto(args.url+"?debug", wait_until="domcontentloaded")
    page.locator(".lobby").wait_for()
    log("idle", browser=browser.version)
    if not args.cycles:
        page.wait_for_timeout(15000)
    start_game(page)
    if args.cycles:
        page.wait_for_function("window.__tableScene.meshes.size >= 100")
        result = page.evaluate("n => window.resetProbe(n)", args.cycles)
        log("cycles", **result)
        print(result)
        if result["owned"] or result["tiles"] or result["growth"] or result["contextsLost"]:
            raise RuntimeError("Board resources retained or WebGL context lost")
        return
    games = 0

    def sample(phase, collect=False):
        if collect:
            cdp.send("HeapProfiler.collectGarbage")
        heap = cdp.send("Runtime.getHeapUsage")
        metrics = {m["name"]: m["value"] for m in cdp.send("Performance.getMetrics")["metrics"]}
        scene = page.evaluate("window.readSoak()")
        if scene["detached"]:
            print(f'Lobby {games}: {heap["usedSize"]/2**20:.2f} MiB, '
                  f'{scene["owned"]} materials, {scene["geometries"]} geometries')
        log("sample", phase=phase, games=games, gc=collect, heap=heap,
            dom=cdp.send("Memory.getDOMCounters"), task=metrics.get("TaskDuration"),
            scene=scene)
        return scene["durations"]

    for phase, duration, cpu in [("normal", args.normal, 1), ("limited", args.limited, 4)]:
        cdp.send("Emulation.setCPUThrottlingRate", {"rate": cpu})
        page.evaluate("limited => window.soak.limited = limited", cpu > 1)
        log("phase", phase=phase, cpu=cpu)
        sample(phase, True)
        gaps = []
        begin = time.monotonic()
        next_sample = begin+15
        last_gc = begin
        while time.monotonic()-begin < duration:
            status = page.evaluate("""() => {
              if (document.querySelector('.game-over')) return 'over';
              const button = document.querySelector('.hand-result > button:not([disabled])')
                || document.querySelector('.action-bar button[data-action="Pass"]:not([disabled])')
                || [...document.querySelectorAll('button.hand-tile:not([disabled]):not([data-inspect])')].pop();
              button?.click();
              return button ? 'tap' : 'wait';
            }""")
            if status == "over":
                games += 1
                page.locator(".game-over > button").last.click()
                page.locator(".lobby").wait_for()
                page.wait_for_timeout(1200)
                gaps.extend(sample(phase, True))
                last_gc = time.monotonic()
                start_game(page)
            if time.monotonic() >= next_sample:
                gc = time.monotonic()-last_gc >= 59
                gaps.extend(sample(phase, gc))
                if gc:
                    last_gc = time.monotonic()
                next_sample = time.monotonic()+15
            page.wait_for_timeout(300)
        gaps.extend(sample(phase, True))
        if gaps:
            p95 = sorted(gaps)[math.ceil(len(gaps)*0.95)-1]
            print(f"{phase}: {len(gaps)*1000/sum(gaps):.2f} active ticks/s, "
                  f"P95 {p95:.1f} ms, {sum(g > 100 for g in gaps)}/{len(gaps)} over 100 ms")
        page.screenshot(path=args.out / (phase+".png"))
    if not page.evaluate("soak.active > 0 && soak.draws > 0 && soak.skipped > 0"):
        raise RuntimeError("Missing animations, draws or simulated stalls")
    log("end", games=games)


def sample_gpu():
    fields = "timestamp,temperature.gpu,power.draw,clocks.gr,clocks.mem,utilization.gpu,utilization.memory,memory.used"
    # A long-running nvidia-smi process buffers its final block until after shutdown.
    with (args.out / "gpu.csv").open("w", encoding="utf8") as f:
        print(fields, file=f, flush=True)
        while not done.is_set():
            try:
                subprocess.run(["nvidia-smi", "--query-gpu="+fields, "--format=csv,nounits,noheader"],
                               stdout=f, timeout=8, check=True)
            except (OSError, subprocess.SubprocessError) as error:
                print("GPU sampling stopped:", error)
                return
            done.wait(2)


done = threading.Event()
monitor = None
try:
    if shutil.which("nvidia-smi"):
        monitor = threading.Thread(target=sample_gpu)
        monitor.start()
    with sync_playwright() as pw:
        browser = pw.chromium.launch(args=["--enable-gpu", "--use-angle=d3d11", "--ignore-gpu-blocklist"])
        try:
            run(browser)
        finally:
            browser.close()
finally:
    if monitor:
        done.set()
        monitor.join()
