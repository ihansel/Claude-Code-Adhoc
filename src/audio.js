'use strict';
/* ---------- sound: a drone, a plucked lyre, a bell; all made here, nothing loaded ---------- */
const AU = { ctx: null, mood: -1, beat: 0, deg: 3, wseq: 0, wt: 0, n: 0 };
const MOOD = [
  { root: 146.83, sc: [0, 2, 3, 5, 7, 9, 10], bt: .46 }, { root: 164.81, sc: [0, 1, 3, 5, 7, 8, 10], bt: .56 }, { root: 196, sc: [0, 2, 4, 5, 7, 9, 10], bt: .4 },
  { root: 138.59, sc: [0, 1, 3, 6, 7, 8], bt: .25 }, { root: 146.83, sc: [0, 2, 3, 5, 7, 10], bt: .6 }, { root: 146.83, sc: [0, 2, 4, 7, 9], bt: .38 }
];
function auInit() {
  if (AU.ctx) { if (AU.ctx.state === 'suspended') AU.ctx.resume(); return; }
  try {
    const C = window.AudioContext || window.webkitAudioContext, c = new C(); AU.ctx = c;
    AU.master = c.createGain(); AU.master.gain.value = .6;
    const comp = c.createDynamicsCompressor(); AU.master.connect(comp); comp.connect(c.destination);
    const d = c.createDelay(1); d.delayTime.value = .36; const fb = c.createGain(); fb.gain.value = .34;
    const lp = c.createBiquadFilter(); lp.type = 'lowpass'; lp.frequency.value = 1700;
    AU.send = c.createGain(); AU.send.gain.value = .55; AU.send.connect(d); d.connect(lp); lp.connect(fb); fb.connect(d); lp.connect(AU.master);
    AU.dg = c.createGain(); AU.dg.gain.value = 0; AU.df = c.createBiquadFilter(); AU.df.type = 'lowpass'; AU.df.frequency.value = 380;
    AU.df.connect(AU.dg); AU.dg.connect(AU.master); AU.dg.connect(AU.send);
    AU.dr = [0, 1, 2].map(i => { const o = c.createOscillator(); o.type = i === 2 ? 'triangle' : 'sawtooth'; o.detune.value = [-6, 7, 0][i]; o.connect(AU.df); o.start(); return o; });
    AU.dg.gain.linearRampToValueAtTime(.075, c.currentTime + 5);
    const len = c.sampleRate, b = c.createBuffer(1, len, len), ch = b.getChannelData(0); for (let i = 0; i < len; i++) ch[i] = Math.random() * 2 - 1; AU.noise = b;
    auMood(AU.mood < 0 ? 0 : AU.mood, true);
  } catch (e) { AU.ctx = null; }
}
function auMood(m, force) {
  if (m === AU.mood && !force) return; AU.mood = m; if (!AU.ctx) return;
  const r = MOOD[m].root, t = AU.ctx.currentTime;
  [r / 2, r / 2 * 1.498, r / 4].forEach((f, i) => AU.dr[i].frequency.setTargetAtTime(f, t, 1.2));
  AU.df.frequency.setTargetAtTime(m === 3 ? 260 : m === 5 ? 620 : 400, t, 1.5);
}
function auFreq(deg) { const M = MOOD[Math.max(0, AU.mood)], n = M.sc.length, o = Math.floor(deg / n); return M.root * Math.pow(2, (M.sc[((deg % n) + n) % n] + 12 * o) / 12); }
function pluck(f, vol, dec, when) {
  const c = AU.ctx; if (!c) return; const t = c.currentTime + (when || 0), g = c.createGain();
  g.gain.setValueAtTime(0, t); g.gain.linearRampToValueAtTime(vol, t + .005); g.gain.exponentialRampToValueAtTime(.0001, t + (dec || 1.3));
  const o = c.createOscillator(); o.type = 'triangle'; o.frequency.value = f; o.connect(g);
  const o2 = c.createOscillator(), g2 = c.createGain(); o2.frequency.value = f * 2.003; g2.gain.value = .32; o2.connect(g2); g2.connect(g);
  g.connect(AU.master); g.connect(AU.send); o.start(t); o2.start(t); o.stop(t + (dec || 1.3) + .1); o2.stop(t + (dec || 1.3) + .1);
}
function bell(f, vol) {
  const c = AU.ctx; if (!c) return; const t = c.currentTime;
  [[1, 1, 3.8], [2.76, .5, 2], [5.4, .25, 1.1], [.5, .5, 4.5]].forEach(p => {
    const o = c.createOscillator(), g = c.createGain(); o.frequency.value = f * p[0];
    g.gain.setValueAtTime(0, t); g.gain.linearRampToValueAtTime(vol * p[1], t + .008); g.gain.exponentialRampToValueAtTime(.0001, t + p[2]);
    o.connect(g); g.connect(AU.master); g.connect(AU.send); o.start(t); o.stop(t + p[2] + .1);
  });
}
function hiss(vol, dur, f0, f1, type, q) {
  const c = AU.ctx; if (!c) return; const t = c.currentTime, s = c.createBufferSource(); s.buffer = AU.noise; s.loop = true;
  const f = c.createBiquadFilter(); f.type = type || 'bandpass'; f.Q.value = q || 1; f.frequency.setValueAtTime(f0, t); f.frequency.exponentialRampToValueAtTime(f1, t + dur);
  const g = c.createGain(); g.gain.setValueAtTime(0, t); g.gain.linearRampToValueAtTime(vol, t + .012); g.gain.exponentialRampToValueAtTime(.0001, t + dur);
  s.connect(f); f.connect(g); g.connect(AU.master); s.start(t, Math.random() * .5); s.stop(t + dur + .05);
}
function glide(type, f0, f1, f2, dur, vol, vib) {
  const c = AU.ctx; if (!c) return; const t = c.currentTime, o = c.createOscillator(), g = c.createGain(), lp = c.createBiquadFilter();
  o.type = type; o.frequency.setValueAtTime(f0, t); o.frequency.exponentialRampToValueAtTime(f1, t + dur * .4); o.frequency.exponentialRampToValueAtTime(f2, t + dur);
  if (vib) { const l = c.createOscillator(), lg = c.createGain(); l.frequency.value = 5.5; lg.gain.value = vib; l.connect(lg); lg.connect(o.frequency); l.start(t); l.stop(t + dur); }
  lp.type = 'lowpass'; lp.frequency.value = 1400; g.gain.setValueAtTime(0, t); g.gain.linearRampToValueAtTime(vol, t + dur * .2); g.gain.linearRampToValueAtTime(0, t + dur);
  o.connect(lp); lp.connect(g); g.connect(AU.master); g.connect(AU.send); o.start(t); o.stop(t + dur + .05);
}
const SFX = {
  jump() { pluck(auFreq(9), .06, .25); },
  land() { hiss(.16, .09, 240, 90, 'lowpass'); },
  wool() { const c = AU.ctx; if (!c) return; if (c.currentTime - AU.wt > 2.6) AU.wseq = 0; AU.wt = c.currentTime; const d = [4, 5, 7, 8, 9, 11, 12, 14][AU.wseq++ % 8]; pluck(auFreq(d), .22, 1.4); pluck(auFreq(d + 7), .07, .9, .09); },
  hurt() { hiss(.3, .28, 2600, 500, 'bandpass', 2); pluck(auFreq(0) * .5, .22, .7); pluck(auFreq(0) * .53, .18, .7); },
  under() { hiss(.12, .3, 1800, 300, 'bandpass', 1.5); },
  rise() { hiss(.1, .22, 400, 1700, 'bandpass', 1.5); },
  caw() { glide('sawtooth', 620, 520, 400, .16, .09); setTimeout(() => glide('sawtooth', 600, 500, 380, .16, .08), 190); },
  howl() { glide('triangle', 196, 330, 233, 2.2, .2, 9); },
  whine() { glide('sine', 520, 600, 380, .8, .06, 12); },
  bell() { bell(auFreq(7), .2); },
  bigbell() { bell(MOOD[5].root, .32); setTimeout(() => bell(MOOD[5].root * 1.5, .22), 900); setTimeout(() => bell(MOOD[5].root * 2, .2), 1800); },
  splash() { hiss(.3, .45, 900, 200, 'lowpass'); },
  thump(v) { const c = AU.ctx; if (!c) return; const t = c.currentTime, o = c.createOscillator(), g = c.createGain(); o.frequency.setValueAtTime(82, t); o.frequency.exponentialRampToValueAtTime(40, t + .16); g.gain.setValueAtTime(v, t); g.gain.exponentialRampToValueAtTime(.0001, t + .22); o.connect(g); g.connect(AU.master); o.start(t); o.stop(t + .25); },
  unravel() { for (let i = 0; i < 9; i++) pluck(auFreq(12 - i), .1, .4, i * .07); },
  stitch(i) { pluck(auFreq(2 + i), .16, 1.2); },
  bleat() { glide('sawtooth', 520, 560, 470, .32, .05, 26); }
};
/* the lyre wanders through the mode; the hunt has a heartbeat */
function auTick(dt, chase, near) {
  if (!AU.ctx) return; const M = MOOD[Math.max(0, AU.mood)];
  AU.beat -= dt; if (AU.beat > 0) return; AU.beat += M.bt; AU.n++;
  if (chase) { if (AU.n % 2 === 0) SFX.thump(.25 + near * .35); else if (near > .5) SFX.thump(.2); }
  const r = Math.random();
  if (AU.n % 8 === 0) pluck(auFreq(0) * .5, .13, 2.2);
  if (r < (chase ? .5 : .42)) { AU.deg = clamp(AU.deg + [-2, -1, -1, 1, 1, 2, 3][Math.random() * 7 | 0], 0, 11); pluck(auFreq(AU.deg), .08 + Math.random() * .05, 1.6); }
}
