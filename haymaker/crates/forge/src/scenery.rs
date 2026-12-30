//! Scenery and things as triangles: bevelled blocks cut fine enough to hold
//! baked shade, tubes and balls written straight out, a distance-field net for
//! whatever has been cut or melted together, and paint as thin geometry.

use crate::math::*;
use crate::mesh::*;
use crate::sdf::*;
use crate::thin::{levels, thin, Limits};
use crate::sets::{sm, Piece};

/// Longest side of a quad, metres.
const STEP: f32 = 0.34;

/// Which parts are near a place.
struct Grid<'a> {
    parts: &'a [Part],
    lo: V3,
    n: [usize; 3],
    cells: Vec<Vec<u16>>,
    /// A box round each part before anything was cut from it, and how much of the
    /// way to that box is the least its distance can come to: an ellipsoid makes
    /// itself out nearer than it is, the more so the flatter it is.
    boxes: Vec<(V3, V3, f32)>,
}
const CELL: f32 = 0.6;
const FAR: f32 = 0.62;
impl<'a> Grid<'a> {
    fn new(parts: &'a [Part]) -> Grid<'a> {
        let (mut lo, mut hi) = (v3(1e9, 1e9, 1e9), v3(-1e9, -1e9, -1e9));
        let boxes: Vec<(V3, V3)> = parts.iter().map(part_box).collect();
        for b in &boxes {
            lo = low(lo, b.0);
            hi = high(hi, b.1);
        }
        let d = hi - lo;
        let c = |v: f32| ((v / CELL).ceil() as usize).clamp(1, 64);
        let n = [c(d.x), c(d.y), c(d.z)];
        let mut cells = vec![vec![]; n[0] * n[1] * n[2]];
        for (i, b) in boxes.iter().enumerate() {
            let a = |v: f32, l: f32, n: usize| (((v - l) / CELL).floor().max(0.0) as usize).min(n - 1);
            let (x0, x1) = (a(b.0.x - FAR, lo.x, n[0]), a(b.1.x + FAR, lo.x, n[0]));
            let (y0, y1) = (a(b.0.y - FAR, lo.y, n[1]), a(b.1.y + FAR, lo.y, n[1]));
            let (z0, z1) = (a(b.0.z - FAR, lo.z, n[2]), a(b.1.z + FAR, lo.z, n[2]));
            for z in z0..=z1 {
                for y in y0..=y1 {
                    for x in x0..=x1 {
                        cells[(z * n[1] + y) * n[0] + x].push(i as u16);
                    }
                }
            }
        }
        let boxes = parts.iter().map(|q| {
            let (mut a, mut b, mut k) = (v3(1e9, 1e9, 1e9), v3(-1e9, -1e9, -1e9), 1.0f32);
            for p in &q.prims {
                let e = p.aabb();
                (a, b) = (low(a, e.0), high(b, e.1));
                if let Shape::Ellipsoid(r) = p.shape {
                    k = k.min(r.x.min(r.y).min(r.z) / r.x.max(r.y).max(r.z));
                }
            }
            // Every melt takes a little more off the distance.
            let g = q.prims.iter().map(|p| p.k * 0.26).sum::<f32>();
            (a - v3(g, g, g), b + v3(g, g, g), k * k)
        });
        Grid { parts, lo, n, cells, boxes: boxes.collect() }
    }
    fn near(&self, p: V3, far: f32) -> f32 {
        let q = (p - self.lo) * (1.0 / CELL);
        let a = |v: f32, n: usize| (v.floor().max(0.0) as usize).min(n - 1);
        let c = (a(q.z, self.n[2]) * self.n[1] + a(q.y, self.n[1])) * self.n[0] + a(q.x, self.n[0]);
        let mut d = far;
        for i in &self.cells[c] {
            let (a, b, k) = self.boxes[*i as usize];
            let e = v3((a.x - p.x).max(p.x - b.x).max(0.0), (a.y - p.y).max(p.y - b.y).max(0.0), (a.z - p.z).max(p.z - b.z).max(0.0));
            if d <= 0.0 || e.dot(e) * k < d * d + 1e-6 {
                d = d.min(self.parts[*i as usize].dist(p));
            }
        }
        d
    }
    /// Openness and fold. Below zero openness means buried.
    fn shade(&self, p: V3, n: V3) -> (f32, f32) {
        let h = 0.016;
        let touch = self.near(p + n * h, h) / h;
        if touch < -0.2 {
            return (-1.0, 0.0);
        }
        let mut open = 0.0;
        for (h, w) in [(0.07, 0.26), (0.22, 0.34), (0.58, 0.40)] {
            // Lean the probe towards the street, where the light comes from.
            let q = (n + v3(0.0, 0.15, 0.25)).norm();
            open += w * clamp(self.near(p + q * h, h) / h, 0.0, 1.0);
        }
        let h = 0.045;
        (open, 1.0 - clamp(self.near(p + n * h, h) / h, 0.0, 1.0))
    }
}

/// Where along one side of a face its lines of vertices run.
fn cuts(h: f32) -> Vec<f32> {
    let e = 0.030f32.min(h * 0.35);
    if h < 0.05 {
        return vec![-h, h];
    }
    let n = ((2.0 * (h - e)) / STEP).ceil().max(1.0) as usize;
    let mut v = vec![-h];
    v.extend((0..=n).map(|i| mix(-h + e, h - e, i as f32 / n as f32)));
    v.push(h);
    v
}
fn axis(m: &M3, i: usize) -> V3 {
    [m.x, m.y, m.z][i]
}

/// A bevelled block whose faces are cut fine enough to carry shade.
fn block(w: &mut Poly, c: V3, h: V3, rot: &M3, r: f32, skip: u8) {
    let h = [h.x, h.y, h.z];
    let r = r.min(h[0] * 0.4).min(h[1] * 0.4).min(h[2] * 0.4);
    let runs: Vec<Vec<f32>> = h.iter().map(|h| cuts(h - r)).collect();
    let mut base = [[u32::MAX; 2]; 3];
    let id = |base: &[[u32; 2]; 3], f: usize, s: usize, i: usize, j: usize| base[f][s] + (j * runs[(f + 1) % 3].len() + i) as u32;
    for f in 0..3 {
        let (p, q) = ((f + 1) % 3, (f + 2) % 3);
        let (np, nq) = (runs[p].len(), runs[q].len());
        for s in 0..2 {
            if skip >> (f * 2 + s) & 1 == 1 {
                continue;
            }
            let sg = if s == 0 { -1.0 } else { 1.0 };
            let n = axis(rot, f) * sg;
            base[f][s] = w.m.v.len() as u32;
            for (j, b) in runs[q].iter().enumerate() {
                for (i, a) in runs[p].iter().enumerate() {
                    let rim = i == 0 || j == 0 || i + 1 == np || j + 1 == nq;
                    w.like.n[3] = if rim { 88 } else { 0 };
                    w.vert(c + axis(rot, f) * (sg * h[f]) + axis(rot, p) * *a + axis(rot, q) * *b, n);
                }
            }
            for j in 0..nq - 1 {
                for i in 0..np - 1 {
                    let v = |i, j| id(&base, f, s, i, j);
                    let q = [v(i, j), v(i + 1, j), v(i + 1, j + 1), v(i, j + 1)];
                    // Split towards the middle so shade falls evenly.
                    let odd = (i * 2 < np) != (j * 2 < nq);
                    let t = if odd { [q[0], q[1], q[3], q[1], q[2], q[3]] } else { [q[0], q[1], q[2], q[0], q[2], q[3]] };
                    if s == 1 { w.m.i.extend(t) } else { w.m.i.extend([t[0], t[2], t[1], t[3], t[5], t[4]]) }
                }
            }
        }
    }
    w.like.n[3] = 0;
    if r <= 0.0 {
        return;
    }
    for a in 0..3 {
        let (u, v) = ((a + 1) % 3, (a + 2) % 3);
        for su in 0..2 {
            for sv in 0..2 {
                if base[u][su] == u32::MAX || base[v][sv] == u32::MAX {
                    continue;
                }
                // Face u runs over (v, a); face v runs over (a, u).
                let iu = if sv == 0 { 0 } else { runs[v].len() - 1 };
                let jv = if su == 0 { 0 } else { runs[u].len() - 1 };
                for k in 0..runs[a].len() - 1 {
                    let q = [id(&base, u, su, iu, k), id(&base, u, su, iu, k + 1), id(&base, v, sv, k + 1, jv), id(&base, v, sv, k, jv)];
                    if su == sv { w.m.quad(q[3], q[2], q[1], q[0]) } else { w.m.quad(q[0], q[1], q[2], q[3]) }
                }
            }
        }
    }
    for c in 0..8usize {
        let s = [c & 1, c >> 1 & 1, c >> 2 & 1];
        if (0..3).any(|f| base[f][s[f]] == u32::MAX) {
            continue;
        }
        let e = |i: usize| if s[i] == 0 { 0 } else { runs[i].len() - 1 };
        let q = [0, 1, 2].map(|f| id(&base, f, s[f], e((f + 1) % 3), e((f + 2) % 3)));
        if (s[0] + s[1] + s[2]) % 2 == 1 { w.m.tri(q[0], q[1], q[2]) } else { w.m.tri(q[2], q[1], q[0]) }
    }
}

/// Outline of a volume on a plane, for paint.
fn outline(p: &Prim, o: V3, r: &M3) -> Vec<[f32; 2]> {
    let f = |w: V3| {
        let l = r.unapply(w - o);
        [l.x, l.y]
    };
    let ring = |c: V3, u: V3, v: V3, n: usize| (0..n).map(|i| (i as f32 / n as f32 * std::f32::consts::TAU).sin_cos()).map(|(s, k)| f(c + u * k + v * s)).collect::<Vec<_>>();
    match p.shape {
        Shape::Box(h, _) => {
            // Whichever two axes lie flattest on the plane.
            let mut a = [(p.rot.x, h.x), (p.rot.y, h.y), (p.rot.z, h.z)];
            a.sort_by(|a, b| a.0.dot(r.z).abs().total_cmp(&b.0.dot(r.z).abs()));
            let (u, v) = (a[0].0 * a[0].1, a[1].0 * a[1].1);
            vec![f(p.pos - u - v), f(p.pos + u - v), f(p.pos + u + v), f(p.pos - u + v)]
        }
        Shape::Ellipsoid(h) => ring(p.pos, p.rot.x * h.x, p.rot.y * h.y, 22),
        Shape::Cyl(_, a, _) | Shape::Torus(a, _) => ring(p.pos, p.rot.x * a, p.rot.z * a, 22),
        Shape::Cone(h, a, b) => {
            let (s, e) = (f(p.pos), f(p.pos + p.rot.y * h));
            let d = [e[0] - s[0], e[1] - s[1]];
            let l = (d[0] * d[0] + d[1] * d[1]).sqrt();
            let t = if l < 1e-5 { 0.0 } else { d[1].atan2(d[0]) };
            let n = 6;
            let half = |c: [f32; 2], r: f32, from: f32| (0..=n).map(move |i| from + i as f32 / n as f32 * std::f32::consts::PI).map(move |a| [c[0] + a.cos() * r, c[1] + a.sin() * r]).collect::<Vec<_>>();
            let q = std::f32::consts::FRAC_PI_2;
            let mut v = half(e, b, t - q);
            v.extend(half(s, a, t + q));
            v
        }
    }
}
/// Keeps the part of a convex outline inside a rectangle.
fn clip(mut v: Vec<[f32; 2]>, hx: f32, hy: f32) -> Vec<[f32; 2]> {
    for (a, s, h) in [(0, 1.0f32, hx), (0, -1.0, hx), (1, 1.0, hy), (1, -1.0, hy)] {
        let mut o = vec![];
        for i in 0..v.len() {
            let (p, q) = (v[i], v[(i + 1) % v.len()]);
            let (dp, dq) = (h - s * p[a], h - s * q[a]);
            if dp >= 0.0 {
                o.push(p);
            }
            if (dp >= 0.0) != (dq >= 0.0) {
                let t = dp / (dp - dq);
                o.push([mix(p[0], q[0], t), mix(p[1], q[1], t)]);
            }
        }
        v = o;
        if v.len() < 3 {
            return vec![];
        }
    }
    v
}

/// How a build is going to be used.
#[derive(Clone, Copy)]
pub struct Way {
    /// Palette row for scenery; ignored for things, which carry their own.
    pub row: u8,
    /// Metres on screen worth caring about.
    pub px: f32,
    /// Never seen from behind.
    pub wall: bool,
    /// Things keep their place in the part's frame for the patterns.
    pub thing: bool,
}

/// Turns a sculpt into triangles.
pub fn mesh(parts: &[Part], way: Way) -> Mesh {
    let mut parts = parts.to_vec();
    parts.iter_mut().for_each(|p| p.finish());
    let parts = &parts[..];
    let grid = Grid::new(parts);
    let mut out = Mesh::default();
    // Print keeps every point it was given: a face is not a thing to round off.
    let mut print = Mesh::default();
    for part in parts {
        let from = out.v.len();
        let tri = out.i.len();
        let [pat, size] = part.bump.code();
        let line = if part.line_group == 251 { 0.0 } else { (part.line * 8192.0).min(32767.0) };
        let mut like = Vtx { m: [part.mat, 255, pat, size], b: [way.row, 0, 0, 0], w: [255, 0, 0, 0], q: [0, 0, 0, line as i16], ..Vtx::default() };
        if way.thing {
            like.b = [0; 4];
        } else {
            like.b[1] = sway(part);
            like.b[2] = match part.mat {
                sm::NEON => 1 + way.row % 4,
                sm::NEON2 => 5 + way.row % 4,
                sm::LAMP => 9 + way.row % 4,
                _ => 0,
            };
        }
        let boxy = part.prims.len() == 1 && matches!(part.prims[0].shape, Shape::Box(..));
        let melt = part.prims.iter().skip(1).any(|p| p.k > 0.0) || !part.cuts.is_empty() || (!part.decals.is_empty() && !boxy);
        if melt {
            let (a, b) = part_box(part);
            let d = b - a;
            let big = d.x.max(d.y).max(d.z);
            let cell = if part.fine > 0.0 { part.fine } else if way.thing { clamp(big / 36.0, 0.008, 0.03) } else { clamp(big / 30.0, 0.012, 0.062) };
            let (pos, nor, idx, _, _) = net(part, cell);
            let base = out.v.len() as u32;
            for (p, n) in pos.iter().zip(&nor) {
                let q = pack_n(*n);
                let m = part.decals.iter().rev().find(|d| d.vol.dist(*p) < 0.0).map(|d| d.mat).unwrap_or(part.mat);
                out.v.push(Vtx { p: [p.x, p.y, p.z], n: [q[0], q[1], q[2], 0], f: [q[0], q[1], q[2], 127], m: [m, 255, pat, size], ..like });
            }
            out.i.extend(idx.iter().map(|i| i + base));
        } else {
            let mut w = Poly { m: &mut out, like };
            for p in &part.prims {
                match p.shape {
                    Shape::Box(h, r) => {
                        let h = h + v3(p.grow, p.grow, p.grow);
                        let back = way.wall && h.x > 0.12 && h.y > 0.12;
                        if h.x.min(h.y).min(h.z) < 0.02 && h.x.max(h.y).max(h.z) < 0.25 {
                            w.block(p.pos, h, &p.rot, r.min(0.004), if back { 16 } else { 0 });
                        } else {
                            block(&mut w, p.pos, h, &p.rot, r.max(0.007), if back { 16 } else { 0 });
                        }
                    }
                    _ => w.prim(p, way.px),
                }
            }
            if boxy {
                let host = part.prims[0];
                let Shape::Box(h, _) = host.shape else { unreachable!() };
                let h = h + v3(host.grow, host.grow, host.grow);
                let mut lift = 0.0030;
                let mut last = (255u8, 0usize);
                for d in &part.decals {
                    // Paint of one colour shares a coat; the next goes on top.
                    let kind = (d.mat, std::mem::discriminant(&d.vol.shape) == std::mem::discriminant(&Shape::Cone(0.0, 0.0, 0.0)));
                    if (kind.0, kind.1 as usize) != last {
                        lift += 0.0016;
                        last = (kind.0, kind.1 as usize);
                    }
                    let v = clip(outline(&d.vol, host.pos, &host.rot), h.x - 0.008, h.y - 0.008);
                    if v.len() < 3 {
                        continue;
                    }
                    w.like = Vtx { m: [d.mat, 255, if d.mat == sm::LEAF && !way.thing { 9 } else { 0 }, 60], q: [0; 4], ..like };
                    let ids: Vec<u32> = v.iter().map(|q| w.vert(host.pos + host.rot.apply(v3(q[0], q[1], h.z + lift)), host.rot.z)).collect();
                    let turn: f32 = (0..v.len()).map(|i| { let (a, b) = (v[i], v[(i + 1) % v.len()]); a[0] * b[1] - a[1] * b[0] }).sum();
                    for i in 1..ids.len() - 1 {
                        if turn > 0.0 { w.m.tri(ids[0], ids[i], ids[i + 1]) } else { w.m.tri(ids[0], ids[i + 1], ids[i]) }
                    }
                }
            }
        }
        // Bake how much light reaches each corner.
        let mut buried = vec![false; out.v.len() - from];
        for (k, v) in out.v[from..].iter_mut().enumerate() {
            let (p, n) = (v3(v.p[0], v.p[1], v.p[2]), unpack_n(v.n));
            let (open, fold) = grid.shade(p, n);
            buried[k] = open < 0.0;
            v.m[1] = (clamp(open, 0.0, 1.0) * 255.0) as u8;
            v.n[3] = (clamp(v.n[3] as f32 / 127.0 * (1.0 - fold) - fold * 0.9, -1.0, 1.0) * 127.0) as i8;
            if way.thing {
                let q = part.frame.unapply(p - part.origin) * (32767.0 / 2.0);
                v.q = [q.x as i16, q.y as i16, q.z as i16, v.q[3]];
            }
        }
        // Three buried corners may still have a metre of daylight between them.
        let hidden = |t: &[u32]| {
            let at = |i: u32| out.v[i as usize];
            let mid = t.iter().fold(V3::ZERO, |p, i| p + v3(at(*i).p[0], at(*i).p[1], at(*i).p[2]) * (1.0 / 3.0));
            t.iter().all(|i| buried[*i as usize - from]) && grid.shade(mid, unpack_n(at(t[0]).n)).0 < 0.0
        };
        let keep: Vec<u32> = out.i[tri..].chunks(3).filter(|t| !hidden(t)).flatten().copied().collect();
        out.i.truncate(tri);
        if part.fine > 0.0 {
            let base = print.v.len() as u32;
            print.v.extend(out.v.drain(from..));
            print.i.extend(keep.iter().map(|i| i - from as u32 + base));
        } else {
            out.i.extend(keep);
        }
    }
    // Things are seen up close; walls are not.
    let k = if way.thing { 1.0 } else { 2.2 };
    thin(&mut out, Limits { drift: 0.0007 * k, edge: 0.25 * k, turn: 0.93, fuss: 1.0 });
    levels(&mut out, &[Limits { drift: 0.0030 * k, edge: 0.6 * k, turn: 0.4, fuss: 0.0 }]);
    if !print.i.is_empty() {
        // The same print at every distance.
        let base = out.v.len() as u32;
        out.v.extend_from_slice(&print.v);
        let ends: Vec<usize> = out.cuts.iter().map(|c| *c as usize).chain([out.i.len()]).collect();
        let (all, mut from) = (std::mem::take(&mut out.i), 0);
        out.cuts.clear();
        for (n, end) in ends.iter().enumerate() {
            if n > 0 {
                out.cuts.push(out.i.len() as u32);
            }
            out.i.extend_from_slice(&all[from..*end]);
            out.i.extend(print.i.iter().map(|i| i + base));
            from = *end;
        }
    }
    out
}

/// Cloth, leaves and rope move in the wind.
fn sway(p: &Part) -> u8 {
    match p.mat {
        sm::CLOTH | sm::CLOTH2 if matches!(p.bump, Bump::Corr(_)) => 90,
        sm::LEAF if matches!(p.prims[0].shape, Shape::Cone(..)) => 70,
        sm::ROPE => 40,
        _ => 0,
    }
}

// ---- the distance ----------------------------------------------------------------

struct Far<'a> {
    w: Poly<'a>,
    r: Rng,
    row: u8,
}
impl Far<'_> {
    fn bx(&mut self, m: u8, x0: f32, y0: f32, x1: f32, y1: f32, z: f32, d: f32) {
        self.w.like = Vtx { m: [m, 235, 0, 0], b: [self.row, 0, 0, 0], ..Vtx::default() };
        self.w.block(v3((x0 + x1) * 0.5, (y0 + y1) * 0.5, z - d), v3((x1 - x0) * 0.5, (y1 - y0) * 0.5, d), &M3::ID, 0.0, 0b010000);
    }
    fn rod(&mut self, m: u8, a: [f32; 2], b: [f32; 2], z: f32, r: f32) {
        self.w.like = Vtx { m: [m, 235, 0, 0], b: [self.row, 0, 0, 0], ..Vtx::default() };
        let (a, b) = (v3(a[0], a[1], z), v3(b[0], b[1], z));
        let d = (b - a).norm();
        let s = v3(-d.y, d.x, 0.0) * r;
        let n = v3(0.0, 0.2, 1.0).norm();
        let q = [a - s, b - s, b + s, a + s].map(|p| self.w.vert(p, n));
        self.w.m.quad(q[0], q[1], q[2], q[3]);
    }
    /// A flat shape, its corners given the way the sun goes backwards.
    fn quad(&mut self, m: u8, c: [[f32; 2]; 4], z: f32) {
        self.w.like = Vtx { m: [m, 235, 0, 0], b: [self.row, 0, 0, 0], ..Vtx::default() };
        let q = c.map(|p| self.w.vert(v3(p[0], p[1], z), v3(0.0, 0.2, 1.0).norm()));
        self.w.m.quad(q[0], q[1], q[2], q[3]);
    }
    fn dot(&mut self, m: u8, x: f32, y: f32, z: f32, r: f32) {
        self.bx(m, x - r, y - r, x + r, y + r, z, 0.01);
    }
}

/// Width of a distant strip, metres on its own scale; it repeats.
pub const SPAN: f32 = 40.0;

/// Whether a kit is one of these strips.
pub fn distant(kit: &str) -> bool {
    matches!(kit, "skyline" | "rooftops" | "harbor" | "hills" | "keep")
}

/// Any piece of scenery, near or far, in the colours of `row`.
pub fn piece(p: &Piece, row: u8) -> Mesh {
    if distant(&p.kit) { far(p, row) } else { mesh(&crate::sets::sculpt(p), Way { row, px: 0.006, wall: true, thing: false }) }
}

/// A strip of distant city or harbour, about fourteen metres tall on the page.
pub fn far(p: &Piece, row: u8) -> Mesh {
    use sm::*;
    let mut m = Mesh::default();
    let mut f = Far { w: Poly { m: &mut m, like: Vtx::default() }, r: Rng::new(p.num("seed", 1.0) as u32 * 77 + 5), row };
    let tall = p.num("height", 120.0) / 360.0 * 14.0;
    let near = p.kit == "rooftops";
    match p.kit.as_str() {
        "skyline" | "rooftops" => {
            for rank in 0..3 {
                let z = -4.0 + rank as f32 * 2.0;
                let wall = [WALL, TRIM, DARK][rank];
                let scale = [1.0, 0.74, 0.50][rank];
                let mut x = 0.0;
                while x < SPAN - 0.6 {
                    let w = f.r.range(0.9, 2.5) * if near { 1.5 } else { 1.0 };
                    let w = w.min(SPAN - x);
                    let peak = if f.r.chance(0.16) { 1.35 } else { 1.0 };
                    let h = tall * scale * f.r.range(0.45, 1.0) * peak;
                    f.bx(wall, x, -3.0, x + w, h, z, 0.6);
                    f.bx(TRIM, x - 0.05, h - 0.06, x + w + 0.05, h + 0.05, z + 0.04, 0.6);
                    // Setbacks, tanks, masts, a hoarding here and there.
                    let kind = f.r.int(7);
                    let c = x + w * f.r.range(0.3, 0.7);
                    match kind {
                        0 | 1 => {
                            let (a, b) = (x + w * 0.2, x + w * 0.8);
                            let up = h + f.r.range(0.4, 1.3);
                            f.bx(wall, a, h, b, up, z - 0.2, 0.3);
                            let mast = f.r.range(0.5, 1.4);
                            f.rod(TRIM, [c, up], [c, up + mast], z, 0.018);
                        }
                        2 => {
                            for k in [-0.22f32, 0.22] {
                                f.rod(TRIM, [c + k, h], [c + k * 0.8, h + 0.42], z, 0.02);
                            }
                            f.bx(WOOD2, c - 0.28, h + 0.40, c + 0.28, h + 0.86, z, 0.2);
                            f.bx(TRIM, c - 0.32, h + 0.84, c + 0.32, h + 0.90, z + 0.02, 0.2);
                        }
                        3 => {
                            f.rod(TRIM, [c, h], [c, h + 1.7], z, 0.022);
                            f.rod(TRIM, [c - 0.14, h + 1.1], [c + 0.14, h + 1.1], z, 0.014);
                            f.dot(NEON, c, h + 1.74, z + 0.1, 0.045);
                        }
                        4 if rank > 0 => {
                            let a = f.r.range(0.35, 0.6);
                            f.rod(TRIM, [c - a * 0.7, h], [c - a * 0.7, h + 0.3], z, 0.02);
                            f.rod(TRIM, [c + a * 0.7, h], [c + a * 0.7, h + 0.3], z, 0.02);
                            f.bx(DARK, c - a, h + 0.26, c + a, h + 0.82, z, 0.05);
                            let m = if f.r.chance(0.5) { NEON } else { NEON2 };
                            f.bx(m, c - a + 0.05, h + 0.31, c + a - 0.05, h + 0.77, z + 0.03, 0.02);
                            f.bx(DARK, c - a * 0.6, h + 0.46, c + a * 0.5, h + 0.54, z + 0.06, 0.02);
                            f.bx(DARK, c - a * 0.6, h + 0.60, c + a * 0.2, h + 0.68, z + 0.06, 0.02);
                        }
                        _ => {}
                    }
                    let (sx, sy) = if near { (0.30, 0.42) } else { (0.20, 0.27) };
                    let lit = f.r.range(0.12, 0.5);
                    let (nx, ny) = (((w - 0.16) / sx) as i32, ((h + 1.0) / sy) as i32);
                    // Some floors burn all night, some columns are stairs.
                    for j in 0..ny {
                        let row = f.r.chance(0.10);
                        for i in 0..nx {
                            if f.r.chance(if row { 0.8 } else { lit }) {
                                let (a, b) = (x + 0.12 + i as f32 * sx, h - 0.22 - j as f32 * sy);
                                let m = if f.r.chance(0.08) { ICE } else { PANE };
                                f.bx(m, a, b - sy * 0.55, a + sx * 0.58, b, z + 0.02, 0.01);
                            }
                        }
                    }
                    x += w + if f.r.chance(0.25) { f.r.range(0.1, 0.5) } else { 0.0 };
                }
            }
        }
        "hills" | "keep" => {
            // Three folds of land with a wood along the top of each, and on the
            // middle one, if it is that sort of country, somebody's castle.
            for rank in 0..3 {
                let z = -4.0 + rank as f32 * 2.0;
                let m = [WALL, TRIM, DARK][rank];
                let scale = tall * [0.62, 0.40, 0.24][rank];
                let (a, b) = (f.r.range(0.0, 6.0), f.r.range(0.0, 6.0));
                // Whole waves only, so that the strip meets its own end.
                let ridge = |x: f32| {
                    let q = x / SPAN * std::f32::consts::TAU;
                    scale * (0.72 + 0.17 * (q * 2.0 + a).sin() + 0.11 * (q * 5.0 + b).sin())
                };
                let step = 0.5;
                for i in 0..(SPAN / step) as i32 {
                    let (x0, x1) = (i as f32 * step, (i + 1) as f32 * step);
                    f.quad(m, [[x0, -3.0], [x1, -3.0], [x1, ridge(x1)], [x0, ridge(x0)]], z);
                }
                if rank == 1 && p.kit == "keep" {
                    let c = SPAN * 0.5;
                    let y = ridge(c) - 0.3;
                    for (x, w, h) in [(0.0f32, 0.95f32, 3.4f32), (-1.9, 0.50, 2.5), (1.8, 0.55, 2.2), (3.3, 0.42, 1.5), (-3.2, 0.40, 1.4)] {
                        f.bx(WALL, c + x - w, y - 1.5, c + x + w, y + h, z + 0.3, 0.4);
                        let n = (w / 0.16) as i32;
                        for k in 0..n {
                            let q = c + x - w - 0.05 + (2.0 * w + 0.10 - 0.18) * k as f32 / (n - 1) as f32;
                            f.bx(WALL, q, y + h, q + 0.18, y + h + 0.22, z + 0.3, 0.1);
                        }
                        for k in 0..2 {
                            let q = c + x + f.r.range(-0.6, 0.6) * w;
                            f.bx(PANE, q - 0.05, y + h * (0.45 + 0.25 * k as f32), q + 0.05, y + h * (0.45 + 0.25 * k as f32) + 0.22, z + 0.32, 0.01);
                        }
                    }
                    f.bx(WALL, c - 3.3, y - 1.5, c + 3.3, y + 1.05, z + 0.2, 0.3);
                    f.rod(TRIM, [c, y + 3.4], [c, y + 4.5], z + 0.3, 0.025);
                    f.quad(AWN, [[c, y + 4.05], [c + 0.75, y + 4.22], [c + 0.70, y + 4.30], [c, y + 4.45]], z + 0.32);
                }
                let mut x = 0.3;
                while x < SPAN - 0.4 {
                    // Firs, mostly, and nobody has cut them all to one height.
                    let (h, w) = (f.r.range(0.45, 1.25) * (0.6 + 0.4 * rank as f32), f.r.range(0.16, 0.30) * (0.7 + 0.3 * rank as f32));
                    let y = ridge(x) - 0.08;
                    let near_keep = rank == 1 && p.kit == "keep" && (x - SPAN * 0.5).abs() < 4.4;
                    if !near_keep {
                        for k in 0..3 {
                            let t = k as f32 / 3.0;
                            let (y0, wd) = (y + h * t * 0.8, w * (1.0 - t * 0.55));
                            f.quad(m, [[x - wd, y0], [x + wd, y0], [x + 0.01, y0 + h * 0.52], [x - 0.01, y0 + h * 0.52]], z + 0.05);
                        }
                    }
                    x += if f.r.chance(0.22) { f.r.range(0.8, 2.6) } else { f.r.range(0.18, 0.55) };
                }
            }
        }
        _ => {
            // A working harbour: quay, sheds, cranes, a bridge with its lights.
            let deck = tall * 0.42;
            for i in 0..3 {
                let x = 4.0 + i as f32 * SPAN / 3.0;
                f.bx(TRIM, x - 0.16, -3.0, x + 0.16, deck * 2.5, -4.0, 0.2);
                f.bx(TRIM, x - 0.26, deck * 2.4, x + 0.26, deck * 2.5, -3.9, 0.2);
                f.dot(NEON, x, deck * 2.56, -3.8, 0.05);
                let (a, b) = (x, x + SPAN / 3.0);
                let sag = |t: f32| mix(deck * 2.42, deck * 1.12, 1.0 - (t * 2.0 - 1.0).powi(2));
                for k in 0..18 {
                    let (t, u) = (k as f32 / 18.0, (k + 1) as f32 / 18.0);
                    let wrap = |x: f32| x;
                    f.rod(TRIM, [wrap(mix(a, b, t)), sag(t)], [wrap(mix(a, b, u)), sag(u)], -4.0, 0.028);
                    f.rod(TRIM, [mix(a, b, t), sag(t)], [mix(a, b, t), deck], -4.1, 0.010);
                    f.dot(LAMP, mix(a, b, t), sag(t) + 0.03, -3.9, 0.028);
                }
            }
            f.bx(TRIM, 0.0, deck - 0.12, SPAN, deck + 0.04, -4.1, 0.2);
            for k in 0..100 {
                f.dot(PANE, k as f32 * 0.4 + 0.1, deck + 0.09, -4.0, 0.016);
            }
            let mut x = 0.0;
            while x < SPAN - 1.0 {
                let w = f.r.range(1.6, 3.2).min(SPAN - x);
                let h = tall * f.r.range(0.16, 0.34);
                let m = [WALL, DARK, TRIM][f.r.int(3) as usize];
                f.bx(m, x, -3.0, x + w, h, -1.6, 0.5);
                for k in 0..(w / 0.4) as i32 {
                    if f.r.chance(0.45) {
                        let a = x + 0.12 + k as f32 * 0.4;
                        f.bx(PANE, a, h - 0.36, a + 0.24, h - 0.16, -1.58, 0.01);
                    }
                }
                x += w + f.r.range(0.0, 0.8);
            }
            for i in 0..5 {
                let x = 2.0 + i as f32 * 8.0 + f.r.range(-1.0, 1.0);
                let h = tall * f.r.range(0.75, 1.0);
                let s = if f.r.chance(0.5) { 1.0 } else { -1.0 };
                let z = -0.8;
                for k in [-0.55f32, 0.55] {
                    f.rod(RUST, [x + k, -3.0], [x + k * 0.35, h * 0.62], z, 0.055);
                }
                for q in 0..5 {
                    let (y0, y1) = (q as f32 * h * 0.12, (q + 1) as f32 * h * 0.12);
                    let k = |y: f32| 0.55 - 0.36 * (y / (h * 0.62));
                    f.rod(RUST, [x - k(y0), y0], [x + k(y1), y1], z, 0.022);
                    f.rod(RUST, [x + k(y0), y0], [x - k(y1), y1], z, 0.022);
                }
                f.bx(DARK, x - 0.42, h * 0.60, x + 0.42, h * 0.72, z, 0.3);
                f.bx(PANE, x + 0.1 * s - 0.12, h * 0.63, x + 0.1 * s + 0.12, h * 0.69, z + 0.02, 0.01);
                f.rod(RUST, [x - 0.9 * s, h * 0.76], [x + 3.0 * s, h * 1.02], z, 0.045);
                f.rod(RUST, [x, h * 0.72], [x, h * 1.12], z, 0.04);
                f.rod(TRIM, [x, h * 1.12], [x + 2.9 * s, h * 1.01], z, 0.012);
                f.rod(TRIM, [x, h * 1.12], [x - 0.9 * s, h * 0.76], z, 0.012);
                let hook = f.r.range(1.4, 2.6) * s;
                f.rod(TRIM, [x + hook, h * 0.92], [x + hook, h * 0.45], z, 0.010);
                f.bx(DARK, x + hook - 0.08, h * 0.40, x + hook + 0.08, h * 0.45, z, 0.05);
                f.dot(NEON, x + 3.0 * s, h * 1.05, z + 0.1, 0.05);
            }
        }
    }
    m
}
