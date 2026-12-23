// Sound mixing. Samples arrive already rendered by the Rust side; this file
// only plays them, and keeps two music stems locked together.
'use strict';

function makeAudio(renderSong) {
  let ctx = null, sfxBus, musBus, muffle, out;
  const takes = new Map();          // id -> {l, r, rate, buf}
  const songs = new Map();          // name -> {base, battle, back, once} | Promise
  let want = '', now = null, level = [0, 0], mix = [0.8, 0.7], live = 0;

  const start = () => {
    if (ctx) { if (ctx.state === 'suspended') ctx.resume().catch(() => {}); return; }
    const AC = self.AudioContext || self.webkitAudioContext;
    if (!AC) return;
    ctx = new AC({ latencyHint: 'interactive' });
    out = ctx.createDynamicsCompressor();
    out.threshold.value = -9; out.knee.value = 8; out.ratio.value = 6; out.attack.value = 0.003; out.release.value = 0.16;
    out.connect(ctx.destination);
    sfxBus = ctx.createGain(); sfxBus.connect(out);
    muffle = ctx.createBiquadFilter(); muffle.type = 'lowpass'; muffle.frequency.value = 18000; muffle.Q.value = 0.5;
    musBus = ctx.createGain(); muffle.connect(musBus); musBus.connect(out);
    setMix(...mix);
    if (want) play(want, 0.05);
  };
  const setMix = (s, m) => {
    mix = [s, m];
    if (!ctx) return;
    sfxBus.gain.setTargetAtTime(s * s * 1.0, ctx.currentTime, 0.02);
    musBus.gain.setTargetAtTime(m * m * 0.9, ctx.currentTime, 0.05);
  };
  const buffer = (l, r, rate) => {
    const b = ctx.createBuffer(2, Math.max(1, l.length), rate);
    b.copyToChannel(l, 0); b.copyToChannel(r, 1);
    return b;
  };
  const put = (id, l, r, rate) => takes.set(id, { l, r, rate, buf: null });
  const fx = (id, gain, pan, rate) => {
    if (!ctx || ctx.state !== 'running') return;
    const t = takes.get(id);
    if (!t || live > 40) return;
    if (!t.buf) { t.buf = buffer(t.l, t.r, t.rate); t.l = t.r = null; }
    const s = ctx.createBufferSource(), g = ctx.createGain();
    s.buffer = t.buf; s.playbackRate.value = rate; g.gain.value = gain;
    s.connect(g);
    if (pan && ctx.createStereoPanner) { const p = ctx.createStereoPanner(); p.pan.value = pan; g.connect(p); p.connect(sfxBus); } else g.connect(sfxBus);
    live++; s.onended = () => { live--; };
    s.start();
  };
  // Songs render once in the worker and stay for a while.
  const load = (name) => {
    if (songs.has(name)) { const v = songs.get(name); songs.delete(name); songs.set(name, v); return Promise.resolve(v); }
    const p = renderSong(name).then((s) => { songs.set(name, s); trim(); return s; }, () => { songs.delete(name); return null; });
    songs.set(name, p);
    return p;
  };
  const trim = () => { for (const k of songs.keys()) { if (songs.size <= 4) break; if (k !== want && !(songs.get(k) instanceof Promise)) songs.delete(k); } };
  const stop = (n, fade) => {
    if (!n) return;
    const t = ctx.currentTime;
    n.g.gain.cancelScheduledValues(t); n.g.gain.setTargetAtTime(0, t, Math.max(0.01, fade / 3));
    n.src.forEach((s) => { try { s.stop(t + fade * 2 + 0.1); } catch (e) { /* already over */ } });
  };
  const play = (name, fade) => {
    want = name;
    if (!ctx) { if (name) load(name); return; }
    stop(now, fade); now = null;
    if (!name) return;
    load(name).then((s) => {
      if (!s || want !== name || !ctx) return;
      if (!s.a) { s.a = buffer(...s.base, 32000); s.b = s.battle ? buffer(...s.battle, 32000) : null; s.base = s.battle = null; }
      stop(now, 0.1);
      const g = ctx.createGain(), b = ctx.createGain(), at = ctx.currentTime + 0.04, src = [];
      g.connect(muffle); b.connect(g); b.gain.value = level[0];
      for (const [buf, to] of [[s.a, g], [s.b, b]]) {
        if (!buf) continue;
        const n = ctx.createBufferSource(); n.buffer = buf;
        if (!s.once) { n.loop = true; n.loopStart = s.back; n.loopEnd = buf.duration; }
        n.connect(to); n.start(at); src.push(n);
      }
      now = { name, g, b, src };
    });
  };
  const setLevel = (battle, muf) => {
    if (level[0] === battle && level[1] === muf) return;
    level = [battle, muf];
    if (!ctx) return;
    // The band leans in fast and drifts off slowly.
    if (now) now.b.gain.setTargetAtTime(battle, ctx.currentTime, battle > 0.5 ? 0.12 : 0.9);
    muffle.frequency.setTargetAtTime(muf > 0.5 ? 520 : 18000, ctx.currentTime, 0.08);
  };
  const hush = (on) => { if (ctx) (on ? ctx.suspend() : ctx.resume()).catch(() => {}); };
  return { start, put, fx, play, setLevel, setMix, load, hush, forget: (n) => { if (n) songs.delete(n); else songs.clear(); if (now && (!n || now.name === n)) play(want, 0.2); }, get ready() { return !!ctx; }, get song() { return want; } };
}
