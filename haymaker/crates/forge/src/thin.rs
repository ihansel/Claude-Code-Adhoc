//! Fewer triangles for the same drawing.
//!
//! The sculptor lays an even net over everything, as fine on a flat back as on
//! a nostril. This takes out every vertex the surface does not need: edges are
//! folded onto one of their own ends, cheapest first, by the distance the
//! surface would move (Garland and Heckbert's quadrics). A vertex keeps all it
//! carries, so weights and patterns stay true, and nothing is folded across an
//! ink line, a crease or a hard turn of the form.

use crate::math::*;
use crate::mesh::*;

/// How far one body may drift from its sculpt.
#[derive(Clone, Copy, Debug)]
pub struct Limits {
    /// Metres the surface may move.
    pub drift: f32,
    /// Longest edge left, so that joints still bend.
    pub edge: f32,
    /// Least cosine between the normals of two ends.
    pub turn: f32,
    /// How much more the folds, seams and creases may shift: 1 keeps every
    /// inked line crisp up close; 0 forgets them, for shadows, reflections
    /// and outlines.
    pub fuss: f32,
}

/// Sum of squared distances to a set of planes, each weighted by its area.
#[derive(Clone, Copy, Default)]
struct Quad([f32; 10], f32);
impl Quad {
    fn plane(n: V3, d: f32, w: f32) -> Quad {
        let (a, b, c) = (n.x, n.y, n.z);
        Quad([a * a, a * b, a * c, a * d, b * b, b * c, b * d, c * c, c * d, d * d].map(|v| v * w), w)
    }
    fn add(&mut self, o: &Quad) {
        for (a, b) in self.0.iter_mut().zip(o.0) {
            *a += b;
        }
        self.1 += o.1;
    }
    fn at(&self, p: V3) -> f32 {
        let q = &self.0;
        let v = q[0] * p.x * p.x + 2.0 * q[1] * p.x * p.y + 2.0 * q[2] * p.x * p.z + 2.0 * q[3] * p.x + q[4] * p.y * p.y + 2.0 * q[5] * p.y * p.z + 2.0 * q[6] * p.y + q[7] * p.z * p.z + 2.0 * q[8] * p.z + q[9];
        (v / self.1.max(1e-12)).max(0.0)
    }
}

fn dot8(a: [i8; 4], b: [i8; 4]) -> f32 {
    (a[0] as i32 * b[0] as i32 + a[1] as i32 * b[1] as i32 + a[2] as i32 * b[2] as i32) as f32 / (127.0 * 127.0)
}
/// How differently two vertices follow the bones, 0 to 2.
fn sway(a: &Vtx, b: &Vtx) -> f32 {
    let of = |v: &Vtx, bone: u8| v.b.iter().zip(v.w).filter(|(q, _)| **q == bone).map(|(_, w)| w as i32).sum::<i32>();
    let half = |a: &Vtx, b: &Vtx| a.b.iter().enumerate().filter(|(k, q)| !a.b[..*k].contains(q)).map(|(_, q)| (of(a, *q) - of(b, *q)).max(0)).sum::<i32>();
    (half(a, b) + half(b, a)) as f32 / 255.0
}
/// May these two be drawn as one?
fn alike(a: &Vtx, b: &Vtx, l: &Limits) -> bool {
    let gap = |x: i8, y: i8| (x as i32 - y as i32).abs() as f32;
    let near = a.f[3].min(b.f[3]);
    if l.fuss == 0.0 {
        return dot8(a.n, b.n) > l.turn && sway(a, b) < 0.9;
    }
    a.m[0] == b.m[0]
        && dot8(a.n, b.n) > l.turn
        && dot8(a.f, b.f) > l.turn
        && ((a.m[1] as i32 - b.m[1] as i32).abs() as f32) * l.fuss < 30.0
        && gap(a.n[3], b.n[3]) * l.fuss < 34.0
        && !(near < 44 && gap(a.f[3], b.f[3]) * l.fuss > 11.0)
        && !(near < 100 && gap(a.f[3], b.f[3]) * l.fuss > 40.0)
        && sway(a, b) < 0.5
}

/// Leaves out what can be left out, and the vertices nobody uses any more.
pub fn thin(m: &mut Mesh, l: Limits) {
    if m.v.len() < 32 {
        return;
    }
    m.i = fold(&m.v, std::mem::take(&mut m.i), l);
    // Close ranks, in the order they are drawn: kinder to the card's cache.
    let mut map = vec![u32::MAX; m.v.len()];
    let mut v = Vec::with_capacity(m.v.len() / 3);
    for i in &mut m.i {
        let k = &mut map[*i as usize];
        if *k == u32::MAX {
            *k = v.len() as u32;
            v.push(m.v[*i as usize]);
        }
        *i = *k;
    }
    m.v = v;
}
/// Adds coarser versions, each made from the one before it.
pub fn levels(m: &mut Mesh, all: &[Limits]) {
    let mut last = m.i.clone();
    for l in all {
        last = fold(&m.v, last, *l);
        m.cuts.push(m.i.len() as u32);
        m.i.extend_from_slice(&last);
    }
}

fn fold(all: &[Vtx], mut tris: Vec<u32>, l: Limits) -> Vec<u32> {
    if tris.is_empty() {
        return tris;
    }
    let n = all.len();
    let p: Vec<V3> = all.iter().map(|v| v3(v.p[0], v.p[1], v.p[2])).collect();
    let mut q = vec![Quad::default(); n];
    // Measured from the middle, where the numbers are small.
    let o = p[0];
    let at = |i: u32| p[i as usize] - o;
    for t in tris.chunks(3) {
        let (a, b, c) = (at(t[0]), at(t[1]), at(t[2]));
        let x = (b - a).cross(c - a);
        let len = x.len();
        if len > 1e-14 {
            let u = x * (1.0 / len);
            let k = Quad::plane(u, -u.dot(a), len);
            for i in t {
                q[*i as usize].add(&k);
            }
        }
    }
    let (drift, edge) = (l.drift * l.drift, l.edge * l.edge);
    let (flip, sliver) = if l.fuss == 1.0 { (0.80, 0.10) } else { (0.55, 0.04) };
    let mut start = vec![0u32; n + 1];
    let mut of: Vec<u32> = vec![];
    // Whose triangles changed in the last round. An edge between two that did
    // not was looked at then, turned down, and would be turned down again: after
    // the first round only the neighbourhoods of folds are worth asking.
    let mut busy = vec![true; n];
    let mut open = vec![false; n];
    let mut goes: Vec<u32> = (0..n as u32).collect();
    for _ in 0..24 {
        let nt = tris.len() / 3;
        // Triangles round each vertex.
        start.iter_mut().for_each(|v| *v = 0);
        for i in &tris {
            start[*i as usize + 1] += 1;
        }
        for i in 0..n {
            start[i + 1] += start[i];
        }
        let mut fill = start.clone();
        of.clear();
        of.resize(tris.len(), 0);
        for (k, i) in tris.iter().enumerate() {
            let f = &mut fill[*i as usize];
            of[*f as usize] = k as u32 / 3;
            *f += 1;
        }
        let ring = |v: u32| of[start[v as usize] as usize..start[v as usize + 1] as usize].iter().map(|t| &tris[*t as usize * 3..*t as usize * 3 + 3]);
        // An edge of the cloth stays where it was cut.
        for v in (0..n as u32).filter(|v| busy[*v as usize]) {
            let mut turn = 0i64;
            for t in ring(v) {
                let k = t.iter().position(|i| *i == v).unwrap();
                turn += t[(k + 1) % 3] as i64 - t[(k + 2) % 3] as i64;
                // The sum is zero round a closed ring; a product of odd
                // numbers settles the rare tie.
                turn += (t[(k + 1) % 3] as i64 * 7919 % 10007) - (t[(k + 2) % 3] as i64 * 7919 % 10007);
            }
            open[v as usize] = turn != 0;
        }
        let mut list: Vec<(f32, u32, u32)> = vec![];
        for t in tris.chunks(3) {
            for k in 0..3 {
                let (a, b) = (t[k], t[(k + 1) % 3]);
                if a > b || !(busy[a as usize] || busy[b as usize]) || (p[a as usize] - p[b as usize]).dot(p[a as usize] - p[b as usize]) > edge {
                    continue;
                }
                let mut s = q[a as usize];
                s.add(&q[b as usize]);
                let ca = if open[b as usize] { f32::MAX } else { s.at(at(a)) };
                let cb = if open[a as usize] { f32::MAX } else { s.at(at(b)) };
                let (c, from, to) = if ca <= cb { (ca, b, a) } else { (cb, a, b) };
                if c < drift && alike(&all[a as usize], &all[b as usize], &l) {
                    list.push((c, from, to));
                }
            }
        }
        list.sort_unstable_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)).then(a.2.cmp(&b.2)));
        busy.fill(false);
        let mut done = 0;
        for (_, from, to) in list {
            if busy[from as usize] || busy[to as usize] {
                continue;
            }
            // Exactly two triangles may vanish, and none of the rest turn over.
            let (mut shared, mut good) = (0, true);
            for t in ring(from) {
                if t.contains(&to) {
                    shared += 1;
                    continue;
                }
                let c = |to_: bool| {
                    let g = |i: u32| at(if to_ && i == from { to } else { i });
                    (g(t[1]) - g(t[0])).cross(g(t[2]) - g(t[0]))
                };
                let (was, now) = (c(false), c(true));
                let (lw, ln) = (was.len(), now.len());
                let long = t.iter().filter(|i| **i != from).any(|i| (p[*i as usize] - p[to as usize]).dot(p[*i as usize] - p[to as usize]) > edge);
                // No slivers: they shade badly.
                let side = t.iter().filter(|i| **i != from).map(|i| (at(*i) - at(to)).len()).fold(0.0f32, f32::max);
                if long || was.dot(now) < flip * lw * ln || ln < sliver * side * side {
                    good = false;
                    break;
                }
            }
            if !good || shared != 2 {
                continue;
            }
            let mut both = 0;
            for t in ring(from) {
                for i in t.iter().filter(|i| **i != from && **i != to) {
                    both += ring(to).any(|u| u.contains(i)) as u32;
                }
            }
            // Each shared neighbour is met twice, once from either triangle.
            if both != 4 {
                continue;
            }
            for t in ring(from) {
                for i in t {
                    busy[*i as usize] = true;
                }
            }
            goes[from as usize] = to;
            let k = q[from as usize];
            q[to as usize].add(&k);
            done += 1;
        }
        let mut keep = Vec::with_capacity(tris.len());
        for t in tris.chunks(3) {
            let u = [goes[t[0] as usize], goes[t[1] as usize], goes[t[2] as usize]];
            if u[0] != u[1] && u[1] != u[2] && u[0] != u[2] {
                keep.extend(u);
            }
        }
        tris = keep;
        if done * 160 < nt {
            break;
        }
    }
    tris
}
