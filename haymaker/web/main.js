// Boots the engine and keeps it fed.
'use strict';

const HM = self.HM = { ready: null };
(() => {
  const $ = (s) => document.querySelector(s);
  const canvas = $('#game'), stage = $('#stage'), bar = $('#bar'), note = $('#note');
  const td = new TextDecoder(), te = new TextEncoder();
  let ex, reply = null, failed = false;
  const mem = () => ex.memory;
  const S = (p, n) => td.decode(new Uint8Array(ex.memory.buffer, p, n));
  const store = { get(k) { try { return localStorage.getItem('haymaker.' + k) || ''; } catch (e) { return ''; } }, set(k, v) { try { localStorage.setItem('haymaker.' + k, v); } catch (e) { /* private mode */ } } };
  HM.store = store;

  const fail = (e) => {
    failed = true;
    console.error(e);
    note.textContent = 'Something went wrong: ' + (e && e.message || e);
    $('#load').hidden = false; bar.parentNode.hidden = true;
  };

  // ---- background work ----
  // One helper copy of the engine renders songs; more join in when there are
  // characters to redraw.
  const team = [], jobs = new Map();
  let serial = 0, code = null, source = HM.workerURL || 'worker.js', spare = '';
  const give = (w, id) => w.postMessage({ id, job: jobs.get(id).job });
  const hire = (at = team.length) => {
    let w = null;
    try { w = new Worker(source); } catch (e) {
      // Some frames may not load a worker by address, but take one made here.
      if (!spare || source === spare) { console.warn('no helpers: ' + e.message); return; }
      source = spare; hire(at); return;
    }
    w.onmessage = (e) => {
      const m = e.data;
      w.up = true;
      if (m.log) { console.log(m.log); return; }
      const j = jobs.get(m.id);
      if (!j) return;
      if (m.sprites) { j.onSprites && j.onSprites(m.sprites); return; }
      jobs.delete(m.id);
      if (m.r.err) j.bad(new Error(m.r.err)); else j.done(m);
    };
    w.onerror = (e) => {
      if (w.up || !spare || source === spare && w.from === spare) { console.error('helper', e.message); return; }
      source = spare; hire(at);
      for (const [id, j] of jobs) if (j.at === at) give(team[at], id);
    };
    w.from = source;
    w.postMessage({ wasm: code });
    team[at] = w;
  };
  const post = (job, onSprites, at = 0) => new Promise((done, bad) => {
    if (!team.length) { bad(new Error('nobody to do it')); return; }
    const id = ++serial; at %= team.length;
    jobs.set(id, { done, bad, onSprites, job, at }); give(team[at], id);
  });

  // Edited files, kept in this browser until they are thrown away.
  let edits = {};
  HM.edits = () => edits;
  HM.setEdits = (e) => { edits = e; store.set('edits', JSON.stringify(e)); };
  const renderSong = (name) => post({ do: 'song', name, files: edits }).then((m) => ({ base: m.tracks[0], battle: m.tracks[1], back: m.r.back, once: m.r.once, title: m.r.title, levels: m.r.levels }));
  const audio = HM.audio = makeAudio(renderSong);
  const HANDS = Math.max(1, Math.min(6, (navigator.hardwareConcurrency || 2) - 1));
  const sprites = (b) => { const p = put(b); ex.sprites(p, b.length); };
  // Redraws sprite sets, one after another, every helper sharing each one.
  HM.bake = async (keys, each, stop) => {
    while (team.length < HANDS) { const n = team.length; hire(); if (team.length === n) break; }
    for (let k = 0; k < keys.length; k++) {
      if (stop && stop()) return false;
      if (each) each(keys[k], k, keys.length);
      const of = /^(fighter|big)/.test(keys[k]) ? team.length : 1;
      await Promise.all(Array.from({ length: of }, (_, i) => post({ do: 'bake', keys: [keys[k]], part: i, of, files: edits }, sprites, i)));
    }
    if (each) each(null, keys.length, keys.length);
    return true;
  };

  const env = {
    env_log: (p, n) => { const s = S(p, n); if (s.startsWith('panic')) fail(new Error(s)); else console.log(s); },
    env_reply: (p, n) => { reply = S(p, n); },
    env_save: (k, kn, v, vn) => store.set(S(k, kn), S(v, vn)),
    snd_put: (id, l, r, n, rate) => { const f = (p) => new Float32Array(ex.memory.buffer, p, n).slice(); audio.put(id, f(l), f(r), rate); },
    snd_play: (id, g, p, r) => audio.fx(id, g, p, r),
    mus_want: (p, n, fade) => { audio.play(S(p, n), fade); },
    mus_soon: (p, n) => audio.soon(S(p, n).split(' ').filter(Boolean)),
    mus_level: (b, m) => audio.setLevel(b, m),
    snd_mix: (s, m) => audio.setMix(s, m),
  };
  const put = (bytes) => { const p = ex.alloc(bytes.length); new Uint8Array(ex.memory.buffer, p, bytes.length).set(bytes); return p; };
  HM.cmd = (o) => { const b = te.encode(JSON.stringify(o)); reply = null; ex.cmd(put(b), b.length); return JSON.parse(reply); };

  // ---- the picture ----
  const fit = () => {
    const r = stage.getBoundingClientRect(), d = Math.min(self.devicePixelRatio || 1, 3);
    let w = r.width, h = w * 9 / 16;
    if (h > r.height) { h = r.height; w = h * 16 / 9; }
    canvas.style.width = w + 'px'; canvas.style.height = h + 'px';
    const pw = Math.min(2560, Math.max(320, Math.round(w * d))), ph = Math.round(pw * 9 / 16);
    if (canvas.width !== pw || canvas.height !== ph) { canvas.width = pw; canvas.height = ph; }
  };
  HM.fit = fit;

  const input = HM.input = makeInput(stage);
  let last = 0, joined = false;
  const loop = (now) => {
    if (failed) return;
    requestAnimationFrame(loop);
    if (document.hidden) { last = now; return; }
    const dt = last ? now - last : 16.7; last = now;
    try {
      const n = ex.players(), [a, b] = input.poll(n);
      ex.input(0, a);
      ex.input(1, n < 2 ? (input.join() ? BTN.start : 0) : b);
      ex.frame(dt, canvas.width, canvas.height);
      if (HM.each) HM.each(now);
    } catch (e) { fail(e); }
  };

  // ---- getting going ----
  const grab = async (url, on) => {
    const r = await fetch(url);
    if (!r.ok) throw new Error(url + ': ' + r.status);
    const total = +r.headers.get('content-length') || 0;
    if (!r.body || !total) { const b = new Uint8Array(await r.arrayBuffer()); on(1); return b; }
    const parts = []; let got = 0;
    for (const rd = r.body.getReader(); ;) { const { done, value } = await rd.read(); if (done) break; parts.push(value); got += value.length; on(Math.min(1, got / total)); }
    const o = new Uint8Array(got); let at = 0;
    for (const p of parts) { o.set(p, at); at += p.length; }
    return o;
  };
  // The art travels as an ordinary picture: three data bytes to a pixel.
  const unpack = async (bytes) => {
    const bmp = await createImageBitmap(new Blob([bytes], { type: 'image/png' }), { colorSpaceConversion: 'none', premultiplyAlpha: 'none' });
    const w = bmp.width, h = bmp.height, rows = 512, c = document.createElement('canvas');
    c.width = w; c.height = rows;
    const x = c.getContext('2d', { willReadFrequently: true });
    const o = new Uint8Array(w * h * 3); let at = 0;
    for (let y = 0; y < h; y += rows) {
      const n = Math.min(rows, h - y);
      x.drawImage(bmp, 0, y, w, n, 0, 0, w, n);
      const d = x.getImageData(0, 0, w, n).data;
      for (let i = 0; i < d.length; i += 4) { o[at++] = d[i]; o[at++] = d[i + 1]; o[at++] = d[i + 2]; }
    }
    return o.subarray(4, 4 + new DataView(o.buffer).getUint32(0, true));
  };
  const boot = async () => {
    const got = { w: 0, a: 0 }, show = () => { bar.style.transform = `scaleX(${got.w * 0.15 + got.a * 0.8})`; };
    const src = HM.embed ? Promise.all([HM.embed('engine'), HM.embed('art')]) : Promise.all([grab('haymaker.wasm', (k) => { got.w = k; show(); }), grab('art.png', (k) => { got.a = k; show(); })]);
    const [wasm, png] = await src;
    note.textContent = 'Lighting the lamps';
    const mod = await WebAssembly.compile(wasm);
    const gl = makeGL(canvas, mem);
    ex = (await WebAssembly.instantiate(mod, { env, gl })).exports;
    code = mod;
    try { spare = URL.createObjectURL(new Blob([await (await fetch('worker.js')).text()], { type: 'text/javascript' })); } catch (e) { /* the address alone, then */ }
    hire();
    fit();
    const pak = await unpack(png);
    const p = put(pak), o = te.encode(store.get('opts') || '{}'), q = put(o);
    ex.boot(p, pak.length, q, o.length);
    if (failed) return;
    bar.style.transform = 'scaleX(1)';
    try { const e = JSON.parse(store.get('edits') || '{}'); if (Object.keys(e).length) HM.saved = e; } catch (e) { /* nothing worth keeping */ }
    $('#load').hidden = true;
    new ResizeObserver(fit).observe(stage);
    const wake = () => audio.start();
    for (const t of ['pointerdown', 'keydown', 'touchend']) addEventListener(t, wake, { passive: true });
    document.addEventListener('visibilitychange', () => audio.hush(document.hidden));
    if (matchMedia('(pointer: coarse)').matches) input.touch(true);
    addEventListener('touchstart', () => input.touch(true), { once: true, passive: true });
    canvas.addEventListener('webglcontextlost', (e) => { e.preventDefault(); fail(new Error('the graphics card dropped the picture. Reload to carry on.')); });
    // Render sound effects while nobody is looking.
    const idle = self.requestIdleCallback || ((f) => setTimeout(() => f({ timeRemaining: () => 6 }), 30));
    const warm = (d) => { let more = 1; while (more && d.timeRemaining() > 4) more = ex.warm(); if (more) idle(warm); };
    idle(warm);
    if (!self.HAYMAKER_KEEP) requestAnimationFrame(loop);
    HM.ex = ex;
    if (HM.ready) HM.ready();
  };
  HM.boot = () => boot().catch(fail);

  // The buttons step aside while you play.
  let nap = 0;
  const awake = () => { stage.classList.add('awake'); clearTimeout(nap); nap = setTimeout(() => stage.classList.remove('awake'), 2200); };
  stage.addEventListener('pointermove', awake); awake();

  $('#full').addEventListener('click', () => {
    const go = document.fullscreenElement ? document.exitFullscreen() : stage.requestFullscreen && stage.requestFullscreen({ navigationUI: 'hide' });
    if (go && go.then) go.then(() => screen.orientation && screen.orientation.lock && screen.orientation.lock('landscape').catch(() => {})).catch(() => {});
    document.activeElement && document.activeElement.blur();
  });
})();
