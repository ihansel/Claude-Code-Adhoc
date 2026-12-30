//! The tailor: turns a [`Look`] into sculpted parts, once, in the bind pose.
//!
//! Lengths are metres on a 1.82 m body and scale with it. In the bind pose X is
//! forward, Y up and +Z the character's right, which is also the near side.

use crate::look::{mat, Look};
use crate::math::*;
use crate::rig::*;
use crate::sdf::*;
use crate::skin::{finger, zone};

mod armour;
mod clothes;
mod drowned;
mod gear;
mod hair;
mod hands;
mod hats;
mod head;
mod trade;
mod trunk;

/// A hanging thing with its own motion: ponytail, scarf end, coat tail.
#[derive(Clone, Debug)]
pub struct ChainSpec {
    pub kind: ChainKind,
    pub anchor: Anchor,
    pub at: V3,
    pub dir: V3,
    pub segs: usize,
    pub len: f32,
    pub stiff: f32,
    /// Thickness at the root.
    pub r: f32,
    /// Cloth over the thighs, for whatever hangs against them.
    pub pad: f32,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ChainKind {
    Hair,
    Braid,
    /// A tail of hair with some weight to it: it hangs down the back, streams
    /// out behind a run, and stands up for nobody but a high kick.
    Whip,
    /// A beard long enough to swing.
    Beard,
    Cloth,
    Coat,
    /// A sheet hanging in front.
    Apron,
    /// A pole on the back: stiff, but it gives way when its owner lies on it.
    /// It comes first of all chains.
    Mast,
}
#[derive(Clone, Copy, Debug)]
pub enum Anchor {
    Head,
    Neck,
    Pelvis,
}
impl ChainSpec {
    pub fn frame(&self, k: &Skel) -> M3 {
        match self.anchor {
            Anchor::Head => k.rh,
            Anchor::Neck => k.rc,
            Anchor::Pelvis => k.rp,
        }
    }
    pub fn root(&self, k: &Skel) -> (V3, V3) {
        let o = match self.anchor {
            Anchor::Head => k.head,
            Anchor::Neck => k.neck,
            Anchor::Pelvis => k.pelvis,
        };
        let m = self.frame(k);
        (o + m.apply(self.at * k.s), m.apply(self.dir).norm())
    }
}

/// Small heads on big shoulders make giants; this is as small as a face can be
/// and still read across a street.
pub const HEAD: f32 = 1.02;

/// How much wider than usual an apron has to be cut.
fn bib(b: &Build) -> f32 {
    (0.86 * b.waist).max(1.0)
}

pub fn chains(l: &Look) -> Vec<ChainSpec> {
    let mut v = vec![];
    let h = l.build.head * HEAD;
    let pad = match l.legs.as_str() {
        "baggy" => 0.034,
        "cargo" | "overalls" => 0.021,
        "tights" => 0.004,
        _ => 0.014,
    };
    let mut add = |kind, anchor, at: V3, dir: V3, segs, len, stiff, r| v.push(ChainSpec { kind, anchor, at, dir, segs, len, stiff, r, pad });
    if l.has("horns") {
        add(ChainKind::Mast, Anchor::Neck, v3(-0.165, -0.320, 0.0), v3(-0.097, 1.0, 0.0), 1, 0.780, 1.0, 0.150);
    }
    match l.hair.as_str() {
        "ponytail" => add(ChainKind::Hair, Anchor::Head, v3(-0.104, 0.090, 0.0) * h, v3(-1.0, 0.55, 0.0), 8, 0.078, 0.03, 0.060),
        "whip" => add(ChainKind::Whip, Anchor::Head, v3(-0.108, 0.052, 0.0) * h, v3(-1.0, 0.05, 0.0), 11, 0.078, 0.04, 0.056),
        "braid" => add(ChainKind::Braid, Anchor::Head, v3(-0.106, 0.070, 0.0) * h, v3(-1.0, 0.1, 0.0), 13, 0.060, 0.07, 0.027),
        "twintails" => {
            for z in [1.0f32, -1.0] {
                add(ChainKind::Hair, Anchor::Head, v3(-0.045, 0.070, 0.082 * z) * h, v3(-0.5, 0.1, 0.8 * z), 6, 0.060, 0.03, 0.030);
            }
        }
        "waves" => {
            for z in [-0.046, 0.0, 0.046] {
                add(ChainKind::Hair, Anchor::Head, v3(-0.074, -0.004, z) * h, v3(-0.32, -1.0, z * 5.0), 6, 0.070, 0.12, 0.046);
            }
        }
        "long" => {
            for z in [-0.056, 0.0, 0.056] {
                add(ChainKind::Hair, Anchor::Head, v3(-0.070, -0.010, z) * h, v3(-0.4, -1.0, z * 3.0), 6, 0.058, 0.10, 0.046);
            }
        }
        "dreads" => {
            for i in 0..7 {
                let a = (i as f32 - 3.0) * 0.44;
                add(ChainKind::Braid, Anchor::Head, v3(-0.052 - 0.050 * a.cos(), 0.026, 0.080 * a.sin()) * h, v3(-0.7 * a.cos(), -0.7, 0.8 * a.sin()), 6, 0.050, 0.06, 0.017);
            }
        }
        _ => {}
    }
    if l.has("seabeard") {
        add(ChainKind::Beard, Anchor::Head, v3(0.052, -0.098, 0.0) * h, v3(0.34, -1.0, 0.0), 7, 0.074, 0.08, 0.094);
    }
    if l.hat == "bandana" {
        for z in [0.012, -0.018] {
            add(ChainKind::Cloth, Anchor::Head, v3(-0.106, 0.040, z) * h, v3(-1.0, -0.2, z * 5.0), 5, 0.050, 0.05, 0.016);
        }
    }
    if l.has("scarf") {
        for (z, n) in [(-0.034, 9), (-0.066, 7)] {
            // Tied on the far side, or a high kick lays it across the eyes.
            add(ChainKind::Cloth, Anchor::Neck, v3(-0.084, 0.026, z), v3(-1.0, -0.3, z * 4.0), n, 0.082, 0.04, 0.036);
        }
    }
    if l.has("sash") {
        for (z, n) in [(0.070, 6), (0.115, 7)] {
            add(ChainKind::Cloth, Anchor::Pelvis, v3(0.100 + pad, 0.030, z), v3(0.4, -1.0, 0.3), n, 0.072, 0.05, 0.050);
        }
    }
    if l.has("apron") {
        // As wide as he is: on a big man it is the biggest flat there is.
        let (q, w) = (l.build.belly, bib(&l.build));
        for z in [-0.165f32, 0.0, 0.165] {
            add(ChainKind::Apron, Anchor::Pelvis, v3(0.142 + 0.072 * q - 1.6 * z * z, 0.085, z * w), v3(0.25, -1.0, z * w), 6, 0.080 * w, 0.16, 0.040);
        }
    }
    if l.over == "gown" {
        // Tight to the knee, then not. Slit up the leading thigh.
        let b = &l.build;
        let (wx, wz) = ((0.098 * b.waist).max(0.096) + 0.012, (0.122 * b.hips).max(0.112) + 0.012);
        // Where each chain leaves the hip, and which way it falls.
        for (deg, to, out) in [(140.0f32, 146.0f32, 0.16), (214.0, 204.0, 0.26), (300.0, 296.0, 0.12), (66.0, 70.0, 0.20), (50.0, 12.0, 0.14)] {
            let ((z, x), (tz, tx)) = (deg.to_radians().sin_cos(), to.to_radians().sin_cos());
            add(ChainKind::Coat, Anchor::Pelvis, v3(x * wx, 0.055, z * wz), v3(tx * out, -1.0, tz * out), 6, 0.170 * b.leg_len * 5.0 / 6.0, 0.12, 0.040);
        }
    }
    if l.over == "tabard" {
        for (at, dir) in armour::skirts(&l.build) {
            add(ChainKind::Apron, Anchor::Pelvis, at, dir, 5, 0.088 * l.build.leg_len, 0.10, 0.040);
        }
    }
    if l.over == "bell" {
        for (at, dir, segs, len, stiff) in trade::bell(&l.build) {
            add(ChainKind::Coat, Anchor::Pelvis, at, dir, segs, len, stiff, 0.040);
        }
    }
    if l.over == "cloak" || l.has("cape") && !matches!(l.over.as_str(), "coat" | "robe" | "oilskin" | "gown" | "bell") {
        // From one point of the shoulders round the back to the other. It hangs
        // wider than whoever wears it, which is what it is for.
        let w = 0.186 * l.build.shoulders.max(0.8);
        for (x, z, d) in [(-0.120, 0.70f32, v3(-0.38, -1.0, 0.34)), (-0.150, 0.0, v3(-0.46, -1.0, 0.0)), (-0.120, -0.70, v3(-0.38, -1.0, -0.34)), (0.010, 1.0, v3(-0.08, -1.0, 0.36)), (0.010, -1.0, v3(-0.08, -1.0, -0.36))] {
            add(ChainKind::Coat, Anchor::Neck, v3(x, 0.004 - 0.030 * z.abs(), z * w), d, 7, 0.196 * l.build.leg_len.max(1.0), 0.10, 0.040);
        }
    }
    if matches!(l.over.as_str(), "coat" | "robe" | "oilskin") {
        // Hung clear of the hips, so that nothing pokes through.
        // The skirt is cut in one with the body: it leaves the waist where the
        // bodice ends, and its front edges sweep back off the leading leg.
        let b = &l.build;
        let (wx, wz) = if b.belly > 0.0 { ((0.094 * b.waist).max(0.100 + 0.040 * b.belly), (0.114 * b.waist).max(0.140 + 0.050 * b.belly)) } else { (0.094 * b.waist, 0.114 * b.waist) };
        // Clear of the seat and of whatever trousers go under it.
        let ease = 0.022 + match l.legs.as_str() { "cargo" | "overalls" => 0.014, "baggy" => 0.024, "tights" => 0.0, _ => 0.008 };
        let (wx, wz) = (wx.max(0.092) + ease, wz.max(0.112) + ease);
        let len = if l.over == "oilskin" { 0.178 * b.leg_len } else if l.has("long") { 0.172 } else if l.over == "robe" { 0.108 } else { 0.138 };
        // An oilskin is a tube with a slit in it: it hangs on him like a wet sail
        // on a mast.
        let (mast, near) = if l.over == "oilskin" { (0.24, -0.16) } else { (1.0, 1.0) };
        for (x, z, d) in [(-0.74, 0.74, v3(-0.30, -1.0, 0.44)), (-1.0, 0.0, v3(-0.38, -1.0, 0.0)), (-0.74, -0.74, v3(-0.30, -1.0, -0.44)), (0.88, 0.66 * near, v3(0.14, -1.0, 0.34)), (0.88, -0.66 * near, v3(0.14, -1.0, -0.34))] {
            let d = v3(d.x * mast, d.y, d.z * mast);
            add(ChainKind::Coat, Anchor::Pelvis, v3(x * wx, 0.100, z * wz), d, 6, len * 5.0 / 6.0, 0.10, 0.040);
        }
    }
    // An apron hangs clear of the knees, the more so the thicker they are.
    v.iter_mut().filter(|c| c.kind == ChainKind::Apron).for_each(|c| c.pad += 0.022 * bib(&l.build));
    v
}

fn e(c: V3, r: V3, k: f32) -> Prim {
    Prim::new(Shape::Ellipsoid(r), M3::ID, c, k)
}
fn er(c: V3, r: V3, rot: M3, k: f32) -> Prim {
    Prim::new(Shape::Ellipsoid(r), rot, c, k)
}
fn cone(a: V3, b: V3, r1: f32, r2: f32, k: f32) -> Prim {
    Prim::bone(a, b, r1, r2, k)
}
fn block(c: V3, h: V3, r: f32, rot: M3, k: f32) -> Prim {
    Prim::new(Shape::Box(h, r), rot, c, k)
}
fn ring(c: V3, axis: V3, a: f32, b: f32, k: f32) -> Prim {
    Prim::new(Shape::Torus(a, b), M3::along(axis, v3(1.0, 0.0, 0.0)), c, k)
}
/// A tapering curl through several points.
fn lock(p: &mut Part, pts: &[V3], r0: f32, r1: f32, k: f32) {
    let n = pts.len() - 1;
    for i in 0..n {
        let t = |i: usize| mix(r0, r1, (i as f32 / n as f32).powf(1.3));
        p.prims.push(cone(pts[i], pts[i + 1], t(i), t(i + 1), if i == 0 { k } else { r1.max(0.004) }));
    }
}
/// Cloth pushed up a limb, falling in the zigzag a pen would give it: each fold
/// leans the other way from the last and ends in a point against it.
#[allow(clippy::too_many_arguments)]
fn rucks(v: &mut Vec<Prim>, a: V3, b: V3, r: (f32, f32), t: (f32, f32), n: usize, amp: f32, seed: u32, z: u8) {
    let d = (b - a).norm();
    let mut q = Rng::new(seed);
    for i in 0..n {
        let u = mix(t.0, t.1, (i as f32 + 0.5) / n as f32) + q.range(-0.015, 0.015);
        let lean = if (i + seed as usize) & 1 == 0 { 1.0 } else { -1.0 };
        let tilt = v3(lean * q.range(0.38, 0.62), 0.0, lean * q.range(0.10, 0.40));
        let m = amp * q.range(0.85, 1.30);
        v.push(ring(a.lerp(b, u), (d + tilt).norm(), mix(r.0, r.1, u) - m * 0.30, m * 0.92, amp * 1.15).of(z));
    }
}
/// A flat tapering blade of hair from `a` to `b`: `w` across, `t` through,
/// its broad side facing `up`.
fn blade(v: &mut Vec<Prim>, a: V3, b: V3, up: V3, w: f32, t: f32, k: f32) {
    let d = b - a;
    let m = M3::along(d, up);
    // A long body that carries the width, and a point.
    v.push(er(a.lerp(b, 0.34), v3(t, d.len() * 0.46, w), m, k));
    v.push(er(a.lerp(b, 0.66), v3(t * 0.72, d.len() * 0.40, w * 0.52), m, k * 0.6));
}

/// How far a set wave stands forward at this height on the head, in face
/// units. The shader draws the same one.
fn wave(y: f32) -> f32 {
    0.0135 * (y * 46.0 + 0.6).sin() * smoothstep(0.10, -0.06, y)
}

struct Tailor<'a> {
    l: &'a Look,
    b: &'a Build,
    k: &'a Skel,
    s: f32,
    out: Vec<Part>,
    /// The body's own shape, for clothes to be cut around.
    torso: Vec<Prim>,
    /// Hair on the skull that runs on, in one piece, into hair that hangs.
    mane: Option<Part>,
    /// What a pole on the back moves with: its own chain, or the chest if only
    /// one of a gang carries it, for the chains are the whole gang's.
    mast: u8,
}

/// Everything that makes up one person.
pub fn sculpt(l: &Look, k: &Skel, chain: &[(ChainSpec, Vec<V3>)]) -> Vec<Part> {
    let mut t = Tailor { l, b: &l.build, k, s: k.s, out: Vec::with_capacity(60), torso: vec![], mane: None, mast: if chain.first().is_some_and(|c| c.0.kind == ChainKind::Mast) { zone::CHAIN } else { zone::CHEST } };
    t.trunk();
    t.legs();
    t.arms();
    t.tops();
    t.outer();
    t.armour();
    t.gear();
    t.trade();
    t.oilskin();
    t.head();
    t.hang(chain);
    let mut parts = t.out;
    for p in &mut parts {
        p.finish();
    }
    parts
}

impl Tailor<'_> {
    fn ch(&self, x: f32, y: f32, z: f32) -> V3 {
        self.k.chest + v3(x, y, z) * self.s
    }
    fn pe(&self, x: f32, y: f32, z: f32) -> V3 {
        self.k.pelvis + v3(x, y, z) * self.s
    }
    fn v(&self, x: f32, y: f32, z: f32) -> V3 {
        v3(x, y, z) * self.s
    }
    fn put(&mut self, p: Part) {
        self.out.push(p);
    }
    /// Where a line from outside first meets the body, `grow` above the skin.
    fn onto(&self, from: V3, dir: V3, grow: f32) -> V3 {
        let body = Part::new(mat::SKIN).shell(&self.torso, grow * self.s);
        let d = dir.norm();
        let mut p = from;
        for _ in 0..40 {
            let q = body.dist(p);
            if q < 0.0006 {
                break;
            }
            p += d * (q * 0.8);
        }
        p
    }
    /// Opens a garment for the neck only, so that it climbs the shoulders.
    fn throat(&self, p: Part, r: f32) -> Part {
        let nk = self.b.neck.max(0.8);
        p.cut(Cut::Outside(e(self.k.neck + self.v(0.008, 0.070, 0.0), self.v(r * nk + 0.004, 0.100, r * nk), 0.0)))
    }
    fn waist(&self) -> f32 {
        self.k.pelvis.y + 0.050 * self.s
    }
    fn above(&self, y: f32) -> Cut {
        Cut::Plane(v3(0.0, -1.0, 0.0), -y)
    }
    fn below(&self, y: f32) -> Cut {
        Cut::Plane(v3(0.0, 1.0, 0.0), y)
    }

    fn hang(&mut self, chain: &[(ChainSpec, Vec<V3>)]) {
        let s = self.s;
        if let Some(mut q) = self.mane.take() {
            // Three chains, one body of hair: it swells and draws in with the
            // waves that are drawn on it, and turns up at the end.
            for (i, (spec, pts)) in chain.iter().enumerate().filter(|(_, c)| c.0.kind == ChainKind::Hair) {
                let n = (pts.len() - 1) as f32;
                let at = |t: f32| {
                    let x = t * n;
                    let j = (x as usize).min(pts.len() - 2);
                    let p = pts[j].lerp(pts[j + 1], x - j as f32);
                    let y = (p.y - self.k.head.y) / (s * self.b.head * HEAD);
                    p + v3(wave(y) * 1.2 + 0.050 * (t - 0.80).max(0.0) * 5.0 * (t - 0.80).max(0.0) * 5.0, 0.0, 0.0) * s
                };
                let r = |t: f32| spec.r * s * (1.02 + 0.34 * (t * 2.4).sin() - 0.95 * t * t * t);
                for j in 0..11 {
                    let (a, b) = (j as f32 / 11.0, (j + 1) as f32 / 11.0);
                    q.prims.push(cone(at(a), at(b), r(a), r(b).max(0.004 * s), 0.034 * s).of(zone::CHAIN + i as u8));
                }
            }
            self.put(q);
        }
        for (i, (spec, pts)) in chain.iter().enumerate() {
            let z = zone::CHAIN + i as u8;
            let n = pts.len() - 1;
            let mut p = Part::new(mat::HAIR).group(120).cell(0.0085 * s);
            p.free = true;
            let r0 = spec.r * s;
            match spec.kind {
                // Woven, not sculpted: see `cloth`.
                ChainKind::Coat | ChainKind::Apron | ChainKind::Cloth | ChainKind::Mast => continue,
                ChainKind::Hair if self.l.hair == "waves" => continue,
                ChainKind::Whip => {
                    self.whip(pts, r0, z);
                    continue;
                }
                ChainKind::Beard => {
                    self.seabeard(pts, r0, z);
                    continue;
                }
                ChainKind::Hair => {
                    // Three twisting strands that part at the tip.
                    for q in 0..5 {
                        let a = q as f32 * 1.2566;
                        let pts: Vec<V3> = (0..=n)
                            .map(|i| {
                                let t = i as f32 / n as f32;
                                let w = r0 * (0.20 + 0.85 * (t * 2.6).sin().max(0.0)) * (1.0 - 0.45 * t);
                                pts[i] + v3(0.0, (a + t * 2.0).cos() * w, (a + t * 2.0).sin() * w)
                            })
                            .collect();
                        for i in 0..n {
                            let r = |i: usize| {
                                let t = i as f32 / n as f32;
                                r0 * (0.60 * (1.0 - t * t) + 0.03) * if i == 0 { 0.7 } else { 1.0 }
                            };
                            p.prims.push(cone(pts[i], pts[i + 1], r(i), r(i + 1), 0.007 * s));
                        }
                    }
                    p = p.bump(Bump::Hair(1.0, 90.0), M3::rot_z(1.2), pts[0]);
                }
                ChainKind::Braid => {
                    let fine = spec.r < 0.02;
                    for i in 0..n {
                        let t = i as f32 / n as f32;
                        let d = (pts[i + 1] - pts[i]).norm();
                        let r = r0 * (1.0 - 0.40 * t);
                        if fine {
                            p.prims.push(cone(pts[i], pts[i + 1], r, r * 0.94, 0.003 * s));
                        } else {
                            let sd = if i & 1 == 0 { 1.0 } else { -1.0 };
                            let c = pts[i].lerp(pts[i + 1], 0.5);
                            p.prims.push(er(c + v3(0.0, 0.0, r * 0.35 * sd), v3(r * 0.95, spec.len * 0.80 * s, r * 0.80), M3::along(d, v3(1.0, 0.0, 0.0)).mul(&M3::rot_x(0.45 * sd)), 0.003 * s));
                        }
                    }
                    p = p.bump(if fine { Bump::Wrap(0.016) } else { Bump::Hair(0.8, 90.0) }, M3::rot_z(1.2), pts[0]);
                }
            }
            self.put(p.zone(z));
            if spec.r > 0.02 {
                let mut q = Part::new(mat::ACCENT).add(ring(pts[0].lerp(pts[1], 0.30), pts[1] - pts[0], r0 * 0.80, 0.010 * s, 0.0)).group(121).cell(0.007 * s);
                q.free = true;
                self.put(q.zone(z));
                if spec.kind == ChainKind::Braid {
                    let mut q = Part::new(mat::ACCENT).add(ring(pts[n - 1], pts[n] - pts[n - 1], 0.017 * s, 0.009 * s, 0.0)).group(121).cell(0.007 * s);
                    q.free = true;
                    self.put(q.zone(z));
                }
            }
        }
    }
}
