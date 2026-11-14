'use strict';
/* ---------- loop, input, boot ---------- */
function tick(dt) {
  const chase = wolf.mode === 'chase';
  const tgt = clamp(pl.x - G.W * (chase ? .56 : .42) + pl.face * 30, 0, WORLD_W - G.W);
  G.cam += (tgt - G.cam) * (1 - Math.exp(-dt * (G.mode === 'unravel' ? 9 : 4.5)));
  if (G.stage < 5) G.rev = Math.min(G.rev, 11380);
  stitchObjs(dt);
  G.shake = Math.max(0, G.shake - dt);
  G.dark += ((G.stage >= 1 && G.stage < 5 ? 1 : 0) - G.dark) * Math.min(1, dt * .7);
  for (let i = G.parts.length - 1; i >= 0; i--) {
    const p = G.parts[i]; p.t += dt;
    if (p.kind === 1) { const tx = wolf.x + wolf.face * 82, ty = wolf.y - 54; p.vx += (tx - p.x) * 9 * dt; p.vy += (ty - p.y) * 9 * dt; p.vx *= .95; p.vy *= .95; if (Math.hypot(tx - p.x, ty - p.y) < 14) p.t = 99; }
    else p.vy += 300 * dt;
    p.x += p.vx * dt; p.y += p.vy * dt; if (p.t > p.life) G.parts.splice(i, 1);
  }
  for (const s of G.snow) { s.y += s.v * dt; s.x += Math.sin(G.t * .7 + s.p) * 9 * dt; if (s.y > FB - 4) { s.y = FT + 4; s.x = Math.random() * 4000; } }
  const pi = panAt(pl.x);
  auMood(pi < 3 ? pi : pi === 3 ? (G.dawn > .5 ? 5 : 3) : pi === 4 ? (G.stage >= 5 ? 5 : 4) : 5);
  auTick(dt, chase, chase ? clamp(1 - (pl.x - wolf.x - 84) / 420, 0, 1) : 0);
}
function frame(ts) {
  const dt = Math.min(.05, (ts - G.last) / 1000 || 0); G.last = ts; G.acc += dt;
  while (G.acc >= 1 / 120) { step(1 / 120); G.acc -= 1 / 120; }
  tick(dt); render(); requestAnimationFrame(frame);
}
function resize() {
  const touch = document.body.classList.contains('touch'), portrait = innerHeight > innerWidth;
  const aw = Math.max(200, document.getElementById('stage').clientWidth), ah = Math.max(200, innerHeight - (touch && portrait ? 132 : 0));
  const W = clamp(H * aw / ah, 420, 1300), cssW = Math.min(aw, ah * W / H), cssH = cssW * H / W;
  VS = Math.max(.5, Math.round(Math.min(cssH * (window.devicePixelRatio || 1) / H, 3) * 100) / 100);
  G.W = W; G.cv.width = Math.round(W * VS); G.cv.height = Math.round(H * VS); G.cv.style.width = cssW + 'px'; G.cv.style.height = cssH + 'px';
  const lin = makeLinen(VS); G.linW = lin.width; G.linen = G.g.createPattern(lin, 'repeat'); chunks.clear();
  G.cam = clamp(G.cam, 0, WORLD_W - G.W);
}
function bindInput() {
  const map = { ArrowLeft: 'left', a: 'left', A: 'left', ArrowRight: 'right', d: 'right', D: 'right', ArrowUp: 'jump', w: 'jump', W: 'jump', ' ': 'jump', ArrowDown: 'down', s: 'down', S: 'down', Shift: 'down' };
  const set = (k, v) => { if (v && k === 'jump' && !G.keys.jump) G.keys.jp = true; G.keys[k] = v; };
  addEventListener('keydown', e => { const k = map[e.key]; if (!k) return; e.preventDefault(); auInit(); if (!e.repeat) set(k, true); });
  addEventListener('keyup', e => { const k = map[e.key]; if (k) { e.preventDefault(); set(k, false); } });
  addEventListener('blur', () => { G.keys = {}; });
  addEventListener('pointerdown', e => { auInit(); if (e.pointerType === 'touch' && !document.body.classList.contains('touch')) { document.body.classList.add('touch'); resize(); } });
  for (const b of document.querySelectorAll('[data-k]')) {
    const k = b.dataset.k, up = e => { e.preventDefault(); set(k, false); b.classList.remove('on'); };
    b.addEventListener('pointerdown', e => { e.preventDefault(); auInit(); set(k, true); b.classList.add('on'); try { b.setPointerCapture(e.pointerId); } catch (x) { } });
    b.addEventListener('pointerup', up); b.addEventListener('pointercancel', up); b.addEventListener('lostpointercapture', up);
    b.addEventListener('contextmenu', e => e.preventDefault());
  }
  addEventListener('resize', resize);
}
function start(data) {
  G.cv = document.getElementById('cloth'); G.g = G.cv.getContext('2d');
  buildWorld(); for (const k of ['sun0', 'thicket']) for (const o of HOLD[k]) o.hold = null; indexChunks();
  G.snow = []; const sr = rng(9); for (let i = 0; i < 70; i++) G.snow.push({ x: sr() * 4000, y: FT + sr() * (FB - FT), v: 22 + sr() * 30, p: sr() * 9, r: 1 + sr() * .8 });
  let sv = data && data.cp !== undefined ? data : null;
  if (!sv) try { sv = JSON.parse(localStorage.getItem(SAVE)); } catch (e) { }
  if (sv && sv.cp > 0 && sv.cp < CPS.length) {
    pl.cp = sv.cp; for (const id of sv.wool || []) if (TUFTS[id] && !TUFTS[id].got) { TUFTS[id].got = true; G.wool++; }
    for (let i = 1; i <= pl.cp; i++) { CPS[i].lit = true; reveal('cp' + i); }
    G.stage = sv.cp === 5 ? 1 : sv.cp === 6 ? 2 : 0;
    if (G.stage === 2) { wolf.mode = 'bay'; wolf.x = 9345; wolf.y = ground(9345); G.unpickX = 9275; }
    if (G.stage) G.dark = 1;
    placeAtCp();
    for (const o of OBJS) if ((o.on || !o.hold) && o.trig < pl.x - 200) { o.on = true; o.n = o.ops.length; }
  }
  G.cam = pl.x - 400; bindInput(); resize();
  if (window.__lamb) window.__lamb(G, pl, wolf, lamb, { step, ground, PLATS, HEDGES, RAVENS, CPS, TUFTS });
  try { if (window.claude && window.claude.hot && window.claude.hot.snapshot) window.claude.hot.snapshot(snapData); } catch (e) { }
  requestAnimationFrame(frame);
}
(function () {
  const hot = window.claude && window.claude.hot;
  if (hot && hot.ready) hot.ready(start); else start((hot && hot.data) || {});
})();
