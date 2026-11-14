'use strict';
/* ---------- figures: shepherd, sheep, raven, wolf ---------- */
let VS = 2;                       // device pixels per cloth unit
const SPR = {};
function sprite(key, w, h, ox, oy, build, sc) {
  let s = SPR[key]; if (s && s.S === VS) return s;
  sc = sc || 1;
  const c = document.createElement('canvas'); c.width = Math.ceil(w * VS); c.height = Math.ceil(h * VS);
  const g = c.getContext('2d'); g.scale(VS, VS); g.translate(ox, oy); g.scale(sc, sc);
  const R = new Rec(hash(key)); build(R); drawOps(g, R.ops, 0, R.ops.length);
  return SPR[key] = { c, ox, oy, w, h, S: VS };
}
function blit(g, s, x, y, flip, alpha) {
  if (alpha !== undefined) g.globalAlpha = alpha;
  if (flip) { g.save(); g.translate(x, y); g.scale(-1, 1); g.drawImage(s.c, -s.ox, -s.oy, s.w, s.h); g.restore(); }
  else g.drawImage(s.c, x - s.ox, y - s.oy, s.w, s.h);
  if (alpha !== undefined) g.globalAlpha = 1;
}
const rot = (pts, cx, cy, a) => { const c = Math.cos(a), s = Math.sin(a); return pts.map(p => [cx + (p[0] - cx) * c - (p[1] - cy) * s, cy + (p[0] - cx) * s + (p[1] - cy) * c]); };

function bShepherd(R, pose, f, ink) {
  const a = pose === 'walk' ? f / 6 * TAU : 0, sw = pose === 'walk' ? Math.sin(a) : 0;
  const b = pose === 'walk' ? -Math.abs(Math.cos(a)) * 1.4 : (pose === 'idle' && f ? -.7 : 0);
  let la = sw * .62, lb = -sw * .62; if (pose === 'jump') { la = .95; lb = -.55; }
  const hy = -17 + b, fl = pose === 'jump' ? 3.2 : sw * 1.5;
  const leg = (hx, ang, col) => {
    const fx = hx + Math.sin(ang) * 17, fy = hy + Math.cos(ang) * 17;
    R.stem([[hx, hy], [(hx + fx) / 2 + Math.sin(ang) * 1.5, (hy + fy) / 2], [fx, fy]], col, 2.5, 4);
    R.st(fx - 1, fy - .6, fx + 4.6, fy - .2, ink, 2.2);
  };
  R.stem([[-3, -32 + b], [-4 - sw * 5, -24 + b]], mix(P.red, '#000000', .22), 2.2, 4);
  leg(-1.5, lb, mix(P.blue, '#000000', .18)); leg(1.5, la, P.blue);
  const tunic = curve([[-5, -35 + b], [5, -35 + b], [7.5, -24 + b], [9 + fl, -13 + b], [0, -11.5 + b], [-9 - fl, -13 + b], [-7, -24 + b]], true, 4);
  R.fill(tunic, P.red, { a: Math.PI / 2 + .12, gap: 1.35, len: 9 }); R.stem(tunic, ink, 1.1, 3.5, true);
  R.stem([[-9 - fl, -13 + b], [0, -11.5 + b], [9 + fl, -13 + b]], P.gold, 1.4, 3);
  R.stem([[-6.5, -25 + b], [7, -25 + b]], P.gold, 1.3, 3);
  R.stem([[-4, -45 + b], [-10 - fl, -43 + b], [-13 - fl, -37 + b]], P.blue, 2.1, 3.5);
  const hood = curve([[-5, -35 + b], [-6, -42 + b], [-2.5, -47 + b], [3, -47 + b], [6, -44 + b], [1.5, -43.5 + b], [-.5, -40 + b], [0, -35.5 + b]], true, 4);
  R.fill(hood, P.blue, { a: .9, gap: 1.3, len: 8 });
  R.fill(ell(2.6, -40 + b, 3.5, 4.1, 12), P.flesh, { a: .2, gap: 1.15, len: 8 });
  R.stem(hood, ink, 1, 3.5, true); R.stem(arc(2.6, -40 + b, 3.9, -1.25, 1.5, 6), ink, .9, 3);
  R.knot(4.3, -41 + b, ink, .75); R.st(5.9, -39.6 + b, 7.1, -39 + b, ink, 1);
  const cx = 11.5, lx = cx + 7, ly = -43 + b;
  R.stem([[cx, -1], [cx, -47 + b]], P.brown, 1.9, 4.5);
  R.stem(curve([[cx, -47 + b], [cx + .5, -53 + b], [cx + 4.5, -56 + b], [cx + 8, -53 + b], [cx + 7, -49 + b]], false, 5), P.brown, 1.9, 3.5);
  R.st(lx, -49 + b, lx, ly - 3.5, ink, .9);
  for (let i = 0; i < 8; i++) { const an = i / 8 * TAU + .2; R.st(lx + Math.cos(an) * 5.4, ly + Math.sin(an) * 5.4, lx + Math.cos(an) * 8.4, ly + Math.sin(an) * 8.4, P.metal, 1.1); }
  R.fill(ell(lx, ly, 3.4, 3.8, 10), P.metal, { gap: 1.2, len: 6 }); R.stem(ell(lx, ly, 3.6, 4, 10), P.gold, .9, 3, true); R.knot(lx, ly, '#fff6cf', 1.3);
  R.stem([[3, -32 + b], [7.5, -27.5 + b], [cx - .5, -29 + b]], P.red, 2.3, 4); R.knot(cx, -29 + b, P.flesh, 1.5);
}
const LANTERN = [18.5, -43];
function sprShepherd(pose, f, ink) { return sprite('sh' + pose + f + ink, 60, 72, 26, 64, R => bShepherd(R, pose, f, ink)); }

function bSheep(R, lamb, f) {
  const ink = P.ink, sw = f === 1 ? 2.2 : f === 2 ? -2.2 : 0, legs = [[-8, sw], [-4, -sw], [5, sw], [9, -sw]];
  for (const l of legs) R.stem([[l[0], -8], [l[0] + l[1], 0]], ink, 1.5, 4);
  const hx = 13.5, hy = -18;
  if (lamb) { R.stem(ell(hx, hy - .5, 7, 7, 16), P.metal, 1.3, 3, true); for (let i = 0; i < 3; i++) { const a = -Math.PI / 2 + (i - 1) * 1.15; R.st(hx + Math.cos(a) * 4.6, hy - .5 + Math.sin(a) * 4.6, hx + Math.cos(a) * 6.6, hy - .5 + Math.sin(a) * 6.6, P.red, 1.1); } }
  R.st(11, -20, 8, -22.5, lamb ? P.wool : ink, 1.8);
  R.fill(ell(hx, hy, 4.4, 3.4, 12, .35), lamb ? P.white : ink, { gap: 1.2, len: 6 });
  if (lamb) R.stem(ell(hx, hy, 4.5, 3.5, 12, .35), P.grey, .8, 3, true);
  R.knot(hx + 1.2, hy - .8, lamb ? ink : P.silver, .65);
  for (let i = 0; i < 46; i++) { const a = R.r() * TAU, d = Math.sqrt(R.r()); R.knot(Math.cos(a) * d * 11.5, -14.5 + Math.sin(a) * d * 7, mix(P.wool, P.buff, R.r() * .24), 2 + R.r() * .7); }
  R.knot(-12.5, -15, P.wool, 1.8);
}
function sprSheep(lamb, f, v) { return sprite('shp' + lamb + f + (v || 0), 46, 40, 22, 34, R => bSheep(R, lamb, f), lamb ? .8 : 1); }

function bRaven(R, f) {
  const d = P.ink, w = mix(P.ink, P.blue, .55);
  for (const t of [[-17, -2], [-17.5, 1], [-16, 3.6]]) R.st(-9, 0, t[0], t[1], d, 1.8);
  const wing = f ? [[-4, 1], [-10, 13], [-3, 9.5], [1, 14], [4.5, 1]] : [[-4, -3], [-10, -16], [-3, -12], [1, -18], [4.5, -3]];
  R.fill(wing, w, { a: f ? 1.2 : -1.2, gap: 1.4, len: 8 }); R.stem(wing, P.grey, .8, 3.5, true);
  const body = curve([[-11, 0], [-4, -4.2], [5, -4.2], [10, -1.5], [5, 3], [-4, 3.2]], true, 4);
  R.fill(body, d, { a: .15, gap: 1.3, len: 9 }); R.stem(body, P.grey, .7, 3.5, true);
  R.knot(9, -3, d, 3); R.st(11.5, -3, 16.5, -1.4, P.gold, 1.5); R.knot(10, -3.7, P.silver, .7);
}
function sprRaven(f) { return sprite('rv' + f, 46, 44, 23, 22, R => bRaven(R, f)); }

/* the wolf: pose run | walk | stand | lie ; mended = sewn whole with wool */
function bWolf(R, pose, f, mended) {
  const lie = pose === 'lie', run = pose === 'run';
  const dy = lie ? 30 : run ? [0, -3, -5, -2][f] : 0;
  const body = P.night, fur = mix(P.night, P.sky, .38), line = P.silver;
  const T = pts => pts.map(p => [p[0], p[1] + dy]);
  const tw = run ? [0, 5, 9, 4][f] : lie ? 18 : 12;
  const tail = curve(T([[-62, -64], [-88, -80 + tw], [-112, -74 + tw * 1.4], [-126, -54 + tw * 1.6], [-106, -60 + tw * 1.4], [-88, -64 + tw], [-66, -50]]), true, 4);
  R.fill(tail, fur, { a: .3, gap: 1.6 }); R.stem(tail, line, 1.2, 4, true);
  const FA = run ? [1.0, .4, -.6, -.1] : pose === 'walk' ? [.35, .1, -.3, -.05] : [0, 0, 0, 0];
  const HA = run ? [-1.0, -.3, .7, .2] : pose === 'walk' ? [-.3, -.05, .35, .1] : [0, 0, 0, 0];
  const leg = (ax, ay, ang, col) => {
    const kx = ax + Math.sin(ang) * 24, ky = ay + Math.cos(ang) * 24, a2 = ang * .35 - .25;
    const px = kx + Math.sin(a2) * 22, py = ky + Math.cos(a2) * 22;
    R.stem([[ax, ay], [kx, ky]], col, 8, 5); R.stem([[kx, ky], [px, py]], col, 5.5, 5); R.st(px - 1, py - 1, px + 6, py - .5, col, 4.5); R.stem([[ax + 3, ay], [kx + 3, ky], [px + 2.5, py]], line, .9, 4);
  };
  const far = mix(body, '#000000', .3);
  if (lie) { R.stem([[14, -10], [50, -5]], far, 7, 5); R.fill(ell(-46, -17, 22, 14, 16), far, { gap: 1.7 }); }
  else { leg(18, -44 + dy, FA[(f + 2) % 4], far); leg(-54, -46 + dy, HA[(f + 2) % 4], far); }
  const torso = curve(T([[-66, -62], [-52, -74], [-24, -78], [8, -84], [30, -82], [44, -70], [40, -52], [26, -40], [0, -34], [-34, -40], [-58, -42], [-70, -52]]), true, 5);
  R.fill(torso, body, { a: .08, gap: 1.7, len: 16, couch: fur, cg: 8 }); R.stem(torso, line, 1.5, 4.5, true);
  if (run || !mended) for (let i = 0; i < 9; i++) { const x = -50 + i * 11; R.st(x, -77 - (i > 4 ? 5 : 0) + dy, x - 6, -84 - (i > 4 ? 5 : 0) + dy, line, 1.1); }
  if (mended) {
    R.run(T([[-58, -66], [-30, -70], [0, -74], [26, -74]]), P.wool, 1.6, 4, 3);
    for (const q of [[-40, -56], [-12, -50], [14, -60], [-26, -62], [4, -44]]) for (let k = 0; k < 4; k++) R.cross(q[0] + (k % 2) * 4.4, q[1] + dy + (k >> 1) * 4.4, 1.7, k % 3 ? P.wool : P.metal, 1.3);
  }
  if (lie) { R.stem([[20, -12], [56, -5]], body, 7.5, 5); R.stem([[22, -15], [58, -8]], line, .9, 4); const h = ell(-44, -16, 21, 13, 16); R.fill(h, body, { gap: 1.7, couch: fur }); R.stem(h, line, 1.2, 4, true); }
  else { leg(26, -46 + dy, FA[f], body); leg(-46, -46 + dy, HA[f], body); }
  const hd = lie ? .32 : 0, H = pts => T(rot(pts, 30, -70, hd));
  for (const e of [[[42, -88], [38, -105], [51, -92]], [[51, -91], [52, -106], [61, -88]]]) { const q = H(e); R.fill(q, fur, { gap: 1.4, a: 1.3 }); R.stem(q, line, 1, 3.5, true); }
  const ja = run ? [.36, .22, .06, .2][f] : lie ? .04 : .1;
  R.stem(H([[56, -56], [78, -53 + ja * 22]]), P.red, 2.4, 4);
  const jaw = H(rot([[48, -58], [62, -56], [84, -52], [88, -48.5], [66, -47], [48, -49]], 50, -56, ja));
  R.fill(jaw, body, { gap: 1.5 }); R.stem(jaw, line, 1.1, 4, true);
  const up = H(curve([[24, -78], [44, -90], [58, -88], [66, -80], [86, -70], [93, -64], [90, -59], [70, -60], [58, -57], [44, -56], [30, -56]], true, 3));
  R.fill(up, body, { a: -.3, gap: 1.6, couch: fur, cg: 9 }); R.stem(up, line, 1.3, 4, true);
  for (let x = 68; x <= 88; x += 5) { const q = H([[x, -60], [x - .6, -56]]); R.st(q[0][0], q[0][1], q[1][0], q[1][1], P.white, 1.4); }
  for (let x = 66; x <= 82; x += 5.3) { const q = H(rot([[x, -55.5], [x + .5, -59]], 50, -56, ja)); R.st(q[0][0], q[0][1], q[1][0], q[1][1], P.white, 1.3); }
  const e = H([[63, -77], [57, -81], [68, -80], [92, -64]]);
  R.knot(e[0][0], e[0][1], mended ? P.metal : '#e0492c', 2.1); R.knot(e[0][0] + .5, e[0][1], P.ink, .8);
  R.st(e[1][0], e[1][1], e[2][0], e[2][1], line, 1.2); R.knot(e[3][0], e[3][1], P.ink, 2);
}
function sprWolf(pose, f, mended) { return sprite('wf' + pose + f + (mended ? 1 : 0), 250, 132, 132, 112, R => bWolf(R, pose, f, mended)); }
