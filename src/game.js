'use strict';
/* ---------- the play: a shepherd, a thread, a wolf ---------- */
const H = 540, CW = 400, SAVE = 'hundredth-lamb';
const G = { W: 960, t: 0, cam: 0, mode: 'play', keys: {}, parts: [], trail: [], cpTrail: 0, wool: 0, dawn: 0, dark: 0, shake: 0, stage: 0, rev: 0, unpickX: -1e9, sunrise: null, mendReady: false, acc: 0, last: 0, endT: 0 };
const pl = { x: 250, y: 400, vx: 0, vy: 0, ground: true, plat: null, face: 1, under: false, um: 1, inv: 0, lights: 3, cj: 0, jb: 0, anim: 0, safe: null, cp: 0 };
const wolf = { mode: 'off', x: 0, y: 396, f: 0, ft: 0, mended: false, face: 1, mend: 0, sn: 0 };
const lamb = { st: 'thorn', x: 10598, y: 176, f: 0, face: -1, bt: 2 };

/* --- cloth chunks: finished stitches are kept, new ones are added as they are made --- */
const chunks = new Map(); let chunkObjs = [];
function indexChunks() {
  const n = Math.ceil(WORLD_W / CW); chunkObjs = Array.from({ length: n }, () => []);
  for (const o of OBJS) for (let i = Math.max(0, Math.floor(o.x1 / CW)); i <= Math.min(n - 1, Math.floor(o.x2 / CW)); i++) chunkObjs[i].push(o);
}
const sketchCol = o => (o.pan === 3 || (o.pan === 4 && G.dawn < .5)) ? 'rgba(226,230,246,.3)' : 'rgba(46,66,110,.36)';
function getChunk(i) {
  let c = chunks.get(i);
  if (!c) {
    if (chunks.size > 8) { let far = -1, fd = -1; for (const k of chunks.keys()) { const d = Math.abs(k - i); if (d > fd) { fd = d; far = k; } } chunks.delete(far); }
    const cv = document.createElement('canvas'); cv.width = Math.round(CW * VS); cv.height = Math.round(H * VS);
    c = { c: cv, g: cv.getContext('2d'), dirty: true }; chunks.set(i, c);
  }
  if (c.dirty) {
    const g = c.g; g.setTransform(1, 0, 0, 1, 0, 0); g.clearRect(0, 0, c.c.width, c.c.height); g.setTransform(VS, 0, 0, VS, -i * CW * VS, 0);
    for (const o of chunkObjs[i]) { if (o.n < o.ops.length && !o.hold) drawSketch(g, o.ops, sketchCol(o)); if (o.n >= 1) drawOps(g, o.ops, 0, o.n | 0); }
    c.dirty = false;
  }
  return c;
}
function eachChunk(o, fn) { for (let i = Math.max(0, Math.floor(o.x1 / CW)); i <= Math.floor(o.x2 / CW); i++) { const c = chunks.get(i); if (c) fn(c, i); } }
function reveal(name) { for (const o of HOLD[name] || []) o.on = true; }
function stitchObjs(dt) {
  const rx = pl.x + Math.min(430, G.W * .52); if (rx > G.rev) G.rev = rx;
  const wx = wolf.mended ? -1e9 : G.unpickX;
  for (const o of OBJS) {
    if (!o.on) { if (!o.hold && o.trig < G.rev) o.on = true; else continue; }
    if (o.x2 < wx && o.x1 > 6800) {
      if (o.n > 0) {
        for (let k = 0; k < 5; k++) { const q = o.ops[Math.random() * o.ops.length | 0]; if (Math.abs(q[0] - G.cam - G.W / 2) < G.W) G.parts.push({ x: q[0], y: q[1], vx: 0, vy: -40, t: 0, life: 1.1, col: TH[q[5]].c, kind: 1 }); }
        o.n = 0; eachChunk(o, c => c.dirty = true);
      }
      continue;
    }
    const full = o.ops.length;
    if (o.n < full) {
      const n2 = Math.min(full, o.n + full / (o.dur || (.45 + full / 1400)) * dt), a = o.n | 0, b = n2 | 0;
      if (b > a) eachChunk(o, (c, i) => { if (c.dirty) return; c.g.setTransform(VS, 0, 0, VS, -i * CW * VS, 0); drawOps(c.g, o.ops, a, b); });
      o.n = n2;
    }
  }
}
function unpickObj(name) { for (const o of HOLD[name] || []) { o.on = false; o.hold = name; o.n = 0; eachChunk(o, c => c.dirty = true); burst((o.x1 + o.x2) / 2, 160, P.red, 14); } }

/* --- small helpers --- */
function burst(x, y, col, n) { for (let i = 0; i < n; i++) { const a = Math.random() * TAU, s = 40 + Math.random() * 110; G.parts.push({ x, y, vx: Math.cos(a) * s, vy: Math.sin(a) * s - 40, t: 0, life: .5 + Math.random() * .4, col, kind: 0 }); } }
function save() { try { localStorage.setItem(SAVE, JSON.stringify({ cp: pl.cp, wool: TUFTS.filter(t => t.got).map(t => t.id) })); } catch (e) { } }
function snapData() { return { cp: pl.cp, wool: TUFTS.filter(t => t.got).map(t => t.id) }; }
function placeAtCp() {
  const c = CPS[pl.cp]; pl.x = c.x; pl.y = c.y; pl.vx = pl.vy = 0; pl.ground = true; pl.plat = null; pl.lights = 3; pl.inv = 1.6; pl.under = false; pl.um = 1; pl.safe = { x: c.x, y: c.y };
  if (G.stage === 1) { wolf.mode = 'chase'; wolf.x = c.x - 430; wolf.y = c.y; G.unpickX = wolf.x - 70; }
}
function hurt(dir) {
  if (pl.inv > 0 || G.mode !== 'play') return; pl.lights--; pl.inv = 1.3; G.shake = .28; SFX.hurt(); burst(pl.x, pl.y - 24, P.red, 9);
  if (pl.lights <= 0) { G.mode = 'unravel'; G.unr = 0; pl.under = false; SFX.unravel(); return; }
  if (dir) { pl.vx = dir * 230; pl.vy = -250; pl.ground = false; pl.plat = null; }
}
function fall(wet) {
  if (G.mode !== 'play') return; if (wet) { SFX.splash(); burst(pl.x, pl.y - 6, P.white, 12); }
  pl.inv = 0; hurt(0); if (G.mode !== 'play') return;
  const s = pl.safe || CPS[pl.cp]; pl.vx = pl.vy = 0; pl.ground = true; pl.inv = 1.6;
  if (s.plat) { pl.plat = s.plat; pl.x = s.plat.x; pl.y = s.plat.y; } else { pl.plat = null; pl.x = s.x; pl.y = s.y; }
}

/* --- one step of the world: 1/120 s --- */
function step(h) {
  G.t += h; const k = G.keys, T = G.t;
  for (const p of PLATS) {
    const ox = p.x, oy = p.y;
    if (p.kind === 'floe') { if (p.m === 1) p.y = p.y0 + Math.sin(T * 2 + p.x0) * 5; else if (p.m === 2) p.x = p.x0 + Math.sin(T * 1.1) * 46; }
    else if (p.kind === 'coil') p.y = p.y0 + Math.sin(T * p.sp - p.k * p.ph) * p.amp;
    else if (p.kind === 'head') p.y = p.y0 + Math.sin(T * 1.2) * 14;
    else if (p.kind === 'ship') { const on = pl.plat === p; let v = 0; if (on && p.x < p.x1) v = 85; else if (!on && pl.x < p.x - p.w / 2 - 12 && p.x > p.x0) v = -240; p.x = clamp(p.x + v * h, p.x0, p.x1); p.y = 401 + Math.sin(T * 1.6) * 2.5; }
    p.dx = p.x - ox; p.dy = p.y - oy;
  }
  if (G.mode === 'unravel') {
    G.unr += h; let n = 1 + (G.unr * 14 | 0);
    while (n-- > 0 && G.trail.length > G.cpTrail + 1) G.trail.pop();
    const e = G.trail[G.trail.length - 1]; if (e) { pl.x = e.x; pl.y = e.y; }
    if (G.trail.length <= G.cpTrail + 1 || G.unr > 6) { G.mode = 'play'; placeAtCp(); SFX.bell(); }
    return;
  }
  /* shepherd */
  let ax = (k.right ? 1 : 0) - (k.left ? 1 : 0);
  const wantU = !!k.down && !G.mendReady;
  if (pl.under) { pl.um -= h / 1.45; if (!wantU || pl.um <= 0) { pl.under = false; SFX.rise(); } }
  else { pl.um = Math.min(1, pl.um + h * .6); if (wantU && pl.um > .3) { pl.under = true; SFX.under(); } }
  if (G.mendReady && k.down) ax = 0;
  pl.vx = lerp(pl.vx, ax * (pl.under ? 195 : 172), 1 - Math.exp(-h * (pl.ground ? 16 : 9)));
  if (ax) pl.face = ax;
  pl.cj -= h; pl.jb -= h; pl.inv -= h; if (pl.ground) pl.cj = .1;
  if (k.jp) { pl.jb = .13; k.jp = false; }
  if (pl.jb > 0 && pl.cj > 0 && !pl.under) { pl.vy = -525; pl.ground = false; pl.plat = null; pl.cj = 0; pl.jb = 0; SFX.jump(); }
  if (!k.jump && pl.vy < 0) pl.vy += 1700 * h;
  pl.vy = Math.min(720, pl.vy + 1500 * h);
  let nx = clamp(pl.x + pl.vx * h, 30, WORLD_W - 40);
  const dir = Math.sign(nx - pl.x);
  if (dir) { const pg = ground(nx + dir * 3); if (pg !== null && pl.y - pg > 9) { nx = pl.x; pl.vx = 0; } }
  if (!pl.under) for (const hd of HEDGES) {
    const r = hd.w / 2 + 5; if (pl.y <= hd.y - hd.h + 4) continue;
    if (Math.abs(nx - hd.x) < r) { const s = pl.x < hd.x ? -1 : 1; if (Math.abs(pl.x - hd.x) >= r) { nx = pl.x; pl.vx = 0; } else nx = pl.x + s * 150 * h; hurt(s); }
  }
  pl.x = nx; const py = pl.y;
  if (pl.ground) {
    if (pl.plat) { const p = pl.plat; pl.x += p.dx; pl.y = p.y; if (Math.abs(pl.x - p.x) > p.w / 2 + 4) { pl.ground = false; pl.plat = null; pl.vy = 0; } }
    else { const g2 = ground(pl.x); if (g2 === null || g2 - pl.y > 14) { pl.ground = false; pl.vy = 0; } else { pl.y = g2; pl.vy = 0; } }
  }
  if (!pl.ground) {
    pl.y += pl.vy * h;
    if (pl.vy >= 0) {
      const g2 = ground(pl.x);
      if (g2 !== null && pl.y >= g2 && py <= g2 + 12) { pl.y = g2; pl.ground = true; pl.vy = 0; SFX.land(); }
      else for (const p of PLATS) if (Math.abs(pl.x - p.x) <= p.w / 2 + 3 && py <= p.y + 5 + Math.max(0, p.dy) && pl.y >= p.y) { pl.y = p.y; pl.plat = p; pl.ground = true; pl.vy = 0; SFX.land(); break; }
    }
  }
  if (Math.abs(pl.vx) > 20 && pl.ground) pl.anim += Math.abs(pl.vx) * h / 7.5;
  const wy = waterAt(pl.x);
  if (wy !== null && pl.y > wy + (pl.ground ? 3 : 16)) fall(true); else if (pl.y > 505) fall(false);
  if (pl.ground && G.mode === 'play') {
    if (pl.plat) { if (pl.plat.safe) pl.safe = { plat: pl.plat }; }
    else if (ground(pl.x - 26) !== null && ground(pl.x + 26) !== null && !HEDGES.some(q => Math.abs(q.x - pl.x) < q.w / 2 + 40)) pl.safe = { x: pl.x, y: pl.y };
  }
  const tl = G.trail, lt = tl[tl.length - 1];
  if (!lt || Math.hypot(lt.x - pl.x, lt.y - pl.y) > 5) { tl.push({ x: pl.x, y: pl.y, u: pl.under }); if (tl.length > 3200) { tl.splice(0, 600); G.cpTrail = Math.max(0, G.cpTrail - 600); } }
  /* wool, waymarks, ravens */
  if (!pl.under) for (const t of TUFTS) if (!t.got && Math.abs(t.x - pl.x) < 20 && Math.abs(t.y - (pl.y - 22)) < 30) { t.got = true; G.wool++; SFX.wool(); burst(t.x, t.y, P.metal, 7); }
  CPS.forEach((c, i) => { if (i > pl.cp && pl.x > c.x - 12 && Math.abs(pl.y - c.y) < 60) { pl.cp = i; pl.lights = 3; c.lit = true; reveal('cp' + i); G.cpTrail = G.trail.length; SFX.bell(); burst(c.x, c.y - 70, P.metal, 16); save(); } });
  for (const r of RAVENS) {
    r.cd -= h;
    if (r.st === 0) {
      r.x = r.hx + Math.sin(T * .8 + r.ph) * 90; r.y = r.hy + Math.sin(T * 2.1 + r.ph) * 9; r.face = Math.cos(T * .8 + r.ph) > 0 ? 1 : -1;
      if (!pl.under && r.cd <= 0 && Math.abs(pl.x - r.x) < 175 && pl.y - r.y < 190 && pl.y > r.y) { r.st = 1; r.tx = pl.x + pl.vx * .35; r.ty = pl.y - 24; SFX.caw(); }
    } else {
      const tx = r.st === 1 ? r.tx : r.hx + Math.sin(T * .8 + r.ph) * 90, ty = r.st === 1 ? r.ty : r.hy, d = Math.hypot(tx - r.x, ty - r.y), v = (r.st === 1 ? 310 : 190) * h;
      r.face = tx > r.x ? 1 : -1;
      if (d <= v + 2) { if (r.st === 1) r.st = 2; else { r.st = 0; r.cd = 2.2; } } else { r.x += (tx - r.x) / d * v; r.y += (ty - r.y) / d * v; }
    }
    if (r.st === 1 && !pl.under && Math.hypot(r.x - pl.x, r.y - (pl.y - 24)) < 20) { hurt(r.x < pl.x ? 1 : -1); r.st = 2; }
  }
  script(h);
}

/* --- the wolf and the lamb --- */
function script(h) {
  const T = G.t;
  if (G.stage === 0 && pl.x > 7080) { G.stage = 1; wolf.mode = 'chase'; wolf.x = pl.x - 440; wolf.y = ground(Math.max(6600, wolf.x)) || 396; SFX.howl(); }
  if (wolf.mode === 'chase') {
    const d = pl.x - (wolf.x + 84), v = pl.under ? 96 : d > 330 ? 240 : d < 110 ? 126 : 158;
    wolf.x = Math.min(wolf.x + v * h, 9345); const g2 = ground(wolf.x + 30); if (g2 !== null) wolf.y = lerp(wolf.y, g2, 1 - Math.exp(-h * 12));
    wolf.ft += h * (wolf.x >= 9345 ? 3 : 11); wolf.f = (wolf.ft | 0) % 4; G.unpickX = Math.max(G.unpickX, wolf.x - 70);
    if (d < 0 && pl.x < 9440 && G.mode === 'play') { pl.lights = 1; pl.inv = 0; hurt(0); }
    if (pl.x > 9610) { G.stage = 2; wolf.mode = 'bay'; pl.cj = 0; }
    wolf.sn -= h; if (wolf.sn < 0) { wolf.sn = 3.5 + Math.random() * 3; if (d < 500) SFX.howl(); }
  }
  if (lamb.st === 'thorn') {
    lamb.bt -= h; if (lamb.bt < 0 && Math.abs(pl.x - lamb.x) < 520) { lamb.bt = 2.6 + Math.random() * 2; SFX.bleat(); lamb.f = 1; } if (lamb.bt < 2.2) lamb.f = 0;
    if (G.stage === 2 && Math.hypot(pl.x - lamb.x, pl.y - lamb.y) < 34) {
      lamb.st = 'follow'; G.stage = 3; unpickObj('thicket'); SFX.bleat(); SFX.bell(); reveal('wolfcome');
      wolf.mode = 'arrive'; wolf.x = 9660; wolf.y = ground(9660); setTimeout(SFX.howl, 500);
    }
  } else if (lamb.st === 'follow') {
    const e = G.trail[Math.max(0, G.trail.length - 9)]; if (e) { const ox = lamb.x; lamb.x = lerp(lamb.x, e.x, 1 - Math.exp(-h * 14)); lamb.y = lerp(lamb.y, e.y, 1 - Math.exp(-h * 18)); if (Math.abs(lamb.x - ox) > .15) { lamb.face = lamb.x > ox ? 1 : -1; lamb.f = 1 + ((T * 9 | 0) % 2); } else lamb.f = 0; }
  } else if (lamb.st === 'home') {
    if (lamb.x < 12416) { lamb.x += 95 * h; lamb.face = 1; lamb.f = 1 + ((T * 9 | 0) % 2); } else lamb.f = 0; lamb.y = ground(lamb.x);
  }
  if (wolf.mode === 'arrive') {
    wolf.x += 205 * h; wolf.y = ground(wolf.x); wolf.ft += h * 11; wolf.f = (wolf.ft | 0) % 4; wolf.face = 1;
    if (wolf.x >= 10190) { wolf.mode = 'lie'; G.stage = 4; SFX.whine(); }
  }
  G.mendReady = false;
  if (G.stage === 4) {
    const near = Math.abs(pl.x - (wolf.x + 80)) < 105 && pl.ground && !pl.plat;
    G.mendReady = near;
    if (near && G.keys.down) { const m0 = wolf.mend; wolf.mend = Math.min(1, wolf.mend + h / 2.8); if ((m0 * 9 | 0) !== (wolf.mend * 9 | 0)) SFX.stitch(wolf.mend * 9 | 0); pl.face = wolf.x + 40 > pl.x ? 1 : -1; }
    else wolf.mend = Math.max(0, wolf.mend - h * .12);
    if (wolf.mend >= 1) { G.stage = 5; wolf.mended = true; G.sunrise = { t: 0, x: wolf.x + 86, y: wolf.y - 34 }; reveal('mend'); SFX.bigbell(); burst(wolf.x + 30, wolf.y - 50, P.wool, 26); }
  }
  if (G.sunrise) {
    const s = G.sunrise; s.t += h;
    if (s.t > 3.4 && !s.done) { s.done = true; reveal('dawn'); }
    if (s.t > 1.2) G.dawn = Math.min(1, G.dawn + h / 5);
    if (s.t > 4.2 && wolf.mode === 'lie') wolf.mode = 'follow';
    if (s.t > 9 && G.dawn >= 1) G.sunrise = null;
  }
  if (wolf.mode === 'follow') {
    const tx = G.stage === 6 ? 12170 : pl.x - pl.face * 150, d = tx - wolf.x;
    if (Math.abs(d) > 26) { wolf.x += Math.sign(d) * Math.min(150, Math.abs(d) * 2 + 30) * h; wolf.face = d > 0 ? 1 : -1; wolf.ft += h * 6; wolf.f = (wolf.ft | 0) % 4; wolf.walk = true; }
    else { wolf.walk = false; if (G.stage === 6) { wolf.mode = 'rest'; wolf.face = 1; } }
    const g2 = ground(wolf.x); if (g2 !== null) wolf.y = g2;
  }
  if (G.stage === 5 && pl.x > 12230 && lamb.st === 'follow') { G.stage = 6; reveal('finis'); lamb.st = 'home'; SFX.bigbell(); G.endT = 0; try { localStorage.removeItem(SAVE); } catch (e) { } }
  if (G.stage === 6) G.endT += h;
}
