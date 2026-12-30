//! One person, ready for the graphics card: a skinned mesh made from a
//! [`Look`] in a fraction of a second.

use crate::body::{chains, sculpt, HEAD};
use crate::look::{mat, Look};
use crate::math::*;
use crate::mesh::*;
use crate::planes::facing;
use crate::sdf::*;
use crate::thin::{levels, thin, Limits};
use crate::skin::{mingle, seal, Bind};

#[derive(Clone, Debug)]
pub struct Model {
    pub mesh: Mesh,
    pub bind: Bind,
    /// Head centre at rest, and the length that is one unit of the face map.
    pub head: [f32; 4],
}

/// One skin, or one garment: a trunk and the limbs that run on from it. Where
/// they meet there is no edge to draw; a ring there makes a doll.
fn kin(a: &Part, b: &Part) -> bool {
    let of = |g: u8| if a.mat == mat::SKIN { g <= 3 } else { matches!(g, 32 | 33 | 40 | 44) };
    a.mat == b.mat && of(a.line_group) && of(b.line_group)
}

/// One part as seen from a block: which it is, how far its surface is from the
/// middle of the block, and those of its primitives that can matter there.
struct Seen {
    i: usize,
    off: f32,
    pace: f32,
    list: Near,
}
/// What can matter near one block. A distance changes no faster
/// than one moves, so from a point `t` away from the middle nothing is nearer
/// than its `off` less `t`: no question below asks a part that cannot
/// better the answer it has. That is most of them.
struct Around {
    c: V3,
    list: Vec<Seen>,
}
impl Around {
    fn new(parts: &[Part], c: V3, r: f32) -> Around {
        let mut list = vec![];
        for (i, q) in parts.iter().enumerate() {
            if (c - q.bound.0).len() - q.bound.1 < r {
                let mut near = Near::default();
                q.close(c, r, &mut near);
                if !near.list.is_empty() {
                    let pace = near.list.iter().fold(1.0, |m: f32, l| m.max(l.pace));
                    list.push(Seen { i, pace, off: q.dist_of(&near, c, f32::MAX), list: near });
                }
            }
        }
        Around { c, list }
    }
    /// The nearest of the parts `of` picks, if any is within `far`.
    #[inline]
    fn least(&self, parts: &[Part], p: V3, far: f32, of: impl Fn(usize, &Part) -> bool) -> f32 {
        let t = (p - self.c).len();
        let mut d = far;
        for s in &self.list {
            let q = &parts[s.i];
            if s.off - t * s.pace < d && (p - q.bound.0).len() - q.bound.1 < d && of(s.i, q) {
                d = d.min(q.dist_of(&s.list, p, d));
            }
        }
        d
    }
    /// Distance to the nearest part, if any is within `far`. With `own`, what
    /// runs on from that part does not count. What hangs loose shuts out no
    /// light, nor is any shut out from it: it is somewhere else by the time it is
    /// looked at.
    fn near(&self, parts: &[Part], own: Option<usize>, loose: bool, p: V3, far: f32) -> f32 {
        self.least(parts, p, far, |i, q| q.free == loose && !own.is_some_and(|o| o != i && kin(q, &parts[o])))
    }
    /// How far to the nearest piece of something else.
    fn seam(&self, parts: &[Part], own: usize, p: V3, s: f32) -> i8 {
        let (far, o) = (0.03 * s, &parts[own]);
        // Nor does it draw a line round where it happens to hang.
        let d = self.least(parts, p, far, |i, q| i != own && q.free == o.free && !kin(q, o) && (q.mat != o.mat || q.line_group != o.line_group));
        (d.max(0.0) / far * 127.0) as i8
    }
    /// How heavy the outline is here. A limb takes over from the trunk's
    /// outline as it comes clear of it, like a brush being put down.
    fn weight(&self, parts: &[Part], own: usize, p: V3, s: f32) -> f32 {
        let o = &parts[own];
        // The trunk keeps its line right up to the limb that covers it.
        let limb = |g: u8| matches!(g, 2 | 3 | 32 | 33);
        let far = if limb(o.line_group) { 0.040 } else { 0.012 } * s;
        smoothstep(0.004 * s, far, self.least(parts, p, far, |i, q| i != own && limb(q.line_group) != limb(o.line_group) && kin(q, o)))
    }
    /// Is it inside any of the parts `of` picks, by as much as `of` says?
    fn within(&self, parts: &[Part], p: V3, of: impl Fn(usize, &Part) -> Option<f32>) -> bool {
        let t = (p - self.c).len();
        self.list.iter().any(|s| s.off - t * s.pace < 0.0 && (p - parts[s.i].bound.0).len() < parts[s.i].bound.1 && of(s.i, &parts[s.i]).is_some_and(|deep| parts[s.i].dist_of(&s.list, p, 0.0) < deep))
    }
    /// Openness and crease for a point on the surface of part `own`.
    fn shade(&self, parts: &[Part], own: usize, p: V3, n: V3, s: f32) -> (u8, i8) {
        let mut open = 0.0;
        for (h, w) in [(0.034, 0.42), (0.110, 0.58)] {
            let h = h * s;
            open += w * clamp(self.near(parts, None, parts[own].free, p + n * h, h) / h, 0.0, 1.0);
        }
        let h = 0.0105 * s;
        let dip = 1.0 - clamp(self.near(parts, Some(own), parts[own].free, p + n * h, h) / h, 0.0, 1.0);
        let h2 = 0.0080 * s;
        let edge = match self.list.iter().find(|q| q.i == own) {
            Some(q) => 1.0 - clamp(-parts[own].dist_of(&q.list, p - n * h2, 0.0) / h2, 0.0, 1.0),
            None => 0.0,
        };
        let k = clamp(edge * 1.4 - dip * 1.9, -1.0, 1.0);
        ((clamp(open, 0.0, 1.0) * 255.0) as u8, (k * 127.0) as i8)
    }
}

/// Shadow and crease are measured one vertex at a time, and a net a centimetre
/// wide turns their edges into saw teeth. Shared out between neighbours they
/// become a curve again: a brush mark, not a row of triangles. Vertices that
/// lie under something else were never measured; they take after the nearest
/// that were, or every strap and collar would be fringed with black.
fn settle(tone: &mut [(u8, i8)], hidden: &[bool], idx: &[u32], rounds: usize) {
    let mut known: Vec<bool> = hidden.iter().map(|h| !h).collect();
    for _ in 0..3 {
        let mut add: Vec<(u32, [f32; 3])> = vec![];
        let mut at: std::collections::HashMap<u32, usize> = Default::default();
        for t in idx.chunks_exact(3) {
            for (i, j) in [(0, 1), (1, 2), (2, 0), (1, 0), (2, 1), (0, 2)] {
                if !known[t[i] as usize] && known[t[j] as usize] {
                    let k = *at.entry(t[i]).or_insert_with(|| {
                        add.push((t[i], [0.0; 3]));
                        add.len() - 1
                    });
                    let (q, s) = (tone[t[j] as usize], &mut add[k].1);
                    *s = [s[0] + q.0 as f32, s[1] + q.1 as f32, s[2] + 1.0];
                }
            }
        }
        for (i, s) in add {
            tone[i as usize] = ((s[0] / s[2]) as u8, (s[1] / s[2]) as i8);
            known[i as usize] = true;
        }
    }
    let mut a: Vec<[f32; 2]> = tone.iter().map(|t| [t.0 as f32, t.1 as f32]).collect();
    let mut sum = vec![[0.0f32; 3]; a.len()];
    for _ in 0..rounds {
        for (s, a) in sum.iter_mut().zip(&a) {
            *s = [a[0] * 2.0, a[1] * 2.0, 2.0];
        }
        for t in idx.chunks_exact(3) {
            for (i, j) in [(0, 1), (1, 2), (2, 0)] {
                let (i, j) = (t[i] as usize, t[j] as usize);
                if known[j] {
                    let q = a[j];
                    let s = &mut sum[i];
                    *s = [s[0] + q[0], s[1] + q[1], s[2] + 1.0];
                }
            }
        }
        for ((a, s), h) in a.iter_mut().zip(&sum).zip(&known) {
            if *h {
                *a = [s[0] / s[2], s[1] / s[2]];
            }
        }
    }
    for (t, a) in tone.iter_mut().zip(&a) {
        *t = (a[0].round() as u8, a[1].round() as i8);
    }
}

/// Parts are independent, so a caller with several hands can share them out.
pub fn part_mesh(parts: &[Part], i: usize, bind: &Bind, detail: f32) -> Mesh {
    let part = &parts[i];
    let s = bind.skel.s;
    let (pos, nor, idx, lumps, reach) = net(part, part.cell * detail);
    // Ink wants the big shape: smooth over about three centimetres of cloth
    // or muscle, but keep the planes of a face.
    let reach_f = if part.mat == mat::FACE { 0.007 } else { 0.026 } * s;
    let mut form = broad(&nor, &idx, ((reach_f / (part.cell * detail)).powi(2) * 1.5).round().clamp(1.0, if part.mat == mat::METAL { 2.0 } else { 40.0 }) as usize);
    let block = if part.mat == mat::METAL || part.mat == mat::FACE { 0.0 } else { 0.80 };
    // What lies well under another part can never be seen.
    let deep = if part.mat == mat::SKIN || part.mat == mat::FACE { -0.0035 } else { -0.007 } * s;
    let mut hidden = vec![false; pos.len()];
    let mut under = vec![false; pos.len()];
    let mut tone = vec![(0u8, 0i8); pos.len()];
    let mut seams = vec![127i8; pos.len()];
    let mut heavy = vec![1.0f32; pos.len()];
    for l in &lumps {
        let a = Around::new(parts, l.centre, reach + 0.115 * s);
        for k in l.from..l.to {
            let p = pos[k];
            hidden[k] = a.within(parts, p, |j, q| (j != i && q.free == part.free && (q.line_group != part.line_group || q.mat != part.mat)).then(|| if kin(q, part) { -0.020 * s } else { deep }));
            // Under its own trunk a limb is not under anything: no line there,
            // and enough of it goes on inside that no pose can pull them apart.
            let own = hidden[k] && a.within(parts, p, |j, q| (j != i && kin(q, part)).then_some(0.0));
            seams[k] = if hidden[k] && !own { 0 } else { a.seam(parts, i, p, s) };
            heavy[k] = a.weight(parts, i, p, s);
            // Just under a strap or a hem the sky is shut out, but nobody sees
            // that; what shows is the cloth beside it.
            under[k] = hidden[k] || (part.mat != mat::FACE && seams[k] == 0);
            if !under[k] {
                tone[k] = a.shade(parts, i, p, nor[k], s);
            }
        }
    }
    settle(&mut tone, &under, &idx, if part.mat == mat::FACE { 1 } else { 3 });
    let mut map = vec![u32::MAX; pos.len()];
    let mut m = Mesh::default();
    let [pat, size] = part.bump.code();
    let mut zones: Vec<u8> = part.prims.iter().map(|p| p.zone).collect();
    zones.sort();
    zones.dedup();
    for t in idx.chunks(3) {
        if t.iter().all(|i| hidden[*i as usize]) {
            continue;
        }
        for &i in t {
            let k = i as usize;
            if map[k] == u32::MAX {
                map[k] = m.v.len() as u32;
                let (p, n) = (pos[k], nor[k]);
                let mut w = vec![];
                let mut share: Vec<(u8, f32)> = vec![];
                if zones.len() == 1 {
                    share.push((zones[0], 1.0));
                    mingle(&mut w, &bind.weigh(p, zones[0]), 1.0);
                } else {
                    let mut d: Vec<f32> = vec![f32::MAX; zones.len()];
                    for q in &part.prims {
                        let z = zones.iter().position(|z| *z == q.zone).unwrap();
                        d[z] = d[z].min(q.dist(p));
                    }
                    let lo = d.iter().copied().fold(f32::MAX, f32::min);
                    for (z, d) in zones.iter().zip(&d) {
                        let k = (1.0 - (d - lo) / (0.034 * s)).max(0.0);
                        if k > 0.0 {
                            share.push((*z, k * k));
                            mingle(&mut w, &bind.weigh(p, *z), k * k);
                        }
                    }
                }
                if block > 0.0 {
                    let mut f = V3::ZERO;
                    for (z, q) in &share {
                        f += facing(bind, p, form[k], *z).unwrap_or(form[k]) * *q;
                    }
                    form[k] = form[k].lerp(f.norm(), block).norm();
                }
                let (b, w) = seal(w);
                let (open, crease) = tone[k];
                let q = part.frame.unapply(p - part.origin) * (32767.0 / 2.0);
                let nn = pack_n(n);
                let ff = pack_n(form[k]);
                m.v.push(Vtx {
                    p: [p.x, p.y, p.z],
                    n: [nn[0], nn[1], nn[2], crease],
                    m: [part.mat, open, pat, size],
                    b,
                    w,
                    q: [q.x as i16, q.y as i16, q.z as i16, (part.line * heavy[k] * 8192.0) as i16],
                    f: [ff[0], ff[1], ff[2], seams[k]],
                });
            }
        }
        m.i.extend(t.iter().map(|i| map[*i as usize]));
    }
    let face = part.mat == mat::FACE || part.mat == mat::EYE || part.mat == mat::LIP;
    thin(&mut m, if face { Limits { drift: 0.00016 * s, edge: 0.016 * s, turn: 0.965, fuss: 1.0 } } else { Limits { drift: 0.00045 * s, edge: 0.045 * s, turn: 0.90, fuss: 1.0 } });
    m
}

impl Model {
    /// `detail` stretches the grid: 1 for heroes, more for crowds.
    pub fn new(l: &Look, detail: f32) -> Model {
        let bind = Bind { fist: l.fists(), ..Bind::new(&l.build, chains(l)) };
        let parts = sculpt(l, &bind.skel, &bind.chains);
        let mut mesh = Mesh::default();
        for i in 0..parts.len() {
            mesh.join(&part_mesh(&parts, i, &bind, detail));
        }
        mesh.join(&crate::cloth::sheets(l, &bind));
        Model::coarsen(&mut mesh, bind.skel.s);
        Model::wrap(mesh, bind, l)
    }
    /// A whole gang in one mesh: first what all of them have in common, then
    /// for each, the first being `l` itself, what only he has. Every piece has
    /// its own levels of detail, and `Mesh::cuts` says where each begins.
    pub fn family(l: &Look, kin: &[Look], detail: f32) -> Model {
        if kin.is_empty() {
            return Model::new(l, detail);
        }
        let bind = Bind { fist: l.fists(), ..Bind::new(&l.build, chains(l)) };
        // Nobody's hair may add a bone: they share the skeleton as well.
        let all: Vec<Vec<Part>> = std::iter::once(l).chain(kin).map(|l| sculpt(l, &bind.skel, &bind.chains)).collect();
        let names: Vec<Vec<String>> = all.iter().map(|v| v.iter().map(|p| format!("{p:?}")).collect()).collect();
        let shared = |n: &String| names.iter().all(|v| v.contains(n));
        let common: Vec<Part> = all[0].iter().zip(&names[0]).filter(|(_, n)| shared(n)).map(|(p, _)| p.clone()).collect();
        let mut mesh = Mesh::default();
        let mut piece = Mesh::default();
        for i in 0..common.len() {
            piece.join(&part_mesh(&common, i, &bind, detail));
        }
        piece.join(&crate::cloth::sheets(l, &bind));
        let mut add = |mut piece: Mesh| {
            Model::coarsen(&mut piece, bind.skel.s);
            let (v0, i0) = (mesh.v.len() as u32, mesh.i.len() as u32);
            let end = piece.i.len() as u32;
            mesh.v.extend(piece.v);
            mesh.i.extend(piece.i.iter().map(|i| i + v0));
            mesh.cuts.extend(piece.cuts.iter().chain([&end]).map(|c| c + i0));
        };
        add(piece);
        for (k, (parts, names)) in all.iter().zip(&names).enumerate() {
            let mut piece = Mesh::default();
            // The look itself is what portraits are made of. The others are met
            // in the street, and need not be cut as fine.
            let detail = if k == 0 { detail } else { detail * 1.5 };
            for i in (0..parts.len()).filter(|i| !shared(&names[*i])) {
                piece.join(&part_mesh(parts, i, &bind, detail));
            }
            add(piece);
        }
        Model::wrap(mesh, bind, l)
    }
    pub fn coarsen(mesh: &mut Mesh, s: f32) {
        if mesh.v.is_empty() {
            mesh.cuts = vec![0, 0];
            return;
        }
        levels(mesh, &[Limits { drift: 0.0013 * s, edge: 0.080 * s, turn: 0.76, fuss: 0.4 }, Limits { drift: 0.0036 * s, edge: 0.130 * s, turn: 0.30, fuss: 0.0 }]);
    }
    pub fn wrap(mesh: Mesh, bind: Bind, l: &Look) -> Model {
        let h = bind.skel.head;
        let head = [h.x, h.y, h.z, bind.skel.s * l.build.head * HEAD];
        Model { mesh, bind, head }
    }
}

/// Meshes travel between copies of the engine as plain bytes.
impl Mesh {
    pub fn pack(&self, out: &mut Vec<u8>) {
        out.extend((self.v.len() as u32).to_le_bytes());
        out.extend((self.i.len() as u32).to_le_bytes());
        out.extend((self.cuts.len() as u32).to_le_bytes());
        out.extend(self.cuts.iter().flat_map(|i| i.to_le_bytes()));
        out.extend(self.bytes());
        out.extend(self.i.iter().flat_map(|i| i.to_le_bytes()));
    }
    pub fn unpack(b: &[u8]) -> Option<Mesh> {
        let n = |at: usize| Some(u32::from_le_bytes(b.get(at..at + 4)?.try_into().ok()?) as usize);
        let (nv, ni, nc) = (n(0)?, n(4)?, n(8)?);
        let words = |b: &[u8]| b.chunks(4).map(|c| u32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect::<Vec<u32>>();
        let (cuts, b) = b.get(12..)?.split_at_checked(nc * 4)?;
        let size = std::mem::size_of::<Vtx>();
        let v = b.get(..nv * size)?;
        let mut m = Mesh { v: vec![Vtx::default(); nv], i: words(b.get(nv * size..nv * size + ni * 4)?), cuts: words(cuts) };
        // Vtx is plain old data: any bytes make one.
        unsafe { std::ptr::copy_nonoverlapping(v.as_ptr(), m.v.as_mut_ptr() as *mut u8, v.len()) };
        (m.i.iter().all(|i| (*i as usize) < nv) && m.cuts.iter().all(|c| *c as usize <= ni)).then_some(m)
    }
}
