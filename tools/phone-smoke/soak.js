// Loaded only in the local benchmark tab. No global clock or power settings change.
() => {
  const scene = window.__tableScene;
  if (!scene) throw Error("Missing 3D stage. Use the local client with ?debug.");
  if (window.soak) return;
  const renderer = scene.renderer;
  const gl = renderer.getContext();
  const ext = gl.getExtension("WEBGL_debug_renderer_info");
  const state = window.soak = {
    gpu: ext ? gl.getParameter(ext.UNMASKED_RENDERER_WEBGL) : gl.getParameter(gl.RENDERER),
    limited: false, frames: 0, active: 0, draws: 0, skipped: 0, transfers: 0,
    actions: {}, durations: [], late: 0, peakGap: 0, contextsLost: 0,
  };
  gl.canvas.addEventListener("webglcontextlost", () => state.contextsLost++);
  let ready = 0, last = 0, bytes = 0;
  // WebGL uploads. A typed-array range is bounded by its actual source length.
  for (const key of ["bufferData", "bufferSubData", "texImage2D", "texSubImage2D"]) {
    const call = gl[key].bind(gl);
    gl[key] = (...args) => {
      const image = key.startsWith("tex");
      const i = image ? (args.length >= 9 ? 8 : args.length - 1) : key === "bufferData" ? 1 : 2;
      const src = args[i];
      if (ArrayBuffer.isView(src)) {
        const unit = src.BYTES_PER_ELEMENT || 1;
        const left = Math.max(0, src.byteLength - (args[i + 1] || 0) * unit);
        bytes += Math.min(left, (args[i + 2] || Infinity) * unit);
      } else if (src instanceof ArrayBuffer) bytes += src.byteLength;
      else if (image && src?.width) bytes += src.width * src.height * 4;
      return call(...args);
    };
  }
  const render = renderer.render.bind(renderer);
  renderer.render = (...args) => {
    const result = render(...args);
    state.draws++;
    const px = gl.drawingBufferWidth * gl.drawingBufferHeight;
    const traffic = px * 8 + bytes; // RGBA + depth write estimate, excludes overdraw.
    bytes = 0;
    state.transfers += traffic;
    // Model one fill and memory pass before the next scene tick, without busy-waiting.
    if (state.limited) ready = performance.now() + 1000 * (px / 35000000 + traffic / (320 * 1024 ** 2));
    return result;
  };
  const tick = scene.tick.bind(scene);
  scene.tick = now => {
    if (state.limited && performance.now() < ready) { state.skipped++; return; }
    const active = scene.tweens.active || scene.diceTweens.active;
    tick(now);
    if (!gl.canvas.isConnected) { last = 0; return; }
    state.frames++;
    if (active) {
      state.active++;
      if (last) {
        const gap = now - last;
        state.durations.push(gap);
        state.peakGap = Math.max(state.peakGap, gap);
        if (gap > 100) state.late++;
      }
      last = now;
    } else last = 0;
  };
  const animate = scene.animate.bind(scene);
  scene.animate = step => {
    state.actions[step.kind] = (state.actions[step.kind] || 0) + 1;
    return animate(step);
  };
  // Run synchronously so live bot messages cannot change the fixture between resets.
  window.resetProbe = cycles => {
    const river = new Map(Array.from({ length: 60 }, (_, tile) => ["t" + tile, {
      tile, zone: "river", seat: 0, rotY: 0, faceUp: true, sideways: false,
      pos: [tile % 10 - 5, 1, Math.floor(tile / 10) - 3], dim: false, scale: 1,
    }]));
    scene.highlightTiles([...river.values()].map(slot => slot.tile));
    let base;
    for (let i = 0; i <= cycles; i++) {
      scene.snap(river);
      scene.tick(performance.now());
      scene.snap(new Map());
      scene.tick(performance.now());
      if (!i) base = renderer.info.memory.geometries;
    }
    const { owned, tiles, geometries, contextsLost, draws } = window.readSoak();
    if (draws < 2 * (cycles + 1)) throw Error("Incomplete board rendering");
    return { cycles, tiles, owned, geometries, growth: geometries - base, contextsLost };
  };
  window.readSoak = () => ({
    ...state, durations: state.durations.splice(0), tiles: scene.meshes.size,
    owned: scene.tiles.owned.size ?? scene.tiles.owned.length, faces: scene.tiles.faces.size,
    ...renderer.info.memory, programs: renderer.info.programs.length,
    detached: !gl.canvas.isConnected, lowSpec: scene.lowSpec,
  });
}
