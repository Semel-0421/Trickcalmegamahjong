// Installed inside the local fixture tab, before soak.js wraps tick with simulated delays.
() => {
  const scene = window.__tableScene;
  const canvas = document.querySelector(".table-canvas");
  const tick = scene.tick.bind(scene);
  const animate = scene.animate.bind(scene);
  const send = fixtureSocket.send.bind(fixtureSocket);
  let ready = 0, phase, last, dealt;
  const intervals = {};
  const trace = window.roundTrace = [];
  window.roundBoundaries = [];
  window.roundResources = [];
  const stalls = window.roundStalls = [];
  if (PerformanceObserver.supportedEntryTypes.includes("long-animation-frame")) {
    new PerformanceObserver(entries => {
      for (const entry of entries.getEntries()) {
        if (entry.duration <= 100) continue;
        stalls.push({ phase, ms: Math.round(entry.duration), scripts: entry.scripts.map(s =>
          [s.invoker, s.sourceFunctionName, Math.round(s.duration), Math.round(s.forcedStyleAndLayoutDuration)]) });
      }
    }).observe({ type: "long-animation-frame" });
  }
  fixtureSocket.send = data => {
    if (JSON.parse(data).type === "next_round") ready++;
    send(data);
  };
  scene.tick = now => {
    tick(now);
    if (phase) {
      if (last !== undefined) (intervals[phase] ??= []).push(now - last);
      last = now;
    }
  };
  scene.animate = async step => {
    if (step.kind === "deal") phase = "deal";
    await animate(step);
    if (step.kind === "deal") dealt = true;
  };
  const frame = () => new Promise(resolve => requestAnimationFrame(resolve));
  const until = async (test, label) => {
    const end = performance.now() + 24000;
    while (!test()) {
      if (performance.now() > end) throw Error("Timed out at " + label);
      await frame();
    }
  };
  const four = () => [[], [], [], []];
  const hand = [0, 4, 8, 12, 16, 20, 24, 28, 32, 36, 37, 40, 41];
  const other = [44, 48, 52, 56, 60, 64, 76, 80, 84, 88, 92, 96, 101];
  const scores = Array(4).fill(25000000);
  const base = {
    seat: 0, dealer: 1, my_hand: hand, my_draw: null, others_hand_sizes: [13, 13, 13, 13],
    riichi: Array(4).fill(false), dora_indicators: [100], melds: four(), scores,
    deposits: 0, honba: 0, round: [27, 1], wall_break: { seat: 1, stacks: 7 },
    legal_actions: [], sp: Array(4).fill(0), uses_left: Array(4).fill(null), effects: [],
  };
  const update = (view, events, acting = []) => fixtureSocket.onmessage({ data: JSON.stringify({
    type: "update", view, events, timer: { acting, turn_ms_left: Array(4).fill(0), reserve_ms_left: Array(4).fill(0) },
  }) });
  const grades = [
    ["mangan", 5, 8000000], ["haneman", 6, 12000000], ["baiman", 8, 16000000],
    ["sanbaiman", 11, 24000000], ["yakuman", 13, 32000000],
  ];
  const run = async (win, grade = grades[0], tiers = false) => {
    const [label, han, points] = grade;
    const yakuman = win && han === 13;
    // Presentation snapshots, not a scoring engine simulation.
    const concealed = yakuman ? [124, 125, 126, 128, 129, 130, 132, 133, 134, 44, 48, 52, 101] : other;
    const rivers = four();
    const pool = Array.from({ length: 136 }, (_, i) => i)
      .filter(id => ![...hand, ...concealed, 102, 100].includes(id));
    for (let i = 0; i < (win ? 39 : 70); i++) {
      rivers[(i + 1) % 4].push({ tile: win && i === 38 ? 102 : pool[i],
        called_by: null, riichi_declare: false, tsumogiri: true });
    }
    const view = { ...base, scores: tiers ? Array(4).fill(40000000) : scores, rivers, wall_remaining: win ? 31 : 0 };
    update(view, [], [1]);
    await frame();
    await frame();
    const deltas = win ? [0, 0, points, -points] : [1500000, -1500000, 1500000, -1500000];
    const scores_after = view.scores.map((n, i) => n + deltas[i]);
    const event = win ? { Win: {
      winner: 2, from: 3, win_tile: 102, hand: [...concealed, 102], melds: [], ura_indicators: [],
      dealer: 1, honba: 0, deposits: 0, pao: [], deltas, scores_after,
      result: { yaku: yakuman ? [["Daisangen", 13]] : [["Tanyao", 1]], dora: yakuman ? 0 : han - 1,
        red: 0, ura: 0, honba_han: 0, han, fu: 30, base: points / 4000 },
    } } : { Draw: { tenpai: [true, false, true, false], hands: [hand, [], other, []], deltas, scores_after } };
    last = undefined;
    phase = win ? (tiers ? label : "win") : "draw";
    await until(() => last !== undefined, phase);
    update({ ...view, scores: scores_after }, [event]);
    await until(() => document.querySelector(".round-presentation"), phase);
    if (win && tiers) {
      await until(() => document.querySelector('.table-cutin img[src$="daya/clips/ron.webp"]')?.naturalWidth, "Daya clip");
      if (yakuman) {
        await until(() => document.querySelector(".yakuman-stage"), label);
        const stage = document.querySelector(".yakuman-stage");
        const video = stage.querySelector("video");
        const sample = { mode: stage.dataset.mode, src: video?.currentSrc };
        (window.yakumanPlayback ??= []).push(sample);
        if (video) {
          await until(() => video.currentTime > 0 && video.videoWidth > 0, "yakuman playback");
          sample.width = video.videoWidth;
          sample.frames = video.getVideoPlaybackQuality().totalVideoFrames;
        }
      }
    }
    await until(() => document.querySelector(".result-scores"), "result");
    phase = "settlement";
    const table = document.querySelector(".result-scores");
    table.scrollIntoView({ block: "nearest" });
    await until(() => table.classList.contains("is-settled"), phase);
    if (document.activeElement !== document.querySelector(".hand-result button")) throw Error("Missing result focus");
    if (win && !document.querySelector(".result-stamp canvas")) throw Error("Missing result stamp");
    const actual = Array.from(table.tBodies[0].rows, row => Number(row.cells[2].textContent.replace(/[^0-9]/g, "")));
    if (actual.join() !== scores_after.join()) throw Error("Wrong scores: " + actual);
    const previous = ready;
    phase = "dice";
    document.querySelector(".hand-result button").click();
    if (ready !== previous + 1 || table.isConnected) throw Error("Round confirmation failed");
    dealt = false;
    update({ ...base, rivers: four(), scores: scores_after, round: [27, 2], dealer: 2,
      honba: win ? 0 : 1, wall_remaining: 69, others_hand_sizes: [13, 13, 14, 13] }, [
      { WallBreakRolled: { roll: [3, 4], dealer: 2, break_at: 0 } },
      { Dealt: { dealer: 2, hands: [hand, [], [], []], dora_indicator: 100 } },
    ], [2]);
    await until(() => dealt && !document.querySelector(".table-screen.dealing"), "next hand");
    await frame();
    await frame();
    if (!canvas.isConnected || ready !== previous + 1) throw Error("Table replaced or duplicate ready");
    phase = undefined;
    const { textures, geometries } = scene.renderer.info.memory;
    roundResources.push({ label: win ? label : "draw", textures, geometries,
      owned: scene.tiles.owned.size, tiles: scene.meshes.size, canvases: document.querySelectorAll("canvas").length });
    if (document.querySelector(".win-tier-fx, .round-presentation, .yakuman-fx, .table-cutin, .result-layer")) {
      throw Error("Stale presentation after deal");
    }
  };
  window.runRounds = async ({ cycles, tiers, cold }) => {
    if (tiers) {
      const origin = performance.now();
      // Videos preload off-DOM, so document capture misses readiness events.
      const load = HTMLVideoElement.prototype.load;
      const watched = new WeakSet();
      HTMLVideoElement.prototype.load = function () {
        if (!watched.has(this)) {
          watched.add(this);
          const start = performance.now();
          for (const event of ["loadstart", "loadeddata", "canplay", "error", "emptied"]) {
            this.addEventListener(event, () => {
              trace.push([phase, event, Math.round(start - origin), Math.round(performance.now() - start), 0]);
            });
          }
        }
        return load.call(this);
      };
      for (const key of ["useModels", "useAtlas", "tick"]) {
        const original = scene[key].bind(scene);
        scene[key] = (...args) => {
          const start = performance.now();
          const bytes = soak.transfers;
          const result = original(...args);
          const ms = performance.now() - start;
          const mib = (soak.transfers - bytes) / 2 ** 20;
          if (key !== "tick" || ms > 20 || mib > 3) {
            trace.push([phase, key, Math.round(start - origin), Math.round(ms), +mib.toFixed(2)]);
          }
          return result;
        };
      }
    }
    await document.fonts.ready;
    await frame();
    await frame();
    for (let i = 0; i < cycles; i++) {
      if (cold) await run(true, grades[0], true);
      else if (tiers) {
        for (const grade of grades) await run(true, grade, true);
      } else await run(true);
      if (!cold) await run(false, undefined, tiers);
      roundBoundaries.push(Object.fromEntries(Object.entries(intervals).map(([key, gaps]) => [key, gaps.length])));
    }
    return intervals;
  };
}
