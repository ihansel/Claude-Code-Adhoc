'use strict';
/* ---------- thread, needle and cloth: every mark in the game is a stitch ---------- */
const TAU = Math.PI * 2;
const clamp = (v, a, b) => v < a ? a : v > b ? b : v;
const lerp = (a, b, t) => a + (b - a) * t;
const ease = t => t * t * (3 - 2 * t);
function rng(a) { return function () { a |= 0; a = a + 0x6D2B79F5 | 0; let t = Math.imul(a ^ a >>> 15, 1 | a); t = t + Math.imul(t ^ t >>> 7, 61 | t) ^ t; return ((t ^ t >>> 14) >>> 0) / 4294967296; }; }
function hash(s) { let h = 2166136261; for (let i = 0; i < s.length; i++) { h ^= s.charCodeAt(i); h = Math.imul(h, 16777619); } return h >>> 0; }

/* wool dyed with madder, weld, woad and walnut */
const P = {
  linen: '#d9ccb0', ink: '#2a2833', red: '#a5402d', terra: '#c1683d', gold: '#c79a35', buff: '#d8b469',
  blue: '#34526f', sky: '#7391a5', sage: '#74824f', green: '#41593f', wool: '#f0e8d2', flesh: '#d8a886',
  night: '#1d2140', silver: '#cdd0d8', metal: '#e6c15c', brown: '#6b4a33', grey: '#8b8a86', white: '#f7f2e4',
  rose: '#c98a7a', ice: '#bfd3da'
};
function rgb(h) { const n = parseInt(h.slice(1), 16); return [n >> 16, n >> 8 & 255, n & 255]; }
function mix(h1, h2, t) { const a = rgb(h1), b = rgb(h2); return '#' + a.map((v, i) => Math.round(lerp(v, b[i], t)).toString(16).padStart(2, '0')).join(''); }
const TH = [], THI = {};
function cid(col) { let i = THI[col]; if (i === undefined) { i = TH.length; THI[col] = i; TH.push({ c: col, hi: mix(col, '#fff6e0', .4), lo: mix(col, '#1a1208', .3) }); } return i; }

/* ---------- geometry helpers ---------- */
function resample(p, step) {
  let L = 0; const d = [0];
  for (let i = 1; i < p.length; i++) { L += Math.hypot(p[i][0] - p[i - 1][0], p[i][1] - p[i - 1][1]); d.push(L); }
  const n = Math.max(1, Math.round(L / step)), out = []; let k = 0;
  for (let i = 0; i <= n; i++) {
    const t = L * i / n; while (k < p.length - 2 && d[k + 1] < t) k++;
    const s = d[k + 1] - d[k] || 1, u = (t - d[k]) / s;
    out.push([lerp(p[k][0], p[k + 1][0], u), lerp(p[k][1], p[k + 1][1], u)]);
  }
  return out;
}
function curve(p, closed, seg) {
  seg = seg || 8; const n = p.length, out = [];
  const g = i => closed ? p[(i % n + n) % n] : p[clamp(i, 0, n - 1)];
  const m = closed ? n : n - 1;
  for (let i = 0; i < m; i++) {
    const a = g(i - 1), b = g(i), c = g(i + 1), d = g(i + 2);
    for (let s = 0; s < seg; s++) {
      const t = s / seg, t2 = t * t, t3 = t2 * t;
      out.push([.5 * (2 * b[0] + (c[0] - a[0]) * t + (2 * a[0] - 5 * b[0] + 4 * c[0] - d[0]) * t2 + (3 * b[0] - a[0] - 3 * c[0] + d[0]) * t3),
      .5 * (2 * b[1] + (c[1] - a[1]) * t + (2 * a[1] - 5 * b[1] + 4 * c[1] - d[1]) * t2 + (3 * b[1] - a[1] - 3 * c[1] + d[1]) * t3)]);
    }
  }
  if (!closed) out.push(p[n - 1]);
  return out;
}
function ell(cx, cy, rx, ry, n, rot) {
  const o = [], c = Math.cos(rot || 0), s = Math.sin(rot || 0); n = n || 20;
  for (let i = 0; i < n; i++) { const a = i / n * TAU, x = Math.cos(a) * rx, y = Math.sin(a) * ry; o.push([cx + x * c - y * s, cy + x * s + y * c]); }
  return o;
}
function arc(cx, cy, r, a0, a1, n) { const o = []; n = n || 12; for (let i = 0; i <= n; i++) { const a = lerp(a0, a1, i / n); o.push([cx + Math.cos(a) * r, cy + Math.sin(a) * r]); } return o; }
function xf(pts, dx, dy, sc, rot) {
  const c = Math.cos(rot || 0), s = Math.sin(rot || 0); sc = sc || 1;
  return pts.map(p => [dx + (p[0] * c - p[1] * s) * sc, dy + (p[0] * s + p[1] * c) * sc]);
}
/* parallel rows across a polygon: the laid threads */
function hatch(poly, ang, gap) {
  const c = Math.cos(-ang), s = Math.sin(-ang), c2 = Math.cos(ang), s2 = Math.sin(ang);
  const q = poly.map(p => [p[0] * c - p[1] * s, p[0] * s + p[1] * c]);
  let y0 = Infinity, y1 = -Infinity; for (const p of q) { if (p[1] < y0) y0 = p[1]; if (p[1] > y1) y1 = p[1]; }
  const segs = [];
  for (let y = y0 + gap * .5; y < y1; y += gap) {
    const xs = [];
    for (let i = 0; i < q.length; i++) {
      const a = q[i], b = q[(i + 1) % q.length];
      if ((a[1] <= y && b[1] > y) || (b[1] <= y && a[1] > y)) xs.push(a[0] + (y - a[1]) / (b[1] - a[1]) * (b[0] - a[0]));
    }
    xs.sort((m, n) => m - n);
    for (let k = 0; k + 1 < xs.length; k += 2) {
      const xa = xs[k], xb = xs[k + 1]; if (xb - xa < .5) continue;
      segs.push([xa * c2 - y * s2, xa * s2 + y * c2, xb * c2 - y * s2, xb * s2 + y * c2]);
    }
  }
  return segs;
}

/* ---------- the recorder: collects stitches in the order a hand would make them ---------- */
class Rec {
  constructor(seed) { this.ops = []; this.r = rng(seed || 1); }
  j(a) { return (this.r() - .5) * 2 * a; }
  st(x1, y1, x2, y2, col, w, out) { this.ops.push([x1, y1, x2, y2, w || 1.5, cid(col), out ? 1 : 0]); return this; }
  /* stem stitch: slightly slanted, overlapping, like rope */
  stem(pts, col, w, len, closed) {
    w = w || 1.5; const q = resample(closed ? pts.concat([pts[0]]) : pts, len || 4.4);
    for (let i = 0; i + 1 < q.length; i++) {
      const a = q[i], b = q[i + 1], dx = b[0] - a[0], dy = b[1] - a[1], l = Math.hypot(dx, dy) || 1;
      const nx = -dy / l * w * .26, ny = dx / l * w * .26, ex = dx / l * w * .45, ey = dy / l * w * .45;
      this.st(a[0] - nx - ex, a[1] - ny - ey, b[0] + nx + ex, b[1] + ny + ey, col, w, 1);
    }
    return this;
  }
  /* running stitch: over, under, over */
  run(pts, col, w, len, gap) {
    len = len || 4; gap = gap || 3; const q = resample(pts, len + gap);
    for (let i = 0; i + 1 < q.length; i++) {
      const a = q[i], b = q[i + 1], t = len / (len + gap);
      this.st(a[0], a[1], lerp(a[0], b[0], t), lerp(a[1], b[1], t), col, w || 1.4, 1);
    }
    return this;
  }
  /* laid and couched work: long threads laid side by side, then tied down across */
  fill(poly, col, o) {
    o = o || {}; const gap = o.gap || 1.5, w = o.w || 1.65, max = o.len || 14, ang = o.a || 0;
    const cols = [col, col, mix(col, '#120c04', .09), mix(col, '#fff4dc', .1)];
    let row = 0;
    for (const s of hatch(poly, ang, gap)) {
      const L = Math.hypot(s[2] - s[0], s[3] - s[1]), n = Math.max(1, Math.round(L / max)), ph = (row++ % 2) * .5;
      let t0 = 0;
      for (let k = 1; k <= n + 1; k++) {
        const t1 = clamp((k - ph) / n, 0, 1); if (t1 - t0 < .02) continue;
        this.st(lerp(s[0], s[2], t0) + this.j(.25), lerp(s[1], s[3], t0) + this.j(.25), lerp(s[0], s[2], t1) + this.j(.25), lerp(s[1], s[3], t1) + this.j(.25), cols[this.r() * 4 | 0], w);
        t0 = t1; if (t1 >= 1) break;
      }
    }
    if (o.couch) {
      const cc = o.couch === true ? mix(col, '#120c04', .28) : o.couch;
      for (const s of hatch(poly, ang + Math.PI / 2, o.cg || 6.5)) {
        const L = Math.hypot(s[2] - s[0], s[3] - s[1]), n = Math.max(1, Math.round(L / 9));
        for (let k = 0; k < n; k++) this.st(lerp(s[0], s[2], k / n), lerp(s[1], s[3], k / n), lerp(s[0], s[2], (k + .8) / n), lerp(s[1], s[3], (k + .8) / n), cc, .85);
      }
    }
    return this;
  }
  shape(poly, col, ink, o) { this.fill(poly, col, o); if (ink) this.stem(poly, ink, (o && o.ow) || 1.3, 4, true); return this; }
  knot(x, y, col, r) { this.ops.push([x, y, x + .01, y + .01, (r || 1.6) * 2, cid(col), 0]); return this; }
  cross(x, y, s, col, w) { this.st(x - s, y - s, x + s, y + s, col, w || 1.3); this.st(x - s, y + s, x + s, y - s, col, w || 1.3); return this; }
  star(x, y, r, col, w) { for (let i = 0; i < 4; i++) { const a = i * Math.PI / 4, k = i % 2 ? .6 : 1; this.st(x - Math.cos(a) * r * k, y - Math.sin(a) * r * k, x + Math.cos(a) * r * k, y + Math.sin(a) * r * k, col, w || 1.1); } return this; }
}

/* draw stitches: a shadow on the cloth, the wool itself, a glint along the twist */
function drawOps(g, ops, a, b) {
  g.lineCap = 'round';
  for (let i = a; i < b; i++) {
    const o = ops[i], t = TH[o[5]], w = o[4];
    g.lineWidth = w; g.strokeStyle = 'rgba(24,16,8,.32)';
    g.beginPath(); g.moveTo(o[0] + .45, o[1] + .7); g.lineTo(o[2] + .45, o[3] + .7); g.stroke();
    g.strokeStyle = t.c; g.beginPath(); g.moveTo(o[0], o[1]); g.lineTo(o[2], o[3]); g.stroke();
    const dx = o[2] - o[0], dy = o[3] - o[1];
    g.lineWidth = w * .34; g.strokeStyle = t.hi; g.globalAlpha = .6;
    g.beginPath(); g.moveTo(o[0] + dx * .2 - .2 * w, o[1] + dy * .2 - .24 * w); g.lineTo(o[0] + dx * .8 - .2 * w, o[1] + dy * .8 - .24 * w); g.stroke();
    g.globalAlpha = 1;
  }
}
/* the pattern transferred to the cloth before any thread is laid */
function drawSketch(g, ops, col) {
  g.lineCap = 'round'; g.lineWidth = .7; g.strokeStyle = col; g.beginPath();
  for (let i = 0; i < ops.length; i++) { const o = ops[i]; if (!o[6]) continue; g.moveTo(o[0], o[1]); g.lineTo(o[2], o[3]); }
  g.stroke();
}

/* plain-weave linen */
function makeLinen(S) {
  const n = 160, c = document.createElement('canvas'); c.width = c.height = Math.round(n * S);
  const g = c.getContext('2d'), k = c.width / n; g.scale(k, k);
  g.fillStyle = P.linen; g.fillRect(0, 0, n, n);
  const r = rng(11), cell = 2, m = n / cell, row = [], colv = [];
  for (let i = 0; i < m; i++) { row.push(r()); colv.push(r()); }
  for (let j = 0; j < m; j++) for (let i = 0; i < m; i++) {
    const over = (i + j) & 1, v = (over ? row[j] : colv[i]) * .5 + r() * .5;
    if (over) { g.fillStyle = 'rgba(255,248,228,' + (.10 + v * .2) + ')'; g.fillRect(i * cell, j * cell + .25, cell, cell - .5); }
    else { g.fillStyle = 'rgba(96,74,40,' + (.05 + v * .13) + ')'; g.fillRect(i * cell + .25, j * cell, cell - .5, cell); }
    g.fillStyle = 'rgba(60,44,20,.16)'; g.fillRect(i * cell + cell - .35, j * cell + cell - .35, .5, .5);
  }
  for (let i = 0; i < 26; i++) { const x = 8 + r() * (n - 30), y = 4 + r() * (n - 8), h = r() < .5; g.fillStyle = 'rgba(255,246,222,.22)'; g.fillRect(x, y, h ? 6 + r() * 10 : 1.2, h ? 1.2 : 6 + r() * 10); }
  return c;
}

/* ---------- stitched capitals ---------- */
const GLY = {
  A: '06 20 46|13 33', B: '00 06|~00 30 41 42 33 03|~03 33 44 45 36 06', C: '~41 30 10 01 05 16 36 45', D: '00 06|~00 20 41 45 26 06',
  E: '40 00 06 46|03 33', F: '40 00 06|03 33', G: '~41 30 10 01 05 16 36 45 43|43 23', H: '00 06|40 46|03 43', I: '10 16|00 20|06 26',
  J: '~30 35 26 16 05', K: '00 06|40 03 46', L: '00 06 46', M: '06 00 23 40 46', N: '06 00 46 40', O: '~10 30 41 45 36 16 05 01 10',
  P: '00 06|~00 30 41 42 33 03', Q: '~10 30 41 45 36 16 05 01 10|34 46', R: '00 06|~00 30 41 42 33 03|23 46', S: '~41 30 10 01 02 13 33 44 45 36 16 05',
  T: '00 40|20 26', U: '~00 04 16 36 44 40', V: '00 26 40', W: '00 16 23 36 40', X: '00 46|40 06', Y: '00 23 40|23 26', Z: '00 40 06 46',
  ':': '02|04', '.': '06', '-': '03 33', '<': '03 43|22 03 24', '>': '03 43|22 43 24', '^': '26 20|02 20 42', '_': '20 26|04 26 44', '+': '20 26|01 41'
};
const GW = { I: 2, ':': 0, '.': 0, '-': 3 };
function textW(str, sz) { const u = sz / 6; let w = 0; for (const ch of str) w += ch === ' ' ? u * 3.4 : ((GW[ch] !== undefined ? GW[ch] : 4) + 1.7) * u; return w - u * 1.7; }
function text(R, str, x, y, sz, cols, w) {
  const u = sz / 6; let cx = x, wi = 0; w = w || Math.max(1.3, sz / 13);
  for (const ch of str) {
    if (ch === ' ') { cx += u * 3.4; wi++; continue; }
    const gl = GLY[ch], col = cols[wi % cols.length];
    if (gl) for (let pl of gl.split('|')) {
      const sm = pl[0] === '~'; if (sm) pl = pl.slice(1);
      let pts = pl.split(' ').map(s => [cx + (+s[0]) * u, y + (+s[1]) * u]);
      if (pts.length === 1) R.knot(pts[0][0], pts[0][1], col, w * .85);
      else { if (sm) pts = curve(pts, false, 5); R.stem(pts, col, w, Math.max(3, u * 1.1)); }
    }
    cx += ((GW[ch] !== undefined ? GW[ch] : 4) + 1.7) * u;
  }
  return cx - x;
}
