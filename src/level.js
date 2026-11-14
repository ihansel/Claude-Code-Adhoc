'use strict';
/* ---------- the hanging: six panels, read left to right ---------- */
const WORLD_W = 12800, FT = 54, FB = 486;
const PAN = [
  { x0: 0, x1: 1600, tint: [255, 255, 255], ink: P.ink, g: [P.green, P.buff, P.sage, P.red], deco: 'grass', bm: ['bird', 'cross', 'leaf', 'beast'], bc: [[P.red, P.gold], [P.blue, P.gold], [P.green, P.red], [P.gold, P.blue]] },
  { x0: 1600, x1: 4200, tint: [198, 212, 222], ink: P.ink, g: [P.white, P.sky, P.blue], deco: 'snow', bm: ['bird', 'star', 'knot', 'beast'], bc: [[P.ink, P.gold], [P.white, P.blue], [P.blue, P.white], [P.blue, P.silver]] },
  { x0: 4200, x1: 6800, tint: [142, 180, 186], ink: P.ink, g: [P.buff, P.terra, P.brown], deco: 'sand', bm: ['fish', 'knot', 'ship', 'cross'], bc: [[P.blue, P.gold], [P.white, P.blue], [P.red, P.buff], [P.gold, P.red]] },
  { x0: 6800, x1: 9600, tint: [62, 66, 108], dawn: [226, 198, 190], ink: P.silver, g: [P.silver, P.sky, P.sky, P.rose], deco: 'night', bm: ['beast', 'star', 'knot', 'star'], bc: [[P.sky, P.silver], [P.silver, P.metal], [P.rose, P.silver], [P.metal, P.silver]] },
  { x0: 9600, x1: 11400, tint: [124, 114, 152], dawn: [246, 212, 182], ink: P.ink, g: [P.gold, P.green, P.sage, P.metal], deco: 'grass', bm: ['leaf', 'cross', 'bird', 'knot'], bc: [[P.gold, P.green], [P.metal, P.red], [P.wool, P.gold], [P.gold, P.red]] },
  { x0: 11400, x1: 12800, tint: [255, 246, 220], ink: P.ink, g: [P.green, P.gold, P.sage, P.red], deco: 'grass', bm: ['lamb', 'cross', 'bird', 'leaf'], bc: [[P.wool, P.gold], [P.red, P.gold], [P.blue, P.gold], [P.green, P.red]] }
];
const panAt = x => { for (let i = 0; i < PAN.length; i++) if (x < PAN[i].x1) return i; return PAN.length - 1; };
const TERR = [
  [[0, 400], [300, 402], [600, 398], [860, 400], [1060, 398], [1094, 398], [1098, 366], [1250, 364], [1262, 364], [1266, 398], [1376, 400]],
  [[1440, 400], [1600, 398], [1800, 392], [2000, 396], [2004, 366], [2200, 360], [2400, 356], [2600, 372], [2800, 380], [3000, 392], [3090, 396]],
  [[3700, 396], [3900, 388], [4200, 392], [4380, 398], [4440, 400]],
  [[5900, 394], [5960, 380], [6040, 380], [6100, 394]],
  [[6580, 400], [6640, 392], [6800, 396], [7000, 394], [7300, 398], [7392, 398], [7396, 368], [7600, 366], [7700, 380], [7800, 384]],
  [[7870, 384], [8100, 390], [8192, 390], [8196, 360], [8298, 358], [8302, 330], [8480, 328], [8600, 360], [8700, 372]],
  [[8780, 372], [9000, 380], [9200, 380]],
  [[9260, 380], [9400, 384], [9600, 388], [9800, 392], [10200, 396], [10900, 396], [11400, 394], [12000, 398], [12800, 398]]
];
function ground(x) {
  for (const t of TERR) {
    if (x < t[0][0] || x > t[t.length - 1][0]) continue;
    for (let i = 1; i < t.length; i++) if (x <= t[i][0]) { const a = t[i - 1], b = t[i]; return a[1] + (b[1] - a[1]) * (x - a[0]) / (b[0] - a[0] || 1); }
  }
  return null;
}
const SEA = [[1376, 1440, 410], [3090, 3700, 408], [4440, 5900, 412], [6100, 6580, 412]];
const waterAt = x => { for (const s of SEA) if (x >= s[0] && x <= s[1]) return s[2]; return null; };

const OBJS = [], PLATS = [], HEDGES = [], TUFTS = [], RAVENS = [], CPS = [], FLOCK = [], HOLD = {};
function addObj(seed, fn, o) {
  const R = new Rec(seed); fn(R); o = o || {};
  let x1 = Infinity, x2 = -Infinity; for (const p of R.ops) { x1 = Math.min(x1, p[0], p[2]); x2 = Math.max(x2, p[0], p[2]); }
  const ob = { ops: R.ops, x1: x1 - 4, x2: x2 + 4, n: 0, on: false, hold: o.hold || null, trig: o.trig !== undefined ? o.trig : x1, dur: o.dur || 0, pan: panAt((x1 + x2) / 2) };
  if (o.hold) HOLD[o.hold] = (HOLD[o.hold] || []).concat([ob]);
  OBJS.push(ob); return ob;
}
function cap(x, y, str, sz, cols, o) { addObj(hash(str), R => text(R, str, x, y, sz || 15, cols), o); }

function buildWorld() {
  let sd = 100; const S = () => ++sd;
  /* borders */
  for (let x = 0; x < WORLD_W; x += 200) {
    const p = PAN[panAt(x + 100)], c = p.bc;
    addObj(S(), R => { R.stem([[x, 51.5], [x + 200, 51.5]], c[0][0], 1.7, 5); R.stem([[x, 55.5], [x + 200, 55.5]], p.ink, 1.3, 5); R.stem([[x, 484.5], [x + 200, 484.5]], p.ink, 1.3, 5); R.stem([[x, 488.5], [x + 200, 488.5]], c[0][0], 1.7, 5); });
  }
  for (let i = 0, x = 0; x < WORLD_W; x += 100, i++) {
    const p = PAN[panAt(x + 50)], k = (i * 7 + 3) % 4, k2 = (i * 5 + 1) % 4;
    addObj(S(), R => { R.stem([[x - 9, 47], [x + 9, 5]], p.bc[1][0], 1.6, 4.5); R.stem([[x - 3, 47], [x + 15, 5]], p.bc[0][1], 1.6, 4.5); bMotif(R, p.bm[k], x + 54, 27, p.bc[k], p.ink); });
    addObj(S(), R => { R.stem([[x + 9, 535], [x - 9, 493]], p.bc[1][0], 1.6, 4.5); R.stem([[x + 15, 535], [x - 3, 493]], p.bc[0][1], 1.6, 4.5); bMotif(R, p.bm[k2], x + 54, 514, p.bc[k2], p.ink); });
  }
  for (const x of [1600, 4200, 6800, 9600, 11400]) addObj(S(), R => sDivider(R, x, [PAN[panAt(x - 1)].ink, P.red, P.gold]));
  /* hills behind */
  const hills = [[620, 1040, 400, 90, [P.sage, P.buff]], [1250, 1590, 400, 66, [P.buff, P.sage]], [1650, 2000, 396, 80, [P.white, P.sky]], [2500, 3060, 384, 110, [P.white, P.sky, P.white]], [3720, 4180, 394, 90, [P.sky, P.white]],
  [6850, 7380, 398, 84, [P.sky, P.blue]], [8320, 8480, 329, 50, [P.sky]], [9650, 10150, 394, 70, [P.rose, P.gold]], [11450, 12050, 398, 96, [P.sage, P.gold, P.sage]], [12200, 12700, 398, 60, [P.gold, P.sage]]];
  for (const h of hills) addObj(S(), R => sHill(R, h[0], h[1], h[2], h[3], h[4]));
  const W2 = [P.white, P.sky], CL = [[360, 170, 90, [P.sky, P.blue]], [980, 200, 110, [P.blue, P.sky]], [1420, 160, 80, [P.sky, P.blue]], [1750, 170, 120, W2], [2380, 150, 100, W2], [2880, 190, 130, W2], [3500, 150, 110, W2], [4040, 180, 90, W2],
  [4470, 160, 110, W2], [4980, 150, 90, W2], [5620, 170, 120, W2], [6260, 150, 100, W2], [11640, 150, 100, [P.gold, P.rose]], [12470, 210, 120, [P.rose, P.gold]]];
  for (const c of CL) addObj(S(), R => sCloud(R, c[0], c[1], c[2], c[3]));
  for (const f of [[700, 190, 4, P.ink], [5150, 200, 3, P.white], [3300, 210, 3, P.ink], [11900, 140, 5, P.blue]]) addObj(S(), R => sFlight(R, f[0], f[1], f[2], f[3]));
  /* water */
  const seaCols = [[P.sky, P.blue, P.white], [P.sky, P.blue, P.white], [P.blue, '#2c6a73', P.sky], [P.blue, '#2c6a73', P.sky]];
  SEA.forEach((s, i) => { for (let x = s[0]; x < s[1]; x += 240) addObj(S(), R => sSea(R, x, Math.min(x + 240, s[1]), s[2] + (i > 1 ? 8 : 4), i === 0 ? 3 : i === 1 ? 5 : 5, seaCols[i])); });
  /* the ground line */
  for (const t of TERR) {
    const d = resample(t, 6); let seg = [d[0]];
    for (let i = 1; i < d.length; i++) {
      seg.push(d[i]);
      if (d[i][0] - seg[0][0] > 230 || i === d.length - 1) { const pts = seg, p = PAN[panAt((pts[0][0] + pts[pts.length - 1][0]) / 2)]; addObj(S(), R => sGround(R, pts, p.g, p.deco)); seg = [d[i]]; }
    }
    const a = t[0], b = t[t.length - 1], pa = PAN[panAt(a[0])], pb = PAN[panAt(b[0])];
    if (a[0] > 0) addObj(S(), R => R.stem(curve([[a[0], a[1]], [a[0] - 3, a[1] + 16], [a[0] + 5, a[1] + 44]], false, 5), pa.g[0], 1.8, 5));
    if (b[0] < WORLD_W) addObj(S(), R => R.stem(curve([[b[0], b[1]], [b[0] + 3, b[1] + 16], [b[0] - 5, b[1] + 44]], false, 5), pb.g[0], 1.8, 5));
  }
  /* trees */
  const TR = [[470, 150], [960, 170], [1330, 140], [1760, 150, 1], [2450, 160, 1], [2760, 140, 1], [3040, 150, 1], [3780, 150, 1], [4020, 160, 1], [4290, 130], [6720, 140],
  [6960, 150, 2], [7280, 160, 2], [7650, 150, 2], [7960, 150, 2], [8380, 140, 2], [8830, 150, 2], [9040, 150, 2], [9330, 150, 2], [9880, 130, 3], [11080, 150, 3], [11290, 140, 3], [11560, 160], [11820, 170], [12240, 150]];
  for (const t of TR) {
    const gy = ground(t[0]), k = t[2] || 0, p = PAN[panAt(t[0])];
    const o = k === 1 ? { bare: 1, snow: 1, trunk: [P.brown, P.ink, P.brown] } : k === 2 ? { bare: 1, trunk: [P.silver, P.sky, P.silver], ink: P.silver } : k === 3 ? { leaf: [P.gold, P.metal, P.terra], trunk: [P.brown, P.gold, P.brown] } : { ink: p.ink };
    addObj(S(), R => sTree(R, t[0], gy + 1, t[1], o));
  }
  /* buildings, suns, stars */
  addObj(S(), R => sChapel(R, 70, 401));
  addObj(S(), R => sFold(R, 560, 900, 399));
  addObj(S(), R => sSun(R, 7180, 170, 30), { hold: 'sun0' });
  for (let x = 6850; x < 9560; x += 300) addObj(S(), R => sStars(R, x, x + 300, 112, 250, 9, [P.metal, P.silver, P.wool]));
  for (let x = 9640; x < 11300; x += 400) addObj(S(), R => sStars(R, x, x + 400, 118, 200, 5, [P.metal, P.wool]));
  const BOUGHS = [{ x: 10345, y: 338, w: 110 }, { x: 10525, y: 284, w: 170 }, { x: 10380, y: 230, w: 160 }, { x: 10540, y: 176, w: 200 }];
  addObj(S(), R => sGreatTree(R, 10450, 397, BOUGHS, P.ink), { dur: 2.6 });
  for (const b of BOUGHS) PLATS.push({ x: b.x, y: b.y, w: b.w, kind: 'bough', dx: 0, dy: 0, safe: 0 });
  addObj(S(), R => { sThorn(R, 10598, 177, 60, 34, [P.red, P.brown, P.metal]); R.stem(arc(10598, 176, 26, Math.PI, TAU, 10), P.red, 1.6, 4.5); R.stem(arc(10598, 176, 19, Math.PI * 1.05, TAU * .98, 8), P.brown, 1.4, 4.5); }, { hold: 'thicket' });
  addObj(S(), R => sSun(R, 10870, 200, 36), { hold: 'dawn', dur: 2.5 });
  addObj(S(), R => sSun(R, 12120, 170, 42, { c2: P.terra }), { dur: 2.2 });
  addObj(S(), R => sFold(R, 12300, 12640, 399));
  addObj(S(), R => sChapel(R, 12650, 399));
  /* thorns */
  const HD = [[1895, 34, 24], [2325, 44, 120], [3905, 44, 120], [7520, 34, 24], [8020, 40, 120], [8900, 34, 24], [9100, 40, 120], [9515, 150, 130]];
  for (const h of HD) {
    const gy = ground(h[0]), night = h[0] > 6800;
    HEDGES.push({ x: h[0], w: h[1], h: h[2], y: gy });
    for (let x = h[0] - h[1] / 2; x < h[0] + h[1] / 2 - 1; x += 50) { const w = Math.min(50, h[0] + h[1] / 2 - x); addObj(S(), R => sThorn(R, x + w / 2, ground(x + w / 2) + 2, w, h[2], night ? [P.rose, P.terra, P.metal] : undefined)); }
  }
  /* waymarks */
  [260, 1540, 4120, 6000, 6880, 8440, 9700].forEach((x, i) => {
    const gy = ground(x); CPS.push({ x, y: gy, lit: i === 0 });
    if (i) { addObj(S(), R => sCross(R, x, gy + 1, PAN[panAt(x)].ink)); addObj(S(), R => sHalo(R, x, gy + 1), { hold: 'cp' + i }); }
  });
  /* words */
  const K = P.ink, RD = P.red, BL = P.blue, SV = P.silver, MT = P.metal;
  cap(232, 82, 'THE HUNDREDTH LAMB', 30, [K, RD, K], { dur: 2.4 });
  cap(234, 128, '< > WALK   ^ LEAP', 10, [BL]);
  cap(770, 72, 'HERE THE SHEPHERD COUNTS', 15, [K, RD]); cap(770, 96, 'NINETY AND NINE', 15, [RD, K]);
  cap(1150, 72, 'AND ONE IS NOT', 15, [K, RD]);
  cap(1670, 72, 'HERE COMES THE WOLF-WINTER', 15, [K, BL]);
  cap(2040, 298, '_ HOLD : GO UNDER THE CLOTH', 10, [BL]);
  cap(2600, 72, 'THREE YEARS WITHOUT A SUMMER', 15, [BL, K]);
  cap(3200, 72, 'THE RAVENS CARRY WORD OF IT', 15, [K, BL]);
  cap(4260, 72, 'HERE THE SERPENT GIRDS THE SEA', 15, [K, RD]);
  cap(5260, 72, 'ITS BACK IS THE ONLY ROAD', 15, [RD, K]);
  cap(6900, 72, 'HERE THE WOLF SWALLOWS THE SUN', 15, [SV, MT]);
  cap(7900, 72, 'AND UNPICKS THE WORLD BEHIND HIM', 15, [MT, SV]);
  cap(9740, 72, 'HERE STANDS THE TREE', 15, [P.wool, MT]); cap(9740, 96, 'AND THE LAMB IN ITS THORNS', 15, [MT, P.wool]);
  cap(10660, 72, 'THE WOLF COMES UNRAVELLING', 15, [P.wool, MT], { hold: 'wolfcome' });
  cap(10660, 96, 'THE SHEPHERD MENDS HIM WITH WOOL', 15, [RD, K], { hold: 'mend' });
  cap(11480, 72, 'AND THE WOLF SHALL DWELL WITH THE LAMB', 15, [K, RD]);
  cap(12330, 104, 'FINIS', 34, [RD], { hold: 'finis', dur: 2.5 });
  /* things that move */
  const fl = (x, w, m, safe) => PLATS.push({ x, x0: x, y: 398, y0: 398, w, kind: 'floe', m, safe, dx: 0, dy: 0 });
  fl(3150, 70, 0, 1); fl(3275, 60, 1, 0); fl(3400, 64, 2, 0); fl(3540, 60, 1, 0); fl(3640, 56, 0, 1);
  PLATS.push({ x: 4520, x0: 4520, x1: 5080, y: 401, w: 124, kind: 'ship', safe: 1, dx: 0, dy: 0 });
  for (let k = 0; k < 7; k++) PLATS.push({ x: 5220 + k * 105, y: 372, y0: 372, w: 48, kind: 'coil', k, amp: 46, sp: 1.3, ph: .9, dx: 0, dy: 0 });
  for (let k = 0; k < 4; k++) PLATS.push({ x: 6170 + k * 100, y: 370, y0: 370, w: 48, kind: 'coil', k, amp: 50, sp: 1.75, ph: 1.0, dx: 0, dy: 0 });
  PLATS.push({ x: 6537, y: 366, y0: 366, w: 58, kind: 'head', dx: 0, dy: 0 });
  /* wool to gather */
  const TF = [[900], [1000], [1180], [1408, 346], [1500], [1895, 330], [2100], [2500], [2750], [3150, 372], [3400, 348], [3640, 372], [3800], [4050],
  [4300], [4650, 340], [4900, 330], [5325, 296], [5535, 290], [5745, 296], [6000, 352], [6270, 288], [6470, 288], [6700],
  [7200], [7520, 316], [7835, 326], [8250], [8400, 296], [8740, 316], [8900, 322], [9230, 326], [9350],
  [9900], [10345, 312], [10545, 258], [10360, 204], [10900], [11700], [11900]];
  TF.forEach((t, i) => TUFTS.push({ id: i, x: t[0], y: t[1] || ground(t[0]) - 22, got: false }));
  for (const r of [[2720, 250], [2900, 240], [3420, 256], [3990, 250], [4760, 250], [4960, 244]]) RAVENS.push({ hx: r[0], hy: r[1], x: r[0], y: r[1], st: 0, cd: 0, tx: 0, ty: 0, ph: r[0] * .01, face: 1 });
  const fr = rng(5);
  for (let i = 0; i < 8; i++) FLOCK.push({ x: 585 + i * 38 + fr() * 14, y: 400, v: i, face: fr() < .5 ? 1 : -1, t: fr() * 9 });
  for (let i = 0; i < 9; i++) FLOCK.push({ x: 12320 + i * 36 + fr() * 12, y: 398.5, v: i + 8, face: fr() < .5 ? 1 : -1, t: fr() * 9 });
}
