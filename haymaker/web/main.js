// Boots the engine and keeps it fed.
'use strict';

const HM = self.HM = { ready: null };
(() => {
  const $ = (s) => document.querySelector(s);
  const canvas = $('#game'), stage = $('#stage'), bar = $('#bar'), note = $('#note');
  const td = new TextDecoder(), te = new TextEncoder();
  let ex, reply = null, failed = false, edits = {}, lost = false;
  const mem = () => ex.memory;
  const S = (p, n) => td.decode(new Uint8Array(ex.memory.buffer, p, n));
  // Games on one address keep out of each other's drawers. The first one's has no name on it.
  const id = document.documentElement.dataset.game, own = !id || id === 'tidebreakers' ? 'haymaker.' : `haymaker.${id}.`;
  // Says whether it was kept: a private window has no room, and a full one none left.
  const store = {
    get(k) { try { return localStorage.getItem(own + k) || ''; } catch (e) { return ''; } },
    set(k, v) { try { localStorage.setItem(own + k, v); return true; } catch (e) { return false; } },
  };
  HM.store = store;

  // The end of the road: nothing in there can be trusted after a panic, so the
  // game stops, says what is left of the story, and offers to begin again. The
  // first thing to go wrong is the one that is told.
  const fail = (e) => {
    if (failed) return;
    failed = true;
    console.error(e);
    try { audio.hush(true); } catch (x) { /* not even a sound */ }
    const text = String(e && e.message || e).replace(/^panic: panicked at ([^\n]*):\n/, '$1: ');
    let kept = false;
    try { kept = !!JSON.parse(store.get('opts') || '{}').run; } catch (x) { /* nothing then */ }
    note.textContent = `Something went wrong. ${text}${kept ? '\n\nYour story is kept up to its last page.' : ''}`;
    const again = (label, f) => { const b = document.createElement('button'); b.type = 'button'; b.textContent = label; b.onclick = () => { f(); location.reload(); }; return b; };
    const row = document.createElement('div'); row.className = 'row';
    row.append(again('Start again', () => {}));
    // What somebody changed in the Workshop may be the reason, every time.
    if (Object.keys(edits).length || HM.saved) row.append(again('Start again without my changes', () => { store.set('edits.old', store.get('edits')); store.set('edits', '{}'); }));
    $('#load').append(row);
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
  HM.edits = () => edits;
  HM.setEdits = (e) => { edits = e; return store.set('edits', JSON.stringify(e)); };
  HM.lose = (e) => store.set('edits.lost', JSON.stringify(e));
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

  // Sound effects, a handful to a helper, before the fight that needs them.
  // Without helpers they are rendered here, whenever there is nothing to do.
  const tune = async () => {
    const names = HM.cmd({ do: 'unheard' }).names, bits = [];
    for (let i = 0; i < names.length; i += 8) bits.push(names.slice(i, i + 8));
    try {
      await Promise.all(bits.map((b, i) => post({ do: 'sfx', names: b, files: edits }, null, i).then((m) => {
        let at = 0;
        for (const [name, n, rate] of m.r.got) {
          const { first } = HM.cmd({ do: 'heard', name, n });
          for (let k = 0; k < n; k++, at++) if (first != null) audio.put(first + k, m.tracks[at][0], m.tracks[at][1], rate);
        }
      })));
    } catch (e) {
      const idle = self.requestIdleCallback || ((f) => setTimeout(() => f({ timeRemaining: () => 6 }), 30));
      const warm = (d) => { let more = 1; while (more && d.timeRemaining() > 4) more = ex.warm(); if (more) idle(warm); };
      idle(warm);
    }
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
    mus_duck: (k) => audio.duck(k),
    pad_rumble: (who, strong, weak, ms) => HM.input.rumble(who, strong, weak, ms),
    keys_ask: (tab, act) => { setTimeout(() => HM.input.ask(tab, act)); },
    page_keep: (k, kn, n, nn) => { if (HM.comic) HM.comic.keep(S(k, kn), S(n, nn), canvas); },
    snd_mix: (s, m) => audio.setMix(s, m),
  };
  // JSON in, JSON out. After a panic there is nobody behind the door.
  const put = (bytes) => { const p = ex.alloc(bytes.length); new Uint8Array(ex.memory.buffer, p, bytes.length).set(bytes); return p; };
  HM.cmd = (o) => {
    if (failed) return { err: 'the game has stopped' };
    const b = te.encode(JSON.stringify(o)); reply = null;
    try { ex.cmd(put(b), b.length); } catch (e) { fail(e); }
    return failed || reply === null ? { err: 'the game has stopped' } : JSON.parse(reply);
  };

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

  const input = HM.input = makeInput(stage, { load: () => store.get('keys'), save: (s) => store.set('keys', s), told: (names, done) => { if (ex) HM.cmd({ do: 'keys', names, done, hands: HM.input.hands() }); } });
  let last = 0;
  const loop = (now) => {
    if (failed) return;
    requestAnimationFrame(loop);
    if (lost || document.hidden || HM.comic && HM.comic.open) { last = now; return; }
    const dt = last ? now - last : 16.7; last = now;
    try {
      const n = ex.players(), [a, b] = input.poll(n);
      ex.input(0, a);
      ex.input(1, b);
      HM.gauge.frame(dt, () => ex.frame(dt, canvas.width, canvas.height));
      if (HM.gauge.show) HM.gauge.tick(dt, `${canvas.width} × ${canvas.height}${ex.share() < 0.995 ? `, drawn at ${Math.round(ex.share() * 100)}%` : ''}`);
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
    if (typeof WebAssembly !== 'object') throw new Error('This browser cannot run it: it has no WebAssembly.');
    const show = (k) => { bar.style.transform = `scaleX(${k})`; };
    const wasm = await (HM.embed ? HM.embed('engine') : grab('haymaker.wasm', (k) => show(k * 0.35)));
    note.textContent = 'Sculpting the cast';
    const mod = await WebAssembly.compile(wasm);
    const gl = makeGL(canvas, mem);
    HM.stat = gl.stat; HM.gauge = gl.gauge;
    ex = (await WebAssembly.instantiate(mod, { env, gl })).exports;
    code = mod;
    try { spare = URL.createObjectURL(new Blob([await (await fetch('worker.js')).text()], { type: 'text/javascript' })); } catch (e) { /* the address alone, then */ }
    fit();
    const o = te.encode(store.get('opts') || '{}'), q = put(o);
    ex.boot(q, o.length);
    if (failed) return;
    // The page is called what the game is called.
    const { game } = HM.cmd({ do: 'game' });
    if (game) document.title = game.replace(/\S+/g, (w) => w[0] + w.slice(1).toLowerCase());
    // Everybody is sculpted afresh from their recipe. The faces on the first
    // screen come first; the rest follow while it plays.
    const want = HM.cmd({ do: 'stale', first: true });
    const now = want.first, later = want.rest;
    hire();
    let tuned = null;
    const all = HM.sculpt(now.concat(later), (id, n) => { if (n <= now.length) show(0.35 + 0.6 * n / now.length); if (n >= now.length) { tuned = tuned || tune(); if (HM.go) HM.go(); } });
    await Promise.race([all, new Promise((r) => { HM.go = r; }), new Promise((r) => setTimeout(r, 12000))]);
    ex.open();
    if (failed) return;
    HM.cmd({ do: 'keys', names: input.names(), hands: input.hands() });
    show(1);
    try { const e = JSON.parse(store.get('edits') || '{}'); if (Object.keys(e).length) HM.saved = e; } catch (e) { /* nothing worth keeping */ }
    $('#load').hidden = true;
    new ResizeObserver(fit).observe(stage);
    const wake = () => audio.start();
    for (const t of ['pointerdown', 'keydown', 'touchend']) addEventListener(t, wake, { passive: true });
    document.addEventListener('visibilitychange', () => { audio.hush(document.hidden); if (document.hidden && !failed) ex.away(); });
    addEventListener('gamepaddisconnected', () => { if (!failed) ex.away(); });
    if (matchMedia('(pointer: coarse)').matches) input.touch(true);
    addEventListener('touchstart', () => input.touch(true), { once: true, passive: true });
    // Phones take the graphics card away from a page that was put aside, and
    // give it back empty. The fight waits while everything on it is made again.
    canvas.addEventListener('webglcontextlost', (e) => { e.preventDefault(); lost = true; note.textContent = 'The graphics card has dropped the picture'; show(0); $('#load').hidden = false; });
    canvas.addEventListener('webglcontextrestored', async () => {
      note.textContent = 'Drawing everybody again';
      try {
        gl.reset(); ex.restored();
        const { first, rest } = HM.cmd({ do: 'stale' });
        await HM.sculpt(first, (id, n) => show(n / first.length));
        ex.refit(); lost = false; $('#load').hidden = true;
        HM.sculpt(rest);
      } catch (e) { fail(e); }
    });
    if (!self.HAYMAKER_KEEP) requestAnimationFrame(loop);
    HM.ex = ex;
    HM.tuned = tuned || tune();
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

  addEventListener('keydown', (e) => { if (e.code === 'Backquote' && HM.gauge && !/INPUT|TEXTAREA|SELECT/.test(e.target.tagName)) HM.gauge.open(); });
  $('#full').addEventListener('click', () => {
    const go = document.fullscreenElement ? document.exitFullscreen() : stage.requestFullscreen && stage.requestFullscreen({ navigationUI: 'hide' });
    if (go && go.then) go.then(() => screen.orientation && screen.orientation.lock && screen.orientation.lock('landscape').catch(() => {})).catch(() => {});
    document.activeElement && document.activeElement.blur();
  });
})();
