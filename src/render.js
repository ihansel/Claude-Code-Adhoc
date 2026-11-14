'use strict';
/* ---------- drawing the frame ---------- */
function panTint(i) { const p = PAN[i]; return p.dawn ? p.tint.map((v, k) => lerp(v, p.dawn[k], G.dawn)) : p.tint; }
function tintAt(x) {
  x = clamp(x, 0, WORLD_W - 1); const i = panAt(x), p = PAN[i], B = 190; let c = panTint(i), o = null, t = 1;
  if (x - p.x0 < B && i > 0) { o = panTint(i - 1); t = .5 + (x - p.x0) / B * .5; } else if (p.x1 - x < B && i < PAN.length - 1) { o = panTint(i + 1); t = .5 + (p.x1 - x) / B * .5; }
  if (o) { t = ease(t); c = c.map((v, k) => lerp(o[k], v, t)); }
  return 'rgb(' + (c[0] | 0) + ',' + (c[1] | 0) + ',' + (c[2] | 0) + ')';
}
function rrect(g, x, y, w, h, r) { g.beginPath(); g.moveTo(x + r, y); g.arcTo(x + w, y, x + w, y + h, r); g.arcTo(x + w, y + h, x, y + h, r); g.arcTo(x, y + h, x, y, r); g.arcTo(x, y, x + w, y, r); g.closePath(); }
const fadeIn = x => clamp((G.rev - x) / 90, 0, 1);
const vis = (x, m) => x > G.cam - (m || 80) && x < G.cam + G.W + (m || 80);
function thread(g, pts, col, w, a) {
  g.lineCap = 'round'; g.lineJoin = 'round'; g.globalAlpha = (a === undefined ? 1 : a) * .35; g.strokeStyle = '#1a1208'; g.lineWidth = w;
  g.beginPath(); pts.forEach((p, i) => i ? g.lineTo(p[0] + .5, p[1] + .8) : g.moveTo(p[0] + .5, p[1] + .8)); g.stroke();
  g.globalAlpha = a === undefined ? 1 : a; g.strokeStyle = col; g.beginPath(); pts.forEach((p, i) => i ? g.lineTo(p[0], p[1]) : g.moveTo(p[0], p[1])); g.stroke(); g.globalAlpha = 1;
}
function drawFray(g, amt) {
  const T = G.t, f = wolf.face, lie = wolf.mode === 'lie', cols = [P.silver, P.sky, '#e0492c', '#5b6390'];
  for (let i = 0; i < 14; i++) {
    const bx = wolf.x + f * (-66 + i * 8), by = wolf.y - (lie ? 50 : 80) - (i > 8 ? 3 : 0), L = (28 + (i * 37) % 52) * amt, pts = [];
    for (let s = 0; s <= 6; s++) pts.push([bx - f * s * L / 6 * (lie ? .5 : 1), by - s * (lie ? 9 : 2.2) * amt + Math.sin(T * (lie ? 3 : 7) + i * 1.7 + s * 1.2) * (1 + s * 1.5)]);
    thread(g, pts, cols[i % 4], 1.15, .9);
  }
}
function render() {
  const g = G.g, cw = G.cv.width, chh = G.cv.height, T = G.t;
  const sh = G.shake > 0 ? G.shake * 14 : 0, cx = Math.round((G.cam + (Math.random() - .5) * sh) * VS), sy = Math.round((Math.random() - .5) * sh * VS);
  g.setTransform(1, 0, 0, 1, 0, 0); g.globalAlpha = 1; g.globalCompositeOperation = 'source-over';
  g.save(); g.translate(-(((cx % G.linW) + G.linW) % G.linW), 0); g.fillStyle = G.linen; g.fillRect(0, 0, cw + G.linW, chh); g.restore();
  const gr = g.createLinearGradient(0, 0, cw, 0); for (let i = 0; i <= 6; i++) gr.addColorStop(i / 6, tintAt(G.cam + G.W * i / 6));
  g.globalCompositeOperation = 'multiply'; g.fillStyle = gr; g.fillRect(0, 0, cw, chh); g.globalCompositeOperation = 'source-over';
  g.setTransform(VS, 0, 0, VS, -cx, sy);
  for (let i = Math.max(0, Math.floor(G.cam / CW)); i <= Math.min(chunkObjs.length - 1, Math.floor((G.cam + G.W) / CW)); i++) g.drawImage(getChunk(i).c, i * CW, 0, CW, H);
  /* things afloat */
  g.save(); g.beginPath(); g.rect(G.cam - 20, FT + 3, G.W + 40, FB - FT - 6); g.clip();
  for (const p of PLATS) {
    if (p.kind === 'bough' || !vis(p.x, 160)) continue; const a = fadeIn(p.x); if (a <= 0) continue;
    const s = p.kind === 'floe' ? sprFloe(p.w) : p.kind === 'ship' ? sprShip() : p.kind === 'coil' ? sprCoil(p.k % 2) : sprSerpHead();
    blit(g, s, p.kind === 'head' ? p.x - 4 : p.x, p.y, false, a);
  }
  g.restore();
  for (let i = 0; i < SEA.length; i++) {
    const s = SEA[i]; if (s[1] < G.cam || s[0] > G.cam + G.W || s[0] > G.rev) continue;
    const wv = sprite('wave' + (i > 1 ? 1 : 0), 232, 22, 4, 13, R => sSea(R, 0, 224, 0, 1, i > 1 ? [P.sky, P.white, P.sky] : [P.white, P.sky, P.white]));
    g.save(); g.beginPath(); g.rect(s[0] + 2, s[2] - 16, Math.min(s[1], G.rev) - s[0] - 4, 60); g.clip();
    for (let r = 0; r < 2; r++) { const off = Math.sin(T * .9 + r * 1.7) * 8 + r * 14; for (let x = Math.floor((G.cam - 30) / 224) * 224; x < G.cam + G.W + 30; x += 224) blit(g, wv, x + off, s[2] - 1 + r * 10 + Math.sin(T * 1.3 + r) * 1.2); }
    g.restore();
  }
  /* the thread that follows the shepherd */
  const tl = G.trail; g.lineCap = 'round'; g.lineJoin = 'round';
  for (let pass = 0; pass < 2; pass++) {
    g.strokeStyle = pass ? P.red : 'rgba(26,18,8,.3)'; g.lineWidth = 1.5; g.beginPath(); let open = false;
    for (let i = 1; i < tl.length; i++) {
      const a = tl[i - 1], b = tl[i]; if (b.x < G.cam - 20 || a.x > G.cam + G.W + 20 || Math.abs(b.x - a.x) + Math.abs(b.y - a.y) > 40 || (b.u && i % 2)) { open = false; continue; }
      const o = pass ? 0 : .7; if (!open) { g.moveTo(a.x + o * .6, a.y - 1.5 + o); open = true; } g.lineTo(b.x + o * .6, b.y - 1.5 + o);
    }
    g.stroke();
  }
  /* creatures */
  for (const s of FLOCK) { if (!vis(s.x)) continue; const a = fadeIn(s.x), hop = G.stage === 6 && s.x > 12000 ? -Math.abs(Math.sin(T * 5 + s.t)) * 7 : 0; if (a > 0) blit(g, sprSheep(0, ((T * 1.1 + s.t) | 0) % 6 === 0 ? 1 : 0, s.v), s.x, s.y + hop, s.face < 0, a); }
  const tf = sprTuft(); for (const t of TUFTS) if (!t.got && vis(t.x) && t.x < G.rev) blit(g, tf, t.x, t.y + Math.sin(T * 2.4 + t.x) * 2.5, false, fadeIn(t.x));
  for (const r of RAVENS) if (vis(r.x) && r.hx < G.rev) blit(g, sprRaven(r.st === 1 ? 0 : ((T * 7 + r.ph) | 0) % 2), r.x, r.y, r.face < 0, fadeIn(r.hx));
  if (wolf.mode !== 'off' && vis(wolf.x, 200)) {
    const m = wolf.mode, pose = m === 'chase' || m === 'arrive' ? 'run' : m === 'lie' || m === 'rest' ? 'lie' : m === 'follow' && wolf.walk ? 'walk' : 'stand';
    blit(g, sprWolf(pose, pose === 'run' || pose === 'walk' ? wolf.f : 0, wolf.mended), wolf.x, wolf.y + 1, wolf.face < 0);
    if (!wolf.mended) drawFray(g, 1 - wolf.mend * .85);
    if (G.stage === 4 && wolf.mend > 0) {
      const pts = [[-40, -26], [-12, -20], [14, -30], [-26, -34], [4, -14], [30, -24], [-52, -22], [44, -34], [-6, -36], [22, -12]], n = Math.ceil(wolf.mend * 10);
      for (let i = 0; i < n; i++) { const x = wolf.x + pts[i][0], y = wolf.y + pts[i][1]; thread(g, [[x - 2.4, y - 2.4], [x + 2.4, y + 2.4]], i % 3 ? P.wool : P.metal, 1.5); thread(g, [[x - 2.4, y + 2.4], [x + 2.4, y - 2.4]], i % 3 ? P.wool : P.metal, 1.5); }
      const q = pts[n - 1], hx = pl.x + pl.face * 11, hy = pl.y - 29;
      thread(g, curve([[hx, hy], [(hx + wolf.x + q[0]) / 2, hy - 22 + Math.sin(T * 5) * 5], [wolf.x + q[0], wolf.y + q[1]]], false, 6), P.wool, 1.3);
    }
    if (G.mendReady && wolf.mend < 1) blit(g, sprite('prompt', 64, 20, 4, 4, R => text(R, '_ HOLD', 0, 0, 10, [P.metal, P.wool])), wolf.x + 62, wolf.y - 108 + Math.sin(T * 4) * 3);
  }
  if (G.sunrise && !G.sunrise.done) { const s = G.sunrise, u = ease(clamp(s.t / 3.4, 0, 1)); blit(g, sprite('sunmove', 150, 150, 75, 75, R => sSun(R, 0, 0, 36)), lerp(s.x, 10870, u), lerp(s.y, 200, u) - Math.sin(u * Math.PI) * 60, false, clamp(s.t * 2, 0, 1)); }
  if (lamb.x < G.rev) blit(g, sprSheep(1, lamb.f), lamb.x, lamb.y + (lamb.st === 'thorn' ? -1 : 0), lamb.face < 0, fadeIn(lamb.x));
  /* shepherd */
  const night = panAt(pl.x) === 3 && G.dawn < .5, lx = pl.x + pl.face * LANTERN[0], ly = pl.y + LANTERN[1];
  if (G.mode === 'play') {
    const pose = !pl.ground ? 'jump' : Math.abs(pl.vx) > 22 ? 'walk' : 'idle', f = pose === 'walk' ? (pl.anim | 0) % 6 : pose === 'idle' ? (T * 1.6 | 0) % 2 : 0;
    const a = pl.under ? .2 : pl.inv > 0 && (T * 14 | 0) % 2 ? .45 : 1;
    blit(g, sprShepherd(pose, f, night ? P.silver : P.ink), pl.x, pl.y + 1, pl.face < 0, a);
    if (pl.um < .995) for (let i = 0; i < 8; i++) if (i / 8 < pl.um) { const an = Math.PI * (1.15 + i * .1); thread(g, [[pl.x + Math.cos(an) * 17, pl.y - 44 + Math.sin(an) * 17], [pl.x + Math.cos(an + .06) * 17, pl.y - 44 + Math.sin(an + .06) * 17]], pl.under ? P.metal : P.sky, 2); }
    g.globalCompositeOperation = 'screen'; const rr = 52 + G.dark * 70 + Math.sin(T * 9) * 2, lg = g.createRadialGradient(lx, ly, 2, lx, ly, rr);
    lg.addColorStop(0, 'rgba(255,214,130,' + (pl.under ? .08 : .2 + G.dark * .3) + ')'); lg.addColorStop(1, 'rgba(255,200,110,0)'); g.fillStyle = lg; g.fillRect(lx - rr, ly - rr, rr * 2, rr * 2); g.globalCompositeOperation = 'source-over';
  } else { const e = tl[tl.length - 1]; if (e) { g.fillStyle = P.red; g.beginPath(); g.arc(e.x, e.y - 1.5, 2.6, 0, TAU); g.fill(); } }
  /* loose ends */
  for (const p of G.parts) {
    const a = clamp(1 - p.t / p.life, 0, 1);
    if (p.kind === 2) { g.fillStyle = 'rgba(26,18,8,.25)'; g.beginPath(); g.arc(p.x + .5, p.y + .8, 1.5, 0, TAU); g.fill(); g.fillStyle = P.white; g.globalAlpha = a; g.beginPath(); g.arc(p.x, p.y, 1.5, 0, TAU); g.fill(); g.globalAlpha = 1; }
    else thread(g, [[p.x, p.y], [p.x - p.vx * .035, p.y - p.vy * .035]], p.col, 1.4, a);
  }
  for (const s of G.snow) {
    const x = G.cam + (((s.x - G.cam) % G.W) + G.W) % G.W, a = clamp(Math.min(x - 1560, 4240 - x) / 160, 0, 1) * .9; if (a <= 0) continue;
    g.fillStyle = 'rgba(30,40,60,.22)'; g.beginPath(); g.arc(x + .5, s.y + .8, s.r, 0, TAU); g.fill(); g.globalAlpha = a; g.fillStyle = P.white; g.beginPath(); g.arc(x, s.y, s.r, 0, TAU); g.fill(); g.globalAlpha = 1;
  }
  /* night, and the edge of the cloth */
  g.setTransform(1, 0, 0, 1, 0, 0);
  const dk = G.dark * clamp((G.cam + G.W / 2 - 6950) / 420, 0, 1) * (1 - G.dawn);
  if (dk > .01) { const px = (lx - G.cam) * VS, py = ly * VS, dg = g.createRadialGradient(px, py, 46 * VS, px, py, 350 * VS); dg.addColorStop(0, 'rgba(6,8,26,0)'); dg.addColorStop(1, 'rgba(6,8,26,' + (.62 * dk) + ')'); g.fillStyle = dg; g.fillRect(0, 0, cw, chh); }
  const vg = g.createRadialGradient(cw / 2, chh / 2, chh * .5, cw / 2, chh / 2, Math.hypot(cw, chh) * .56); vg.addColorStop(0, 'rgba(40,26,10,0)'); vg.addColorStop(1, 'rgba(40,26,10,.3)'); g.fillStyle = vg; g.fillRect(0, 0, cw, chh);
  /* patches sewn on top: lantern lights, and the wool tally */
  g.setTransform(VS, 0, 0, VS, 0, 0);
  const patch = (x, y, w, h) => { g.fillStyle = 'rgba(20,12,4,.28)'; rrect(g, x + 1.5, y + 2.5, w, h, 7); g.fill(); g.fillStyle = '#ece2c8'; rrect(g, x, y, w, h, 7); g.fill(); blit(g, sprite('pe' + w, w + 6, h + 6, 3, 3, R => bPatchEdge(R, w, h, P.red)), x, y); };
  patch(12, 8, 82, 38); for (let i = 0; i < 3; i++) blit(g, sprFlame(i < pl.lights ? 1 : 0), 31 + i * 22, 29 + (i < pl.lights ? Math.sin(T * 6 + i) * .6 : 0));
  if (G.wool > 0) { const gs = Math.ceil(G.wool / 5), w = 38 + gs * 19, x = G.W - 12 - w; patch(x, 8, w, 38); blit(g, sprite('wi', 26, 26, 13, 13, R => { R.fill(ell(0, 0, 9.5, 9.5, 18), P.blue, { gap: 1.4 }); bTuft(R); }), x + 17, 27); blit(g, sprite('tally' + G.wool, gs * 19 + 8, 18, 4, 3, R => bTally(R, G.wool, P.ink)), x + 31, 21); }
}
