() => {
  // Seat 1 discards, seat 2 calls pon and discards, seat 3 draws and discards.
  const four = () => [[], [], [], []];
  const timer = { acting: [1], turn_ms_left: [0, 0, 0, 0], reserve_ms_left: [0, 0, 0, 0] };
  const start = {
    seat: 0, dealer: 1, my_hand: [0, 4, 8, 12, 16, 20, 24, 28, 32, 36, 37, 40, 41],
    my_draw: null, others_hand_sizes: [13, 14, 13, 13], rivers: four(), melds: four(),
    riichi: [false, false, false, false], dora_indicators: [100], scores: Array(4).fill(25000),
    deposits: 0, honba: 0, round: [27, 1], wall_remaining: 69, wall_break: { seat: 1, stacks: 7 },
    legal_actions: [], sp: [0, 0, 0, 0], uses_left: Array(4).fill(null), effects: [],
  };
  const send = (view, events, seat) => fixtureSocket.onmessage({ data: JSON.stringify({
    type: "update", view, events, timer: { ...timer, acting: [seat] },
  }) });
  send(start, [], 1);
  window.runSequence = async () => {
    const scene = window.__tableScene;
    const animate = scene.animate;
    const seen = [];
    let finish;
    const done = new Promise(resolve => { finish = resolve; });
    scene.animate = async function(step) {
      seen.push(step.kind);
      await animate.call(this, step);
      if (seen.length === 5) finish();
    };
    const frame = () => new Promise(resolve => requestAnimationFrame(resolve));
    const view = structuredClone(start);
    const discard = (seat, tile, tsumogiri) => {
      view.rivers[seat].push({ tile, called_by: null, riichi_declare: false, tsumogiri });
      view.others_hand_sizes[seat]--;
      send(view, [{ Discarded: { seat, tile, tsumogiri, riichi: false } }], (seat + 1) % 4);
    };
    let timeout;
    try {
      send(view, [], 1);
      await frame();
      await frame();
      discard(1, 52, true);
      const meld = { Pon: { tiles: [52, 53, 54], called: 52, from: 1 } };
      view.rivers[1][0].called_by = 2;
      view.melds[2].push(meld);
      view.others_hand_sizes[2] -= 2;
      send(view, [{ Called: { seat: 2, meld } }], 2);
      discard(2, 64, false);
      view.others_hand_sizes[3]++;
      view.wall_remaining--;
      send(view, [{ DrewHidden: { seat: 3 } }], 3);
      discard(3, 76, true);
      await Promise.race([done, new Promise((_, reject) => {
        timeout = setTimeout(() => reject(Error("Incomplete replay: " + seen)), 10000);
      })]);
      if (seen.join() !== "tsumogiri,call,discard,draw,tsumogiri") throw Error("Unexpected steps: " + seen);
      await frame();
      await frame();
    } finally {
      clearTimeout(timeout);
      scene.animate = animate;
    }
  };
}
