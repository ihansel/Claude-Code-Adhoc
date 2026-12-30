// The speed gauge: what a frame costs, part by part, measured by the graphics
// card itself where it knows how. Off, it costs one comparison a part.
'use strict';

const PARTS = ['Posing', 'Faces', 'Shadows', 'Wet ground', 'Street', 'Ground', 'People', 'Ink lines', 'Effects', 'Glow', 'Printing', 'Page'];

function makeGauge(gl) {
  let ext = gl.getExtension('EXT_disjoint_timer_query_webgl2');
  const now = () => performance.now();
  // 0 off, 1 clocks on the card, 2 stop and wait after every part (slow, but
  // any machine can do it, and only the shares matter), 3 the processor alone.
  let mode = 0, at = -1, had = 0, part = -1, began = 0, frame = 0, open = null;
  const free = [], flying = [];
  const g = { gpu: new Float64Array(PARTS.length), tri: new Float64Array(PARTS.length), cpu: 0, sim: 0, draw: 0, dt: 16.7, worst: 0, calls: 0, tris: 0, frames: 0, clocks: !!ext, parts: PARTS };
  const px = new Uint8Array(4);
  let spot = null;
  const settle = () => {
    const was = gl.getParameter(gl.READ_FRAMEBUFFER_BINDING);
    if (!spot) {
      spot = gl.createFramebuffer(); const r = gl.createRenderbuffer();
      gl.bindRenderbuffer(gl.RENDERBUFFER, r); gl.renderbufferStorage(gl.RENDERBUFFER, gl.RGBA8, 1, 1);
      gl.bindFramebuffer(gl.READ_FRAMEBUFFER, spot); gl.framebufferRenderbuffer(gl.READ_FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.RENDERBUFFER, r);
    }
    gl.bindFramebuffer(gl.READ_FRAMEBUFFER, spot); gl.readPixels(0, 0, 1, 1, gl.RGBA, gl.UNSIGNED_BYTE, px);
    gl.bindFramebuffer(gl.READ_FRAMEBUFFER, was);
  };
  const mix = (o, k, v) => { o[k] += (v - o[k]) * Math.max(0.06, 1 / (g.frames + 1)); };
  let sum = new Float64Array(PARTS.length), t0 = 0;
  const shut = () => { if (open) { gl.endQuery(ext.TIME_ELAPSED_EXT); flying.push(open); open = null; } };
  g.mark = (k) => {
    if (!mode) return;
    if (began === 0 && k >= 0) began = now();
    const s = gl.stat; if (at >= 0) g.tri[at] += s.tris - had; had = s.tris; at = k;
    if (mode === 3) return;
    if (mode === 1) {
      shut();
      if (k >= 0 && flying.length < 80) { const q = free.pop() || gl.createQuery(); gl.beginQuery(ext.TIME_ELAPSED_EXT, q); open = { q, k, frame }; }
    } else {
      settle(); const t = now();
      if (part >= 0) sum[part] += t - t0;
      settle(); t0 = now(); part = k;
    }
  };
  g.on = (m) => { shut(); mode = m === 1 && !ext ? 3 : m; g.gpu.fill(0); part = -1; g.frames = 0; g.worst = 0; };
  g.reset = () => { ext = gl.getExtension('EXT_disjoint_timer_query_webgl2'); open = spot = null; free.length = flying.length = 0; };
  // Wraps one whole frame: `run` ticks and draws.
  g.frame = (dt, run) => {
    if (!mode && !g.show) return run();
    const s = gl.stat; s.calls = s.tris = had = 0; at = -1; g.tri.fill(0); began = 0; frame++; sum.fill(0);
    const a = now(); run(); const b = now(); g.mark(-1);
    if (began) { mix(g, 'sim', began - a); mix(g, 'draw', b - began); } else mix(g, 'cpu', 0);
    mix(g, 'cpu', b - a); mix(g, 'dt', dt); g.worst = Math.max(g.worst * 0.995, dt);
    g.calls = s.calls; g.tris = s.tris; g.frames++;
    if (mode === 2) { for (let i = 0; i < sum.length; i++) g.gpu[i] += (sum[i] - g.gpu[i]) / g.frames; return; }
    if (mode !== 1) return;
    // Answers come back a few frames late, in order.
    const lost = gl.getParameter(ext.GPU_DISJOINT_EXT);
    while (flying.length && (lost || gl.getQueryParameter(flying[0].q, gl.QUERY_RESULT_AVAILABLE))) {
      const f = flying.shift();
      if (!lost) { if (f.frame !== g.of) { if (g.of) for (let i = 0; i < got.length; i++) mix(g.gpu, i, got[i]); got.fill(0); g.of = f.frame; } got[f.k] += gl.getQueryParameter(f.q, gl.QUERY_RESULT) / 1e6; }
      free.push(f.q);
    }
  };
  const got = new Float64Array(PARTS.length);
  g.total = () => g.gpu.reduce((a, b) => a + b, 0);

  // ---- the little window ----
  let box = null, bars = null, trace = null, past = [];
  g.open = (want) => {
    if (want === undefined) want = !g.show;
    g.show = want; g.on(want ? 1 : 0);
    if (!want) { if (box) box.remove(); box = null; return; }
    box = document.createElement('div'); box.id = 'gauge';
    box.innerHTML = '<b></b><canvas width="240" height="44" aria-hidden="true"></canvas><p></p><div></div>';
    trace = box.children[1].getContext('2d'); bars = box.children[3]; past = [];
    document.querySelector('#stage').appendChild(box);
  };
  g.tick = (dt, size) => {
    if (!box) return;
    past.push(dt); if (past.length > 120) past.shift();
    if (frame % 10) return;
    box.children[0].textContent = `${(1000 / g.dt).toFixed(0)} frames a second`;
    trace.clearRect(0, 0, 240, 44); trace.fillStyle = '#5a4c54'; trace.fillRect(0, 44 - 16.7, 240, 1);
    past.forEach((d, i) => { trace.fillStyle = d > 20 ? '#ff5a46' : '#ffc23a'; const h = Math.min(43, d); trace.fillRect(i * 2, 44 - h, 1.5, h); });
    const f = HM.cmd({ do: 'frame' }), kb = (n) => (n / 1024).toFixed(0) + ' kB';
    box.children[2].textContent = `Rules ${g.sim.toFixed(2)} ms · Drawing orders ${g.draw.toFixed(2)} ms\n${f.draws} orders · ${(f.tris / 1000).toFixed(0)}k triangles · ${size}\n${f.programs} programs · ${f.uniforms} settings · ${f.passes.length} passes\nsent ${kb(f.buffer_bytes + f.texture_bytes + f.uniform_bytes)} · made room ${f.allocs} times`;
    const all = g.total();
    bars.innerHTML = all ? `<i>Graphics card ${all.toFixed(1)} ms</i>` + PARTS.map((n, i) => g.gpu[i] > 0.005 ? `<span><u style="width:${Math.min(100, g.gpu[i] / Math.max(all, 4) * 100)}%"></u>${n}<em>${g.gpu[i].toFixed(2)}</em></span>` : '').join('') : `<i>${ext ? 'Asking the graphics card' : 'This browser does not say what the graphics card does'}</i>`;
  };
  return g;
}
