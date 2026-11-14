'use strict';
/* ---------- scenery: each builder lays stitches into a recorder ---------- */
function sTree(R, x, y, h, o) {
  o = o || {}; const ink = o.ink || P.ink, tc = o.trunk || [P.brown, P.gold, P.brown], lf = o.leaf || [P.green, P.sage, P.gold];
  const lean = R.j(h * .12), n = o.n || 5;
  const cl = curve([[x, y], [x + lean * .3 + R.j(3), y - h * .3], [x + lean, y - h * .62], [x + lean * 1.2, y - h * .8]], false, 6);
  for (let k = -1; k <= 1; k++) R.stem(cl.map((p, i) => [p[0] + k * 2.5 * (1 - i / cl.length * .55), p[1]]), tc[k + 1], 1.9, 4.5);
  R.st(x - 3, y - 3, x - 10, y + 1, tc[0], 1.8, 1); R.st(x + 3, y - 3, x + 10, y + 1, tc[2], 1.8, 1);
  for (let i = 0; i < n; i++) {
    const t = .38 + .62 * i / (n - 1), p = cl[Math.round(t * (cl.length - 1))], side = i % 2 ? 1 : -1, L = h * (.44 - .2 * t) + R.j(4), up = h * (.1 + .1 * t);
    let ex = p[0] + side * L, ey = p[1] - up; if (i === n - 1) { ex = p[0] + R.j(4); ey = p[1] - h * .2; }
    const br = curve([p, [p[0] + (ex - p[0]) * .55, p[1] - up * .15], [ex, ey]], false, 6); R.stem(br, tc[i % 3], 1.6, 4);
    const q = br[br.length - 3], base = Math.atan2(ey - q[1], ex - q[0]);
    if (o.bare) {
      for (const d of [-.6, .5]) R.st(ex, ey, ex + Math.cos(base + d) * 9, ey + Math.sin(base + d) * 9, tc[0], 1.3, 1);
      if (o.snow) for (let k = 0; k < 4; k++) { const b = br[2 + k * 3 | 0] || br[br.length - 1]; R.knot(b[0], b[1] - 2.2, P.white, 1.5); }
    } else for (let j = -1; j <= 1; j++) {
      const an = base + j * .75, cx = ex + Math.cos(an) * 7.5, cy = ey + Math.sin(an) * 7.5, lp = ell(cx, cy, 8.5, 3.8, 10, an);
      R.fill(lp, lf[(i + j + 3) % lf.length], { a: an, gap: 1.4, len: 9 }); R.stem(lp, ink, .9, 3.5, true);
    }
  }
}
function sHill(R, x1, x2, y, h, cols) {
  for (let k = 0; k < cols.length; k++) {
    const s = 1 - k * .24, m = (x1 + x2) / 2, w = (x2 - x1) / 2 * s, pts = [];
    for (let i = 0; i <= 28; i++) { const t = i / 28, px = m - w + 2 * w * t, py = y - h * s * Math.pow(Math.sin(Math.PI * t), .8), gy = ground(px); if (gy === null || py < gy - 2) pts.push([px, py]); }
    if (pts.length > 2) R.stem(pts, cols[k], 1.6, 5);
  }
}
/* the ground is a line, as in every old hanging: no earth, only where feet go */
function sGround(R, pts, cols, deco) {
  R.stem(pts, cols[0], 2, 5);
  R.stem(pts.map((p, i) => [p[0], p[1] + 4.6 + Math.sin(p[0] * .05) * .8]), cols[1], 1.4, 5);
  const q = resample(pts, 38);
  for (let i = 1; i < q.length - 1; i++) {
    const p = q[i], x = p[0] + R.j(10), y = p[1], k = R.r();
    if (deco === 'snow') { for (let s = 0; s < 3; s++) R.knot(x + s * 3.4 - 3, y - 1.6 - (s === 1 ? 1.4 : 0), P.white, 1.7); }
    else if (deco === 'sand') { R.knot(x, y + 9, cols[2], 1); R.knot(x + 7, y + 11, cols[1], .9); }
    else if (k < .62) { for (const d of [-.5, 0, .5]) R.st(x, y - 1, x + d * 6, y - 6 - R.r() * 3, cols[2], 1.2); }
    else if (k < .85) { R.st(x, y - 1, x + 1, y - 9, cols[2], 1.1); R.knot(x + 1, y - 10, cols[3] || P.red, 1.5); }
    else R.knot(x, y + 9, P.grey, 1.5);
  }
}
function sChapel(R, x, y, ink) {
  ink = ink || P.ink;
  const nave = [[x + 26, y], [x + 26, y - 50], [x + 116, y - 50], [x + 116, y]];
  R.fill(nave, P.buff, { gap: 1.7, couch: P.terra, cg: 9, len: 16 }); R.stem(nave, ink, 1.4, 4.5, true);
  const roof = [[x + 20, y - 50], [x + 40, y - 82], [x + 106, y - 82], [x + 122, y - 50]];
  R.fill(roof, P.red, { a: .0, gap: 1.6, couch: P.gold, cg: 7 }); R.stem(roof, ink, 1.4, 4.5, true);
  const tw = [[x, y], [x, y - 84], [x + 28, y - 84], [x + 28, y]];
  R.fill(tw, mix(P.buff, P.grey, .35), { a: Math.PI / 2, gap: 1.7, couch: P.brown, cg: 10 }); R.stem(tw, ink, 1.4, 4.5, true);
  const sp = [[x - 3, y - 84], [x + 14, y - 116], [x + 31, y - 84]];
  R.fill(sp, P.blue, { a: 1.1, gap: 1.6 }); R.stem(sp, ink, 1.3, 4.5, true);
  R.st(x + 14, y - 116, x + 14, y - 132, P.gold, 1.8, 1); R.st(x + 8, y - 126, x + 20, y - 126, P.gold, 1.8, 1);
  const arch = (cx, w, h, col) => { const a = [[cx - w, y], [cx - w, y - h]].concat(arc(cx, y - h, w, Math.PI, TAU, 8), [[cx + w, y]]); R.fill(a, col, { a: Math.PI / 2, gap: 1.5 }); R.stem(a, ink, 1.2, 4, true); };
  arch(x + 86, 10, 22, P.blue);
  for (const wx of [x + 46, x + 64]) { const a = [[wx - 4, y - 22], [wx - 4, y - 34]].concat(arc(wx, y - 34, 4, Math.PI, TAU, 6), [[wx + 4, y - 22]]); R.fill(a, P.ink, { gap: 1.4 }); R.stem(a, P.gold, 1, 3.5, true); }
  const b = [[x + 9, y - 58], [x + 9, y - 68]].concat(arc(x + 14, y - 68, 5, Math.PI, TAU, 6), [[x + 19, y - 58]]); R.fill(b, P.ink, { gap: 1.4 }); R.knot(x + 14, y - 62, P.metal, 2);
}
function sFold(R, x1, x2, y) {
  for (let k = 0; k < 3; k++) { const pts = []; for (let x = x1; x <= x2; x += 5.5) pts.push([x, y - 7 - k * 7 + Math.sin((x - x1) / 22 * Math.PI + k * Math.PI) * 1.6]); R.stem(pts, k % 2 ? P.buff : P.brown, 1.6, 4.5); }
  for (let x = x1; x <= x2 + 1; x += 22) R.stem([[x, y + 1], [x + R.j(1), y - 27]], P.brown, 2.4, 4.5);
}
function sSun(R, x, y, r, o) {
  o = o || {}; const c1 = o.c1 || P.metal, c2 = o.c2 || P.red;
  for (let i = 0; i < 16; i++) {
    const a = i / 16 * TAU, L = r * (i % 2 ? 1.5 : 1.85), w = .13;
    const tri = [[x + Math.cos(a - w) * r * 1.08, y + Math.sin(a - w) * r * 1.08], [x + Math.cos(a) * L, y + Math.sin(a) * L], [x + Math.cos(a + w) * r * 1.08, y + Math.sin(a + w) * r * 1.08]];
    R.fill(tri, i % 2 ? c2 : c1, { a: a, gap: 1.3 }); R.stem(tri, o.ink || P.gold, .9, 3.5, true);
  }
  R.fill(ell(x, y, r, r, 26), c1, { a: .6, gap: 1.6, couch: P.gold, cg: 6 });
  R.stem(ell(x, y, r, r, 26), o.ink || P.gold, 1.5, 4, true); R.stem(ell(x, y, r * .62, r * .62, 20), c2, 1.3, 4, true);
  R.stem(ell(x, y, r * .28, r * .28, 12), P.gold, 1.2, 3, true);
}
function sThorn(R, x, y, w, h, cols) {
  cols = cols || [P.brown, mix(P.red, P.brown, .5), P.red];
  const n = Math.max(3, w / 9 | 0);
  for (let i = 0; i < n; i++) {
    const bx = x - w / 2 + (i + .5) * w / n, hh = h * (.7 + R.r() * .3), sway = R.j(w * .25);
    const c = curve([[bx, y], [bx + sway, y - hh * .4], [bx - sway * .6, y - hh * .75], [bx + sway * .5, y - hh]], false, 6);
    R.stem(c, cols[i % 2], 1.7, 4.5);
    for (let k = 2; k < c.length - 1; k += 2) { const p = c[k], d = (k % 4 ? 1 : -1); R.st(p[0], p[1], p[0] + d * 5.5, p[1] - 3.5, cols[i % 2], 1.2); }
    if (R.r() < .6) R.knot(c[c.length - 1][0], c[c.length - 1][1], cols[2], 1.7);
  }
}
/* a tall ringed waymark cross, as stands at Gosforth */
function sCross(R, x, y, ink) {
  ink = ink || P.ink; const st = mix(P.buff, P.grey, .5);
  for (const b of [[14, 0, 6], [10, 6, 6]]) { const q = [[x - b[0], y - b[1]], [x - b[0], y - b[1] - b[2]], [x + b[0], y - b[1] - b[2]], [x + b[0], y - b[1]]]; R.fill(q, st, { gap: 1.6 }); R.stem(q, ink, 1.1, 4, true); }
  const sh = [[x - 4.5, y - 12], [x - 3, y - 62], [x + 3, y - 62], [x + 4.5, y - 12]]; R.fill(sh, st, { a: Math.PI / 2, gap: 1.5 }); R.stem(sh, ink, 1.1, 4, true);
  const zz = []; for (let i = 0; i <= 10; i++) zz.push([x + (i % 2 ? 2 : -2), y - 15 - i * 4.4]); R.stem(zz, P.red, 1, 4);
  R.stem(ell(x, y - 70, 8, 8, 16), ink, 1.6, 3.5, true);
  for (const a of [[x - 3, y - 60, x - 3, y - 82], [x + 3, y - 60, x + 3, y - 82], [x - 11, y - 73, x + 11, y - 73], [x - 11, y - 67, x + 11, y - 67]]) R.st(a[0], a[1], a[2], a[3], ink, 1.3, 1);
  R.fill([[x - 2.5, y - 81], [x + 2.5, y - 81], [x + 2.5, y - 61], [x - 2.5, y - 61]], st, { gap: 1.4 }); R.fill([[x - 10.5, y - 72.5], [x + 10.5, y - 72.5], [x + 10.5, y - 67.5], [x - 10.5, y - 67.5]], st, { gap: 1.4 });
  R.knot(x, y - 70, P.red, 1.6);
}
function sHalo(R, x, y) { R.stem(ell(x, y - 70, 15, 15, 24), P.metal, 1.7, 3.5, true); for (let i = 0; i < 12; i++) { const a = i / 12 * TAU; R.st(x + Math.cos(a) * 18.5, y - 70 + Math.sin(a) * 18.5, x + Math.cos(a) * 24, y - 70 + Math.sin(a) * 24, i % 2 ? P.metal : P.red, 1.3); } }
function sSea(R, x1, x2, y, rows, cols) {
  for (let r = 0; r < rows; r++) for (let x = x1 - (r % 2) * 14; x < x2; x += 28) {
    const a = arc(x + 14, y + r * 12 + 5, 14, Math.PI * 1.08, Math.PI * 1.92, 6).filter(p => p[0] >= x1 - 2 && p[0] <= x2 + 2);
    if (a.length > 1) R.stem(a, cols[(r + (x / 28 | 0)) % cols.length], 1.5, 4.5);
  }
}
function sDivider(R, x, cols) {
  R.stem([[x - 5, 60], [x - 5, 480]], cols[0], 1.6, 5); R.stem([[x + 5, 60], [x + 5, 480]], cols[0], 1.6, 5);
  for (let y = 64, i = 0; y < 476; y += 7, i++) R.st(x - 3.2, y + 5, x + 3.2, y, cols[1 + i % 2], 1.7);
}
function sStars(R, x1, x2, y1, y2, n, cols) { for (let i = 0; i < n; i++) { const x = lerp(x1, x2, R.r()), y = lerp(y1, y2, R.r()); if (R.r() < .5) R.star(x, y, 2.5 + R.r() * 2.5, cols[i % cols.length], 1); else R.knot(x, y, cols[i % cols.length], .9 + R.r() * .5); } }
/* the tree at the middle of the world; boughs are the places to stand */
function sGreatTree(R, x, y, boughs, ink) {
  const tr = curve([[x - 46, y + 2], [x - 26, y - 30], [x - 21, y - 150], [x - 15, y - 300], [x + 15, y - 300], [x + 21, y - 150], [x + 26, y - 30], [x + 46, y + 2]], false, 5);
  R.fill(tr, P.brown, { a: Math.PI / 2, gap: 1.8, len: 18, couch: P.gold, cg: 11 }); R.stem(tr, ink, 1.6, 5);
  for (const s of [-1, 1]) R.stem(curve([[x + s * 30, y - 10], [x + s * 56, y - 2], [x + s * 78, y + 3]], false, 5), P.brown, 2.4, 5);
  for (const b of boughs) {
    const s = b.x > x ? 1 : -1, tx = x + s * 17, ex = b.x + s * b.w / 2, py = b.y, m = (tx + ex) / 2;
    const poly = [[tx, py], [ex, py]].concat(curve([[ex, py + 3], [m, py + 9], [tx, py + 22]], false, 5));
    R.fill(poly, P.brown, { a: 0, gap: 1.7, len: 16 }); R.stem(poly, ink, 1.4, 4.5, true);
    for (let k = 0; k < 5; k++) {
      const lx = lerp(m, ex + s * 8, k / 4), ly = py + 8 + (k % 2) * 7 - (k === 4 ? 10 : 0), an = s > 0 ? .5 + k * .2 : Math.PI - .5 - k * .2;
      const lp = ell(lx + Math.cos(an) * 8, ly + Math.sin(an) * 8, 9, 4, 10, an);
      R.st(lx, ly - 4, lx + Math.cos(an) * 4, ly + Math.sin(an) * 4, P.brown, 1.2);
      R.fill(lp, [P.gold, P.sage, P.metal, P.green, P.terra][k], { a: an, gap: 1.4, len: 9 }); R.stem(lp, ink, .9, 3.5, true);
    }
  }
  for (let i = 0; i < 13; i++) {
    const a = Math.PI + i / 12 * Math.PI, rr = 44 + (i % 3) * 14, cx = x + Math.cos(a) * rr * 1.5, cy = y - 306 + Math.sin(a) * rr * .5 + 16, an = a + R.j(.4);
    R.st(x, y - 296, cx, cy, P.brown, 1.4, 1);
    const lp = ell(cx + Math.cos(an) * 8, cy + Math.sin(an) * 8, 10, 4.4, 10, an); R.fill(lp, [P.metal, P.sage, P.gold, P.green][i % 4], { a: an, gap: 1.4, len: 9 }); R.stem(lp, ink, .9, 3.5, true);
  }
}
function sCloud(R, x, y, w, cols) {
  const n = Math.max(3, w / 22 | 0);
  for (let i = 0; i < n; i++) { const cx = x + i * w / n + w / n / 2, r = w / n / 2 * (1 + (i % 2) * .25); R.stem(arc(cx, y, r, Math.PI, TAU, 7), cols[i % cols.length], 1.5, 4.5); }
  R.stem([[x, y + 3.5], [x + w, y + 3.5]], cols[1 % cols.length], 1.3, 5);
  R.stem(arc(x + w, y - 2, 5.5, -1.2, 2.2, 6), cols[0], 1.3, 3.5); R.stem(arc(x, y - 2, 5.5, 1, 4.4, 6), cols[0], 1.3, 3.5);
}
function sFlight(R, x, y, n, col) {
  for (let i = 0; i < n; i++) { const bx = x + i * 17 + R.j(4), by = y + (i % 2 ? -7 : 5) + R.j(3); R.stem(curve([[bx - 6, by - 3], [bx - 2, by - 5], [bx, by], [bx + 2, by - 5], [bx + 6, by - 3]], false, 3), col, 1.2, 3); }
}
