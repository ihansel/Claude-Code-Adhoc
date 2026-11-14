'use strict';
/* ---------- moving things and border creatures ---------- */
function bShip(R) {
  const ink = P.ink;
  R.stem([[0, 0], [0, -114]], P.brown, 2.8, 5);
  R.st(0, -112, -74, -10, ink, .8, 1); R.st(0, -112, 74, -10, ink, .8, 1);
  for (let i = 0; i < 6; i++) {
    const x0 = -42 + i * 14, band = [[x0, -104], [x0 + 14, -104], [x0 + 14 + (i > 2 ? 1.5 : -1.5), -46], [x0 + (i > 2 ? 1.5 : -1.5), -46]];
    R.fill(band, i % 2 ? P.buff : P.red, { a: Math.PI / 2, gap: 1.6, len: 14 });
  }
  R.stem([[-42, -104], [42, -104], [43.5, -46], [-43.5, -46]], ink, 1.3, 4.5, true);
  R.fill([[-4, -96], [4, -96], [4, -54], [-4, -54]], P.metal, { a: Math.PI / 2, gap: 1.4 }); R.fill([[-17, -86], [17, -86], [17, -78], [-17, -78]], P.metal, { gap: 1.4 });
  R.stem([[-48, -105], [48, -105]], P.brown, 2.3, 5);
  const hull = curve([[-92, -44], [-84, -18], [-64, 0], [0, 3], [64, 0], [84, -18], [92, -44], [86, -18], [62, 17], [0, 24], [-62, 17], [-86, -18]], true, 5);
  R.fill(hull, P.terra, { a: 0, gap: 1.7, len: 18, couch: P.brown, cg: 9 }); R.stem(hull, ink, 1.6, 5, true);
  R.stem(curve([[-80, -8], [-58, 9], [0, 13], [58, 9], [80, -8]], false, 6), P.gold, 1.3, 5);
  for (let i = -2; i <= 2; i++) { const c = [P.red, P.blue, P.gold][(i + 2) % 3]; R.fill(ell(i * 24, 9, 6.5, 6.5, 14), c, { gap: 1.4 }); R.stem(ell(i * 24, 9, 6.5, 6.5, 14), ink, 1, 3.5, true); R.knot(i * 24, 9, P.metal, 1.5); }
  R.stem(curve([[92, -44], [95, -56], [104, -60], [110, -53], [105, -48]], false, 5), ink, 2, 4); R.knot(106, -53, P.red, 1.4); R.st(110, -53, 117, -51, P.red, 1.2);
  R.stem(curve([[-92, -44], [-95, -56], [-103, -58], [-106, -51], [-101, -48]], false, 5), ink, 2, 4);
}
function sprShip() { return sprite('ship', 240, 156, 120, 126, bShip); }
function bCoil(R, v) {
  const out = curve([[-30, 104], [-30, 62], [-28, 26], [-17, 6], [0, 0], [17, 6], [28, 26], [30, 62], [30, 104]], false, 5);
  const inn = curve([[12, 104], [12, 62], [11, 36], [6, 24], [0, 21], [-6, 24], [-11, 36], [-12, 62], [-12, 104]], false, 5);
  const poly = out.concat(inn);
  R.fill(poly, v ? P.sage : P.green, { a: 0, gap: 1.6, len: 10, couch: P.gold, cg: 6 });
  R.stem(out, P.ink, 1.5, 4.5); R.stem(inn, P.gold, 1.4, 4.5);
  for (let i = 0; i < 7; i++) { const a = Math.PI * (1.12 + i * .127), x = Math.cos(a) * 21, y = 24 + Math.sin(a) * 19; R.st(x - 3, y - 2, x, y + 2, P.metal, 1.2); R.st(x, y + 2, x + 3, y - 2, P.metal, 1.2); }
}
function sprCoil(v) { return sprite('coil' + v, 72, 118, 36, 8, R => bCoil(R, v)); }
function bSerpHead(R) {
  const h = curve([[-24, 12], [-18, 2], [0, 0], [24, 1], [42, 10], [42, 19], [22, 23], [2, 26], [-10, 40], [-10, 122], [-32, 122], [-32, 40]], true, 4);
  R.fill(h, P.green, { a: .2, gap: 1.6, len: 12, couch: P.gold, cg: 7 }); R.stem(h, P.ink, 1.6, 4.5, true);
  R.stem([[12, 19], [40, 16]], P.ink, 1.3, 4); R.st(42, 15, 52, 12, P.red, 1.4); R.st(42, 15, 52, 19, P.red, 1.4);
  R.knot(20, 9, P.metal, 3); R.knot(20.6, 9, P.ink, 1.2);
  for (let i = 0; i < 4; i++) R.st(-30 - (i % 2), 44 + i * 10, -38, 40 + i * 10, P.red, 1.6);
}
function sprSerpHead() { return sprite('shead', 100, 136, 42, 8, bSerpHead); }
function bFloe(R, w) {
  const p = [[-w / 2, 1.5], [-w / 2 + 5, 0], [w / 2 - 5, 0], [w / 2, 1.5], [w / 2 - 5, 10], [0, 13], [-w / 2 + 7, 10]];
  R.fill(p, P.ice, { gap: 1.6, len: 12 }); R.stem(p, P.sky, 1.2, 4.5, true);
  R.st(-w / 2 + 8, 2.2, w / 2 - 12, 2.2, P.white, 1.3); R.st(-w / 4, 6, w / 5, 6, P.white, 1.1);
}
function sprFloe(w) { return sprite('floe' + w, w + 12, 24, w / 2 + 6, 5, R => bFloe(R, w)); }
function bTuft(R) { R.star(0, 0, 8.5, P.metal, 1); for (let i = 0; i < 7; i++) { const a = i / 7 * TAU; R.knot(Math.cos(a) * 3.4 * (i ? 1 : 0), Math.sin(a) * 2.8 * (i ? 1 : 0), mix(P.white, P.buff, R.r() * .15), 2.2); } R.st(4, -3, 7.5, -6.5, P.wool, 1.1); }
function sprTuft() { return sprite('tuft', 22, 22, 11, 11, bTuft); }
function bFlame(R, on) {
  const f = curve([[0, -12], [4, -4], [5, 2], [0, 7], [-5, 2], [-4, -4]], true, 4);
  if (on) { R.fill(f, P.metal, { a: Math.PI / 2, gap: 1.3, len: 8 }); R.stem(f, P.red, 1.1, 3.5, true); R.st(0, -3, 0, 4, '#fff6cf', 1.6); }
  else R.run(f.concat([f[0]]), P.grey, 1, 2.6, 2.4);
}
function sprFlame(on) { return sprite('fl' + on, 18, 28, 9, 16, R => bFlame(R, on)); }
function bPatchEdge(R, w, h, col) {
  const r = 7, pts = [].concat(arc(r, r, r, Math.PI, Math.PI * 1.5, 4), arc(w - r, r, r, Math.PI * 1.5, TAU, 4), arc(w - r, h - r, r, 0, Math.PI / 2, 4), arc(r, h - r, r, Math.PI / 2, Math.PI, 4));
  const q = resample(pts.concat([pts[0]]), 5.2), cx = w / 2, cy = h / 2;
  for (let i = 0; i < q.length - 1; i++) { const p = q[i], dx = clamp(p[0], r, w - r) - p[0], dy = clamp(p[1], r, h - r) - p[1], l = Math.hypot(dx, dy) || 1; R.st(p[0], p[1], p[0] + dx / l * 4.2, p[1] + dy / l * 4.2, col, 1.1); }
  R.stem(pts, col, 1.3, 4.5, true);
}
function bTally(R, n, col) { for (let i = 0; i < n; i++) { const g = i / 5 | 0, k = i % 5, x = g * 19; if (k < 4) R.st(x + k * 3.6, 0, x + k * 3.6 + R.j(.5), 11, col, 1.4); else R.st(x - 2.5, 9, x + 13.5, 2, P.red, 1.4); } }

/* small creatures and signs for the borders */
function bMotif(R, kind, x, y, c, ink) {
  const c0 = c[0], c1 = c[1];
  if (kind === 'bird') {
    for (const t of [[-15, -3], [-16, 1], [-14, 4]]) R.st(x - 7, y, x + t[0], y + t[1], c1, 1.5);
    const b = ell(x, y, 9, 5.2, 12, -.2); R.fill(b, c0, { gap: 1.4, len: 8 }); R.stem(b, ink, .9, 3.5, true);
    R.stem(arc(x - 1, y - 1, 5, .2, 2.4, 5), c1, 1.3, 3); R.knot(x + 9, y - 6, c0, 3); R.st(x + 11.5, y - 6, x + 15.5, y - 5, c1, 1.3); R.knot(x + 9.6, y - 6.6, ink, .6);
    R.st(x - 1, y + 5, x - 2, y + 11, ink, 1); R.st(x + 3, y + 5, x + 3, y + 11, ink, 1);
  } else if (kind === 'beast') {
    R.stem(curve([[x - 11, y - 3], [x - 17, y - 10], [x - 10, y - 15], [x - 6, y - 11]], false, 5), c1, 1.5, 3.5);
    for (const lx of [-8, -4, 5, 9]) R.st(x + lx, y + 3, x + lx + (lx % 2 ? 1 : -1), y + 12, c0, 1.8);
    const b = ell(x, y - 1, 12, 5.8, 14); R.fill(b, c0, { gap: 1.4, len: 9 }); R.stem(b, ink, .9, 3.5, true);
    const h = ell(x + 13, y - 7, 5, 4, 10, -.3); R.fill(h, c0, { gap: 1.3 }); R.stem(h, ink, .9, 3, true);
    R.st(x + 11, y - 10, x + 10, y - 14, c1, 1.4); R.st(x + 14, y - 10.5, x + 15, y - 14, c1, 1.4); R.knot(x + 14.5, y - 7.5, ink, .6);
  } else if (kind === 'cross') {
    for (let i = 0; i < 4; i++) { const a = i * Math.PI / 2, q = xf([[2, -1.6], [12, -5.5], [12, 5.5], [2, 1.6]], x, y, 1, a); R.fill(q, c0, { a: a, gap: 1.35 }); R.stem(q, ink, .9, 3.5, true); }
    R.knot(x, y, c1, 2.3);
  } else if (kind === 'knot') {
    for (let i = 0; i < 3; i++) { const a = i / 3 * TAU - Math.PI / 2; R.stem(ell(x + Math.cos(a) * 5, y + Math.sin(a) * 5, 9.5, 5, 14, a), i % 2 ? c1 : c0, 1.5, 3.5, true); }
    R.stem(ell(x, y, 6.5, 6.5, 12), c1, 1.1, 3, true);
  } else if (kind === 'fish') {
    const t = [[x - 10, y], [x - 17, y - 6], [x - 16, y + 6]]; R.fill(t, c1, { gap: 1.4 }); R.stem(t, ink, .9, 3.5, true);
    const b = ell(x, y, 12, 5.2, 14); R.fill(b, c0, { gap: 1.4, len: 9 }); R.stem(b, ink, .9, 3.5, true);
    R.knot(x + 7.5, y - 1, ink, .7); for (const sx of [-4, 1]) R.stem(arc(x + sx, y, 3.4, -1, 1, 4), c1, 1, 3);
  } else if (kind === 'leaf') {
    const st = curve([[x - 14, y + 8], [x - 4, y + 2], [x + 4, y - 3], [x + 14, y - 9]], false, 5); R.stem(st, c1, 1.3, 4);
    for (let i = 1; i < 5; i++) { const p = st[i * 3], s = i % 2 ? 1 : -1; for (let k = 0; k < 3; k++) R.st(p[0], p[1], p[0] + 3 + k * 1.6, p[1] + s * (7 - k * 1.5), c0, 1.4); }
  } else if (kind === 'star') {
    R.star(x, y, 10, c0, 1.5); R.star(x, y, 5, c1, 1.2); for (let i = 0; i < 4; i++) { const a = i * Math.PI / 2; R.knot(x + Math.cos(a) * 12, y + Math.sin(a) * 12, c1, 1.2); }
  } else if (kind === 'lamb') {
    for (const lx of [-6, -2, 4, 7]) R.st(x + lx, y + 3, x + lx, y + 10, ink, 1.2);
    for (let i = 0; i < 16; i++) { const a = R.r() * TAU, d = Math.sqrt(R.r()); R.knot(x + Math.cos(a) * d * 8.5, y - 1 + Math.sin(a) * d * 5, P.wool, 1.9); }
    R.fill(ell(x + 10, y - 5, 3.4, 2.8, 8, .3), ink, { gap: 1.2 });
  } else if (kind === 'ship') {
    R.stem(curve([[x - 15, y - 2], [x - 10, y + 7], [x + 10, y + 7], [x + 15, y - 2]], false, 5), c0, 1.8, 3.5); R.st(x, y + 6, x, y - 12, ink, 1.2, 1);
    const s = [[x - 8, y - 10], [x + 8, y - 10], [x + 7, y]], s2 = s.concat([[x - 7, y]]); R.fill(s2, c1, { a: Math.PI / 2, gap: 1.5 }); R.stem(s2, ink, .8, 3.5, true);
  }
}
