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
  // bodies to sculpt.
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
      if (m.body) { j.onBody && j.onBody(m.body); return; }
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
  const post = (job, onBody, at = 0) => new Promise((done, bad) => {
    if (!team.length) { bad(new Error('nobody to do it')); return; }
    const id = ++serial; at %= team.length;
    jobs.set(id, { done, bad, onBody, job, at }); give(team[at], id);
  });

  // Edited files, kept in this browser until they are thrown away.
  let edits = {};
  HM.edits = () => edits;
  HM.setEdits = (e) => { edits = e; store.set('edits', JSON.stringify(e)); };
  const renderSong = (name) => post({ do: 'song', name, files: edits }).then((m) => ({ base: m.tracks[0], battle: m.tracks[1], back: m.r.back, once: m.r.once, title: m.r.title, levels: m.r.levels }));
  const audio = HM.audio = makeAudio(renderSong);
  const HANDS = Math.max(1, Math.min(6, (navigator.hardwareConcurrency || 2) - 1));
  const body = (b) => { const p = put(b); ex.body(p, b.length); };
  // Sculpts fighters, one to a helper, whoever is free next.
  HM.sculpt = async (ids, each) => {
    while (team.length < Math.min(HANDS, ids.length)) { const n = team.length; hire(); if (team.length === n) break; }
    const left = ids.slice(); let done = 0;
    const hand = async (i) => { for (let id; (id = left.shift());) { try { await post({ do: 'model', id, files: edits }, body, i); } catch (e) { if (!team.length) return; console.warn(id + ': ' + e.message); } done++; if (each) each(id, done, ids.length); } };
    await Promise.all(Array.from({ length: Math.max(1, team.length) }, (_, i) => hand(i)));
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
  // Fewer pixels before fewer frames: a machine that cannot keep up draws a
  // smaller picture and stretches it.
  let share = Math.min(1, Math.max(0.4, +store.get('share') || 1)), slow = 0, seen = 0;
  const pace = (dt) => {
    // One long frame is a hiccup (a tab waking up); many are a slow machine.
    if (dt > 1500) return;
    dt = Math.min(dt, 100);
    slow += (dt - slow) * 0.04; seen++;
    if (seen > (slow > 40 ? 24 : 90) && slow > 19.5 && share > 0.4) { share = Math.max(0.4, share * Math.max(0.7, Math.min(0.92, Math.sqrt(16.7 / slow)))); store.set('share', share.toFixed(2)); seen = 0; slow = 16; fit(); }
    // Fast for a whole minute: try a little more.
    else if (seen > 3600 && slow < 17.2 && share < 1) { share = Math.min(1, share * 1.12); store.set('share', share.toFixed(2)); seen = 0; fit(); }
  };
  const fit = () => {
    const r = stage.getBoundingClientRect(), d = Math.min(self.devicePixelRatio || 1, 3) * share;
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
    const dt = last ? now - last : 16.7; last = now; pace(dt);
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
  const boot = async () => {
    const show = (k) => { bar.style.transform = `scaleX(${k})`; };
    const wasm = await (HM.embed ? HM.embed('engine') : grab('haymaker.wasm', (k) => show(k * 0.35)));
    note.textContent = 'Sculpting the cast';
    const mod = await WebAssembly.compile(wasm);
    const gl = makeGL(canvas, mem);
    HM.stat = gl.stat;
    ex = (await WebAssembly.instantiate(mod, { env, gl })).exports;
    code = mod;
    try { spare = URL.createObjectURL(new Blob([await (await fetch('worker.js')).text()], { type: 'text/javascript' })); } catch (e) { /* the address alone, then */ }
    fit();
    const o = te.encode(store.get('opts') || '{}'), q = put(o);
    ex.boot(q, o.length);
    if (failed) return;
    // Everybody is sculpted afresh from their recipe. The faces on the first
    // screen come first; the rest follow while it plays.
    const want = HM.cmd({ do: 'stale', first: true });
    const now = want.first, later = want.rest;
    hire();
    const all = HM.sculpt(now.concat(later), (id, n) => { if (n <= now.length) show(0.35 + 0.6 * n / now.length); if (n >= now.length && HM.go) HM.go(); });
    await Promise.race([all, new Promise((r) => { HM.go = r; }), new Promise((r) => setTimeout(r, 12000))]);
    ex.open();
    if (failed) return;
    show(1);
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
  const awake = (e) => {
    // Thumbs at work are no reason to put buttons in the picture. Pause is.
    if (e && e.target.closest && e.target.closest('#touch') && !e.target.closest('.start')) return;
    stage.classList.add('awake'); clearTimeout(nap); nap = setTimeout(() => stage.classList.remove('awake'), matchMedia('(pointer: coarse)').matches ? 6000 : 2200);
  };
  stage.addEventListener('pointerdown', awake);
  stage.addEventListener('pointermove', awake); awake();

  $('#full').addEventListener('click', () => {
    const go = document.fullscreenElement ? document.exitFullscreen() : stage.requestFullscreen && stage.requestFullscreen({ navigationUI: 'hide' });
    if (go && go.then) go.then(() => screen.orientation && screen.orientation.lock && screen.orientation.lock('landscape').catch(() => {})).catch(() => {});
    document.activeElement && document.activeElement.blur();
  });
})();
