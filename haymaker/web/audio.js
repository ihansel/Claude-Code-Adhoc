// Sound mixing. Samples arrive already rendered by the Rust side; this file
// only plays them, and keeps two music stems locked together.
'use strict';

function makeAudio(renderSong) {
  let ctx = null, sfxBus, musBus, muffle, dip, out, under = 0;
  const takes = new Map();          // id -> {l, r, rate, buf}
  const songs = new Map();          // name -> {base, battle, back, once}
  let want = '', now = null, level = [0, 0], mix = [0.8, 0.7], live = 0;

  // A phone call leaves it 'interrupted' and not 'suspended': anything but running is woken.
  const start = () => {
    if (ctx) { if (ctx.state !== 'running' && ctx.state !== 'closed') ctx.resume().catch(() => {}); return; }
    const AC = self.AudioContext || self.webkitAudioContext;
    if (!AC) return;
    ctx = new AC({ latencyHint: 'interactive' });
    out = ctx.createDynamicsCompressor();
    out.threshold.value = -9; out.knee.value = 8; out.ratio.value = 6; out.attack.value = 0.003; out.release.value = 0.16;
    out.connect(ctx.destination);
    sfxBus = ctx.createGain(); sfxBus.connect(out);
    muffle = ctx.createBiquadFilter(); muffle.type = 'lowpass'; muffle.frequency.value = 18000; muffle.Q.value = 0.5;
    musBus = ctx.createGain(); dip = ctx.createGain(); muffle.connect(musBus); musBus.connect(dip); dip.connect(out);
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
  // A blow lands and the band holds its breath: down at once, back in a beat.
  const duck = (k) => {
    if (!ctx || ctx.state !== 'running') return;
    const t = ctx.currentTime, now = dip.gain.value;
    if (t < under && 1 - k > now) return;       // already further down than this
    under = t + 0.10;
    dip.gain.cancelScheduledValues(t);
    dip.gain.setValueAtTime(now, t);
    dip.gain.linearRampToValueAtTime(1 - k, t + 0.006);
    dip.gain.setTargetAtTime(1, t + 0.04 + 0.06 * k, 0.05 + 0.10 * k);
  };
  // Songs are rendered one at a time by the worker, the one wanted now first,
  // then those the story may reach next. A few stay in memory.
  let ahead = [], busy = false;
  const waiting = new Map();        // name -> [callbacks]
  const pump = () => {
    if (busy) return;
    const name = [want, ...waiting.keys(), ...ahead].find((n) => n && !songs.has(n));
    if (!name) return;
    busy = true;
    const stamp = era;
    renderSong(name).catch((e) => { console.warn(`song ${name}: ${e.message}`); return null; }).then((s) => {
      busy = false;
      if (stamp !== era) { pump(); return; }      // edited while it was being rendered
      songs.set(name, s);
      for (const f of waiting.get(name) || []) f(s);
      waiting.delete(name);
      for (const k of songs.keys()) { if (songs.size <= 5) break; if (k !== want && !ahead.includes(k)) songs.delete(k); }
      for (const k of songs.keys()) { if (songs.size <= 7) break; if (k !== want) songs.delete(k); }
      pump();
    });
  };
  let era = 0;
  const load = (name) => new Promise((done) => {
    if (songs.has(name)) { done(songs.get(name)); return; }
    waiting.set(name, [...(waiting.get(name) || []), done]);
    pump();
  });
  const soon = (list) => { ahead = list; pump(); };
  const stop = (n, fade) => {
    if (!n) return;
    const t = ctx.currentTime;
    n.g.gain.cancelScheduledValues(t); n.g.gain.setTargetAtTime(0, t, Math.max(0.01, fade / 3));
    n.src.forEach((s) => { try { s.stop(t + fade * 2 + 0.1); } catch (e) { /* already over */ } });
  };
  const play = (name, fade) => {
    if (want !== name) waiting.delete(want);
    want = name;
    if (!ctx) { pump(); return; }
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
  return { start, put, fx, duck, play, setLevel, setMix, load, soon, hush, forget: (n) => { era++; if (n) songs.delete(n); else songs.clear(); if (want && (!n || want === n)) play(want, 0.2); }, get ready() { return !!ctx; }, get song() { return want; } };
}
