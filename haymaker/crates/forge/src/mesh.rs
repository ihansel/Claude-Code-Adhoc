//! From distance fields to triangles.
//!
//! Organic parts go through a sparse surface-nets pass whose vertices are then
//! pulled onto the true surface, so a fairly coarse grid still gives smooth
//! outlines and exact normals. Boxes, tubes and balls skip all that and are
//! written straight out as bevelled polygons.

use crate::math::*;
use crate::sdf::*;

/// One vertex, 40 bytes, the same layout for people, things and streets.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vtx {
    /// Position at rest, metres.
    pub p: [f32; 3],
    /// Normal, then crease: below zero in a fold, above zero on an edge.
    pub n: [i8; 4],
    /// Material, openness (255 sees the whole sky), pattern, pattern size.
    pub m: [u8; 4],
    /// Bones, or for scenery: palette row, sway, glow group, spare.
    pub b: [u8; 4],
    pub w: [u8; 4],
    /// Position in the part's own frame, for prints and folds; 32767 is 2 m.
    pub q: [i16; 4],
    /// Normal of the big form under the detail, which is what ink shadows
    /// follow, then the way to the nearest seam: 127 is three centimetres.
    pub f: [i8; 4],
}
#[derive(Clone, Debug, Default)]
pub struct Mesh {
    pub v: Vec<Vtx>,
    /// Triangles; coarser versions follow the full one, over the same vertices.
    pub i: Vec<u32>,
    /// Where each coarser version begins.
    pub cuts: Vec<u32>,
}
impl Mesh {
    pub fn bytes(&self) -> &[u8] {
        // Vtx is plain old data with no padding.
        unsafe { std::slice::from_raw_parts(self.v.as_ptr() as *const u8, self.v.len() * std::mem::size_of::<Vtx>()) }
    }
    pub fn join(&mut self, o: &Mesh) {
        let base = self.v.len() as u32;
        self.v.extend_from_slice(&o.v);
        self.i.extend(o.i.iter().map(|i| i + base));
    }
    pub fn tri(&mut self, a: u32, b: u32, c: u32) {
        self.i.extend([a, b, c]);
    }
    pub fn quad(&mut self, a: u32, b: u32, c: u32, d: u32) {
        self.i.extend([a, b, c, a, c, d]);
    }
}

pub fn pack_n(n: V3) -> [i8; 3] {
    let q = |x: f32| (clamp(x, -1.0, 1.0) * 127.0).round() as i8;
    [q(n.x), q(n.y), q(n.z)]
}
pub fn unpack_n(n: [i8; 4]) -> V3 {
    v3(n[0] as f32, n[1] as f32, n[2] as f32) * (1.0 / 127.0)
}

impl Prim {
    /// Axis-aligned bounds.
    pub fn aabb(&self) -> (V3, V3) {
        let m = &self.rot;
        let abs = |h: V3| {
            v3(
                (m.x.x * h.x).abs() + (m.y.x * h.y).abs() + (m.z.x * h.z).abs(),
                (m.x.y * h.x).abs() + (m.y.y * h.y).abs() + (m.z.y * h.z).abs(),
                (m.x.z * h.x).abs() + (m.y.z * h.y).abs() + (m.z.z * h.z).abs(),
            )
        };
        let round = |h: V3| {
            let f = |a: f32, b: f32, c: f32| (a * a + b * b + c * c).sqrt();
            v3(f(m.x.x * h.x, m.y.x * h.y, m.z.x * h.z), f(m.x.y * h.x, m.y.y * h.y, m.z.y * h.z), f(m.x.z * h.x, m.y.z * h.y, m.z.z * h.z))
        };
        let g = self.grow + self.k * 0.26;
        let g = v3(g, g, g);
        match self.shape {
            Shape::Ellipsoid(r) => {
                let h = round(r) + g;
                (self.pos - h, self.pos + h)
            }
            Shape::Cone(h, a, b) => {
                let e = self.pos + self.rot.y * h;
                let (ra, rb) = (v3(a, a, a) + g, v3(b, b, b) + g);
                (low(self.pos - ra, e - rb), high(self.pos + ra, e + rb))
            }
            Shape::Box(h, _) => {
                let h = abs(h) + g;
                (self.pos - h, self.pos + h)
            }
            Shape::Torus(a, b) => {
                let h = round(v3(a, 0.0, a)) + v3(b, b, b) + g;
                (self.pos - h, self.pos + h)
            }
            Shape::Cyl(h, r, _) => {
                let q = abs(v3(r, h, r)) + g;
                (self.pos - q, self.pos + q)
            }
        }
    }
}
pub fn low(a: V3, b: V3) -> V3 {
    v3(a.x.min(b.x), a.y.min(b.y), a.z.min(b.z))
}
pub fn high(a: V3, b: V3) -> V3 {
    v3(a.x.max(b.x), a.y.max(b.y), a.z.max(b.z))
}

pub fn part_box(p: &Part) -> (V3, V3) {
    let (mut a, mut b) = (v3(1e9, 1e9, 1e9), v3(-1e9, -1e9, -1e9));
    for q in &p.prims {
        let (l, h) = q.aabb();
        a = low(a, l);
        b = high(b, h);
    }
    for c in &p.cuts {
        match c {
            // An upright plane trims the box; a slanted one is left to the grid.
            Cut::Plane(n, d) => {
                for (axis, lo, hi) in [(n.x, &mut a.x, &mut b.x), (n.y, &mut a.y, &mut b.y), (n.z, &mut a.z, &mut b.z)] {
                    if axis > 0.9999 {
                        *hi = hi.min(*d);
                    } else if axis < -0.9999 {
                        *lo = lo.max(-*d);
                    }
                }
            }
            Cut::Inside(q) => {
                let (l, h) = q.aabb();
                a = high(a, l);
                b = low(b, h);
            }
            Cut::Outside(_) | Cut::Carve(..) => {}
        }
    }
    (a, b)
}

/// Normals of the form beneath the folds: each vertex repeatedly takes the
/// average of its neighbours, which reaches about `sqrt(rounds)` edges out.
pub fn broad(n: &[V3], idx: &[u32], rounds: usize) -> Vec<V3> {
    let mut a = n.to_vec();
    let mut b = vec![V3::ZERO; n.len()];
    for _ in 0..rounds {
        b.copy_from_slice(&a);
        for t in idx.chunks_exact(3) {
            let (i, j, k) = (t[0] as usize, t[1] as usize, t[2] as usize);
            let s = (a[i] + a[j] + a[k]) * 0.5;
            b[i] += s;
            b[j] += s;
            b[k] += s;
        }
        for (x, y) in a.iter_mut().zip(&b) {
            *x = y.norm();
        }
    }
    a
}

const NONE: u32 = u32::MAX;

/// Vertices of one little block of the grid, on the surface with their normals.
pub struct Lump {
    pub centre: V3,
    pub from: usize,
    pub to: usize,
}

/// Surface nets over one part: positions, normals, triangles, and the blocks
/// the vertices came from.
pub fn net(part: &Part, cell: f32) -> (Vec<V3>, Vec<V3>, Vec<u32>, Vec<Lump>, f32) {
    let (lo, hi) = part_box(part);
    let mut cell = cell;
    let pad = |c: f32| v3(c, c, c) * 1.6;
    let dims = |c: f32| {
        let d = hi - lo + pad(c) * 2.0;
        [(d.x / c).ceil().max(1.0) as usize, (d.y / c).ceil().max(1.0) as usize, (d.z / c).ceil().max(1.0) as usize]
    };
    if hi.x <= lo.x || hi.y <= lo.y || hi.z <= lo.z {
        return (vec![], vec![], vec![], vec![], cell);
    }
    let mut n = dims(cell);
    while n[0] * n[1] * n[2] > 2_000_000 {
        cell *= 1.25;
        n = dims(cell);
    }
    let o = lo - pad(cell);
    let [nx, ny, nz] = n;
    let (sx, sxy) = (nx + 1, (nx + 1) * (ny + 1));
    let mut val = vec![f32::NAN; sxy * (nz + 1)];
    let mut ids = vec![NONE; nx * ny * nz];
    let at = |x: usize, y: usize, z: usize| o + v3(x as f32, y as f32, z as f32) * cell;
    const B: usize = 4;
    let reach = B as f32 * cell * 0.5 * 1.7321;
    let (mut pos, mut nor): (Vec<V3>, Vec<V3>) = (vec![], vec![]);
    let mut cells: Vec<[usize; 3]> = vec![];
    // Vertices that sit on a cut edge.
    let mut sharp: Vec<bool> = vec![];
    let mut lumps = vec![];
    let mut close = Near::default();
    // Further than this from the surface only the sign of a corner matters.
    let far = cell * 3.0;
    for bz in (0..nz).step_by(B) {
        for by in (0..ny).step_by(B) {
            for bx in (0..nx).step_by(B) {
                let h = B as f32 * 0.5;
                let c = o + v3(bx as f32 + h, by as f32 + h, bz as f32 + h) * cell;
                part.close(c, reach * 1.6 + cell, &mut close);
                if close.list.is_empty() || part.dist_of(&close, c, reach * 2.0 + cell).abs() > reach * 1.5 + cell {
                    continue;
                }
                // Most of a block near the surface is not at it: ask its eight
                // corners again, each for itself, before going cell by cell.
                let mut full = [false; 8];
                for (i, f) in full.iter_mut().enumerate() {
                    let q = c + v3((i & 1) as f32 - 0.5, (i >> 1 & 1) as f32 - 0.5, (i >> 2) as f32 - 0.5) * (h * cell);
                    *f = part.dist_of(&close, q, reach * 2.0 + cell).abs() <= reach * 1.3 + cell;
                }
                let from = pos.len();
                for z in bz..(bz + B).min(nz) {
                    for y in by..(by + B).min(ny) {
                        for x in bx..(bx + B).min(nx) {
                            if !full[(x - bx) / 2 | (y - by) / 2 << 1 | (z - bz) / 2 << 2] {
                                continue;
                            }
                            let mut d = [0.0f32; 8];
                            let mut mask = 0u8;
                            for (i, q) in d.iter_mut().enumerate() {
                                let (cx, cy, cz) = (x + (i & 1), y + (i >> 1 & 1), z + (i >> 2));
                                let ix = cz * sxy + cy * sx + cx;
                                if val[ix].is_nan() {
                                    val[ix] = part.dist_of(&close, at(cx, cy, cz), far);
                                }
                                *q = val[ix];
                                mask |= ((*q < 0.0) as u8) << i;
                            }
                            if mask == 0 || mask == 255 {
                                continue;
                            }
                            let mut s = V3::ZERO;
                            let mut k = 0.0;
                            for (a, b) in [(0, 1), (2, 3), (4, 5), (6, 7), (0, 2), (1, 3), (4, 6), (5, 7), (0, 4), (1, 5), (2, 6), (3, 7)] {
                                if (d[a] < 0.0) != (d[b] < 0.0) {
                                    let t = d[a] / (d[a] - d[b]);
                                    let q = |i: usize| v3((i & 1) as f32, (i >> 1 & 1) as f32, (i >> 2) as f32);
                                    s += q(a).lerp(q(b), t);
                                    k += 1.0;
                                }
                            }
                            ids[z * nx * ny + y * nx + x] = pos.len() as u32;
                            // Pull the vertex onto the true surface.
                            let mut p = at(x, y, z) + s * (cell / k);
                            for _ in 0..2 {
                                let (d, g) = part.grad_of(&close, p);
                                p = p - g * clamp(d, -cell * 0.6, cell * 0.6);
                            }
                            // Where a cut passes through this square of the grid,
                            // the vertex goes exactly onto its edge: a hem is a
                            // clean line, not a row of teeth.
                            let rim = part.edge(&close, p, cell).filter(|q| {
                                let l = *q - at(x, y, z);
                                [l.x, l.y, l.z].iter().all(|v| *v > -0.12 * cell && *v < 1.12 * cell)
                            });
                            if let Some(q) = rim {
                                p = q;
                            }
                            sharp.push(rim.is_some());
                            // Across a sharp cut the normal is shared out, which
                            // reads as a small bevel.
                            let e = cell * 0.22;
                            let g = part.grad_of(&close, p).1;
                            let side = M3::along(g, v3(0.31, 0.77, 0.55));
                            let g2 = g + part.grad_of(&close, p + side.x * e).1 + part.grad_of(&close, p - side.x * e + side.z * e).1;
                            pos.push(p);
                            nor.push(g2.norm());
                            cells.push([x, y, z]);
                        }
                    }
                }
                if pos.len() > from {
                    lumps.push(Lump { centre: c, from, to: pos.len() });
                }
            }
        }
    }
    let mut idx = Vec::with_capacity(pos.len() * 6);
    let id = |x: usize, y: usize, z: usize| ids[z * nx * ny + y * nx + x];
    let mut face = |q: [u32; 4], flip: bool| {
        if q.contains(&NONE) {
            return;
        }
        let q = if flip { [q[3], q[2], q[1], q[0]] } else { q };
        let l = |a: u32, b: u32| (pos[a as usize] - pos[b as usize]).len();
        let on = |a: u32, b: u32| sharp[a as usize] && sharp[b as usize];
        let (first, other) = (on(q[0], q[2]), on(q[1], q[3]));
        if if first == other { l(q[0], q[2]) <= l(q[1], q[3]) } else { first } {
            idx.extend([q[0], q[1], q[2], q[0], q[2], q[3]]);
        } else {
            idx.extend([q[1], q[2], q[3], q[1], q[3], q[0]]);
        }
    };
    for &[x, y, z] in &cells {
        let v = |i: usize| val[(z + (i >> 2)) * sxy + (y + (i >> 1 & 1)) * sx + x + (i & 1)];
        let a = v(0) < 0.0;
        if y > 0 && z > 0 && a != (v(1) < 0.0) {
            face([id(x, y - 1, z - 1), id(x, y, z - 1), id(x, y, z), id(x, y - 1, z)], !a);
        }
        if x > 0 && z > 0 && a != (v(2) < 0.0) {
            face([id(x - 1, y, z - 1), id(x - 1, y, z), id(x, y, z), id(x, y, z - 1)], !a);
        }
        if x > 0 && y > 0 && a != (v(4) < 0.0) {
            face([id(x - 1, y - 1, z), id(x, y - 1, z), id(x, y, z), id(x - 1, y, z)], !a);
        }
    }
    (pos, nor, idx, lumps, reach)
}

/// Writes primitives as polygons.
pub struct Poly<'a> {
    pub m: &'a mut Mesh,
    /// Copied into every vertex made; position and normal are filled in.
    pub like: Vtx,
}
impl Poly<'_> {
    pub fn vert(&mut self, p: V3, n: V3) -> u32 {
        let q = pack_n(n);
        self.m.v.push(Vtx { p: [p.x, p.y, p.z], n: [q[0], q[1], q[2], self.like.n[3]], f: [q[0], q[1], q[2], 127], ..self.like });
        self.m.v.len() as u32 - 1
    }
    /// A box with chamfered edges. `skip` leaves out faces nobody can see:
    /// bits for -x +x -y +y -z +z.
    pub fn block(&mut self, c: V3, h: V3, rot: &M3, r: f32, skip: u8) {
        let r = r.min(h.x * 0.45).min(h.y * 0.45).min(h.z * 0.45);
        let mut ix = [[0u32; 8]; 3];
        for (axis, row) in ix.iter_mut().enumerate() {
            for (i, q) in row.iter_mut().enumerate() {
                let s = [if i & 1 == 0 { -1.0 } else { 1.0 }, if i & 2 == 0 { -1.0 } else { 1.0 }, if i & 4 == 0 { -1.0 } else { 1.0f32 }];
                let e = |a: usize| if a == axis { 0.0 } else { r };
                let l = v3(s[0] * (h.x - e(0)), s[1] * (h.y - e(1)), s[2] * (h.z - e(2)));
                let n = [rot.x, rot.y, rot.z][axis] * s[axis];
                *q = self.vert(c + rot.apply(l), n);
            }
        }
        let faces = [[0usize, 4, 6, 2], [1, 3, 7, 5], [0, 1, 5, 4], [2, 6, 7, 3], [0, 2, 3, 1], [4, 5, 7, 6]];
        for (f, q) in faces.iter().enumerate() {
            if skip >> f & 1 == 0 {
                let r = &ix[f / 2];
                self.m.quad(r[q[0]], r[q[1]], r[q[2]], r[q[3]]);
            }
        }
        if r > 0.0 {
            // Edges along each axis, joining the two faces beside it.
            for axis in 0..3usize {
                let (u, w) = ((axis + 1) % 3, (axis + 2) % 3);
                for su in 0..2usize {
                    for sw in 0..2usize {
                        let base = su << u | sw << w;
                        let (a, b) = (base, base | 1 << axis);
                        let q = [ix[u][a], ix[u][b], ix[w][b], ix[w][a]];
                        if (su ^ sw) == 1 { self.m.quad(q[0], q[1], q[2], q[3]) } else { self.m.quad(q[3], q[2], q[1], q[0]) }
                    }
                }
            }
            for i in 0..8usize {
                let odd = (i & 1) ^ (i >> 1 & 1) ^ (i >> 2 & 1);
                let q = [ix[0][i], ix[1][i], ix[2][i]];
                if odd == 1 { self.m.tri(q[0], q[1], q[2]) } else { self.m.tri(q[2], q[1], q[0]) }
            }
        }
    }
    /// A solid of revolution about local Y: rings of (height, radius, normal up).
    pub fn lathe(&mut self, c: V3, rot: &M3, rings: &[(f32, f32, f32)], seg: usize) {
        let first = self.m.v.len() as u32;
        for &(y, r, up) in rings {
            let out = (1.0 - up * up).max(0.0).sqrt();
            for i in 0..seg {
                let a = i as f32 / seg as f32 * std::f32::consts::TAU;
                let (s, k) = a.sin_cos();
                self.vert(c + rot.apply(v3(k * r, y, s * r)), rot.apply(v3(k * out, up, s * out)));
            }
        }
        let n = seg as u32;
        for j in 0..rings.len() as u32 - 1 {
            for i in 0..n {
                let (a, b) = (first + j * n + i, first + j * n + (i + 1) % n);
                self.m.quad(a, a + n, b + n, b);
            }
        }
        for (ring, up) in [(0u32, false), (rings.len() as u32 - 1, true)] {
            let a = first + ring * n;
            for i in 1..n - 1 {
                if up { self.m.tri(a, a + i + 1, a + i) } else { self.m.tri(a, a + i, a + i + 1) }
            }
        }
    }
    pub fn prim(&mut self, p: &Prim, px: f32) {
        // Enough sides that the outline looks round at this size on screen.
        let sides = |r: f32| ((r / px).sqrt() * 5.0).clamp(6.0, 40.0) as usize;
        match p.shape {
            Shape::Box(h, r) => self.block(p.pos, h + v3(p.grow, p.grow, p.grow), &p.rot, r.max(0.004), 0),
            Shape::Cyl(h, r, e) => {
                let e = e.max(0.004).min(h * 0.5).min(r * 0.5);
                let q = 0.7071;
                self.lathe(p.pos, &p.rot, &[(-h, r - e, -1.0), (-h, r - e, -1.0), (-h + e * 0.3, r - e * 0.3, -q), (-h + e, r, 0.0), (h - e, r, 0.0), (h - e * 0.3, r - e * 0.3, q), (h, r - e, 1.0), (h, r - e, 1.0)], sides(r));
            }
            Shape::Cone(h, a, b) => {
                let mut v = vec![];
                let caps = if a.max(b) < px * 3.0 { 1 } else { 3 };
                let tip = |v: &mut Vec<(f32, f32, f32)>, y: f32, r: f32, from: f32, to: f32| {
                    for i in 0..=caps {
                        let t = mix(from, to, i as f32 / caps as f32);
                        v.push((y + t.sin() * r, (t.cos() * r).max(1e-4), t.sin()));
                    }
                };
                tip(&mut v, 0.0, a + p.grow, -1.5707, 0.0);
                tip(&mut v, h, b + p.grow, 0.0, 1.5707);
                self.lathe(p.pos, &p.rot, &v, sides(a.max(b)));
            }
            Shape::Ellipsoid(r) => {
                let first = self.m.v.len();
                let n = sides(r.x.max(r.y).max(r.z)).max(8);
                let m = n / 2 + 1;
                let v: Vec<_> = (0..=m).map(|i| (i as f32 / m as f32 - 0.5) * std::f32::consts::PI).map(|t| (t.sin(), t.cos().max(1e-4), t.sin())).collect();
                self.lathe(V3::ZERO, &M3::ID, &v, n);
                for q in &mut self.m.v[first..] {
                    let u = v3(q.p[0], q.p[1], q.p[2]);
                    let w = p.pos + p.rot.apply(u.mul_el(r));
                    let e = pack_n(p.rot.apply(v3(u.x / r.x, u.y / r.y, u.z / r.z)).norm());
                    q.p = [w.x, w.y, w.z];
                    q.n = [e[0], e[1], e[2], q.n[3]];
                    q.f = [e[0], e[1], e[2], 127];
                }
            }
            Shape::Torus(a, b) => {
                let (n, k) = (sides(a), sides(b).max(6));
                let first = self.m.v.len() as u32;
                for i in 0..n {
                    let (s, c) = (i as f32 / n as f32 * std::f32::consts::TAU).sin_cos();
                    for j in 0..k {
                        let (t, u) = (j as f32 / k as f32 * std::f32::consts::TAU).sin_cos();
                        let l = v3(c * u, t, s * u);
                        self.vert(p.pos + p.rot.apply(v3(c * a, 0.0, s * a) + l * b), p.rot.apply(l));
                    }
                }
                let (n, k) = (n as u32, k as u32);
                for i in 0..n {
                    for j in 0..k {
                        let q = |i: u32, j: u32| first + (i % n) * k + j % k;
                        self.m.quad(q(i, j), q(i, j + 1), q(i + 1, j + 1), q(i + 1, j));
                    }
                }
            }
        }
    }
}
