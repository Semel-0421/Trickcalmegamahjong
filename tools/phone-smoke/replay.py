"""Replay fixed local server messages against a production client with no game server."""
import argparse
import json
import math
from pathlib import Path
from urllib.parse import urlparse

from playwright.sync_api import sync_playwright

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("url")
parser.add_argument("output", type=Path)
parser.add_argument("--cycles", type=int)
parser.add_argument("--rounds", action="store_true", help="Replay a win and a draw through the next deal")
args = parser.parse_args()
url = urlparse(args.url)
if url.scheme != "http" or url.hostname != "127.0.0.1" or url.port in (None, 5173, 8787, 8790, 3001):
    parser.error("Use an isolated local port")
if args.cycles is None:
    args.cycles = 1 if args.rounds else 6
if args.cycles < 1:
    parser.error("Use a positive cycle count")

with sync_playwright() as p:
    browser = p.chromium.launch(args=["--enable-gpu", "--use-angle=d3d11", "--ignore-gpu-blocklist"])
    page = browser.new_page(viewport={"width": 568, "height": 320}, device_scale_factor=2, has_touch=True)
    errors = []
    page.on("pageerror", lambda error: errors.append(str(error)))
    page.add_init_script("""
        localStorage.setItem("trickcal.nickname", "Replay");
        localStorage.setItem("trickcal.notice.v1", "1");
        localStorage.setItem("trickcal.lowSpec", "1");
        localStorage.setItem("trickcal.quickSettings", JSON.stringify({soundOff:true}));
        window.WebSocket = class {
          static OPEN = 1;
          readyState = 1;
          constructor() { window.fixtureSocket = this; }
          send() {}
          close() {}
        };
    """)
    page.goto(args.url.rstrip("/") + "/?debug", wait_until="domcontentloaded")
    page.wait_for_function("!!window.fixtureSocket?.onmessage")
    page.evaluate(Path(__file__).with_suffix(".js").read_text(encoding="utf8"))
    page.wait_for_selector(".table-canvas")
    if args.rounds:
        page.evaluate(Path(__file__).with_name("rounds.js").read_text(encoding="utf8"))
    page.evaluate(Path(__file__).with_name("soak.js").read_text(encoding="utf8"))
    cdp = page.context.new_cdp_session(page)
    cdp.send("Performance.enable")
    cdp.send("Emulation.setCPUThrottlingRate", {"rate": 4})
    page.evaluate("soak.limited = true")

    def sample():
        cdp.send("HeapProfiler.collectGarbage")
        scene = page.evaluate("readSoak()")
        metrics = {v["name"]: v["value"] for v in cdp.send("Performance.getMetrics")["metrics"]}
        return dict(scene=scene, heap=metrics["JSHeapUsedSize"], task=metrics["TaskDuration"],
                    nodes=metrics["Nodes"], layouts=metrics["LayoutCount"])

    if not args.rounds:
        page.evaluate("runSequence()")  # warm up the scene, fonts and effects
    before = sample()
    phases = {}
    if args.rounds:
        phases = page.evaluate("cycles => runRounds(cycles)", args.cycles)
    else:
        for _ in range(args.cycles):
            page.evaluate("runSequence()")
    after = sample()
    scene = after["scene"]
    gaps = sorted(t for values in phases.values() for t in values) if args.rounds else sorted(scene["durations"])
    if errors or not gaps or scene["contextsLost"] or scene["detached"] or not scene["lowSpec"]:
        raise RuntimeError((errors, scene["actions"], scene["gpu"]))
    if scene["skipped"] == before["scene"]["skipped"]:
        raise RuntimeError("No simulated stalls during measurement on " + scene["gpu"])
    result = dict(cycles=args.cycles, intervals=len(gaps), hz=round(1000*len(gaps)/sum(gaps), 2),
                  p95=round(gaps[math.ceil(.95*len(gaps))-1], 1), late=sum(t > 100 for t in gaps),
                  worst=round(max(gaps), 1), task=round(after["task"]-before["task"], 3),
                  layouts=after["layouts"]-before["layouts"],
                  transferMiB=round((scene["transfers"]-before["scene"]["transfers"])/2**20, 2))
    if args.rounds:
        result["phases"] = {}
        for key in ("win", "draw", "settlement", "dice", "deal"):
            times = sorted(phases[key])
            result["phases"][key] = dict(hz=round(1000*len(times)/sum(times), 2),
                p95=round(times[math.ceil(.95*len(times))-1], 1), worst=round(max(times), 1),
                late=sum(t > 100 for t in times), intervals=len(times))
    print(result)
    report = dict(result=result, before=before, after=after)
    if args.rounds:
        report.update(phases=phases, stalls=page.evaluate("roundStalls"), boundaries=page.evaluate("roundBoundaries"))
    args.output.write_text(json.dumps(report, indent=2), encoding="utf8")
    browser.close()
