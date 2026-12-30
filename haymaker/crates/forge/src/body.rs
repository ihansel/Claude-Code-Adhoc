//! The tailor: turns a [`Look`] into sculpted parts, once, in the bind pose.
//!
//! Lengths are metres on a 1.82 m body and scale with it. In the bind pose X is
//! forward, Y up and +Z the character's right, which is also the near side.

use crate::look::{mat, Look};
use crate::math::*;
use crate::rig::*;
use crate::sdf::*;
use crate::skin::{finger, zone};

#[path = "drowned.rs"]
mod drowned;
#[path = "trade.rs"]
mod trade;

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
    if l.over == "bell" {
        for (at, dir, segs, len, stiff) in trade::bell(&l.build) {
            add(ChainKind::Coat, Anchor::Pelvis, at, dir, segs, len, stiff, 0.040);
        }
    }
    if l.over == "cloak" {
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

    fn trunk(&mut self) {
        let (b, s) = (self.b, self.s);
        let (cw, ww, hw, mu, tl) = (b.chest, b.waist, b.hips, b.muscle, b.torso_len);
        let fem = b.bust > 0.0;
        let mut t = vec![
            // Rib cage, shoulder girdle, waist, pelvis.
            e(self.ch(-0.006, 0.026, 0.0), self.v(0.128 * cw, 0.160 * tl, 0.156 * cw), 0.0),
            e(self.ch(-0.024, 0.112 * tl, 0.0), self.v(0.088 * cw, 0.066, 0.200 * b.shoulders), 0.050 * s),
            er(self.k.pelvis.lerp(self.k.chest, 0.42), self.v(0.094 * ww, 0.150, 0.114 * ww), M3::ID, 0.070 * s),
            e(self.pe(-0.004, 0.002, 0.0), self.v(0.104, 0.088, 0.136 * hw), 0.060 * s),
        ];
        for sd in [1.0f32, -1.0] {
            // Lats, flaring up into the armpit.
            t.push(er(self.ch(-0.040, 0.000, 0.126 * cw * (0.8 + 0.2 * mu) * sd), self.v(0.062, 0.142, 0.046), M3::rot_x(-0.20 * sd), 0.040 * s));
            if fem {
                let r = 0.058 * (0.7 + 0.5 * b.bust);
                t.push(e(self.ch(0.076 * cw + 0.012, 0.020, 0.066 * sd), self.v(r, r * 0.96, r * 1.04), 0.026 * s));
            } else {
                // Pectorals are slabs: flat in front, square underneath.
                let f = M3::rot_y(-0.36 * sd).mul(&M3::rot_z(0.10)).mul(&M3::rot_x(0.12 * sd));
                t.push(block(self.ch(0.080 * cw, 0.066, 0.078 * cw * sd), self.v(0.034, 0.056, 0.082 * cw), 0.026 * s, f, 0.017 * s / (0.45 + 0.55 * mu)));
            }
            // Glutes, trapezius.
            t.push(e(self.pe(-0.050, -0.050, 0.068 * hw * sd), self.v(0.078, 0.090, 0.076), 0.045 * s));
            let sh = if sd > 0.0 { self.k.arm_r.a } else { self.k.arm_l.a };
            let m = 0.55 + 0.45 * mu;
            t.push(cone(self.k.neck + self.v(-0.034, 0.058 + 0.016 * m, 0.024 * sd), sh + self.v(-0.014, 0.036, -0.024 * sd), 0.052 * s * m * if fem { 0.56 } else { 1.0 }, if fem { 0.032 } else { 0.040 } * s, 0.040 * s));
        }
        if b.belly > 0.0 {
            let q = b.belly;
            t.push(e(self.k.pelvis.lerp(self.k.chest, 0.46) + self.v(0.028 + 0.048 * q, -0.010 * q, 0.0), self.v(0.115 + 0.068 * q, 0.140 + 0.035 * q, 0.140 + 0.050 * q), 0.090 * s));
        }
        // Detail that would only push through cloth is left off under cloth.
        let tight = matches!(self.l.top.as_str(), "bare" | "crop" | "none" | "tank" | "singlet") || self.l.has("tight");
        let mut p = Part::new(mat::SKIN).cell(0.0110 * s);
        if self.l.top == "bare" && !fem && b.belly >= 0.4 {
            p = p.bump(Bump::Gut(s * 0.5, self.l.has("loadline")), M3::ID, self.k.chest);
        }
        if self.l.top == "bare" && !fem && b.belly < 0.4 {
            p = p.bump(Bump::Chest(s * 0.25 * (1.0 + cw), if fem { -1.0 } else { 1.0 }), M3::ID, self.k.chest);
        }
        if mu > 0.4 && b.belly < 0.4 && tight && !fem {
            // Abdominals in three rows, obliques, serratus, the line of the back.
            for sd in [1.0f32, -1.0] {
                for (i, y) in [0.26, 0.45, 0.64].iter().enumerate() {
                    let c = self.k.pelvis.lerp(self.k.chest, *y) + self.v(0.082 * ww + 0.008 * i as f32, 0.0, 0.034 * sd);
                    p.prims.push(block(c, self.v(0.020 * mu.min(1.2), 0.029, 0.029), 0.013 * s, M3::rot_y(-0.30 * sd), 0.008 * s));
                }
                p.prims.push(cone(self.pe(0.044, 0.060, 0.092 * ww * sd), self.ch(0.044, -0.090, 0.106 * cw * sd), 0.038 * s, 0.030 * s, 0.012 * s));
                // Serratus: three teeth under the arm.
                for i in 0..3 {
                    let q = i as f32;
                    p.prims.push(er(self.ch(0.066 * cw - 0.006 * q, -0.014 - 0.036 * q, 0.132 * cw * sd - 0.005 * q * sd), self.v(0.032, 0.013, 0.016), M3::rot_y(-0.5 * sd).mul(&M3::rot_z(-0.45)), 0.007 * s));
                }
                p.prims.push(cone(self.pe(-0.078, 0.070, 0.030 * sd), self.ch(-0.095, 0.040, 0.040 * sd), 0.030 * s, 0.036 * s, 0.020 * s));
                p.prims.push(er(self.ch(-0.092, 0.060, 0.088 * cw * sd), self.v(0.040, 0.075, 0.055), M3::rot_x(0.3 * sd), 0.022 * s));
                p.prims.push(cone(self.ch(0.075, 0.128, 0.020 * sd), if sd > 0.0 { self.k.arm_r.a } else { self.k.arm_l.a } + self.v(0.02, 0.020, -0.040 * sd), 0.012 * s, 0.013 * s, 0.014 * s));
            }
        }
        t.extend(std::mem::take(&mut p.prims));
        self.torso = t.clone();
        p.prims = t;
        if self.l.hat == "diver" {
            self.put(p.group(1));
            return;
        }
        // Neck, with the two straps that run to the breastbone.
        let r = if fem { 0.043 } else { 0.061 } * s * b.neck;
        let top = self.k.head + self.v(-0.028, -0.050, 0.0);
        p.prims.push(cone(self.k.neck + self.v(-0.022, -0.030, 0.0), top, r * 1.14, (r * 0.96).min((0.034 + 0.026 * b.jaw) * s * b.head), 0.028 * s));
        for sd in [1.0f32, -1.0] {
            if sd > 0.0 {
                p.prims.push(cone(self.k.neck + self.v(0.028, -0.020, 0.0), self.k.head + self.v(0.006, -0.086, 0.0), if fem { 0.022 } else { 0.030 } * s * b.neck.min(1.3), if fem { 0.018 } else { 0.024 } * s * b.neck.min(1.3), 0.020 * s));
            }
            p.prims.push(cone(self.k.neck + self.v(0.046, -0.012, 0.014 * sd), self.k.head + self.v(-0.030, -0.040, if fem { 0.040 } else { 0.056 } * sd * b.neck.min(1.05)), if fem { 0.009 } else { 0.013 } * s, if fem { 0.012 } else { 0.018 } * s, 0.012 * s));
        }
        if self.l.has("turtle") {
            let q = Part::new(mat::TOP).shell(&p.prims[p.prims.len() - 4..], 0.0055 * s).slab(self.k.neck, (top - self.k.neck).norm(), -0.050 * s, 0.052 * s);
            self.put(q.group(43).zone(zone::CHEST).cell(0.0080 * s));
        }
        self.put(p.group(1));
    }

    fn arms(&mut self) {
        let (l, b, s) = (self.l, self.b, self.s);
        let mu = b.muscle;
        let q = 0.45 + 0.55 * mu;
        for (i, (a, sd)) in [(self.k.arm_r, 1.0f32), (self.k.arm_l, -1.0)].into_iter().enumerate() {
            let z = zone::ARM + i as u8;
            let (ar, fr) = (b.arms, b.forearms);
            let up = (a.b - a.a).norm();
            let lo = (a.c - a.b).norm();
            let (lu, lf) = ((a.b - a.a).len(), (a.c - a.b).len());
            let front = (v3(1.0, 0.0, 0.0) - up * up.x).norm();
            let out = (v3(0.0, 0.0, sd) - up * (up.z * sd)).norm();
            let on = |t: f32, f: f32, o: f32| a.a + up * (lu * t) + front * (f * s) + out * (o * s);
            let fo = |t: f32, f: f32, o: f32| a.b + lo * (lf * t) + front * (f * s) + out * (o * s);
            let along = |r: V3| (r * s, M3::along(up, front));
            let el = |c: V3, r: V3, k: f32| {
                let (r, m) = along(r);
                er(c, r, m, k)
            };
            let upper = vec![
                // Deltoid cap in three heads, humerus, biceps, triceps.
                el(on(0.06, 0.0, 0.014), v3(0.072 * ar, 0.090 * ar, 0.066 * ar), 0.0),
                el(on(0.12, 0.032 * ar, 0.006), v3(0.040 * ar, 0.078 * ar, 0.046 * ar), 0.012 * s),
                el(on(0.12, -0.034 * ar, 0.006), v3(0.042 * ar, 0.076 * ar, 0.046 * ar), 0.014 * s),
                cone(a.a, a.b, 0.048 * ar * s, 0.036 * ar * s, 0.022 * s),
                el(on(0.62, 0.026 * ar * q, -0.004), v3(0.044 * ar * q, 0.076, 0.042 * ar * q), 0.011 * s),
                el(on(0.53, -0.028 * ar * q, 0.012), v3(0.040 * ar * q, 0.090, 0.036 * ar * q), 0.012 * s),
                el(on(0.56, -0.022 * ar * q, -0.018), v3(0.035 * ar * q, 0.084, 0.030 * ar * q), 0.012 * s),
            ];
            let fore = vec![
                cone(a.b, a.c, 0.038 * fr * s, 0.026 * fr * s, 0.016 * s),
                // The meat of the forearm sits high and drops away to the wrist.
                er(fo(0.20, 0.016, 0.016), v3(0.041 * fr, 0.092, 0.040 * fr) * s, M3::along(lo, front), 0.013 * s),
                er(fo(0.28, -0.002, -0.016), v3(0.040 * fr, 0.086, 0.036 * fr) * s, M3::along(lo, front), 0.014 * s),
                er(fo(0.0, -0.030, 0.0), v3(0.020, 0.028, 0.022) * s, M3::along(lo, front), 0.014 * s),
                er(fo(0.97, 0.0, 0.0), v3(0.030, 0.030, 0.023) * (s * fr), M3::along(lo, front), 0.016 * s),
            ];
            let g = 2 + i as u8;
            let mut p = Part::new(mat::SKIN).all(&upper).all(&fore).zone(z).group(g).cell(0.0095 * s);
            if l.has("anchor") && sd > 0.0 {
                p = p.bump(Bump::Anchor(s * 0.5, sd), M3::along(up, front), a.a);
            } else if mu > 0.7 || b.belly > 1.0 {
                p = p.bump(Bump::Sinew(s * 0.5, sd), M3::along(up, front), a.a);
            }
            if (l.has("tattoo") || l.has("blackwork")) && sd > 0.0 {
                p = p.bump(Bump::Ink(if l.has("blackwork") { 0.06 } else { 0.05 }), M3::along(up, front), a.a);
            }
            self.put(p);
            let mitt = l.hands == "boxing" || sd > 0.0 && l.has("mitt");
            if mitt {
                self.mitt(&a, sd, i as u8, g);
            } else {
                self.hand(&a, sd, i as u8, g);
            }

            let cuff = |m: u8, from: f32, to: f32, grow: f32| Part::new(m).shell(&fore, grow * s).slab(a.b, lo, lf * from, lf * to).zone(z).group(g + 20).cell(0.009 * s);
            match l.hands.as_str() {
                "wraps" => self.put(cuff(mat::GLOVE, if l.has("longwraps") { 0.12 } else { 0.50 }, if mitt { 0.70 } else { 1.06 }, 0.006).bump(Bump::Wrap(0.026), M3::along(lo, front), a.b)),
                "gloves" => {
                    self.put(cuff(mat::GLOVE, 0.72, 1.05, 0.010));
                    self.put(cuff(mat::GLOVE, 0.66, 0.76, 0.016));
                }
                "gauntlets" => {
                    self.put(cuff(mat::METAL, 0.30, 1.0, 0.016));
                    self.put(cuff(mat::LEATHER, 0.26, 0.36, 0.021));
                    self.put(cuff(mat::LEATHER, 0.80, 0.90, 0.021));
                }
                "opera" => {
                    // To the middle of the upper arm, and not a crease in it.
                    self.put(Part::new(mat::GLOVE).shell(&fore, 0.0045 * s).shell(&upper, 0.0045 * s).cut(Cut::Plane(-up, -(a.a.dot(up) + lu * 0.52))).cut(Cut::Plane(lo, a.b.dot(lo) + lf * 1.04)).zone(z).group(g + 20).cell(0.009 * s));
                    self.put(Part::new(mat::GLOVE).shell(&upper, 0.0085 * s).slab(on(0.54, 0.0, 0.0), up, -0.008 * s, 0.008 * s).zone(z).group(g + 21).cell(0.008 * s));
                }
                "fingerless" => self.put(cuff(mat::GLOVE, 0.86, 1.05, 0.007)),
                _ => {}
            }
            if l.has("bracers") && l.hands != "gauntlets" {
                self.put(cuff(mat::METAL, 0.30, 0.92, 0.014));
                self.put(cuff(mat::LEATHER, 0.44, 0.52, 0.018));
                self.put(cuff(mat::LEATHER, 0.72, 0.80, 0.018));
            }
            // On the far arm, and turned enough to the page to be read as one. Painted
            // on both sides, since whoever hides behind it is seen from there.
            if l.has("shield") && sd < 0.0 {
                let to = v3(0.62, 0.0, 0.78);
                let n = (to - lo * (to.dot(lo) * 0.8)).norm();
                let turn = M3::along(n, v3(0.0, 1.0, 0.0));
                for (i, (m, up, thick, r)) in [(mat::METAL, 0.080, 0.018, 0.335), (mat::ACCENT, 0.080, 0.030, 0.285), (mat::OVER2, 0.090, 0.032, 0.150), (mat::METAL, 0.130, 0.030, 0.075)].into_iter().enumerate() {
                    self.put(Part::new(m).add(Prim::new(Shape::Cyl(thick * s, r * s, 0.010 * s), turn, fo(0.62, 0.0, 0.0) + n * (up * s), 0.0)).zone(z).group(200 + i as u8).cell(0.012 * s));
                }
            }
            if l.has("armband") && sd > 0.0 {
                self.put(Part::new(mat::ACCENT).shell(&upper, 0.007 * s).slab(a.a, up, lu * 0.46, lu * 0.62).zone(z).group(g + 21).cell(0.009 * s));
            }

            // Sleeves: 0 none, 0.5 to the elbow, 1 to the wrist.
            let sleeve = |m: u8, len: f32, grow: f32, pat: Bump, loose: f32| -> Vec<Part> {
                let mut v = vec![];
                let f = M3::along(up, front);
                let mut p = Part::new(m).shell(&upper, grow * s);
                if len > 0.5 {
                    let fl = (len - 0.5) * 2.0;
                    p = p.shell(&fore, (grow * 0.92) * s);
                    let mut r = vec![];
                    // Clear of the elbow, where they would tangle when it bends:
                    // the folds that belong there are drawn.
                    rucks(&mut r, a.a, a.b, (0.066 * ar * s + grow * s, 0.050 * ar.sqrt() * s + grow * s), (0.44, 0.76), 2, loose * 0.55 * s, 3 + i as u32, z);
                    rucks(&mut r, a.b, a.c, (0.054 * fr.powf(0.8) * s + grow * s, 0.040 * fr.powf(0.6) * s + grow * s), ((fl * 0.92 - 0.62).max(0.28), fl * 0.92), if fl > 0.6 { 3 } else { 1 }, loose * s, 9 + i as u32, z);
                    p = p.all(&r).cut(Cut::Plane(lo, a.b.dot(lo) + lf * fl));
                } else {
                    // Short sleeves stand off the arm at the hem.
                    let t = len * 2.0;
                    p.prims.push(Prim { k: 0.03 * s, ..cone(on(t * 0.4, 0.0, 0.0), on(t * 1.15, 0.0, 0.004), 0.060 * ar * s, (0.056 * ar + grow + 0.008) * s, 0.0) });
                    p = p.cut(Cut::Plane(up, a.a.dot(up) + lu * t));
                }
                v.push(p.zone(z).bump(pat, f, a.a).group(if l.has("tight") && m == mat::TOP { 40 } else { g + 30 }).cell(0.0105 * s));
                if len <= 0.5 {
                    let t = len * 2.0;
                    v.push(Part::new(m).add(cone(on(t * 0.4, 0.0, 0.0), on(t * 1.15, 0.0, 0.004), 0.060 * ar * s, (0.060 * ar + grow + 0.010) * s, 0.0)).shell(&upper[..4], (grow + 0.003) * s).slab(on(t, 0.0, 0.0), up, -0.018 * s, 0.004 * s).zone(z).group(g + 31).cell(0.009 * s));
                } else if len < 0.95 {
                    // Pushed up over the forearm.
                    let c = a.b + lo * (lf * (len - 0.5) * 2.0);
                    let mut r = vec![];
                    rucks(&mut r, a.b, a.c, (0.056 * fr.powf(0.8) * s + grow * s, 0.046 * fr.powf(0.6) * s + grow * s), ((len - 0.5) * 2.0 - 0.18, (len - 0.5) * 2.0), 3, (loose + 0.004) * s, 21, z);
                    v.push(Part::new(m).shell(&fore, (grow + 0.010) * s).all(&r).slab(c, lo, -0.045 * s, 0.012 * s).zone(z).group(g + 40).cell(0.009 * s));
                } else {
                    v.push(Part::new(if m == mat::OVER { mat::OVER2 } else { m }).shell(&fore, (grow + 0.006) * s).slab(a.c, lo, -0.050 * s, -0.004 * s).zone(z).group(g + 40).cell(0.009 * s));
                }
                v
            };
            let folds = |a: f32| if a > 0.5 { Bump::Crook(lu, sd) } else { Bump::Folds(a, 15.0) };
            let pat = self.top_pattern();
            // Nobody sees a sleeve inside a sleeve.
            let covered = matches!(l.over.as_str(), "jacket" | "coat" | "robe" | "oilskin") && l.sleeve >= if l.top == "tee" { 0.40 } else { 0.95 };
            let v = match l.top.as_str() {
                _ if covered => vec![],
                "tee" => sleeve(mat::TOP, 0.30, 0.012, pat.unwrap_or(Bump::Folds(0.6, 15.0)), 0.004),
                "longsleeve" => sleeve(mat::TOP, if l.hands == "gauntlets" { 0.64 } else { 0.98 }, if l.has("tight") { 0.0050 } else { 0.009 } + 0.016 * (ar - 1.0).max(0.0), pat.unwrap_or(folds(if l.has("tight") { 0.2 } else { 0.6 })), if l.has("tight") { 0.002 } else { 0.006 }),
                "hoodie" => sleeve(mat::TOP, 0.98, 0.018, pat.unwrap_or(folds(0.8)), 0.009),
                "shirt" => sleeve(mat::TOP, 0.74, 0.014, pat.unwrap_or(folds(0.8)), 0.007),
                _ => vec![],
            };
            self.out.extend(v);
            if matches!(l.over.as_str(), "jacket" | "coat" | "robe" | "oilskin") && l.sleeve > 0.0 {
                let pat = if l.sleeve > 0.5 && l.has("bands") { Bump::Banded(lu, sd, l.sleeve > 0.9) } else if l.sleeve > 0.5 { folds(0.9) } else { Bump::Folds(0.9, 15.0) };
                let v = sleeve(mat::OVER, l.sleeve, 0.021, pat, 0.010);
                self.out.extend(v);
            }
            if (sd > 0.0 && l.has("padr")) || (sd < 0.0 && l.has("padl")) {
                // A dome over the ball of the shoulder and a rolled edge under it,
                // as big as the arm that has to go through them.
                let g2 = 0.46 + 0.78 * ar;
                let tip = M3::rot_x(0.34 * sd);
                let c = a.a + self.v(0.0, 0.038 * g2, 0.026 * g2 * sd);
                let ax = tip.apply(v3(0.0, 1.0, 0.0));
                self.put(Part::new(mat::METAL).add(er(c, self.v(0.100, 0.086, 0.094) * g2, tip, 0.0)).cut(Cut::Plane(-ax, -(c.dot(ax) - 0.022 * g2 * s))).zone(zone::PAD + i as u8).group(g + 50).cell(0.0115 * s));
                self.put(Part::new(mat::METAL).add(er(c, self.v(0.108, 0.094, 0.102) * g2, tip, 0.0)).slab(c, ax, -0.036 * g2 * s, -0.018 * g2 * s).zone(zone::PAD + i as u8).group(g + 51).cell(0.0115 * s));
            }
            if l.has("spikes") {
                // A leather cap on each shoulder, and three reasons to keep off it.
                let g2 = 0.42 + 0.60 * ar;
                let c = a.a + self.v(0.0, 0.030 * g2, 0.018 * g2 * sd);
                let r = self.v(0.094, 0.084, 0.090) * g2;
                let ax = v3(0.0, 0.94, 0.34 * sd);
                self.put(Part::new(mat::LEATHER).add(e(c, r, 0.0)).cut(Cut::Plane(-ax, -(c.dot(ax) - 0.004 * s))).zone(zone::PAD + i as u8).group(g + 50).cell(0.0145 * s));
                let mut q = Part::new(mat::METAL).zone(zone::PAD + i as u8).group(g + 51).cell(0.0076 * s);
                for (x, y, w) in [(0.62f32, 0.72f32, 0.42f32), (-0.56, 0.80, 0.30), (0.04, 0.62, 0.86)] {
                    let d = v3(x, y, w * sd).norm();
                    let p = c + d.mul_el(r);
                    q.prims.push(cone(p - d * (0.012 * s), p + d * (0.086 * s), 0.0225 * s, 0.0050 * s, 0.0).of(zone::PAD + i as u8));
                }
                self.put(q);
            }
        }
    }

    /// A boxing glove, as big as a bucket: five pieces of leather and no
    /// fingers. Pairs are cut in the colour of gloves, a single one in the
    /// accent colour, with the cuff the other way about.
    fn mitt(&mut self, a: &Limb, sd: f32, i: u8, g: u8) {
        let pair = self.l.hands == "boxing";
        let (skin, trim) = if pair { (mat::GLOVE, mat::TOP) } else { (mat::ACCENT, mat::GLOVE) };
        let hs = self.b.hands * self.s * if self.b.bust > 0.0 { 1.06 } else { 1.20 } * if pair { 0.80 } else { 0.92 };
        let f = &a.end;
        let at = |x: f32, y: f32, z: f32| a.c + f.apply(v3(x, y, z * sd) * hs);
        let r = |x: f32, y: f32, z: f32| v3(x, y, z) * hs;
        let pen = Bump::Mitt(hs * 0.5, sd);
        let (z, zw) = (zone::HAND + i, zone::ARM + i);
        // The fist inside is wide and flat; the padding makes it a loaf, full
        // over the knuckles and rolled under towards the palm.
        let loaf = Part::new(skin)
            .add(er(at(-0.004, 0.066, 0.002), r(0.069, 0.070, 0.056), *f, 0.0))
            .add(block(at(-0.004, 0.096, 0.004), r(0.065, 0.045, 0.053), 0.041 * hs, f.mul(&M3::rot_z(-0.10)), 0.020 * hs))
            .add(er(at(-0.006, 0.112, 0.034), r(0.056, 0.036, 0.034), *f, 0.012 * hs))
            .add(cone(at(0.0, -0.012, 0.0), at(0.0, 0.040, 0.0), 0.040 * hs, 0.052 * hs, 0.022 * hs));
        self.put(loaf.zone(z).bump(pen, *f, a.c).group(g + 10).cell(0.0100 * hs));
        let thumb = Part::new(skin)
            .add(cone(at(0.050, 0.022, 0.010), at(0.070, 0.070, 0.016), 0.0230 * hs, 0.0250 * hs, 0.0))
            .add(cone(at(0.070, 0.070, 0.016), at(0.060, 0.104, 0.026), 0.0250 * hs, 0.0205 * hs, 0.008 * hs));
        self.put(thumb.zone(z).bump(pen, *f, a.c).group(g + 12).cell(0.0086 * hs));
        // The cuff flares over the wrappings and ends in a roll.
        let lo = (a.c - a.b).norm();
        let on = |t: f32| a.c + lo * (t * hs);
        let cuff = Part::new(skin).add(cone(on(-0.074), on(0.004), 0.0520 * hs, 0.0420 * hs, 0.0)).slab(a.c, lo, -0.074 * hs, 0.016 * hs);
        self.put(cuff.zone(zw).bump(pen, *f, a.c).group(g + 13).cell(0.0096 * hs));
        self.put(Part::new(trim).add(cone(on(-0.080), on(-0.052), 0.0560 * hs, 0.0535 * hs, 0.0)).slab(a.c, lo, -0.084 * hs, -0.056 * hs).zone(zw).group(g + 14).cell(0.0086 * hs));
        self.put(Part::new(trim).add(ring(on(0.008), lo, 0.0400 * hs, 0.0090 * hs, 0.0)).zone(z).group(g + 15).cell(0.0076 * hs));
    }

    fn hand(&mut self, a: &Limb, sd: f32, i: u8, g: u8) {
        let l = self.l;
        let hs = self.b.hands * self.s * if self.b.bust > 0.0 { 1.06 } else { 1.20 };
        let f = &a.end;
        let at = |p: V3| a.c + f.apply(p * hs);
        let z = zone::HAND + i;
        let gloved = matches!(l.hands.as_str(), "gloves" | "wraps" | "gauntlets" | "opera" | "rubbers");
        let m = if gloved { mat::GLOVE } else { mat::SKIN };
        let grow = match l.hands.as_str() {
            "gloves" | "gauntlets" | "opera" => 0.0035,
            "rubbers" => 0.0050,
            "wraps" => 0.002,
            _ => 0.0,
        } * hs;
        // Palm: heel, ball of the thumb, knuckle bridge.
        let mut p = Part::new(m)
            .add(block(at(v3(0.001, 0.045, 0.0)), v3(0.0445, 0.039, 0.0200) * hs, 0.013 * hs, *f, 0.0))
            .add(cone(at(v3(0.0, -0.012, 0.0)), at(v3(0.0, 0.020, 0.0)), 0.029 * hs, 0.032 * hs, 0.020 * hs))
            .add(er(at(v3(0.030, 0.034, 0.013 * sd)), v3(0.021, 0.034, 0.019) * hs, f.mul(&M3::rot_z(-0.5)), 0.010 * hs))
            .add(er(at(v3(-0.030, 0.040, 0.008 * sd)), v3(0.014, 0.034, 0.015) * hs, *f, 0.012 * hs));
        for q in &mut p.prims {
            q.zone = z;
        }
        let r = [0.0, 0.0132, 0.0138, 0.0132, 0.0118];
        for fi in 1..5 {
            let (j, _) = finger(fi, sd, 0.0);
            p.prims.push(block(at(j[0] - v3(0.0, 0.005, 0.0060 * sd)), v3(0.0112, 0.0150, 0.0185) * hs, 0.0060 * hs, *f, 0.003 * hs).of(z));
        }
        for q in &mut p.prims {
            q.grow = grow;
        }
        let half = self.b.hands * 0.5;
        p = p.bump(if l.hands == "wraps" { Bump::Taped(half, sd) } else { Bump::Fist(half, sd) }, *f, a.c);
        self.put(p.group(g).cell(0.0065 * hs));
        for fi in 0..5usize {
            let (j, _) = finger(fi, sd, 0.0);
            let zf = zone::FINGER + i * 10 + fi as u8 * 2;
            let (r0, r1) = if fi == 0 { (0.0182, 0.0152) } else { (r[fi], r[fi] * 0.90) };
            let mut q = Part::new(if l.hands == "wraps" { mat::SKIN } else { m }).group(200 + fi as u8).cell(0.0056 * hs);
            // Fingers are square in section, like a carpenter would cut them.
            for (n, w) in j.windows(2).enumerate() {
                let (a, b) = (w[0], w[1]);
                let d = b - a;
                let m3 = f.mul(&M3::along(d, v3(1.0, 0.0, 0.0)));
                let w = if n == 0 { r0 } else { r1 };
                q.prims.push(Prim { grow, ..block(at(a.lerp(b, 0.5)), v3(w * 1.02, d.len() * 0.5 + w * 0.75, w * 1.10) * hs, w * 0.50 * hs, m3, 0.002 * hs).of(zf + n as u8) });
            }
            self.put(q);
            if l.hands == "fingerless" {
                let d = (j[1] - j[0]).norm();
                let w = Part::new(mat::GLOVE).add(Prim { grow: 0.003 * hs, ..cone(at(j[0]), at(j[1]), r0 * hs, r0 * hs, 0.0) });
                self.put(w.slab(at(j[0]), f.apply(d), -0.02 * hs, 0.028 * hs).zone(zf).group(g + 11).cell(0.0058 * hs));
            }
        }
        if l.hands == "fingerless" {
            let w = Part::new(mat::GLOVE).add(Prim { grow: 0.0045 * hs, ..block(at(v3(0.001, 0.045, 0.0)), v3(0.0445, 0.036, 0.0200) * hs, 0.013 * hs, *f, 0.0) });
            self.put(w.add(Prim { grow: 0.004 * hs, ..cone(at(v3(0.0, -0.012, 0.0)), at(v3(0.0, 0.020, 0.0)), 0.029 * hs, 0.032 * hs, 0.020 * hs) }).zone(z).group(g + 11).cell(0.0065 * hs));
        }
        if matches!(l.hands.as_str(), "gauntlets") {
            for fi in 1..5 {
                let (j, _) = finger(fi, sd, 0.0);
                self.put(Part::new(mat::METAL).add(er(at(j[0] - v3(0.0, 0.004, 0.008 * sd)), v3(0.013, 0.016, 0.014) * hs, *f, 0.0)).zone(z).group(g + 12).cell(0.006 * hs));
            }
        }
        if l.has("rings") {
            for fi in 1..5 {
                let (j, _) = finger(fi, sd, 0.0);
                self.put(Part::new(mat::METAL).add(ring(at(j[0].lerp(j[1], 0.45)), f.apply(j[1] - j[0]), 0.0125 * hs, 0.0045 * hs, 0.0)).zone(zone::FINGER + i * 10 + fi as u8 * 2).group(g + 12).cell(0.0045 * hs));
            }
        }
    }

    /// Prints that replace plain cloth on the shirt.
    fn top_pattern(&self) -> Option<Bump> {
        let l = self.l;
        if l.has("stripes") {
            Some(Bump::Stripes(0.052))
        } else if l.has("plaid") {
            Some(Bump::Plaid(0.085))
        } else if l.has("camo") {
            Some(Bump::Camo(0.11))
        } else if l.has("floral") {
            Some(Bump::Floral(0.09))
        } else {
            None
        }
    }

    fn cloth(&self, m: u8, grow: f32) -> Part {
        Part::new(m).shell(&self.torso, grow * self.s).cell(0.0115 * self.s)
    }
    /// Carries a sleeved garment out over the shoulders so it meets its sleeves.
    fn yoke(&self, mut p: Part, grow: f32) -> Part {
        let ar = self.b.arms;
        for (i, a) in [&self.k.arm_r, &self.k.arm_l].into_iter().enumerate() {
            let up = (a.b - a.a).norm();
            let q = er(a.a + up * (0.010 * self.s), self.v(0.064 * ar, 0.070 * ar, 0.060 * ar), M3::along(up, v3(1.0, 0.0, 0.0)), 0.035 * self.s);
            p.prims.push(Prim { grow: (grow - 0.005) * self.s, ..q }.of(zone::ARM + i as u8));
        }
        p
    }
    fn neckline(&self, p: Part, drop: f32) -> Part {
        let n = v3(0.38, 0.92, 0.0).norm();
        p.cut(Cut::Plane(n, (self.k.neck - v3(0.0, drop * self.s, 0.0)).dot(n)))
    }
    fn armhole(&self, sd: f32, r: f32) -> Cut {
        let a = if sd > 0.0 { &self.k.arm_r } else { &self.k.arm_l };
        Cut::Outside(e(a.a + self.v(0.0, 0.006, 0.050 * sd), self.v(r * 1.75, r * 1.55, r), 0.0))
    }

    fn tops(&mut self) {
        let (l, s) = (self.l, self.s);
        let folds = self.top_pattern().unwrap_or(Bump::Cloth(s * 0.5 * (0.4 + 0.6 * self.b.chest), 0));
        let id = M3::ID;
        let c = self.k.chest;
        match l.top.as_str() {
            "tank" | "singlet" => {
                let mut p = self.throat(self.cloth(mat::TOP, 0.0080), 0.100);
                p = p.cut(self.armhole(1.0, 0.052)).cut(self.armhole(-1.0, 0.052));
                p = p.cut(Cut::Outside(e(self.k.neck + self.v(0.090, -0.010, 0.0), self.v(0.11, 0.105, 0.074), 0.0)));
                let y = self.waist() - if l.top == "singlet" { 0.06 } else { 0.02 } * s;
                let mut r = vec![];
                rucks(&mut r, self.pe(0.0, 0.05, 0.0), self.k.chest, (0.112 * s * self.b.waist, 0.120 * s), (0.05, 0.45), 3, 0.006 * s, 4, 0);
                if self.b.belly > 0.2 {
                    r.clear();
                }
                self.put(p.all(&r).cut(self.above(y)).bump(folds, id, c).group(40));
            }
            "crop" => {
                let mut p = self.neckline(self.cloth(mat::TOP, 0.008), 0.015);
                p = p.cut(self.armhole(1.0, 0.074)).cut(self.armhole(-1.0, 0.074));
                p = p.cut(Cut::Outside(e(self.k.neck + self.v(0.060, -0.012, 0.0), self.v(0.10, 0.090, 0.055), 0.0)));
                let y = c.y - 0.048 * s;
                self.put(p.cut(self.above(y)).bump(folds, id, c).group(40));
                self.put(self.cloth(mat::TOP2, 0.0115).slab(v3(0.0, y, 0.0), v3(0.0, 1.0, 0.0), -0.016 * s, 0.010 * s).group(41));
            }
            "tee" | "longsleeve" | "hoodie" | "shirt" => {
                let tight = l.has("tight");
                let grow = if l.top == "hoodie" { 0.020 } else if l.top == "shirt" { 0.014 } else if tight { 0.0055 } else { 0.0095 };
                let folds = if l.has("panel") { Bump::Piping(0.050) } else if tight { Bump::None } else { folds };
                let mut p = self.throat(self.yoke(self.cloth(mat::TOP, grow), grow), 0.074);
                let y = self.waist() - if tight { 0.004 } else { 0.050 } * s;
                let mut r = vec![];
                if self.b.belly < 0.3 && !tight {
                    rucks(&mut r, self.pe(0.0, 0.0, 0.0), c, ((0.108 * self.b.waist + grow) * s, (0.112 + grow) * s), (0.10, 0.50), 3, (0.006 + grow * 0.3) * s, 7, 0);
                }
                p = p.all(&r);
                if l.top == "shirt" {
                    p = p.cut(Cut::Outside(e(self.ch(0.15, 0.03, 0.0), self.v(0.12, 0.24, 0.052), 0.0)));
                }
                self.put(p.cut(self.above(y)).bump(folds, id, c).group(40));
                let nc = self.k.neck + self.v(-0.006, 0.006, 0.0);
                if l.top == "hoodie" {
                    self.put(self.cloth(mat::TOP, grow + 0.008).slab(v3(0.0, y, 0.0), v3(0.0, 1.0, 0.0), -0.004 * s, 0.045 * s).bump(Bump::Ribs(0.3, 120.0), id, c).group(41));
                    // The hood lies in a heap on the shoulders.
                    let h = Part::new(mat::TOP).add(Prim::new(Shape::Torus(0.086 * s, 0.036 * s), M3::rot_z(0.42), nc + self.v(-0.012, 0.006, 0.0), 0.0)).add(e(nc + self.v(-0.090, -0.020, 0.0), self.v(0.048, 0.060, 0.090), 0.030 * s));
                    self.put(h.bump(Bump::Folds(0.9, 16.0), id, nc).group(42).zone(zone::CHEST).cell(0.010 * s));
                    let pk = Part::new(mat::TOP).add(e(self.k.pelvis.lerp(c, 0.36) + self.v(0.090 * self.b.waist + grow, 0.0, 0.0), self.v(0.034, 0.070, 0.105), 0.0));
                    self.put(pk.group(43).cell(0.010 * s));
                    for sd in [1.0f32, -1.0] {
                        self.put(Part::new(mat::TOP2).add(cone(nc + self.v(0.082, -0.016, 0.030 * sd), nc + self.v(0.120, -0.120, 0.034 * sd), 0.0045 * s, 0.0055 * s, 0.0)).group(44).zone(zone::CHEST).cell(0.005 * s));
                    }
                } else if l.top == "shirt" {
                    for sd in [1.0f32, -1.0] {
                        let r = M3::rot_y(-0.5 * sd).mul(&M3::rot_z(0.5)).mul(&M3::rot_x(0.5 * sd));
                        self.put(Part::new(mat::TOP).add(block(nc + self.v(0.056, 0.010, 0.052 * sd), self.v(0.012, 0.042, 0.034), 0.008 * s, r, 0.0)).group(42).zone(zone::CHEST).cell(0.008 * s));
                    }
                } else if !l.has("turtle") && l.hat != "diver" {
                    self.put(Part::new(if l.has("stripes") { mat::TOP2 } else { mat::TOP }).add(Prim::new(Shape::Torus(0.064 * s * self.b.neck.max(0.8), 0.010 * s), M3::rot_z(-0.30), nc + self.v(0.006, 0.012, 0.0), 0.0)).zone(zone::CHEST).group(42).cell(0.007 * s));
                }
            }
            _ => {}
        }
    }

    fn outer(&mut self) {
        let (l, s, b) = (self.l, self.s, self.b);
        let kind = l.over.as_str();
        if kind == "gown" {
            // Poured on. Held up by nothing anybody can see.
            let c = self.k.chest;
            let bust = c.y + 0.052 * s;
            let dip = Cut::Outside(e(self.ch(0.150, 0.080, 0.0), self.v(0.075, 0.066, 0.026), 0.0));
            let p = self.cloth(mat::OVER, 0.0085).cut(self.above(self.pe(0.0, 0.020, 0.0).y)).cut(self.below(bust)).cut(dip);
            let axis = v3(self.k.pelvis.x, self.pe(0.0, 0.055, 0.0).y, 0.0);
            self.put(p.bump(Bump::Scales(s * 0.5), M3::ID, axis).group(44));
            self.put(self.cloth(mat::OVER2, 0.0115).slab(v3(0.0, bust, 0.0), v3(0.0, 1.0, 0.0), -0.007 * s, 0.006 * s).cut(Cut::Outside(e(self.ch(0.150, 0.080, 0.0), self.v(0.075, 0.066, 0.026), 0.0))).group(45).cell(0.007 * s));
            return;
        }
        if !matches!(kind, "vest" | "jacket" | "coat" | "cloak" | "robe" | "lifevest" | "plate") {
            return;
        }
        let id = M3::ID;
        let c = self.k.chest;
        if kind == "plate" {
            // Bolted boiler plate over a leather harness.
            // Beaten over one true barrel, not over a chest, so that the light runs
            // across it in one clean band.
            let (o, r) = (self.ch(-0.010, 0.006, 0.0), self.v(0.134 * b.chest, 0.236, 0.166 * b.chest));
            let barrel = move |g: f32| Part::new(mat::METAL).add(e(o, r + v3(g, g, g) * s, 0.0)).cell(0.0100 * s);
            let p = self.neckline(barrel(0.024), 0.030).cut(self.armhole(1.0, 0.070)).cut(self.armhole(-1.0, 0.070));
            self.put(p.cut(self.above(c.y - 0.080 * s)).group(44));
            // Hoops below it, each tucked under the one above and riveted flush.
            for (i, y) in [-0.100, -0.140, -0.180].iter().enumerate() {
                let q = barrel(0.0190 - 0.0035 * i as f32).slab(self.ch(0.0, *y, 0.0), v3(0.0, 1.0, 0.0), -0.018 * s, 0.022 * s);
                self.put(q.group(45 + (i as u8 & 1)));
            }
            for sd in [1.0f32, -1.0] {
                for (x, y, z) in [(0.128, 0.080, 0.105), (0.140, -0.030, 0.112), (0.146, 0.080, 0.030), (0.150, -0.030, 0.030)] {
                    let q = self.ch(x, y, z * sd * b.chest);
                    let g = r + v3(0.022, 0.022, 0.022) * s;
                    let at = v3(o.x + g.x * (1.0 - ((q.y - o.y) / g.y).powi(2) - ((q.z - o.z) / g.z).powi(2)).max(0.0).sqrt(), q.y, q.z);
                    self.put(Part::new(mat::LEATHER).add(e(at, self.v(0.010, 0.013, 0.013), 0.0)).group(47).cell(0.006 * s));
                }
            }
            return;
        }
        let puffy = kind == "lifevest";
        let grow = if puffy { 0.038 } else { 0.023 };
        let w = if puffy { 0.026 } else if kind == "robe" { 0.050 } else { 0.074 };
        let gap = Cut::Outside(e(self.ch(0.165, -0.13, 0.0), self.v(0.14, 0.42, w), 0.0));
        // Open right up to the throat, or it would close in an arch there.
        let mouth = Cut::Outside(e(self.k.neck + self.v(0.100, -0.060, 0.0), self.v(0.120, 0.150, w * 0.86), 0.0));
        let hem = if kind == "coat" || kind == "robe" { -0.03 } else { 0.030 };
        let base = self.cloth(mat::OVER, grow);
        let base = if kind == "vest" || puffy || l.sleeve <= 0.0 { base } else { self.yoke(base, grow) };
        let mut p = self.throat(base, 0.078).cut(gap).cut(mouth);
        if kind == "vest" || puffy || l.sleeve <= 0.0 {
            p = p.cut(self.armhole(1.0, 0.058)).cut(self.armhole(-1.0, 0.058));
        }
        let pat = if puffy { Bump::Quilt(0.10) } else { Bump::Cloth(s * 0.5 * (0.4 + 0.6 * b.chest), l.printed()) };
        self.put(p.cut(self.above(self.pe(0.0, hem, 0.0).y)).bump(pat, id, c).group(44));
        if puffy {
            for y in [0.050, -0.080] {
                self.put(self.cloth(mat::LEATHER, grow + 0.004).slab(self.ch(0.0, y, 0.0), v3(0.0, 1.0, 0.0), -0.013 * s, 0.013 * s).group(45));
                self.put(Part::new(mat::METAL).add(block(self.ch(0.150 * b.chest + grow + b.belly * 0.05, y, 0.0), self.v(0.012, 0.020, 0.030), 0.006 * s, id, 0.0)).group(46).cell(0.007 * s));
            }
            return;
        }
        // Faced edges down the opening.
        let edge = self.throat(self.cloth(mat::OVER2, grow + 0.0045), 0.076).cut(Cut::Outside(e(self.ch(0.165, -0.13, 0.0), self.v(0.14, 0.42, w), 0.0))).cut(mouth);
        let edge = edge.cut(Cut::Inside(e(self.ch(0.165, -0.13, 0.0), self.v(0.156, 0.45, w + 0.020), 0.0)));
        self.put(edge.cut(self.above(self.pe(0.0, hem + 0.01, 0.0).y)).group(45).cell(0.009 * s));
        if matches!(kind, "vest" | "jacket" | "cloak") {
            let h = self.cloth(mat::OVER2, grow + 0.006).cut(Cut::Outside(e(self.ch(0.165, -0.13, 0.0), self.v(0.14, 0.42, w), 0.0)));
            self.put(h.slab(self.pe(0.0, hem + 0.012, 0.0), v3(0.0, 1.0, 0.0), -0.022 * s, 0.026 * s).bump(Bump::Ribs(0.4, 150.0), id, c).group(46));
        }
        if kind == "vest" || l.sleeve <= 0.0 {
            for sd in [1.0f32, -1.0] {
                let a = if sd > 0.0 { &self.k.arm_r } else { &self.k.arm_l };
                let r = 0.058f32;
                let o = a.a + self.v(0.0, 0.006, 0.050 * sd);
                let q = self.throat(self.cloth(mat::OVER2, grow + 0.005), 0.078).cut(self.armhole(sd, r)).cut(Cut::Inside(e(o, self.v(r * 1.95, r * 1.75, r * 1.22), 0.0)));
                self.put(q.group(47).cell(0.009 * s));
            }
        }
        // Collar: stiff boards standing round the neck, open in front.
        let nc = self.k.neck + self.v(-0.014, 0.020, 0.0);
        let nk = b.neck.max(0.9);
        let tall = if l.has("highcollar") { 0.058 } else if kind == "vest" { 0.026 } else if kind == "robe" { 0.030 } else { 0.044 };
        if kind == "robe" {
            // A soft shawl, rolled over at the nape and running into the lapels.
            let q = Part::new(mat::OVER2).group(49).cell(0.0085 * s).add(Prim::new(Shape::Torus(0.078 * s * nk, 0.021 * s), M3::rot_z(-0.34), nc + self.v(0.006, 0.022, 0.0), 0.0));
            self.put(q.cut(Cut::Plane(v3(1.0, 0.0, 0.0), nc.x + 0.040 * s)).zone(zone::CHEST));
        } else if l.has("fur") {
            // A ruff of pelt that stands off the shoulders in points.
            let mut q = Part::new(mat::OVER2).group(48).cell(0.0098 * s).bump(Bump::Hair(0.7, 60.0), M3::ID, nc);
            q.prims.push(Prim::new(Shape::Torus(0.086 * s * nk, 0.028 * s), M3::rot_z(-0.50), nc + self.v(-0.010, 0.046, 0.0), 0.0));
            for i in 0..19 {
                let a = 0.50 + (std::f32::consts::TAU - 1.0) * i as f32 / 18.0;
                let (sn, cs) = a.sin_cos();
                let far = [1.0f32, 0.62, 0.86, 0.55][i & 3];
                let d = v3(cs, 0.0, sn);
                let root = nc + d * (0.074 * nk * s) + self.v(-0.006, 0.048 - 0.046 * cs, 0.0);
                let tip = nc + d * ((0.116 + 0.066 * far) * s) + self.v(-0.006, 0.062 - 0.026 * far - 0.070 * cs, 0.0);
                blade(&mut q.prims, root, tip, (d * 0.6 + v3(0.0, 1.0, 0.0)).norm(), 0.028 * s, 0.016 * s, 0.005 * s);
            }
            self.put(q.cut(Cut::Outside(e(self.k.neck + self.v(0.150, -0.02, 0.0), self.v(0.130, 0.30, 0.030), 0.0))).zone(zone::CHEST));
        } else if kind != "vest" {
            let mut q = Part::new(mat::OVER2).group(48).cell(0.0070 * s);
            q.prims.push(block(nc + self.v(-0.080 * nk, tall * 0.55, 0.0), self.v(0.008, tall, 0.060 * nk), 0.005 * s, M3::rot_z(0.24), 0.0));
            for sd in [1.0f32, -1.0] {
                // One board a side, turned to wrap the throat, its corner sharp.
                let f = M3::rot_y(0.20 * sd).mul(&M3::rot_x(0.40 * sd)).mul(&M3::rot_z(-0.10));
                q.prims.push(block(nc + self.v(-0.022, tall * 0.50, 0.084 * nk * sd), self.v(0.072, tall, 0.0075), 0.005 * s, f, 0.010 * s));
            }
            self.put(q.zone(zone::CHEST));
        }
        for sd in [1.0f32, -1.0] {
            // Lapels: a second layer of the coat trimmed to a long triangle.
            let low = if kind == "vest" { -0.02 } else { -0.17 };
            let (p1, p2) = (self.ch(0.0, 0.150, 0.132 * sd), self.ch(0.0, low, 0.046 * sd));
            let n = v3(0.0, -(p2.z - p1.z) * sd, (p2.y - p1.y) * sd * sd).norm() * -1.0;
            let n = v3(0.0, n.y, n.z.abs() * sd);
            let notch = self.ch(0.0, 0.118, 0.122 * sd);
            let nn = v3(0.0, 0.86, 0.50 * sd).norm();
            let q = self.throat(self.cloth(mat::OVER2, grow + 0.011), 0.074)
                .cut(Cut::Plane(n, p1.dot(n)))
                .cut(Cut::Plane(nn, notch.dot(nn)))
                .cut(Cut::Outside(e(self.ch(0.165, -0.13, 0.0), self.v(0.14, 0.42, w), 0.0)))
                .cut(mouth)
                .cut(Cut::Plane(v3(0.0, 0.0, -sd), -(self.k.chest.z + 0.010 * s * sd) * sd))
                .cut(Cut::Plane(v3(-1.0, 0.0, 0.0), -(self.k.chest.x + 0.02 * s)));
            self.put(q.zone(zone::CHEST).group(49).cell(0.0080 * s));
            if kind == "robe" || kind == "coat" {
                continue;
            }
            // Pocket flaps.
            let (px, py, pz) = if kind == "vest" { (0.118, -0.050, 0.092) } else { (0.100, -0.150, 0.100) };
            self.put(Part::new(mat::OVER).add(block(self.ch(px * b.chest + grow, py, pz * sd * b.chest), self.v(0.012, 0.017, 0.040), 0.006 * s, M3::rot_y(-0.55 * sd), 0.0)).group(50).cell(0.008 * s));
        }
        if l.has("badge") {
            self.put(Part::new(mat::METAL).add(e(self.ch(0.128 * b.chest + grow, 0.060, -0.075), self.v(0.010, 0.020, 0.018), 0.0)).zone(zone::CHEST).group(51).cell(0.006 * s));
        }
        if l.has("epaulets") {
            for (i, a) in [&self.k.arm_r, &self.k.arm_l].into_iter().enumerate() {
                let sd = 1.0 - 2.0 * i as f32;
                // On top of the sleeve, however thick the arm in it.
                let (w, tip) = (b.arms.max(0.9) * 1.22, M3::rot_x(0.30 * sd));
                let c = a.a + self.v(0.0, 0.070 * w + if l.sleeve > 0.0 { 0.032 } else { 0.014 }, 0.010 * w * sd);
                let board = Part::new(mat::ACCENT).add(er(c + tip.apply(self.v(0.0, 0.0, 0.012 * w * sd)), self.v(0.064 * w, 0.017, 0.070 * w), tip, 0.0)).add(Prim::new(Shape::Cyl(0.007 * s, 0.040 * w * s, 0.004 * s), tip, c + tip.apply(self.v(0.0, 0.010, 0.020 * w * sd)), 0.004 * s));
                let mut v = vec![board.zone(zone::PAD + i as u8).group(52).cell(0.008 * s)];
                let mut fr = Part::new(mat::ACCENT).group(53).cell(0.0092 * s);
                for j in 0..9 {
                    let t = (j as f32 - 4.0) * 0.42;
                    let p = c + tip.apply(self.v(0.060 * w * t.sin(), -0.004, (0.012 + 0.066 * t.cos()) * w * sd));
                    fr.prims.push(cone(p, p + self.v(0.010 * t.sin(), -0.066 - 0.010 * (j & 1) as f32, 0.020 * t.cos() * sd), 0.0175 * s, 0.0125 * s, 0.0));
                }
                v.push(fr.zone(zone::PAD + i as u8));
                self.out.extend(v);
            }
        }
    }

    fn legs(&mut self) {
        let (l, b, s, k) = (self.l, self.b, self.s, *self.k);
        let kind = l.legs.as_str();
        let loose: f32 = match kind {
            "cargo" => 0.021,
            "tights" => 0.004,
            "shorts" | "trunks" => 0.022,
            "overalls" => 0.019,
            "baggy" => 0.034,
            _ => 0.0125,
        };
        let short = matches!(kind, "shorts" | "trunks");
        let bells = kind == "bells";
        let tuck: f32 = match l.shoes.as_str() {
            _ if bells => 1.02,
            "boots" => 0.50,
            "waders" => 0.12,
            _ => 0.94,
        };
        let folds = match kind {
            "tights" => Bump::None,
            "camo" => Bump::Camo(0.11),
            _ => Bump::Trews(0.0, 1.0),
        };
        let folds = if l.has("legcamo") { Bump::Camo(0.11) } else if l.has("legplaid") { Bump::Plaid(0.092) } else { folds };
        let mut seat = Part::new(mat::LEGS).shell(&self.torso[2..4], loose.max(0.010) * s).cell(0.0115 * s);
        let glutes: Vec<Prim> = self.torso.iter().filter(|p| matches!(p.shape, Shape::Ellipsoid(r) if (r.y - 0.090 * s).abs() < 1e-5 && (r.x - 0.078 * s).abs() < 1e-5)).copied().collect();
        seat = seat.shell(&glutes, loose.max(0.010) * s);
        let mu = 0.45 + 0.55 * b.muscle;
        for (i, (g, sd)) in [(k.leg_r, 1.0f32), (k.leg_l, -1.0)].into_iter().enumerate() {
            let z = zone::LEG + i as u8;
            let gid = 60 + i as u8;
            let (t, c) = (b.thighs, b.calves);
            let up = (g.b - g.a).norm();
            let lo = (g.c - g.b).norm();
            let (lu, lf) = ((g.b - g.a).len(), (g.c - g.b).len());
            let on = |u: f32, x: f32, o: f32| g.a + up * (lu * u) + v3(x, 0.0, o * sd) * s;
            let sh = |u: f32, x: f32, o: f32| g.b + lo * (lf * u) + v3(x, 0.0, o * sd) * s;
            let thigh = vec![
                cone(g.a, g.b, 0.082 * t * s, 0.052 * t * s, 0.0),
                e(on(0.44, 0.040 * t, 0.012), self.v(0.050 * t * mu, 0.150, 0.054 * t), 0.018 * s),
                e(on(0.74, 0.030 * t, -0.024), self.v(0.036 * t * mu, 0.066, 0.034 * t), 0.014 * s),
                e(on(0.52, 0.010, 0.040 * t), self.v(0.050 * t, 0.140, 0.036 * t * mu), 0.024 * s),
                e(on(0.44, -0.040 * t, 0.0), self.v(0.048 * t, 0.135, 0.056 * t), 0.026 * s),
            ];
            let calf = vec![
                cone(g.b, g.c, 0.046 * c * s, 0.031 * c * s, 0.018 * s),
                e(sh(0.27, -0.030 * c, 0.015), self.v(0.042 * c * mu, 0.092, 0.036 * c * mu), 0.012 * s),
                e(sh(0.32, -0.027 * c, -0.015), self.v(0.041 * c * mu, 0.086, 0.033 * c * mu), 0.012 * s),
                e(sh(0.0, 0.024, 0.0), self.v(0.030 * t, 0.040, 0.034 * t), 0.018 * s),
                e(sh(0.97, 0.0, 0.0), self.v(0.034, 0.028, 0.038), 0.014 * s),
            ];
            let peg = i == 0 && l.has("peg");
            self.put(if peg { Part::new(mat::SKIN).all(&thigh) } else { Part::new(mat::SKIN).all(&thigh).all(&calf) }.zone(z).group(gid).cell(0.0115 * s));
            // The seat borrows the top of each thigh.
            seat = seat.add(Prim { grow: loose * s, k: 0.030 * s, ..cone(g.a, on(0.36, 0.0, 0.0), 0.084 * t * s, 0.074 * t * s, 0.0) }.of(z));

            let mut p = Part::new(mat::LEGS).shell(&thigh, loose * s);
            if short {
                let e1 = if kind == "trunks" { 0.42 } else { 0.86 };
                p.prims.push(Prim { k: 0.030 * s, ..cone(on(0.10, 0.0, 0.0), on(e1 + 0.05, 0.0, 0.004), 0.092 * t * s, 0.100 * t * s, 0.0) });
                p = p.cut(Cut::Plane(up, on(e1, 0.0, 0.0).dot(up)));
                self.put(Part::new(mat::LEGS2).add(cone(on(0.10, 0.0, 0.0), on(e1 + 0.05, 0.0, 0.004), (0.092 * t + 0.003) * s, (0.100 * t + 0.003) * s, 0.0)).shell(&thigh, (loose + 0.003) * s).slab(on(e1, 0.0, 0.0), up, -0.024 * s, 0.003 * s).zone(z).group(64).cell(0.0105 * s));
            } else {
                if !peg {
                    p = p.shell(&calf, loose * 1.05 * s);
                }
                if kind != "tights" && !peg {
                    let mut r = vec![];
                    let w = loose + 0.004;
                    // Behind the knee and stacked on the boot, where they show in the
                    // outline. The long folds between are drawn.
                    rucks(&mut r, g.a, g.b, ((0.080 * t + w) * s, (0.056 * t + w) * s), (0.80, 0.99), 2, 0.009 * s, 31 + i as u32, z);
                    rucks(&mut r, g.b, g.c, ((0.060 * c + w) * s, (0.052 * c + w) * s), ((tuck - 0.34).max(0.0), tuck - 0.02), 3, 0.014 * s, 43 + i as u32, z);
                    if bells {
                        // Tight to the knee, and then a sail to each foot.
                        r.push(cone(sh(0.24, 0.0, 0.004), sh(1.06, -0.004, 0.006), (0.050 * c + loose) * s, 0.112 * s, 0.030 * s));
                    }
                    if kind == "baggy" {
                        r.push(e(sh(tuck - 0.20, -0.004, 0.006), self.v(0.082, 0.100, 0.080), 0.030 * s));
                    }
                    p = p.all(&r);
                }
                p = p.cut(if peg { Cut::Plane(up, on(0.93, 0.0, 0.0).dot(up)) } else { Cut::Plane(lo, sh(tuck, 0.0, 0.0).dot(lo)) });
            }
            let folds = if let Bump::Trews(..) = folds { Bump::Trews(lu, sd) } else { folds };
            self.put(p.zone(z).bump(if l.has("stripe") { Bump::Piping(0.022) } else { folds }, M3::along(up, v3(1.0, 0.0, 0.0)), g.a).group(62).cell(0.0115 * s));
            if kind == "cargo" || l.has("pockets") {
                let c0 = on(0.62, 0.004, 0.084 * t + loose * 0.6);
                let f = M3::along(-up, v3(1.0, 0.0, 0.0));
                self.put(Part::new(mat::LEGS).add(block(c0, self.v(0.050, 0.058, 0.022), 0.012 * s, f, 0.0)).zone(z).group(63).cell(0.009 * s));
                self.put(Part::new(mat::LEGS2).add(block(c0 - up * (0.046 * s), self.v(0.053, 0.016, 0.027), 0.008 * s, f, 0.0)).zone(z).group(64).cell(0.008 * s));
            }
            if l.has("kneepads") {
                let c0 = sh(0.0, 0.040 + loose * 0.6, 0.0);
                self.put(Part::new(mat::METAL).add(e(c0, self.v(0.032, 0.060, 0.050), 0.0)).add(e(c0 + self.v(-0.004, 0.050, 0.0), self.v(0.026, 0.030, 0.044), 0.010 * s)).zone(z).group(65).cell(0.008 * s));
                for y in [-0.040, 0.040] {
                    self.put(Part::new(mat::LEATHER).shell(&calf, (loose + 0.006) * s).shell(&thigh[..1], (loose + 0.004) * s).slab(sh(0.0, 0.0, 0.0) + v3(0.0, y * s, 0.0), v3(0.0, 1.0, 0.0), -0.010 * s, 0.010 * s).zone(z).group(66).cell(0.009 * s));
                }
            }
            if peg {
                self.peg(&g, up, t, z);
                continue;
            }
            self.shoe(&g, &calf, lo, lf, z, i as u8);
        }
        let y = self.waist();
        let pat = if let Bump::Trews(..) = folds { Bump::None } else { folds };
        self.put(seat.cut(self.below(y)).bump(pat, M3::ID, k.pelvis).group(62));
        if l.has("hull") {
            // Chest waders on a man who fills them: one great ball of rubber.
            let (c, top) = (k.pelvis.lerp(k.chest, 0.46), self.ch(0.0, 0.012, 0.0).y);
            let grow = loose.max(0.014);
            let q = self.cloth(mat::LEGS, grow).cut(self.below(top)).cut(self.above(k.pelvis.y - 0.06 * s));
            self.put(q.bump(Bump::Cloth(s * 0.5 * (0.60 + 0.20 * b.belly), l.printed()), M3::ID, c).group(62));
            self.put(self.cloth(mat::LEGS, grow + 0.012).slab(v3(0.0, top, 0.0), v3(0.0, 1.0, 0.0), -0.016 * s, 0.012 * s).group(63).cell(0.0095 * s));
            for sd in [1.0f32, -1.0] {
                let at = self.onto(v3(0.6 * s, top - 0.022 * s, 0.088 * b.chest * sd * s), v3(-1.0, 0.0, 0.0), grow + 0.014);
                self.put(Part::new(mat::METAL).add(e(at, self.v(0.012, 0.024, 0.024), 0.0)).group(81).cell(0.0060 * s));
            }
        }
        if kind == "overalls" {
            let q = self.cloth(mat::LEGS, 0.0165).cut(self.below(self.ch(0.0, 0.060, 0.0).y)).cut(Cut::Plane(v3(-1.0, 0.0, 0.0), -(k.chest.x - 0.03 * s)));
            self.put(q.slab(k.chest, v3(0.0, 0.0, 1.0), -0.126 * s * b.chest, 0.126 * s * b.chest).bump(Bump::Cloth(s * 0.5 * (0.4 + 0.6 * b.chest), l.printed()), M3::ID, k.chest).group(62));
            let pk = block(self.ch(0.126 * b.chest + 0.016 + b.belly * 0.050, 0.0, 0.0), self.v(0.014, 0.036, 0.050), 0.008 * s, M3::ID, 0.0);
            self.put(Part::new(mat::LEGS).add(pk).group(63).cell(0.009 * s));
            for sd in [1.0f32, -1.0] {
                let q = self.cloth(mat::LEGS, 0.0180).slab(self.ch(0.0, 0.0, 0.092 * sd), v3(0.0, 0.0, 1.0), -0.021 * s, 0.021 * s);
                self.put(q.cut(self.above(y)).group(72));
                self.put(Part::new(mat::METAL).add(e(self.ch(0.134 * b.chest + 0.018 + b.belly * 0.016, 0.050, 0.092 * sd), self.v(0.012, 0.017, 0.017), 0.0)).group(71).cell(0.006 * s));
            }
        }
        if l.has("belt") {
            let grow = loose.max(0.010) + 0.007;
            self.put(self.cloth(mat::BELT, grow).slab(v3(0.0, y, 0.0), v3(0.0, 1.0, 0.0), -0.022 * s, 0.018 * s).group(73).zone(zone::HIPS).cell(0.010 * s));
            let x = 0.106 * b.waist.max(0.95) + grow + if b.belly > 0.0 { 0.046 * b.belly } else { 0.0 };
            let bk = v3(x * s, y - 0.002 * s, 0.0);
            if l.has("title") {
                // The champion's plate: a gold shield and two bars beside it.
                let mut q = Part::new(mat::METAL).add(er(bk + self.v(0.006, 0.006, 0.0), self.v(0.016, 0.058, 0.066), M3::ID, 0.0)).add(block(bk + self.v(0.004, 0.006, 0.0), self.v(0.010, 0.040, 0.066), 0.010 * s, M3::ID, 0.008 * s));
                q.prims.push(ring(bk + self.v(0.018, 0.006, 0.0), v3(1.0, 0.0, 0.0), 0.030 * s, 0.006 * s, 0.003 * s));
                self.put(q.zone(zone::HIPS).group(74).cell(0.0060 * s));
                for sd in [1.0f32, -1.0] {
                    let q = self.cloth(mat::METAL, grow + 0.012).slab(v3(0.0, y, 0.0), v3(0.0, 1.0, 0.0), -0.030 * s, 0.030 * s).slab(v3(0.0, 0.0, 0.098 * s * sd), v3(0.0, 0.0, 1.0), -0.020 * s, 0.020 * s).cut(Cut::Plane(v3(-1.0, 0.0, 0.0), 0.0));
                    self.put(q.zone(zone::HIPS).group(76).cell(0.007 * s));
                }
            }
            if l.has("disc") {
                // A ship's button the size of a fist.
                let q = Part::new(mat::METAL).add(er(bk + self.v(0.002, 0.0, 0.0), self.v(0.014, 0.036, 0.036), M3::ID, 0.0));
                self.put(q.zone(zone::HIPS).group(74).cell(0.0055 * s));
                self.put(Part::new(mat::METAL).add(ring(bk + self.v(0.008, 0.0, 0.0), v3(1.0, 0.0, 0.0), 0.034 * s, 0.0065 * s, 0.0)).zone(zone::HIPS).group(76).cell(0.0055 * s));
            } else if l.has("clasp") {
                // Two leaves that hook into each other.
                for sd in [1.0f32, -1.0] {
                    let c = bk + self.v(0.002, 0.0, 0.024 * sd);
                    self.put(Part::new(mat::METAL).add(er(c, self.v(0.012, 0.030, 0.027), M3::ID, 0.0)).add(block(c + self.v(-0.004, 0.0, 0.026 * sd), self.v(0.008, 0.013, 0.024), 0.005 * s, M3::ID, 0.006 * s)).zone(zone::HIPS).group(if sd > 0.0 { 74 } else { 76 }).cell(0.0055 * s));
                }
            } else if l.has("studs") {
                let mut q = Part::new(mat::METAL).zone(zone::HIPS).group(74).cell(0.0050 * s);
                for i in 0..9 {
                    let (sn, cs) = ((i as f32 - 4.0) * 0.36).sin_cos();
                    let at = self.onto(v3(0.0, y - 0.002 * s, 0.0) + v3(cs, 0.0, sn) * (0.4 * s), v3(-cs, 0.0, -sn), grow + 0.004);
                    q.prims.push(e(at, self.v(0.010, 0.010, 0.010), 0.0));
                }
                self.put(q);
            } else if !l.has("title") {
            self.put(Part::new(mat::METAL).add(block(bk, self.v(0.012, 0.027, 0.036), 0.007 * s, M3::ID, 0.0)).cut(Cut::Outside(block(bk + self.v(0.012, 0.0, 0.0), self.v(0.008, 0.015, 0.022), 0.003 * s, M3::ID, 0.0))).zone(zone::HIPS).group(74).cell(0.0055 * s));
            }
            for z in [0.062f32, -0.062, 0.115, -0.115] {
                let q = self.cloth(mat::LEGS, grow + 0.003).slab(v3(0.0, y, 0.0), v3(0.0, 1.0, 0.0), -0.030 * s, 0.022 * s).slab(v3(0.0, 0.0, z * s), v3(0.0, 0.0, 1.0), -0.007 * s, 0.007 * s);
                self.put(q.zone(zone::HIPS).group(75).cell(0.007 * s));
            }
        }
        if l.has("pouches") {
            for (x, z) in [(0.070, 0.128), (-0.020, 0.158), (-0.090, 0.110), (0.070, -0.128)] {
                let c = v3(x * s, y - 0.040 * s, z * s * b.hips.max(0.95));
                let rot = M3::rot_y(-(z.signum()) * (1.5708 - (z.abs() * 9.0).min(1.5)) * x.signum());
                self.put(Part::new(mat::LEATHER).add(block(c, self.v(0.030, 0.034, 0.022), 0.010 * s, rot, 0.0)).zone(zone::HIPS).group(76).cell(0.008 * s));
                self.put(Part::new(mat::BELT).add(block(c + self.v(0.0, 0.020, 0.0), self.v(0.033, 0.014, 0.026), 0.008 * s, rot, 0.0)).zone(zone::HIPS).group(77).cell(0.008 * s));
            }
        }
    }

    /// A leg of bone, in `sole`: a socket of leather laced to the thigh, a long
    /// jawbone out of the sea, waisted like a table leg, and an iron shoe.
    fn peg(&mut self, g: &Limb, up: V3, t: f32, z: u8) {
        let s = self.s;
        let end = g.c + g.end.apply(v3(-0.004, -0.074, 0.0) * (self.b.feet * s));
        let ax = (end - g.b).norm();
        let l = (end - g.b).len();
        let at = |u: f32| g.b + ax * (l * u);
        let cup = Part::new(mat::LEATHER)
            .add(cone(g.b - up * (0.105 * s), g.b, 0.072 * t * s, 0.062 * t * s, 0.0))
            .add(cone(g.b, at(0.17), 0.062 * t * s, 0.046 * s, 0.016 * s));
        self.put(cup.zone(z).group(67).cell(0.0095 * s));
        for u in [-0.082f32, -0.030] {
            let c = g.b + up * (u * s);
            self.put(Part::new(mat::METAL).add(ring(c, up, (0.071 - u.abs() * -0.02) * t * s, 0.0085 * s, 0.0)).zone(z).group(73).cell(0.0070 * s));
        }
        let bone = Part::new(mat::SOLE)
            .add(cone(at(0.15), at(0.52), 0.054 * s, 0.0330 * s, 0.0))
            .add(cone(at(0.50), at(0.92), 0.0330 * s, 0.0430 * s, 0.030 * s))
            .add(e(at(0.17), self.v(0.060, 0.034, 0.060), 0.020 * s));
        self.put(bone.zone(z).group(68).cell(0.0080 * s));
        self.put(Part::new(mat::METAL).add(cone(at(0.88), at(0.985), 0.0490 * s, 0.0360 * s, 0.0)).zone(z).group(69).cell(0.0075 * s));
    }

    fn shoe(&mut self, g: &Limb, calf: &[Prim], lo: V3, lf: f32, z: u8, i: u8) {
        let (l, s) = (self.l, self.s);
        let fs = self.b.feet * s;
        let f = &g.end;
        let at = |x: f32, y: f32, z: f32| g.c + f.apply(v3(x, y, z) * fs);
        let kind = l.shoes.as_str();
        let foot = [
            cone(at(-0.034, -0.034, 0.0), at(0.086, -0.044, 0.0), 0.038 * fs, 0.031 * fs, 0.0),
            er(at(0.108, -0.046, 0.002), v3(0.060, 0.024, 0.042) * fs, *f, 0.020 * fs),
            cone(at(-0.004, 0.02, 0.0), at(0.060, -0.022, 0.0), 0.039 * fs, 0.034 * fs, 0.028 * fs),
        ];
        if kind == "bare" {
            let mut p = Part::new(mat::SKIN).all(&foot).cell(0.008 * fs);
            for j in 0..5 {
                let zz = -0.034 + 0.017 * j as f32;
                let r = if (j == 0 && z & 1 == 0) || (j == 4 && z & 1 == 1) { 0.015 } else { 0.0105 };
                p.prims.push(er(at(0.166 - 0.5 * zz.abs(), -0.056, zz), v3(0.022, r, 0.0095) * fs, *f, 0.005 * fs));
            }
            self.put(p.zone(z).group(60 + i));
            return;
        }
        if kind == "heels" {
            // The foot in its stocking, arched as `heel` in the body asks, and
            // the toes flat on the ground beyond the ball.
            let down = clamp(-f.x.y, 0.0, 0.94).asin();
            let (t, ball) = (f.mul(&M3::rot_z(down * 0.92)), at(0.088, -0.052, 0.0));
            let on = |x: f32, y: f32, z: f32| ball + t.apply(v3(x, y, z) * fs);
            let arch = [
                cone(at(-0.030, -0.030, 0.0), at(0.020, -0.030, 0.0), 0.034 * fs, 0.026 * fs, 0.010 * fs),
                cone(at(0.010, -0.018, 0.0), on(0.0, 0.010, 0.0), 0.030 * fs, 0.029 * fs, 0.026 * fs),
                cone(on(-0.004, 0.004, 0.0), on(0.052, -0.006, 0.0), 0.030 * fs, 0.017 * fs, 0.016 * fs),
            ];
            self.put(Part::new(if l.legs == "tights" { mat::LEGS } else { mat::SKIN }).all(&arch).zone(z).group(60 + i).cell(0.0080 * fs));
            // A pump cut low, pointed like a pen, on a heel like a nail.
            let toe = cone(on(0.020, 0.000, 0.0), on(0.104, -0.014, 0.0), 0.030 * fs, 0.006 * fs, 0.014 * fs);
            let rim = (f.y * 0.90 - f.x * 0.44).norm();
            let floor = Cut::Plane(v3(0.0, -1.0, 0.0), -0.008 * fs);
            self.put(Part::new(mat::SHOE).shell(&arch, 0.0065 * fs).add(toe).cut(Cut::Plane(rim, at(0.058, -0.030, 0.0).dot(rim))).cut(floor).zone(z).group(67 + i).cell(0.0075 * fs));
            let seat = at(-0.046, -0.050, 0.0);
            let nail = v3(seat.x + 0.004 * fs, 0.005 * fs, seat.z);
            self.put(Part::new(mat::SHOE).add(cone(at(-0.038, -0.046, 0.0), seat.lerp(nail, 0.35), 0.024 * fs, 0.0105 * fs, 0.0)).add(cone(seat.lerp(nail, 0.30), nail, 0.0110 * fs, 0.0065 * fs, 0.006 * fs)).zone(z).group(69).cell(0.0062 * fs));
            self.put(Part::new(mat::SOLE).add(block(on(0.030, -0.0245, 0.0), v3(0.052, 0.0050, 0.024) * fs, 0.004 * fs, t, 0.0)).zone(z).group(70).cell(0.0070 * fs));
            return;
        }
        let top = match kind {
            "boots" => 0.56,
            "waders" => 0.92,
            "ankle" => 0.24,
            _ => 0.10,
        };
        let soft = kind == "sneakers";
        let g0 = if soft { 0.011 } else { 0.010 };
        let shaft = g0 + if kind == "waders" { 0.016 } else { 0.007 };
        let wf = if self.b.bust > 0.0 { 0.84 } else { 1.0 };
        let sd = if z & 1 == 0 { 1.0 } else { -1.0 };
        let mut p = Part::new(mat::SHOE);
        if soft {
            p = p.shell(&foot, g0 * fs).shell(calf, shaft * s);
        } else {
            // Cut from blocks: a heel that stands up straight, an instep that
            // falls to a square toe, and a shaft with a crease at the ankle.
            p = p.shell(calf, shaft * s);
            p.prims.push(cone(at(-0.030, -0.040, 0.0), at(-0.010, 0.040, 0.0), 0.043 * fs, 0.043 * fs, 0.014 * fs));
            p.prims.push(block(at(0.044, -0.022, 0.001), v3(0.066, 0.027, 0.037 * wf) * fs, 0.012 * fs, f.mul(&M3::rot_z(-0.36)), 0.012 * fs));
            p.prims.push(block(at(0.114, -0.042, 0.002), v3(0.056, 0.0235, 0.046 * wf) * fs, 0.013 * fs, f.mul(&M3::rot_z(-0.07)), 0.006 * fs));
            let mut r = vec![];
            rucks(&mut r, g.b, g.c, (0.062 * s, 0.056 * s), (0.82, 1.00), 2, 0.009 * s, 51 + i as u32, z);
            p = p.all(&r);
        }
        // The upper ends where the sole begins, or it bulges through it.
        p = p.cut(Cut::Plane(-lo, -(g.c.dot(lo) - lf * top))).cut(Cut::Plane(-f.y, -at(0.0, -0.0500, 0.0).dot(f.y)));
        self.put(p.zone(z).bump(if soft { Bump::None } else { Bump::Boot(fs * 0.5, sd) }, M3::ID, g.c).group(67 + i).cell(0.0095 * fs));
        // A heel, an arch that clears the ground, and a tread.
        let mut q = Part::new(mat::SOLE);
        if soft {
            q.prims.push(block(at(0.094, -0.0610, 0.002), v3(0.082, 0.0150, 0.0545) * fs, 0.007 * fs, *f, 0.0));
            q.prims.push(block(at(-0.028, -0.0535, 0.0), v3(0.048, 0.0230, 0.0520) * fs, 0.006 * fs, *f, 0.004 * fs));
            q.prims.push(block(at(0.050, -0.063, 0.0), v3(0.060, 0.014, 0.048) * fs, 0.010 * fs, *f, 0.008 * fs));
        } else {
            q.prims.push(block(at(0.114, -0.0620, 0.002), v3(0.068, 0.0140, 0.0540 * wf) * fs, 0.004 * fs, *f, 0.0));
            q.prims.push(block(at(-0.030, -0.0590, 0.0), v3(0.050, 0.0170, 0.0510 * wf) * fs, 0.003 * fs, *f, 0.0));
            q.prims.push(block(at(0.040, -0.0530, 0.0), v3(0.060, 0.0075, 0.0480 * wf) * fs, 0.004 * fs, *f, 0.0));
            if l.has("toecaps") {
                let q = Part::new(mat::METAL).add(block(at(0.120, -0.0400, 0.002), v3(0.056, 0.0270, 0.0495 * wf) * fs, 0.014 * fs, f.mul(&M3::rot_z(-0.07)), 0.0)).add(er(at(0.122, -0.0250, 0.002), v3(0.058, 0.0340, 0.0500 * wf) * fs, *f, 0.004 * fs));
                self.put(q.cut(Cut::Plane(-f.x, -at(0.108, 0.0, 0.0).dot(f.x))).cut(Cut::Plane(-f.y, -at(0.0, -0.0500, 0.0).dot(f.y))).zone(z).group(72).cell(0.0090 * fs));
            }
        }
        self.put(q.zone(z).bump(if soft { Bump::None } else { Bump::Boot(fs * 0.5, sd) }, M3::ID, g.c).group(69).cell(0.0085 * fs));
        if soft {
            self.put(Part::new(mat::SOLE).shell(&foot, (g0 + 0.0035) * fs).cut(Cut::Plane(-f.x, -at(0.126, 0.0, 0.0).dot(f.x))).cut(Cut::Plane(f.y, at(0.0, -0.026, 0.0).dot(f.y))).zone(z).group(70).cell(0.0085 * fs));
            for (x, w) in [(0.030, 0.010), (0.062, 0.010)] {
                let ax = (f.x * 0.9 + f.y * 0.45).norm();
                self.put(Part::new(mat::ACCENT).shell(&foot, (g0 + 0.003) * fs).slab(at(x, -0.02, 0.0), ax, -w * fs, w * fs).cut(Cut::Plane(f.y, at(0.0, 0.004, 0.0).dot(f.y))).zone(z).group(71).cell(0.0075 * fs));
            }
        }
        // Laces. On a boot they are drawn.
        for j in 0..if soft { 3 } else { 0 } {
            let c = at(0.088 - 0.028 * j as f32, -0.004 + 0.016 * j as f32 + g0 - 0.010, 0.0);
            self.put(Part::new(mat::SOLE).add(block(c, v3(0.0055, 0.0055, 0.022) * fs, 0.004 * fs, f.mul(&M3::rot_z(0.6)), 0.0)).zone(z).group(72 + (j as u8 & 1)).cell(0.0052 * fs));
        }
        if !soft {
            let c0 = g.c - lo * (lf * (top - 0.03));
            self.put(Part::new(if kind == "waders" { mat::SOLE } else { mat::SHOE }).shell(calf, (shaft + 0.013) * s).slab(c0, lo, -0.034 * s, 0.022 * s).zone(z).group(70).cell(0.0095 * s));
            if kind == "boots" {
                let c1 = g.c - lo * (lf * 0.16);
                self.put(Part::new(mat::BELT).shell(calf, (shaft + 0.010) * s).slab(c1, (lo + v3(0.25, 0.0, 0.0)).norm(), -0.011 * s, 0.011 * s).zone(z).group(71).cell(0.008 * s));
                self.put(Part::new(mat::METAL).add(block(c1 + v3(0.012, 0.0, if z & 1 == 0 { 0.050 } else { -0.050 }) * s, self.v(0.016, 0.013, 0.012), 0.004 * s, M3::ID, 0.0)).zone(z).group(73).cell(0.0055 * s));
            }
        }
    }

    fn gear(&mut self) {
        let (l, s, b) = (self.l, self.s, self.b);
        let y = self.waist();
        let up = v3(0.0, 1.0, 0.0);
        // Armour of one's own: `:chest` or `:hips`, then parts in the words of props.rs.
        for (i, w) in l.gear.iter().filter_map(|w| w.strip_prefix(':')?.split_once(' ')).flat_map(|(at, w)| w.split(';').map(move |p| (at, p))).enumerate() {
            let (o, z) = if w.0 == "hips" { (self.k.pelvis, zone::HIPS) } else { (self.k.chest, zone::CHEST) };
            if let Some(p) = crate::props::written(w.1, &mat::NAMES, o, s) {
                self.put(p.zone(z).group(200 + i as u8 % 40).cell(0.0090 * s));
            }
        }
        if l.has("suspenders") {
            for sd in [1.0f32, -1.0] {
                // Thin and finely cut: a thick strap shows every step of its side.
                let p = self.cloth(mat::LEATHER, 0.0105).slab(self.ch(0.0, 0.0, 0.088 * b.chest * sd), v3(0.0, 0.0, 1.0), -0.018 * s, 0.018 * s);
                self.put(p.cut(self.above(y)).cut(self.below(self.k.neck.y + 0.03 * s)).group(80).cell(0.0066 * s));
                self.put(Part::new(mat::METAL).add(block(v3((0.110 * b.waist + 0.024 + 0.05 * b.belly) * s, y + 0.020 * s, 0.084 * b.chest * sd * s), self.v(0.008, 0.016, 0.020), 0.005 * s, M3::ID, 0.0)).group(81).cell(0.006 * s));
            }
        }
        if l.has("apron") {
            let p = self.cloth(mat::LEATHER, 0.018).cut(Cut::Plane(v3(-1.0, 0.0, 0.0), -(self.k.chest.x + 0.015 * s)));
            let p = p.cut(self.below(self.ch(0.0, 0.085, 0.0).y)).slab(self.k.chest, v3(0.0, 0.0, 1.0), -0.132 * bib(b) * s, 0.132 * bib(b) * s);
            self.put(p.bump(Bump::Cloth(s * 0.5 * (0.4 + 0.6 * b.chest), l.printed()), M3::ID, self.k.chest).group(82));
            for sd in [1.0f32, -1.0] {
                self.put(self.cloth(mat::BELT, 0.0150).slab(self.ch(0.0, 0.0, 0.112 * bib(b) * sd), v3(0.0, 0.0, 1.0), -0.017 * s, 0.017 * s).cut(self.above(self.ch(0.0, 0.070, 0.0).y)).group(83).cell(0.009 * s));
            }
        }
        let strap = |t: &Self, m: u8, grow: f32, wd: f32, sd: f32| {
            let ax = v3(0.0, -0.78, 0.62 * sd).norm();
            t.cloth(m, grow).slab(t.ch(0.0, 0.020, 0.0), ax, -wd * s, wd * s).cut(t.above(y - 0.03 * s)).cell(0.009 * s)
        };
        if l.has("satchel") {
            let c = self.pe(-0.060, -0.060, 0.190 * b.hips);
            self.put(Part::new(mat::LEATHER).add(block(c, self.v(0.105, 0.080, 0.036), 0.022 * s, M3::ID, 0.0)).zone(zone::HIPS).group(84).cell(0.010 * s));
            self.put(Part::new(mat::ACCENT).add(block(c + self.v(0.0, 0.034, 0.004), self.v(0.109, 0.046, 0.040), 0.018 * s, M3::ID, 0.0)).zone(zone::HIPS).group(85).cell(0.010 * s));
            for x in [-0.050, 0.050] {
                self.put(Part::new(mat::BELT).add(block(c + self.v(x, -0.004, 0.042), self.v(0.010, 0.040, 0.006), 0.004 * s, M3::ID, 0.0)).zone(zone::HIPS).group(86).cell(0.006 * s));
                self.put(Part::new(mat::METAL).add(block(c + self.v(x, -0.026, 0.048), self.v(0.013, 0.010, 0.005), 0.003 * s, M3::ID, 0.0)).zone(zone::HIPS).group(87).cell(0.0055 * s));
            }
            let p = strap(self, mat::LEATHER, 0.0160, 0.016, 1.0);
            self.put(p.group(86));
        }
        if l.has("headlamp") {
            // The lamp off the front of a tram, in a harness, on the breastbone.
            for sd in [1.0f32, -1.0] {
                let p = strap(self, mat::BELT, 0.0150, 0.015, sd);
                self.put(p.group(86));
            }
            let at = self.onto(self.ch(0.45, 0.016, 0.0), v3(-1.0, 0.0, 0.0), 0.010);
            let f = M3::rot_z(-1.5708);
            self.put(Part::new(mat::METAL).add(Prim::new(Shape::Cyl(0.026 * s, 0.074 * s, 0.010 * s), f, at + self.v(0.008, 0.0, 0.0), 0.0)).add(Prim::new(Shape::Torus(0.066 * s, 0.013 * s), f, at + self.v(0.034, 0.0, 0.0), 0.004 * s)).zone(zone::CHEST).group(130).cell(0.0076 * s));
            self.put(Part::new(mat::GLOW).add(er(at + self.v(0.030, 0.0, 0.0), self.v(0.022, 0.058, 0.058), M3::ID, 0.0)).zone(zone::CHEST).group(131).cell(0.0072 * s));
        }
        if l.has("jaws") {
            // The jaws of the biggest shark she ever landed: the upper stands
            // up behind her head, the lower lies on her chest, and she looks out.
            let c = self.k.neck + self.v(-0.020, 0.052, 0.0);
            let at = |a: f32, out: f32| c + self.v(a.cos() * (0.166 + out) - 0.022, 0.004 - 0.112 * a.cos(), a.sin() * (0.192 + out));
            let mut bone = Part::new(mat::LEATHER).group(132).cell(0.0092 * s);
            let mut fangs = Part::new(mat::SOLE).group(133).cell(0.0070 * s);
            let n = 16;
            for i in 0..n {
                let a = |i: usize| i as f32 / n as f32 * std::f32::consts::TAU;
                let r = |i: usize| (0.0225 - 0.0060 * a(i).cos()) * s;
                bone.prims.push(cone(at(a(i), 0.0), at(a(i + 1), 0.0), r(i), r(i + 1), 0.004 * s));
                let m = a(i) + 0.5 * std::f32::consts::TAU / n as f32;
                // A crown of them behind the head, and a row under the chin.
                let long = 0.092 - 0.020 * m.cos();
                let d = v3(m.cos() * 0.42 - 0.10, 1.0, m.sin() * 0.46).norm();
                let p = at(m, 0.0) + d * (0.008 * s);
                fangs.prims.push(cone(p, p + d * (long * s), (0.0250 - 0.0035 * m.cos()) * s, 0.0010 * s, 0.0));
            }
            self.put(bone.zone(zone::CHEST));
            self.put(fangs.zone(zone::CHEST));
        }
        if l.has("bandolier") {
            let p = strap(self, mat::LEATHER, 0.0260, 0.022, -1.0);
            self.put(p.group(86));
            for i in 0..6 {
                let t = i as f32 / 5.0;
                let z = mix(-0.085, 0.085, t);
                let c = self.ch(0.128 * b.chest + 0.020 - z.abs() * 0.30, 0.020 + z * 0.80, -z);
                self.put(Part::new(mat::METAL).add(cone(c - self.v(0.0, 0.020, 0.0), c + self.v(0.0, 0.020, 0.0), 0.0095 * s, 0.0080 * s, 0.0)).group(87).cell(0.006 * s));
            }
        }
        if l.has("lifering") {
            // Hung on the near shoulder with the arm through it, so that whoever
            // looks on sees the whole round of it.
            let up = v3(0.0, 0.98, -0.20).norm();
            let (fw, ax) = (v3(1.0, 0.0, 0.0), v3(1.0, 0.0, 0.0).cross(up).norm());
            let (r, th) = (0.212 * s, 0.047 * s);
            let c = self.ch(0.012, -0.052, 0.150 * b.shoulders.min(1.3));
            let dir = |a: f32| fw * a.cos() + up * a.sin();
            let run = |a: f32| up * a.cos() - fw * a.sin();
            for q in 0..8 {
                let band = q % 2 == 1;
                let mid = q as f32 * std::f32::consts::FRAC_PI_4 + 0.30;
                let half = if band { 0.20 } else { 0.60 };
                let (m, g, th) = if band { (mat::OVER2, 87, th + 0.0035 * s) } else { (mat::OVER, 86, th) };
                let (lo, hi) = (run(mid - half) * -1.0, run(mid + half));
                let p = Part::new(m).add(ring(c, ax, r, th, 0.0)).cut(Cut::Plane(lo, c.dot(lo))).cut(Cut::Plane(hi, c.dot(hi))).cut(Cut::Plane(dir(mid) * -1.0, -c.dot(dir(mid))));
                self.put(p.zone(zone::CHEST).group(g).cell(0.0105 * s));
            }
            // The line round it, made fast at every band.
            let mut p = Part::new(mat::WOOD).group(88).cell(0.0072 * s);
            let out = |i: usize| {
                let a = i as f32 * std::f32::consts::TAU / 32.0;
                c + dir(a) * (r + th + (0.004 + 0.022 * ((a - 0.30 - std::f32::consts::FRAC_PI_4) * 2.0).sin().abs()) * s)
            };
            for i in 0..32 {
                p.prims.push(cone(out(i), out(i + 1), 0.0072 * s, 0.0072 * s, 0.0));
            }
            self.put(p.zone(zone::CHEST));
        }
        if l.has("knives") {
            // Four of them, handles up, across the chest.
            let ax = v3(0.0, -0.78, -0.62).norm();
            let p = strap(self, mat::LEATHER, 0.0260, 0.024, -1.0);
            self.put(p.group(86));
            let (mut grip, mut steel) = (Part::new(mat::SOLE).group(87).cell(0.0070 * s), Part::new(mat::METAL).group(88).cell(0.0066 * s));
            for i in 0..4 {
                let z = mix(-0.090, 0.070, i as f32 / 3.0);
                let y = 0.020 + z * 0.795;
                let at = self.onto(self.ch(0.4, y, -z), v3(-1.0, 0.0, 0.0), 0.034);
                let up = (v3(0.10, 0.0, 0.0) - ax).norm();
                grip.prims.push(cone(at + up * (0.022 * s), at + up * (0.074 * s), 0.0115 * s, 0.0140 * s, 0.0));
                steel.prims.push(er(at + up * (0.020 * s), self.v(0.010, 0.006, 0.020), M3::along(up, v3(1.0, 0.0, 0.0)), 0.0));
                steel.prims.push(er(at - up * (0.030 * s), self.v(0.007, 0.052, 0.015), M3::along(up, v3(1.0, 0.0, 0.0)), 0.002 * s));
            }
            self.put(grip.zone(zone::CHEST));
            self.put(steel.zone(zone::CHEST));
        }
        if l.has("rope") {
            for (i, g) in [0.020, 0.030].iter().enumerate() {
                let ax = v3(0.0, -0.78, 0.62).norm();
                let p = self.cloth(mat::ACCENT, *g).slab(self.ch(0.0, 0.010 - 0.030 * i as f32, 0.0), ax, -0.015 * s, 0.015 * s);
                self.put(p.bump(Bump::Wrap(0.020), M3::along(ax, v3(1.0, 0.0, 0.0)), self.k.chest).group(88).cell(0.009 * s));
            }
        }
        if l.has("chain") {
            let nc = self.k.neck + self.v(0.034, -0.040, 0.0);
            let rot = M3::rot_z(-0.80);
            let mut p = Part::new(mat::METAL).group(89).cell(0.0058 * s);
            for i in 0..26 {
                let (t, c) = (i as f32 / 26.0 * std::f32::consts::TAU).sin_cos();
                p.prims.push(er(nc + rot.apply(self.v(0.096 * c, 0.0, 0.096 * t)), self.v(0.0095, 0.0095, 0.0095), M3::ID, 0.003 * s));
            }
            self.put(p.zone(zone::CHEST));
            self.put(Part::new(mat::METAL).add(e(nc + rot.apply(self.v(0.100, 0.014, 0.0)), self.v(0.012, 0.022, 0.020), 0.0)).zone(zone::CHEST).group(90).cell(0.006 * s));
        }
        if l.has("tank") {
            for sd in [1.0f32, -1.0] {
                self.put(Part::new(mat::METAL).add(cone(self.ch(-0.205, -0.170, 0.066 * sd), self.ch(-0.195, 0.190, 0.066 * sd), 0.062 * s, 0.062 * s, 0.0)).zone(zone::CHEST).group(91).cell(0.010 * s));
                self.put(Part::new(mat::BELT).add(cone(self.ch(-0.195, 0.245, 0.066 * sd), self.ch(-0.195, 0.285, 0.066 * sd), 0.018 * s, 0.026 * s, 0.0)).zone(zone::CHEST).group(92).cell(0.007 * s));
                let p = self.cloth(mat::LEATHER, 0.024).slab(self.ch(0.0, 0.0, 0.092 * sd), v3(0.0, 0.0, 1.0), -0.017 * s, 0.017 * s).cut(self.above(y + 0.04 * s)).cut(self.below(self.k.neck.y + 0.02 * s));
                self.put(p.group(93).cell(0.009 * s));
            }
            for y in [-0.090, 0.110] {
                self.put(Part::new(mat::ACCENT).add(block(self.ch(-0.200, y, 0.0), self.v(0.069, 0.022, 0.137), 0.010 * s, M3::ID, 0.0)).zone(zone::CHEST).group(94).cell(0.009 * s));
            }
        }
        if l.has("horns") {
            // The harbour tannoy, mast and all, on a harness: two loudspeakers
            // that stand clear of the head.
            let (foot, top) = (self.ch(-0.165, -0.150, 0.0), self.ch(-0.240, 0.625, 0.0));
            self.put(Part::new(mat::METAL).add(cone(foot, top, 0.017 * s, 0.015 * s, 0.0)).zone(self.mast).group(94).cell(0.0120 * s));
            self.put(Part::new(mat::OVER2).add(block(self.ch(-0.172, -0.010, 0.0), self.v(0.034, 0.090, 0.070), 0.010 * s, M3::rot_z(0.19), 0.0)).zone(zone::CHEST).group(92).cell(0.0180 * s));
            for sd in [1.0f32, -1.0] {
                let d = v3(0.42, 0.16, 0.89 * sd).norm();
                let on = |t: f32| top + d * (t * s);
                let rot = M3::along(d, v3(0.0, 1.0, 0.0));
                // The bell is solid; a painted disc and a plug make the mouth.
                let bell = Part::new(mat::OVER).add(cone(on(0.020), on(0.120), 0.036 * s, 0.040 * s, 0.0)).add(cone(on(0.110), on(0.250), 0.036 * s, 0.092 * s, 0.030 * s)).add(Prim::new(Shape::Cyl(0.018 * s, 0.128 * s, 0.008 * s), rot, on(0.240), 0.034 * s));
                self.put(bell.cut(Cut::Plane(d, on(0.256).dot(d))).zone(self.mast).group(91).cell(0.0138 * s));
                self.put(Part::new(mat::OVER2).add(Prim::new(Shape::Cyl(0.008 * s, 0.104 * s, 0.003 * s), rot, on(0.256), 0.0)).zone(self.mast).group(93).cell(0.0130 * s));
                self.put(Part::new(mat::OVER).add(cone(on(0.254), on(0.276), 0.036 * s, 0.020 * s, 0.0)).zone(self.mast).group(97).cell(0.0110 * s));
                let p = self.cloth(mat::BELT, 0.013).slab(self.ch(0.0, 0.0, 0.078 * sd), v3(0.0, 0.0, 1.0), -0.014 * s, 0.014 * s).cut(self.above(self.ch(0.0, -0.10, 0.0).y)).cut(self.below(self.k.neck.y + 0.02 * s));
                self.put(p.group(95).cell(0.0145 * s));
            }
        }
        if l.has("loot") {
            // Everything that was not nailed down, in a sack half his size.
            let bag = |c: V3, r: V3, rot: f32, k: f32| er(self.ch(c.x, c.y, c.z), r * s, M3::rot_z(rot), k * s);
            let mut q = Part::new(mat::LEATHER).group(91).cell(0.0175 * s);
            q.prims.extend([
                bag(v3(-0.235, -0.020, 0.010), v3(0.150, 0.190, 0.178), 0.20, 0.0),
                bag(v3(-0.270, -0.120, -0.050), v3(0.120, 0.110, 0.130), 0.0, 0.050),
                bag(v3(-0.300, 0.030, 0.080), v3(0.080, 0.080, 0.080), 0.0, 0.030),
                bag(v3(-0.200, 0.150, 0.0), v3(0.090, 0.080, 0.100), 0.30, 0.060),
                bag(v3(-0.215, 0.255, 0.0), v3(0.085, 0.034, 0.100), 0.10, 0.018),
            ]);
            self.put(q.bump(Bump::Folds(1.0, 9.0), M3::ID, self.ch(-0.2, 0.0, 0.0)).zone(zone::CHEST));
            self.put(Part::new(mat::ACCENT).add(Prim::new(Shape::Torus(0.066 * s, 0.013 * s), M3::rot_z(0.24), self.ch(-0.206, 0.218, 0.0), 0.0)).group(92).zone(zone::CHEST).cell(0.0110 * s));
            // A ship's horn, somebody's umbrella, and a frying pan on a string.
            let (a, b) = (self.ch(-0.210, 0.200, 0.040), self.ch(-0.330, 0.430, 0.100));
            let d = (b - a).norm();
            self.put(Part::new(mat::METAL).add(cone(a, b, 0.013 * s, 0.024 * s, 0.0)).add(cone(b - d * (0.030 * s), b + d * (0.050 * s), 0.020 * s, 0.072 * s, 0.010 * s)).cut(Cut::Plane(d, b.dot(d) + 0.070 * s)).group(94).zone(zone::CHEST).cell(0.0125 * s));
            self.put(Part::new(mat::INK).add(Prim::new(Shape::Cyl(0.003 * s, 0.066 * s, 0.002 * s), M3::along(d, v3(1.0, 0.0, 0.0)), b + d * (0.070 * s), 0.0)).group(95).zone(zone::CHEST).cell(0.0125 * s));
            let (a, b) = (self.ch(-0.220, 0.180, -0.050), self.ch(-0.160, 0.500, -0.110));
            let d = (b - a).norm();
            self.put(Part::new(mat::TOP2).add(cone(a, b - d * (0.060 * s), 0.034 * s, 0.012 * s, 0.0)).group(97).zone(zone::CHEST).cell(0.0125 * s));
            let hook = Part::new(mat::WOOD).add(cone(b - d * (0.080 * s), b, 0.0085 * s, 0.0085 * s, 0.0)).add(Prim::new(Shape::Torus(0.026 * s, 0.0085 * s), M3::rot_x(1.5708), b + self.v(-0.026, 0.0, 0.0), 0.002 * s)).cut(Cut::Outside(block(b + self.v(-0.040, -0.040, 0.0), self.v(0.030, 0.040, 0.030), 0.001, M3::ID, 0.0)));
            self.put(hook.group(98).zone(zone::CHEST).cell(0.0092 * s));
            let c = self.ch(-0.250, -0.100, 0.205);
            let f = M3::rot_x(1.40).mul(&M3::rot_z(0.10));
            self.put(Part::new(mat::METAL).add(Prim::new(Shape::Cyl(0.013 * s, 0.080 * s, 0.006 * s), f, c, 0.0)).add(cone(c + self.v(0.010, 0.070, 0.0), c + self.v(0.040, 0.205, -0.020), 0.0100 * s, 0.0115 * s, 0.004 * s)).group(99).zone(zone::CHEST).cell(0.0115 * s));
            for sd in [1.0f32, -1.0] {
                let p = self.cloth(mat::BELT, 0.027).slab(self.ch(0.0, 0.0, 0.095 * sd), v3(0.0, 0.0, 1.0), -0.017 * s, 0.017 * s).cut(self.above(self.ch(0.0, -0.08, 0.0).y)).cut(self.below(self.k.neck.y + 0.02 * s));
                self.put(p.group(93).cell(0.009 * s));
            }
        }
        if l.has("backpack") {
            self.put(Part::new(mat::LEATHER).add(block(self.ch(-0.190, 0.000, 0.0), self.v(0.075, 0.165, 0.120), 0.040 * s, M3::ID, 0.0)).zone(zone::CHEST).bump(Bump::Folds(0.7, 12.0), M3::ID, self.k.chest).group(91).cell(0.012 * s));
            self.put(Part::new(mat::ACCENT).add(cone(self.ch(-0.185, 0.185, -0.130), self.ch(-0.185, 0.185, 0.130), 0.044 * s, 0.044 * s, 0.0)).zone(zone::CHEST).group(92).cell(0.010 * s));
            for sd in [1.0f32, -1.0] {
                let p = self.cloth(mat::BELT, 0.027).slab(self.ch(0.0, 0.0, 0.095 * sd), v3(0.0, 0.0, 1.0), -0.017 * s, 0.017 * s).cut(self.above(self.ch(0.0, -0.08, 0.0).y)).cut(self.below(self.k.neck.y + 0.02 * s));
                self.put(p.group(93).cell(0.009 * s));
            }
        }
        if l.has("scarf") {
            // Wound three times, each turn lying its own way over the last,
            // and one end thrown down the front.
            let nc = self.k.neck + self.v(-0.004, 0.018, 0.0);
            for (i, (r, q, tilt, roll, y)) in [(0.070, 0.0165, -0.06, 0.10, 0.030), (0.080, 0.0185, -0.36, -0.12, 0.004), (0.088, 0.0170, -0.62, 0.10, -0.026)].into_iter().enumerate() {
                let m = M3::rot_x(roll).mul(&M3::rot_z(tilt));
                let mut p = Part::new(mat::ACCENT).add(Prim::new(Shape::Torus(r * s, q * s), m, nc + up * (y * s), 0.0));
                p.prims.push(Prim::new(Shape::Torus((r + 0.002) * s, q * 0.72 * s), m, nc + up * ((y - 0.017) * s), 0.010 * s));
                self.put(p.zone(zone::CHEST).group([95, 122, 95][i]).cell(0.0080 * s));
            }
            let kn = nc + self.v(0.074, -0.052, 0.052);
            self.put(Part::new(mat::ACCENT).add(er(kn, self.v(0.022, 0.026, 0.025), M3::rot_z(0.3), 0.0)).zone(zone::CHEST).group(123).cell(0.0070 * s));
            let mut q = Part::new(mat::ACCENT).group(124).cell(0.0075 * s);
            blade(&mut q.prims, kn, kn + self.v(0.034, -0.150, 0.026), v3(1.0, 0.2, 0.55).norm(), 0.034 * s, 0.0075 * s, 0.008 * s);
            blade(&mut q.prims, kn, kn + self.v(0.020, -0.105, 0.052), v3(1.0, 0.2, 0.75).norm(), 0.024 * s, 0.0075 * s, 0.004 * s);
            self.put(q.zone(zone::CHEST));
        }
        if l.has("sash") {
            self.put(self.cloth(mat::ACCENT, 0.026).slab(v3(0.0, y - 0.004 * s, 0.0), v3(0.06, 1.0, 0.10).norm(), -0.034 * s, 0.032 * s).zone(zone::HIPS).group(96).cell(0.010 * s));
            self.put(Part::new(mat::ACCENT).add(e(self.pe(0.105 + 0.03 * b.belly, 0.045, 0.080), self.v(0.032, 0.034, 0.034), 0.0)).zone(zone::HIPS).group(97).cell(0.009 * s));
        }
        if l.has("hook") {
            let c = self.pe(0.020, -0.030, -0.170);
            self.put(Part::new(mat::METAL).add(cone(c + self.v(0.0, 0.07, 0.0), c, 0.010 * s, 0.010 * s, 0.0)).add(Prim::new(Shape::Torus(0.034 * s, 0.010 * s), M3::rot_x(1.5708), c - self.v(-0.034, 0.010, 0.0), 0.006 * s)).zone(zone::HIPS).group(98).cell(0.007 * s));
        }
    }

    fn head(&mut self) {
        let (l, b) = (self.l, self.b);
        let s = self.s * b.head * HEAD;
        let o = self.k.head;
        let h = |x: f32, y: f32, z: f32| o + v3(x, y, z) * s;
        let r = |x: f32, y: f32, z: f32| v3(x, y, z) * s;
        let z = zone::HEAD;
        let (j, n) = (b.jaw, b.nose);
        let fem = b.bust > 0.0;
        let id = M3::ID;
        let cell = 0.0056 * s;

        // ---- skull and face ---------------------------------------------------
        let mut p = Part::new(mat::FACE).group(1).cell(cell);
        p.origin = o;
        let br = b.brow * if fem { 0.45 } else { 1.0 };
        let gn = b.gaunt * if fem { 0.6 } else { 1.0 };
        let masked = l.has("mask") || l.has("kerchief") || l.has("gasmask") || matches!(l.hat.as_str(), "diver" | "welder");
        // The crown grows from the ears up, the chin forwards and down.
        let (cr, ch) = (b.crown, b.chin - 1.0);
        p.prims.extend([
            // Cranium, and a forehead that leans back in one plane.
            e(h(-0.016, 0.036 + 0.050 * (cr - 1.0), 0.0), r(0.088, 0.094 + 0.050 * (cr - 1.0), 0.076), 0.0),
            block(h(0.040, 0.056 + 0.030 * (cr - 1.0), 0.0), r(0.030, 0.036 + 0.030 * (cr - 1.0), 0.047), 0.022 * s, M3::rot_z(0.20), 0.026 * s),
            // The muzzle, and the block of the chin.
            e(h(0.028, -0.034, 0.0), r(0.056, 0.058, 0.050), 0.030 * s),
            e(h(0.046, -0.056, 0.0), r(0.038, 0.028, 0.031), 0.020 * s),
            block(h(0.060 + 0.030 * ch, -0.098 - 0.014 * ch, 0.0), if fem { r(0.018, 0.015, 0.0165 * j) } else { r(0.022 + 0.004 * ch, 0.020 + 0.012 * ch, 0.030 * j) }, if fem { 0.012 } else { 0.010 + 0.010 * ch.max(0.0) } * s, M3::rot_z(-0.10), if fem { 0.016 } else { 0.016 + 0.006 * ch.max(0.0) } * s),
        ]);
        if b.jowls > 0.0 {
            // Fat under the jaw, wider than the head it hangs from, and rolls at
            // the nape where a neck used to be.
            let q = b.jowls;
            p.prims.push(e(h(0.030, -0.118 - 0.012 * q, 0.0), r(0.056 + 0.010 * q, 0.030 + 0.012 * q, 0.054 + 0.022 * q), 0.012 * s));
            p.prims.push(e(h(-0.072 - 0.008 * q, -0.040, 0.0), r(0.030, 0.022 + 0.004 * q, 0.056 + 0.010 * q), 0.010 * s));
            p.prims.push(e(h(-0.078 - 0.012 * q, -0.082, 0.0), r(0.036, 0.024 + 0.004 * q, 0.064 + 0.014 * q), 0.005 * s));
            for sd in [1.0f32, -1.0] {
                p.prims.push(e(h(0.026, -0.072 - 0.006 * q, (0.046 + 0.016 * q) * sd), r(0.044, 0.036 + 0.008 * q, 0.030 + 0.008 * q), 0.014 * s));
            }
        }
        if !masked {
          p.prims.extend([
            // Nose: a flat bridge with an edge each side, then the tip.
            cone(h(0.074, 0.018, 0.0), h(if fem { 0.094 } else { 0.100 } + 0.008 * n, -0.022, 0.0), 0.0080 * s, 0.0098 * s * n, 0.007 * s),
            block(h(if fem { 0.086 } else { 0.092 } + 0.004 * n, -0.004, 0.0), r(0.0085, 0.0230, 0.0058 * n), 0.0025 * s, M3::rot_z(0.44), if fem { 0.007 } else { 0.004 } * s),
            e(h(if fem && l.has("hooknose") { 0.088 } else if fem { 0.096 } else { 0.102 } + 0.008 * n, -0.0235, 0.0), r(0.0120 * n, 0.0095 * n, 0.0098 * n), if fem { 0.009 } else { 0.005 } * s),
            // Lips.
            e(h(if fem { 0.0865 } else { 0.0835 }, -0.0560, 0.0), r(0.0095, if fem { 0.0080 } else { 0.0050 }, if fem { 0.0175 } else { 0.0205 }), 0.005 * s),
            e(h(if fem { 0.0850 } else { 0.0815 + 0.012 * ch.max(0.0) }, -0.0680, 0.0), r(0.0110, if fem { 0.0095 } else { 0.0068 + 0.002 * ch.max(0.0) }, if fem { 0.0150 } else { 0.0175 + 0.004 * ch.max(0.0) }), 0.005 * s),
          ]);
          if l.has("hooknose") {
            // A beak: high at the bridge, and the tip hangs.
            let (x, w) = if fem { (0.099, 0.74) } else { (0.108, 1.0) };
            p.prims.push(cone(h(0.080, 0.014, 0.0), h(x + 0.008 * n, -0.004, 0.0), 0.0085 * w * s, 0.0092 * w * s, 0.006 * s));
            p.prims.push(cone(h(x + 0.008 * n, -0.004, 0.0), h(x + 0.003 + 0.010 * n, if fem { -0.0300 } else { -0.0325 }, 0.0), 0.0092 * w * s, 0.0080 * w * n * s, 0.004 * s));
          }
          if l.has("broadnose") {
            // Low in the bridge, and the wings as wide as an eye.
            p.prims.push(e(h(0.095, -0.0265, 0.0), r(0.0130, 0.0092, 0.0205), 0.006 * s));
          }
          if l.has("fulllips") {
            p.prims.push(e(h(0.0880, -0.0550, 0.0), r(0.0110, 0.0090, 0.0185), 0.004 * s));
            p.prims.push(e(h(0.0865, -0.0685, 0.0), r(0.0125, 0.0105, 0.0170), 0.004 * s));
          }
          if l.has("roundcheeks") {
            for sd in [1.0f32, -1.0] {
                p.prims.push(e(h(0.050, -0.030, 0.041 * sd), r(0.030, 0.027, 0.023), 0.014 * s));
            }
          }
          if l.has("bulbnose") {
            // Every penny of it paid for, a glass at a time.
            p.prims.push(e(h(0.106 + 0.010 * n, -0.0200, 0.0), r(0.0170 * n, 0.0155 * n, 0.0165 * n), 0.005 * s));
          }
          if l.has("brokennose") {
            // Set by somebody in a hurry: flat, wide, and round a corner.
            p.prims.push(cone(h(0.080, 0.014, 0.001), h(0.101, -0.002, 0.0065), 0.0095 * s, 0.0115 * s, 0.004 * s));
            p.prims.push(cone(h(0.101, -0.002, 0.0065), h(0.106, -0.0230, -0.002), 0.0115 * s, 0.0130 * s, 0.004 * s));
            p.prims.push(e(h(0.097, -0.0265, 0.0), r(0.0140, 0.0100, 0.0245 * n.min(1.3)), 0.005 * s));
          }
        }
        for sd in [1.0f32, -1.0] {
            p.prims.extend([
                // The jaw: down from the ear to a corner, then forward to the chin.
                cone(h(-0.012, -0.012, if fem { 0.060 } else { 0.066 } * sd), h(-0.004, if fem { -0.050 } else { -0.062 }, (0.034 + 0.026 * j) * sd), 0.0140 * s, if fem { 0.0135 } else { 0.0165 } * s, 0.018 * s),
                cone(h(-0.004, if fem { -0.052 } else { -0.064 }, (0.034 + 0.026 * j) * sd), h(0.058 + 0.026 * ch, if fem { -0.098 } else { -0.102 - 0.016 * ch }, if fem { 0.007 } else { 0.017 * j } * sd), if fem { 0.0135 } else { 0.0165 } * s, if fem { 0.0120 } else { 0.0150 } * s, 0.014 * s),
                // Cheekbone, running back to the ear as a ridge.
                cone(h(0.066, -0.014, 0.036 * sd), h(0.030, -0.008, 0.062 * sd), 0.0150 * s, 0.0125 * s, 0.012 * s),
                cone(h(0.030, -0.008, 0.062 * sd), h(-0.012, 0.000, 0.071 * sd), 0.0125 * s, 0.0080 * s, 0.010 * s),
                er(h(-0.020, -0.004, 0.082 * sd), r(0.0175, 0.0310, 0.0085), M3::rot_z(0.20).mul(&M3::rot_y(0.38 * sd)), 0.004 * s),
            ]);
            if !masked {
                p.prims.push(e(h(0.0920, -0.0285, 0.0125 * n * sd), r(0.0120, 0.0082, 0.0076 * n), 0.004 * s));
            }
            if b.gaunt > 0.8 {
                // Temples fall in on the old and the hungry.
                p.cuts.push(Cut::Carve(e(h(0.034, 0.040, 0.082 * sd), r(0.026, 0.026, 0.016), 0.0), 0.014 * s));
            }
            // Hollow cheek, then the socket, then the brow that roofs it.
            if fem && b.gaunt > 0.7 {
                p.cuts.push(Cut::Carve(er(h(0.040, -0.050, 0.064 * sd), r(0.030, 0.021, 0.0135), M3::rot_y(0.45 * sd), 0.0), 0.016 * s));
            }
            if !fem {
                p.cuts.push(Cut::Carve(er(h(0.044, -0.048, (0.066 + 0.022 * (j - 1.0).max(0.0) - 0.007 * gn) * sd), r(0.030, 0.024, 0.0110 + 0.0115 * gn), M3::rot_y(0.45 * sd), 0.0), 0.022 * s));
            }
            p.cuts.push(Cut::Carve(e(h(0.103 - 0.004 * br, 0.000, 0.037 * sd), r(0.0290, 0.0150, 0.0250), 0.0), 0.007 * s));
            p.cuts.push(Cut::Outside(er(h(-0.013, 0.000, 0.0935 * sd), r(0.0090, 0.0190, 0.0065), M3::rot_z(0.20), 0.0)));
        }
        // A dent under the lower lip keeps the chin apart.
        p.cuts.push(Cut::Carve(e(h(0.094, -0.0800, 0.0), r(0.0160, 0.0065, 0.0230), 0.0), 0.006 * s));
        // Behind the glass of a lantern there is a flame, and nobody.
        let nobody = l.hat == "lantern";
        if !nobody {
            self.put(p.zone(z));
        }
        // The brow is its own ridge, laid on after the sockets are cut.
        let mut p = Part::new(mat::FACE).group(1).cell(cell);
        p.origin = o;
        for sd in [1.0f32, -1.0] {
            let (a, q) = (0.0085 + 0.0045 * br, 0.0070 + 0.0035 * br);
            p.prims.extend([
                cone(h(0.074 + 0.004 * br, 0.022, 0.006 * sd), h(0.070 + 0.004 * br, 0.026, 0.032 * sd), a * s, a * s, 0.006 * s),
                cone(h(0.070 + 0.004 * br, 0.026, 0.032 * sd), h(0.044, 0.022, 0.058 * sd), a * s, q * s, 0.006 * s),
            ]);
        }
        if !fem && !nobody {
            p.prims.push(block(h(0.048, 0.044, 0.0), r(0.022, 0.024, 0.044), 0.018 * s, M3::rot_z(0.20), 0.014 * s));
            self.put(p.zone(z));
        }

        // ---- hair ---------------------------------------------------------------
        let covered = matches!(l.hat.as_str(), "beanie" | "captain" | "hood" | "souwester" | "helmet" | "cap" | "bucket" | "diver" | "welder" | "topper" | "bicorne" | "fishhead" | "drowned") || l.hat.starts_with(':');
        let cap = |g: f32| Prim { grow: g * s, ..e(h(-0.016, 0.040, 0.0), r(0.095, 0.099, 0.084), 0.0) };
        let line = |p: Part, x: f32, y: f32| {
            let n = v3(0.80, -0.60, 0.0);
            p.cut(Cut::Plane(n, h(x, y, 0.0).dot(n)))
        };
        let strand = Bump::Hair(1.0, 75.0);
        // Strands run back over the skull, or straight down for hair that hangs.
        let grain = if matches!(l.hair.as_str(), "bob" | "long" | "waves") { id } else { M3::along(v3(-1.0, 0.0, 0.0), v3(0.0, 1.0, 0.0)) };
        let hp = || Part::new(mat::HAIR).group(100).cell(0.0062 * s).bump(strand, grain, o);
        // A lock that leaves the scalp at `d` and is combed towards `to`.
        let comb = |p: &mut Part, d: V3, to: V3, len: f32, w: f32, lift: f32| {
            let c = h(-0.016, 0.040, 0.0);
            let d = d.norm();
            let tan = (to - d * to.dot(d)).norm();
            // Round the skull, rising off it and settling again at the tip.
            let at = |t: f32| {
                let (sn, cs) = (len * t / 0.100).sin_cos();
                let q = d * cs + tan * sn;
                c + q.mul_el(r(0.092, 0.096, 0.081)) + q * (lift * (t * 3.0).sin().max(0.0) * s)
            };
            lock(p, &[at(0.0), at(0.28), at(0.55), at(0.80), at(1.0)], w * s, 0.0040 * s, 0.010 * s);
        };
        match l.hair.as_str() {
            "bald" => {}
            "buzz" => self.put(line(hp().add(cap(0.0035)), 0.069, 0.056).zone(z)),
            "flattop" => {
                let q = line(hp().add(cap(0.003)), 0.068, 0.056);
                self.put(q.zone(z));
                let q = hp().add(block(h(-0.010, 0.128, 0.0), r(0.084, 0.042, 0.072), 0.016 * s, M3::rot_z(0.08), 0.0));
                self.put(q.add(block(h(-0.012, 0.100, 0.0), r(0.078, 0.030, 0.076), 0.020 * s, id, 0.010 * s)).zone(z));
            }
            "quiff" => {
                // Shaved round the sides, and all of it on top thrown forward
                // like the bow of a ship: up off the crown, out over the brow.
                self.put(line(hp().add(cap(0.0035)), 0.069, 0.055).zone(z));
                let mut q = hp();
                for i in 0..5 {
                    let a = (i as f32 - 2.0) / 2.0;
                    let k = 1.0 - a * a;
                    let p = [
                        h(-0.088 + 0.020 * k, 0.086 + 0.018 * k, 0.050 * a),
                        h(-0.034, 0.120 + 0.016 * k, 0.056 * a),
                        h(0.034 + 0.010 * k, 0.134 + 0.026 * k, 0.057 * a),
                        h(0.096 + 0.034 * k, 0.126 + 0.034 * k, 0.050 * a),
                        h(0.120 + 0.060 * k, 0.092 + 0.040 * k, 0.036 * a),
                    ];
                    for (j, w) in [0.020f32, 0.030, 0.034, 0.024, 0.0030].windows(2).enumerate() {
                        q.prims.push(cone(p[j], p[j + 1], w[0] * s, w[1] * s, 0.005 * s));
                    }
                }
                // What it stands on.
                q.prims.push(er(h(0.030, 0.104, 0.0), r(0.056, 0.042, 0.058), M3::rot_z(0.30), 0.012 * s));
                blade(&mut q.prims, h(0.074, 0.110, 0.026), h(0.112, 0.044, 0.042), v3(1.0, 0.5, 0.2), 0.0110 * s, 0.0065 * s, 0.004 * s);
                for sd in [1.0f32, -1.0] {
                    blade(&mut q.prims, h(0.004, 0.044, 0.078 * sd), h(0.018, -0.046, 0.077 * sd), v3(0.0, 0.0, sd), 0.0150 * s, 0.0055 * s, 0.003 * s);
                }
                if covered {
                    q = q.cut(self.below(h(0.0, 0.050, 0.0).y));
                }
                self.put(q.zone(z));
            }
            "loaf" | "fallen" => self.loaf(),
            "mohawk" => {
                // One tall fin of blades, the front ones raked forward.
                let mut q = hp();
                let c = h(-0.014, 0.034, 0.0);
                for i in 0..13 {
                    let a = 0.92 - i as f32 * 0.215;
                    let d = v3(a.sin(), a.cos(), 0.0);
                    let t = i as f32 / 12.0;
                    let l = 0.150 + 0.066 * (1.0 - (t * 2.2 - 0.7).abs()).max(0.0) - if i & 1 == 1 { 0.020 } else { 0.0 };
                    let rake = v3(0.030 - 0.075 * t, 0.012, 0.0);
                    let z = if i & 1 == 0 { 0.004 } else { -0.004 };
                    lock(&mut q, &[c + d * (0.076 * s) + v3(0.0, 0.0, z * s), c + (d * (l * 0.72) + rake * 0.35) * s, c + (d * l + rake) * s], 0.0230 * s, 0.0025 * s, 0.010 * s);
                }
                self.put(q.zone(z));
            }
            "slick" | "ponytail" | "whip" | "braid" | "undercut" | "twintails" | "bun" | "topknot" => {
                let tied = !matches!(l.hair.as_str(), "slick" | "undercut");
                if tied && l.has("rows") {
                    // Plaited flat to the head, nine rows from the brow to the
                    // knot, and skin in the partings.
                    let c = h(-0.016, 0.040, 0.0);
                    let on = |x: f32, y: f32, z: f32| c + v3(x, y, z).norm().mul_el(r(0.0925, 0.0985, 0.0805));
                    let mut q = Part::new(mat::HAIR).group(100).cell(0.0046 * s);
                    for i in 0..9 {
                        let a = (i as f32 - 4.0) / 4.0;
                        let start = if i & 1 == 0 { 0.05 } else { -0.05 };
                        let pts = [on(0.90 - 0.42 * a * a, 0.50 + start - 0.30 * a * a, 0.92 * a), on(0.40, 0.92 - 0.42 * a * a, 1.05 * a), on(-0.42, 0.86 - 0.52 * a * a, 0.98 * a), on(-0.98, 0.20 - 0.10 * a * a, 0.30 * a)];
                        let at = |t: f32| {
                            let x = clamp(t, 0.0, 1.0) * 3.0;
                            let (j, u) = ((x as usize).min(2) as i32, x - (x as usize).min(2) as f32);
                            let p = |n: i32| pts[n.clamp(0, 3) as usize];
                            let (a, b, c, d) = (p(j - 1), p(j), p(j + 1), p(j + 2));
                            (b * 2.0 + (c - a) * u + (a * 2.0 - b * 5.0 + c * 4.0 - d) * (u * u) + (b * 3.0 - a - c * 3.0 + d) * (u * u * u)) * 0.5
                        };
                        let m = 14;
                        let w = |t: f32| 0.0112 * s * (0.40 + 0.60 * (t * 5.0).min(1.0)) * (1.0 + 0.10 * ((t * m as f32 * std::f32::consts::PI).cos())) * (1.0 - 0.25 * smoothstep(0.7, 1.0, t));
                        for n in 0..m * 2 {
                            let (t0, t1) = (n as f32 / (2 * m) as f32, (n + 1) as f32 / (2 * m) as f32);
                            q.prims.push(cone(at(t0), at(t1), w(t0), w(t1), 0.0004 * s));
                        }
                    }
                    self.put(q.zone(z));
                    // The nape, where it is too short to plait.
                    self.put(hp().add(cap(0.001)).cut(self.above(h(0.0, 0.030, 0.0).y)).cut(Cut::Plane(v3(1.0, 0.0, 0.0), h(-0.040, 0.0, 0.0).x)).zone(z));
                } else {
                let q = line(hp().add(cap(0.006)), 0.074, 0.062);
                if l.hair == "undercut" || l.hair == "topknot" {
                    self.put(line(Part::new(mat::HAIR).add(cap(0.002)).group(99).cell(0.0065 * s), 0.066, 0.052).zone(z));
                    self.put(q.cut(self.above(h(0.0, 0.066, 0.0).y)).zone(z));
                } else {
                    self.put(q.zone(z));
                }
                let mut q = hp();
                if tied {
                    // Drawn back to the knot over a full crown.
                    q.prims.push(cap(0.006));
                    q.prims.push(er(h(-0.014, 0.078, 0.0), r(0.074, 0.056, 0.070), M3::rot_z(0.30), 0.030 * s));
                    q.prims.push(cone(h(-0.050, 0.060, 0.0), h(-0.104, 0.080, 0.0), 0.066 * s, 0.028 * s, 0.020 * s));
                    q = line(q, 0.072, 0.066);
                } else {
                    // Combed back in a few flat blades, each with its own edge.
                    for i in 0..7 {
                        let a = (i as f32 - 3.0) / 3.0;
                        let lift = 0.012 * (1.0 - a * a);
                        let p0 = h(0.062 - 0.030 * a * a, 0.098 - 0.036 * a * a, 0.052 * a);
                        let p1 = h(0.000, 0.138 + lift - 0.040 * a * a, 0.070 * a);
                        let p2 = h(-0.100, 0.086 - 0.050 * a.abs(), 0.060 * a);
                        let up = v3(0.1, 1.0, a * 1.3).norm();
                        blade(&mut q.prims, p0 - (p1 - p0) * 0.15, p1 + (p2 - p1) * 0.30, up, 0.0190 * s, 0.0095 * s, 0.004 * s);
                        blade(&mut q.prims, p1 - (p2 - p1) * 0.18, p2, (up + v3(-0.8, 0.0, 0.0)).norm(), 0.0200 * s, 0.0095 * s, 0.004 * s);
                    }
                }
                self.put(q.zone(z));
                if tied && l.hair != "topknot" && !l.has("nofringe") {
                    // One big sweep from a parting on the far side, over the
                    // crown and down past the near temple, clear of the eyes.
                    let sweep = M3::along(v3(-0.30, -0.45, 1.0).norm(), v3(0.6, 0.8, 0.0));
                    let mut q = Part::new(mat::HAIR).group(101).cell(0.0060 * s).bump(strand, sweep, o);
                    let long = l.hair == "braid";
                    for i in 0..6 {
                        let t = i as f32 / 5.0;
                        let fall = if long { [-0.095, -0.050, -0.006, 0.020, 0.030, 0.040][i] } else { [-0.060, 0.004, -0.014, 0.022, 0.030, 0.040][i] };
                        let a0 = h(0.056 - 0.105 * t, 0.116 + 0.014 * (t * 3.1).sin(), -0.044);
                        let a1 = h(0.080 - 0.110 * t, 0.104 + 0.022 * (t * 3.1).sin(), 0.030 + 0.012 * t);
                        let a2 = h(0.074 - 0.108 * t, 0.058, 0.080 + 0.008 * (t * 3.1).sin());
                        let a3 = h(0.040 - 0.088 * t, fall, 0.092 + 0.004 * (t * 3.1).sin());
                        let w = 0.0235 - 0.003 * t;
                        blade(&mut q.prims, a0, a1 + (a2 - a1) * 0.35, v3(0.45 - 0.5 * t, 1.0, 0.1).norm(), w * s, 0.0115 * s, 0.012 * s);
                        blade(&mut q.prims, a1 - (a2 - a1) * 0.25, a2 + (a3 - a2) * 0.35, v3(0.45 - 0.5 * t, 0.7, 0.8).norm(), w * s, 0.0105 * s, 0.012 * s);
                        blade(&mut q.prims, a2 - (a3 - a2) * 0.30, a3, v3(0.35 - 0.4 * t, 0.1, 1.0).norm(), w * 0.86 * s, 0.0090 * s, 0.005 * s);
                    }
                    // What falls on the far side of the parting.
                    blade(&mut q.prims, h(0.040, 0.124, -0.034), h(0.060, 0.030, -0.082), v3(1.0, 0.6, -0.8).norm(), 0.0190 * s, 0.0085 * s, 0.004 * s);
                    self.put(q.zone(z));
                }
                if matches!(l.hair.as_str(), "bun" | "topknot") {
                    let c = if l.hair == "bun" { h(-0.112, 0.070, 0.0) } else { h(-0.040, 0.158, 0.0) };
                    let mut q = hp().add(e(c, r(0.040, 0.040, 0.040), 0.0));
                    for i in 0..5 {
                        let a = i as f32 * 1.25;
                        q.prims.push(e(c + r(0.022 * a.sin(), 0.022 * a.cos(), 0.012 * (i as f32 - 2.0)), r(0.024, 0.024, 0.020), 0.004 * s));
                    }
                    self.put(q.zone(z));
                    self.put(Part::new(mat::ACCENT).add(ring(c.lerp(o, 0.24), c - o, 0.026 * s, 0.008 * s, 0.0)).zone(z).group(103).cell(0.006 * s));
                }
                }
            }
            "mane" => {
                // Swept straight back off the skull in long torn wedges.
                self.put(line(hp().add(cap(0.006)), 0.066, 0.070).zone(z));
                let mut q = hp();
                let mut g = Rng::new(31);
                for row in 0..4 {
                    for i in 0..7 {
                        let a = (i as f32 - 3.0) / 3.0;
                        let t = [0.95, 0.35, -0.35, -1.05][row] + g.range(-0.08, 0.08);
                        let d = v3(t.sin(), t.cos() * (1.0 - 0.55 * a * a), a * 1.05).norm();
                        let c = h(-0.016, 0.036, 0.0) + d.mul_el(r(0.086, 0.092, 0.076));
                        let to = v3(-1.0, 0.10 - 0.22 * row as f32, a * 0.42).norm();
                        let l = [0.105, 0.120, 0.130, 0.120][row] * g.range(0.80, 1.20);
                        blade(&mut q.prims, c - to * (0.020 * s), c + to * (l * s) + d * (0.022 * s), d, 0.0230 * s, 0.0105 * s, 0.004 * s);
                    }
                }
                if covered {
                    q = q.cut(self.below(h(0.0, 0.050, 0.0).y));
                }
                self.put(q.zone(z));
            }
            "shock" => {
                // Every hair as far from every other as it can get.
                self.put(line(hp().add(cap(0.006)), 0.072, 0.060).zone(z));
                let mut q = hp().cell(0.0070 * s);
                let mut g = Rng::new(41);
                for (row, up) in [(-0.40f32, -0.42f32), (-0.06, 0.05), (0.34, 0.48), (0.80, 1.00)].into_iter().take(if covered { 2 } else { 4 }) {
                    for i in 0..8 {
                        let a = 1.36 + i as f32 * 0.510 + if row > -0.2 { 0.06 } else { 0.30 };
                        let w = (1.0 - row * row).max(0.0).sqrt();
                        let d = v3(a.cos() * w, row, a.sin() * w).norm();
                        let c = h(-0.016, 0.036, 0.0) + d.mul_el(r(0.086, 0.092, 0.076));
                        let to = v3(d.x, up + g.range(-0.12, 0.12), d.z).norm();
                        let l = g.range(0.115, 0.165) * if i & 1 == 0 { 1.15 } else { 0.85 };
                        q.prims.push(cone(c, c + to * (l * 0.45 * s), 0.0220 * s, 0.0120 * s, 0.006 * s));
                        q.prims.push(cone(c + to * (l * 0.45 * s), c + to * (l * s), 0.0120 * s, 0.0016 * s, 0.002 * s));
                    }
                }
                self.put(q.zone(z));
            }
            "bob" => {
                // Cut with a ruler: one bell of hair, short at the nape and
                // running down to a point beside each cheek, with a window for
                // the face and a fringe as straight as a sill.
                let bell = [
                    e(h(-0.016, 0.046, 0.0), r(0.106, 0.104, 0.096), 0.0),
                    e(h(-0.022, -0.022, 0.0), r(0.110, 0.092, 0.110), 0.050 * s),
                    cone(h(-0.018, -0.030, 0.0), h(0.000, -0.120, 0.0), 0.106 * s, 0.112 * s, 0.040 * s),
                ];
                let n = v3(-0.42, -1.0, 0.0).norm();
                let mut q = hp().all(&bell).cut(Cut::Plane(n, h(0.062, -0.112, 0.0).dot(n)));
                q = q.cut(Cut::Plane(v3(1.0, 0.0, 0.0), h(0.088, 0.0, 0.0).x));
                // The window: straight sides, square corners.
                q = q.cut(Cut::Outside(block(h(0.112, -0.080, 0.0), r(0.098, 0.1150, 0.0560), 0.008 * s, id, 0.0)));
                // The sides stop short of the eyes, which must show from the side.
                q = q.cut(Cut::Outside(block(h(0.150, -0.080, 0.0), r(0.092, 0.1150, 0.200), 0.004 * s, id, 0.0)));
                // Partings that nick the hem, where the pen will find them.
                for (x, z, d) in [(0.030, 0.112, 0.060), (-0.030, 0.116, 0.045), (-0.080, 0.080, 0.050), (0.030, -0.112, 0.060), (-0.030, -0.116, 0.045), (-0.080, -0.080, 0.050)] {
                    q.cuts.push(Cut::Outside(cone(h(x * 1.08, -0.125, z * 1.06), h(x * 1.02, -0.125 + d * 1.5, z * 1.05), 0.0075 * s, 0.0010 * s, 0.0)));
                }
                // Under a hat only what hangs out of it.
                let brim = self.below(h(0.0, 0.056, 0.0).y);
                let tuck = |q: Part| if covered { q.cut(brim) } else { q };
                self.put(tuck(q).zone(z));
            }
            "waves" => {
                // One mass of hair, set in waves. It is parted low on the near
                // side and swept off that temple, so that the ear shows and
                // what hangs from it; the rest goes over the crown, dips across
                // the far eye and comes in again at the jaw. `hang` runs it on
                // down the back, and the waves themselves are drawn.
                let mut q = Part::new(mat::HAIR).group(100).cell(0.0088 * s).bump(Bump::Waves(1.0), id, o);
                q.free = true;
                q.prims.push(e(h(-0.020, 0.046, -0.002), r(0.099, 0.101, 0.090), 0.0));
                q.prims.push(e(h(-0.056, 0.000, 0.0), r(0.066, 0.078, 0.082), 0.040 * s));
                let roll = |q: &mut Part, pts: &[(f32, f32, f32, f32)], k: f32| {
                    for w in pts.windows(2) {
                        q.prims.push(cone(h(w[0].0, w[0].1, w[0].2), h(w[1].0, w[1].1, w[1].2), w[0].3 * s, w[1].3 * s, k * s));
                    }
                };
                // Over the crown, across the far eye and in under the cheekbone.
                roll(&mut q, &[(0.004, 0.122, 0.022, 0.030), (0.052, 0.116, -0.008, 0.034), (0.082, 0.078, -0.044, 0.034), (0.080, 0.028, -0.074, 0.031), (0.056, -0.022, -0.090, 0.030), (0.052, -0.070, -0.084, 0.029), (0.026, -0.118, -0.094, 0.028), (-0.012, -0.160, -0.092, 0.024)], 0.016);
                // Off the near temple and back behind the ear.
                roll(&mut q, &[(0.040, 0.112, 0.036, 0.022), (0.030, 0.092, 0.066, 0.027), (-0.012, 0.062, 0.084, 0.028), (-0.052, 0.022, 0.084, 0.030), (-0.074, -0.030, 0.076, 0.034)], 0.014);
                // The face, and the near ear.
                q = q.cut(Cut::Carve(er(h(0.082, -0.032, 0.012), r(0.066, 0.108, 0.070), M3::rot_z(0.12), 0.0), 0.006 * s));
                q = q.cut(Cut::Carve(er(h(0.010, -0.034, 0.104), r(0.044, 0.056, 0.044), M3::rot_z(0.30), 0.0), 0.006 * s));
                if covered {
                    q = q.cut(self.below(h(0.0, 0.056, 0.0).y));
                }
                self.mane = Some(q.zone(z));
            }
            "long" => {
                // Under a hat only what hangs out of it.
                let brim = self.below(h(0.0, 0.056, 0.0).y);
                let tuck = |q: Part| if covered { q.cut(brim) } else { q };
                let q = line(hp().add(cap(0.007)), 0.076, 0.052);
                self.put(tuck(q).zone(z));
                let low = -0.060;
                let mut q = hp();
                for i in 0..15 {
                    let a = (i as f32 - 7.0) / 7.0 * 2.25;
                    let (sn, c) = a.sin_cos();
                    let (x, y) = (-0.016 - 0.094 * c, 0.090 * sn);
                    lock(&mut q, &[h(x * 0.72, 0.100, y * 0.72), h(x * 1.08, 0.040, y * 1.08), h(x * 1.12, -0.030, y * 1.10), h(x * 0.98 + 0.010, low, y * 0.98)], 0.0230 * s, 0.0085 * s, 0.010 * s);
                }
                // A fringe across the brow.
                for i in 0..if covered { 0 } else { 7 } {
                    let t = (i as f32 - 3.0) / 3.0;
                    lock(&mut q, &[h(0.030, 0.118, 0.030 * t), h(0.072, 0.092, 0.046 * t), h(0.084 - 0.020 * t * t, 0.052, 0.060 * t), h(0.082 - 0.024 * t * t, 0.030 - 0.012 * t.abs(), 0.066 * t)], 0.0170 * s, 0.0040 * s, 0.007 * s);
                }
                self.put(tuck(q).zone(z));
            }
            "curly" | "afro" => {
                let big = if l.hair == "afro" { 1.45 } else { 1.0 };
                let mut q = line(hp().bump(Bump::Curls(0.030), id, o).add(cap(0.004)), 0.070, 0.050);
                q.cuts.clear();
                let mut g = Rng::new(11);
                for i in 0..46 {
                    let y = 1.0 - i as f32 / 46.0 * 1.35;
                    let a = i as f32 * 2.39996;
                    let q0 = (1.0 - y * y).max(0.0).sqrt();
                    let d = v3(a.cos() * q0, y, a.sin() * q0);
                    if d.x > 0.45 && d.y < 0.48 {
                        continue;
                    }
                    let w = g.range(0.027, 0.036) * big;
                    q.prims.push(e(h(-0.016, 0.040, 0.0) + d.mul_el(r(0.090 * big, 0.094 * big, 0.081 * big)), r(w, w, w), 0.006 * s));
                }
                self.put(q.zone(z));
            }
            "dreads" => {
                self.put(line(hp().add(cap(0.006)), 0.074, 0.056).zone(z));
                let mut q = hp().bump(Bump::Wrap(0.016), id, o);
                for i in 0..9 {
                    let a = (i as f32 - 4.0) / 4.0;
                    comb(&mut q, v3(0.55 - 0.3 * a * a, 0.9, a * 0.9), v3(-1.0, 0.1, a * 0.4), 0.170, 0.0150, 0.010);
                }
                self.put(q.zone(z));
            }
            "spiky" => {
                self.put(line(hp().add(cap(0.004)), 0.070, 0.054).zone(z));
                let mut q = hp();
                let mut g = Rng::new(23);
                for i in 0..26 {
                    let y = 1.0 - i as f32 / 26.0 * 0.95;
                    let a = i as f32 * 2.39996;
                    let q0 = (1.0 - y * y).max(0.0).sqrt();
                    let d = v3(a.cos() * q0, y, a.sin() * q0);
                    if d.x > 0.62 && d.y < 0.55 {
                        continue;
                    }
                    let c = h(-0.016, 0.040, 0.0) + d.mul_el(r(0.084, 0.088, 0.074));
                    let e1 = (d + v3(-0.35, 0.40, 0.0)).norm();
                    let len = g.range(0.050, 0.085);
                    lock(&mut q, &[c, c + d * (0.030 * s) + e1 * (len * 0.3 * s), c + d * (0.030 * s) + e1 * (len * s)], 0.026 * s, 0.0030 * s, 0.006 * s);
                }
                self.put(q.zone(z));
            }
            _ => {
                // Short: swept up and over from a parting.
                self.put(line(hp().add(cap(0.0045)), 0.070, 0.054).zone(z));
                if !covered {
                    let mut q = hp();
                    // Three rows of blades, brushed up off the brow and back.
                    for (row, (x, y, dx, dy, w)) in [(0.066, 0.084, -0.030, 0.064, 0.022), (0.034, 0.112, -0.068, 0.046, 0.023), (-0.022, 0.124, -0.084, 0.004, 0.023)].into_iter().enumerate() {
                        for i in 0..5 {
                            let a = (i as f32 - 2.0) / 2.0 + if row & 1 == 0 { 0.0 } else { 0.18 };
                            let j = if i & 1 == 0 { 1.0 } else { 0.72 };
                            let p0 = h(x - 0.022 * a * a, y - 0.030 * a * a, 0.050 * a);
                            blade(&mut q.prims, p0, p0 + r(dx, dy * j, 0.016 * a), v3(if row == 0 { 1.0 } else { -0.2 }, 1.0, a).norm(), w * s, 0.0100 * s, 0.004 * s);
                        }
                    }
                    // Two locks that never stay up.
                    blade(&mut q.prims, h(0.058, 0.096, 0.020), h(0.098, 0.036, 0.034), v3(1.0, 0.5, 0.2), 0.0120 * s, 0.0065 * s, 0.004 * s);
                    blade(&mut q.prims, h(0.060, 0.094, 0.004), h(0.104, 0.052, 0.006), v3(1.0, 0.5, 0.0), 0.0095 * s, 0.0060 * s, 0.004 * s);
                    for sd in [1.0f32, -1.0] {
                        // Sideburns.
                        blade(&mut q.prims, h(0.008, 0.040, 0.078 * sd), h(0.016, -0.034, 0.077 * sd), v3(0.0, 0.0, sd), 0.0120 * s, 0.0055 * s, 0.003 * s);
                    }
                    self.put(q.zone(z));
                }
            }
        }

        // ---- facial hair --------------------------------------------------------
        let big = (b.chin - 1.0).max(0.0);
        let jawline = [
            e(h(0.024, -0.058, 0.0), r(0.062, 0.050, 0.060 * (0.5 + 0.5 * j)), 0.0),
            e(h(0.012, -0.070, 0.0), r(0.062, 0.036, 0.050 * j), 0.024 * s),
            // As big as the chin that has to go under it.
            e(h(0.068 + 0.028 * big, -0.100 - 0.014 * big, 0.0), r(0.026 + 0.004 * big, 0.022 + 0.012 * big, 0.030 * j.max(1.0)), 0.020 * s),
        ];
        let clear = |q: Part| {
            let q = q.cut(Cut::Outside(e(h(0.092, -0.024, 0.0), r(0.060, 0.026, 0.050), 0.0)));
            q.cut(Cut::Outside(e(h(0.104, -0.0665, 0.0), r(0.024, 0.0070, 0.024), 0.0))).cut(self.below(h(0.0, -0.014, 0.0).y))
        };
        let bp = || Part::new(mat::BEARD).group(105).cell(0.0060 * s).bump(strand, id, o);
        let mut add: Vec<Part> = vec![];
        if l.has("beard") || l.has("goatee") {
            let mut q = clear(bp().shell(&jawline, 0.010 * s));
            for i in 0..7 {
                let a = (i as f32 - 3.0) / 3.0 * 1.30;
                let l = if i & 1 == 0 { 0.152 } else { 0.134 };
                blade(&mut q.prims, h(0.018 + 0.050 * a.cos(), -0.070, 0.054 * a.sin()), h(0.038 + 0.046 * a.cos(), -l, 0.034 * a.sin()), v3(a.cos(), 0.0, a.sin()), 0.0200 * s, 0.0110 * s, 0.004 * s);
            }
            if l.has("goatee") {
                q = q.cut(Cut::Inside(e(h(0.085, -0.085, 0.0), r(0.055, 0.060, 0.032 * j.clamp(1.0, 1.4)), 0.0)));
            }
            add.push(q);
        }
        let sea = l.has("seabeard");
        if sea {
            // What stays on the jaw, for the rest to hang from.
            let mut q = clear(bp().shell(&jawline, 0.019 * s));
            for sd in [1.0f32, -1.0] {
                blade(&mut q.prims, h(-0.004, -0.004, 0.070 * sd), h(0.022, -0.128, 0.076 * sd), v3(0.2, 0.0, sd), 0.0300 * s, 0.0170 * s, 0.006 * s);
                blade(&mut q.prims, h(0.036, -0.050, 0.052 * sd), h(0.062, -0.176, 0.066 * sd), v3(0.7, 0.0, sd), 0.0300 * s, 0.0180 * s, 0.006 * s);
            }
            // A short full beard of its own, down to the collar bone: when the
            // long one is blown aside this is what is under it, not a chin.
            for (z, x, y, w) in [(0.0f32, 0.084f32, -0.268f32, 0.040f32), (0.036, 0.070, -0.232, 0.034), (-0.036, 0.070, -0.232, 0.034)] {
                blade(&mut q.prims, h(0.050, -0.086, z), h(x, y, z * 0.8), v3(1.0, 0.0, z * 12.0).norm(), w * s, 0.0300 * s, 0.008 * s);
            }
            // All of it is ink: a beard is white over black, not a second face.
            add.push(q.bump(Bump::Under, id, o));
        }
        if l.has("bigbeard") {
            let mut q = clear(bp().shell(&jawline, 0.017 * s));
            // It grows right up under the moustache; the shader opens a mouth in it.
            add.push(bp().add(e(h(0.072, -0.074, 0.0), r(0.034, 0.024, 0.040), 0.0)).bump(Bump::Under, id, o));
            // Slabs like a thatch, parting into a fork at the bottom.
            for (i, (a, y)) in [(-1.0f32, -0.150), (-0.66, -0.205), (-0.30, -0.262), (0.0, -0.190), (0.30, -0.250), (0.66, -0.212), (1.0, -0.146)].into_iter().enumerate() {
                let x = 0.070 - 0.046 * a * a;
                let top = h(x, -0.058, 0.060 * a);
                let end = h(x + 0.062 + 0.012 * (i & 1) as f32, y, 0.066 * a + 0.012 * a.signum() * (a.abs() < 0.5) as i32 as f32);
                blade(&mut q.prims, top, end, v3(1.0, 0.0, a * 0.9).norm(), 0.0330 * s, 0.0220 * s, 0.005 * s);
            }
            add.push(q);
        }
        if l.has("chops") {
            // Mutton chops, joined to whatever is under the nose.
            let mut q = bp();
            for sd in [1.0f32, -1.0] {
                blade(&mut q.prims, h(0.000, 0.022, 0.076 * sd), h(0.030, -0.092, (0.040 + 0.026 * j) * sd), v3(0.2, 0.0, sd), 0.0240 * s, 0.0100 * s, 0.004 * s);
                blade(&mut q.prims, h(0.022, -0.060, (0.038 + 0.024 * j) * sd), h(0.092, -0.066, 0.026 * sd), v3(0.6, 0.0, sd), 0.0180 * s, 0.0095 * s, 0.004 * s);
            }
            add.push(q);
        }
        if l.has("moustache") || l.has("bigbeard") || sea || l.has("handlebar") || l.has("walrus") || l.has("bolt") {
            let mut q = bp();
            q.line_group = 106;
            for sd in [1.0f32, -1.0] {
                let drop = if l.has("handlebar") { 0.010 } else { -0.020 };
                if l.has("walrus") {
                    // Two tusks of hair that hang past the jaw.
                    blade(&mut q.prims, h(0.106, -0.0360, 0.000), h(0.088, -0.0900, 0.060 * sd), v3(1.0, 0.3, 0.6 * sd), 0.0290 * s, 0.0170 * s, 0.004 * s);
                    blade(&mut q.prims, h(0.099, -0.0600, 0.032 * sd), h(0.092, -0.2300, 0.078 * sd), v3(1.0, 0.1, 0.5 * sd), 0.0300 * s, 0.0150 * s, 0.006 * s);
                    continue;
                }
                if l.has("bolt") {
                    // Waxed into forked lightning.
                    let p = [h(0.102, -0.0430, 0.002 * sd), h(0.093, -0.0560, 0.034 * sd), h(0.088, -0.0370, 0.040 * sd), h(0.070, -0.0540, 0.076 * sd), h(0.066, -0.0320, 0.084 * sd), h(0.050, -0.0360, 0.118 * sd)];
                    for (i, w) in [0.0125f32, 0.0085, 0.0110, 0.0070, 0.0080, 0.0014].windows(2).enumerate() {
                        q.prims.push(cone(p[i], p[i + 1], w[0] * s, w[1] * s, 0.0));
                    }
                    continue;
                }
                if sea {
                    // Two breakers, rolling away from the nose.
                    lock(&mut q, &[h(0.102, -0.0440, 0.004 * sd), h(0.103, -0.0540, 0.028 * sd), h(0.088, -0.0730, 0.056 * sd), h(0.070, -0.0760, 0.086 * sd), h(0.062, -0.0560, 0.108 * sd)], 0.0190 * s, 0.0030 * s, 0.006 * s);
                    continue;
                }
                lock(&mut q, &[h(0.098, -0.0465, 0.003 * sd), h(0.094, -0.0520, 0.024 * sd), h(0.078, -0.0600, 0.044 * sd), h(0.072, -0.0600 + drop, 0.060 * sd)], 0.0125 * s, 0.0035 * s, 0.006 * s);
            }
            add.push(q);
        }

        if l.has("wisps") {
            // What some men call a beard: a few long strings, no two alike.
            let mut q = bp();
            for (z, x, y, w) in [(0.000f32, 0.052f32, -0.250f32, 0.0190f32), (0.017, 0.034, -0.205, 0.0165), (-0.017, 0.040, -0.215, 0.0165), (0.034, 0.010, -0.168, 0.0135), (-0.034, 0.012, -0.172, 0.0135)] {
                let a = h(0.066 - 0.5 * z.abs(), -0.092 + 0.4 * z.abs(), z);
                lock(&mut q, &[a, h(0.082 - 0.5 * z.abs(), -0.120, z * 1.2), h(0.066 + x * 0.35, y * 0.78, z * 1.35), h(0.050 + x, y, z * 0.9)], w * s, 0.0030 * s, 0.006 * s);
            }
            for sd in [1.0f32, -1.0] {
                lock(&mut q, &[h(0.100, -0.0440, 0.004 * sd), h(0.097, -0.0500, 0.026 * sd), h(0.084, -0.0680, 0.046 * sd), h(0.090, -0.1050, 0.054 * sd)], 0.0105 * s, 0.0026 * s, 0.005 * s);
            }
            add.push(q);
        }

        // ---- on the face ----------------------------------------------------------
        if l.has("cigar") {
            // Clamped in the near corner of the mouth, and lit.
            let (a, b) = (h(0.080 + 0.010 * ch.max(0.0), -0.0625, 0.016), h(0.190, -0.0500, 0.070));
            let d = (b - a).norm();
            add.push(Part::new(mat::WOOD).add(cone(a, b, 0.0082 * s, 0.0098 * s, 0.0)).cut(Cut::Plane(d, b.dot(d) - 0.004 * s)).group(125).cell(0.0072 * s));
            add.push(Part::new(mat::GLOW).add(er(b - d * (0.002 * s), r(0.0098, 0.0120, 0.0098), M3::along(d, v3(0.0, 1.0, 0.0)), 0.0)).group(126).cell(0.0066 * s));
        }
        if l.has("shades") {
            let mut q = Part::new(mat::INK).group(107).cell(0.0048 * s);
            for sd in [1.0f32, -1.0] {
                q.prims.push(block(h(0.092, 0.003, 0.034 * sd), r(0.0075, 0.0175, 0.0265), 0.007 * s, M3::rot_y(-0.30 * sd).mul(&M3::rot_z(-0.10)), 0.0));
                q.prims.push(cone(h(0.080, 0.012, 0.060 * sd), h(-0.012, 0.010, 0.082 * sd), 0.0042 * s, 0.0042 * s, 0.0));
            }
            q.prims.push(cone(h(0.097, 0.010, -0.010), h(0.097, 0.010, 0.010), 0.0042 * s, 0.0042 * s, 0.0));
            add.push(q);
        }
        if l.has("goggles") {
            let worn = l.has("mask") || l.has("gasmask");
            let y = if worn { 0.004 } else { 0.074 };
            let ax = v3(if worn { 0.0 } else { -0.24 }, 1.0, 0.0).norm();
            add.push(Part::new(mat::LEATHER).add(cap(0.013)).slab(h(0.0, y, 0.0), ax, -0.012 * s, 0.012 * s).group(107).cell(0.0062 * s));
            for sd in [1.0f32, -1.0] {
                let f = M3::rot_y(-0.36 * sd).mul(&M3::rot_z(-1.5708 + if worn { 0.0 } else { 0.42 }));
                let c = h(if worn { 0.090 } else { 0.072 }, y + 0.006, 0.034 * sd);
                add.push(Part::new(mat::METAL).add(Prim::new(Shape::Cyl(0.0150 * s, 0.0300 * s, 0.005 * s), f, c, 0.0)).group(108).cell(0.0055 * s));
                add.push(Part::new(mat::GLOW).add(er(c + f.y * (0.010 * s), r(0.0235, 0.0090, 0.0235), f, 0.0)).group(109).cell(0.0055 * s));
            }
        }
        if l.has("eyepatch") {
            add.push(Part::new(mat::INK).add(er(h(0.082, 0.001, 0.036), r(0.0150, 0.0215, 0.0235), M3::rot_y(-0.30), 0.0)).group(107).cell(0.005 * s));
            let ax = v3(-0.05, 0.9, -0.34).norm();
            add.push(Part::new(mat::INK).add(cap(0.0095)).slab(h(0.080, 0.014, 0.034), ax, -0.0055 * s, 0.0055 * s).group(107).cell(0.005 * s));
        }
        if l.has("mask") || l.has("kerchief") {
            let jp = [
                e(h(0.026, -0.044, 0.0), r(0.064, 0.056, 0.062), 0.0),
                e(h(0.078, -0.046, 0.0), r(0.034, 0.034, 0.036), 0.028 * s),
                e(h(0.022, -0.090, 0.0), r(0.056, 0.036, 0.054), 0.028 * s),
                e(h(0.066, -0.098, 0.0), r(0.032, 0.028, 0.036), 0.014 * s),
            ];
            let mut q = Part::new(mat::ACCENT).shell(&jp, 0.009 * s).cut(self.below(h(0.0, -0.016, 0.0).y)).group(110).cell(0.0065 * s);
            if l.has("kerchief") {
                q.prims.push(cone(h(0.066, -0.090, 0.0), h(0.082, -0.168, 0.0), 0.046 * s, 0.010 * s, 0.030 * s));
            }
            add.push(q.bump(Bump::Folds(0.8, 26.0), id, o));
        }
        if l.has("gasmask") {
            let q = Part::new(mat::LEATHER).add(e(h(0.016, 0.006, 0.0), r(0.094, 0.090, 0.080), 0.0)).add(e(h(0.046, -0.058, 0.0), r(0.058, 0.060, 0.058), 0.030 * s));
            add.push(q.cut(Cut::Plane(v3(-1.0, 0.0, 0.0), -h(0.002, 0.0, 0.0).x)).group(107).cell(0.0065 * s));
            add.push(Part::new(mat::BELT).add(cap(0.012)).slab(h(0.0, 0.010, 0.0), v3(0.0, 1.0, 0.0), -0.010 * s, 0.010 * s).group(112).cell(0.0065 * s));
            for sd in [1.0f32, -1.0] {
                let f = M3::rot_y(-0.50 * sd).mul(&M3::rot_z(-1.5708));
                let c = h(0.094, 0.010, 0.039 * sd);
                add.push(Part::new(mat::METAL).add(Prim::new(Shape::Cyl(0.0100 * s, 0.0310 * s, 0.004 * s), f, c, 0.0)).group(108).cell(0.0055 * s));
                add.push(Part::new(mat::GLOW).add(er(c + f.y * (0.006 * s), r(0.0240, 0.0110, 0.0240), f, 0.0)).group(109).cell(0.0055 * s));
                let f = M3::rot_y(-0.9 * sd).mul(&M3::rot_z(-1.95));
                let c = h(0.092, -0.070, 0.040 * sd);
                add.push(Part::new(mat::METAL).add(Prim::new(Shape::Cyl(0.0260 * s, 0.0290 * s, 0.006 * s), f, c, 0.0)).group(111).cell(0.006 * s));
                add.push(Part::new(mat::INK).add(Prim::new(Shape::Cyl(0.0050 * s, 0.0205 * s, 0.003 * s), f, c + f.y * (0.0265 * s), 0.0)).group(112).cell(0.005 * s));
            }
        }
        if l.has("earrings") {
            for sd in [1.0f32, -1.0] {
                add.push(Part::new(mat::METAL).add(Prim::new(Shape::Torus(0.0110 * s, 0.0030 * s), M3::rot_x(1.5708), h(-0.012, -0.044, 0.086 * sd), 0.0)).group(113).cell(0.0036 * s));
            }
        }

        // ---- hats -------------------------------------------------------------------
        let dome = |x: f32, y: f32, z: f32| e(h(-0.016, 0.044 + 0.030 * (cr - 1.0), 0.0), r(x, y + 0.070 * (cr - 1.0), z), 0.0);
        let hat = |m: u8| Part::new(m).group(115).cell(0.0070 * s);
        match l.hat.as_str() {
            // One that is written out in the fighter's own file, in the words of props.rs.
            w if w.starts_with(':') => add.extend(w[1..].split(';').enumerate().filter_map(|(i, p)| Some(crate::props::written(p, &mat::NAMES, o, s)?.group(150 + i as u8 % 40).cell(0.0070 * s)))),
            "beanie" => {
                // Pulled down to the brows, and standing up behind where the wool
                // has nothing in it.
                let ax = v3(0.20, 1.0, 0.0).norm();
                let c = h(0.0, 0.066, 0.0);
                let q = hat(mat::HAT).add(dome(0.112, 0.112, 0.095)).add(er(h(-0.058, 0.136 + 0.030 * (cr - 1.0), 0.0), r(0.066, 0.050, 0.062), M3::rot_z(0.4), 0.040 * s)).add(er(h(-0.136, 0.132 + 0.030 * (cr - 1.0), 0.0), r(0.050, 0.033, 0.042), M3::rot_z(0.45), 0.026 * s));
                add.push(q.cut(Cut::Plane(-ax, -c.dot(ax))).bump(Bump::Ribs(0.7, 115.0), M3::ID, o));
                let q = hat(mat::HAT).add(dome(0.123, 0.123, 0.105)).slab(c, ax, -0.020 * s, 0.024 * s);
                add.push(q.bump(Bump::Ribs(0.9, 115.0), M3::ID, o).group(116));
            }
            "cap" => {
                let c = h(0.0, 0.056, 0.0);
                add.push(hat(mat::HAT).add(dome(0.113, 0.108, 0.096)).cut(self.above(c.y)));
                add.push(hat(mat::ACCENT).add(er(h(0.106, 0.062, 0.0), r(0.074, 0.0090, 0.070), M3::rot_z(-0.14), 0.0)).group(116));
                add.push(hat(mat::ACCENT).add(e(h(-0.016, 0.153, 0.0), r(0.010, 0.006, 0.010), 0.0)).group(117));
            }
            "hankie" => {
                // Knotted at the four corners: the whole of his seaside.
                let ax = v3(0.16, 1.0, 0.0).norm();
                let y = 0.062 + 0.020 * (cr - 1.0);
                let skull = e(h(-0.016, 0.036 + 0.050 * (cr - 1.0), 0.0), r(0.088, 0.094 + 0.050 * (cr - 1.0), 0.076), 0.0);
                let brow = block(h(0.040, 0.056 + 0.030 * (cr - 1.0), 0.0), r(0.030, 0.036 + 0.030 * (cr - 1.0), 0.047), 0.022 * s, M3::rot_z(0.20), 0.026 * s);
                let mut q = hat(mat::HAT).add(Prim { grow: 0.0125 * s, ..skull }).add(Prim { grow: 0.0110 * s, ..brow }).cut(Cut::Plane(-ax, -h(0.0, y, 0.0).dot(ax)));
                q = q.bump(Bump::Folds(1.0, 20.0), id, o);
                for (x, z) in [(0.050f32, 0.058f32), (0.050, -0.058), (-0.084, 0.060), (-0.084, -0.060)] {
                    let p = h(x, y + 0.010 - 0.16 * x, z);
                    let d = v3(if x > 0.0 { 0.7 } else { -0.8 }, 0.0, if z > 0.0 { 0.7 } else { -0.7 }).norm();
                    q.prims.push(e(p + d * (0.007 * s), r(0.0145, 0.0140, 0.0145), 0.014 * s));
                    let side = d.cross(v3(0.0, 1.0, 0.0)).norm();
                    for (u, w, l) in [(0.62f32, 0.62f32, 0.046f32), (-0.10, -0.80, 0.042)] {
                        blade(&mut q.prims, p + d * (0.010 * s), p + (d + v3(0.0, u, 0.0) + side * w).norm() * (l * s), side, 0.0140 * s, 0.0075 * s, 0.007 * s);
                    }
                }
                add.push(q.cell(0.0058 * s));
            }
            "topper" => {
                // A top hat that has been sat on, more than once.
                let kink = [(0.092f32, 0.040f32, 0.090f32, 0.10f32, -0.012f32), (0.158, 0.036, 0.094, -0.20, -0.020), (0.222, 0.040, 0.102, 0.12, -0.044)];
                let mut q = hat(mat::HAT).cell(0.0100 * s);
                for (y, hh, w, t, x) in kink {
                    q.prims.push(Prim::new(Shape::Cyl(hh * s, w * s, 0.012 * s), M3::rot_z(t), h(x, y, 0.0), 0.010 * s));
                }
                // Somebody put a foot in it.
                q.cuts.push(Cut::Carve(e(h(0.030, 0.262, 0.030), r(0.060, 0.034, 0.060), 0.0), 0.020 * s));
                add.push(q);
                let t = M3::rot_z(0.10);
                let brim = er(h(-0.012, 0.058, 0.0), r(0.176, 0.0130, 0.158), t, 0.0);
                let curl = |sd: f32| er(h(-0.012, 0.070, 0.142 * sd), r(0.120, 0.012, 0.030), t.mul(&M3::rot_x(-0.7 * sd)), 0.012 * s);
                add.push(hat(mat::HAT).add(brim).add(curl(1.0)).add(curl(-1.0)).cut(Cut::Outside(e(h(-0.010, -0.050, 0.0), r(0.090, 0.200, 0.078), 0.0))).group(116));
                let ax = v3(-0.10, 0.995, 0.0);
                add.push(hat(mat::ACCENT).add(Prim::new(Shape::Cyl(0.017 * s, 0.0955 * s, 0.004 * s), M3::rot_z(0.10), h(-0.012, 0.082, 0.0) + ax * (0.004 * s), 0.0)).group(117));
            }
            "welder" => {
                // Two plates that meet in a keel, a slit to look out of, and
                // whatever he felt like painting on them that day.
                let c = h(0.0, 0.052, 0.0);
                add.push(hat(mat::LEATHER).add(dome(0.114, 0.110, 0.098)).cut(self.above(c.y - 0.030 * s)).cell(0.0080 * s));
                let mut q = hat(mat::HAT).group(116).cell(0.0062 * s);
                let (mut frame, mut glass) = (hat(mat::METAL).group(118).cell(0.0056 * s), hat(mat::GLOW).group(119).cell(0.0056 * s));
                for sd in [1.0f32, -1.0] {
                    let f = M3::rot_y(-0.52 * sd);
                    let m = h(0.108, -0.022, 0.050 * sd);
                    q.prims.push(block(m, r(0.0085, 0.122, 0.060), 0.006 * s, f, 0.002 * s));
                    q.prims.push(block(h(0.036, -0.012, 0.099 * sd), r(0.056, 0.104, 0.0085), 0.006 * s, M3::rot_y(-0.06 * sd), 0.010 * s));
                    let at = |out: f32, y: f32, z: f32| m + f.apply(r(out, y, z * sd));
                    frame.prims.push(block(at(0.006, 0.042, -0.002), r(0.0085, 0.0270, 0.0500), 0.005 * s, f, 0.002 * s));
                    glass.prims.push(block(at(0.0125, 0.042, -0.002), r(0.0050, 0.0150, 0.0400), 0.003 * s, f, 0.001 * s));
                    add.push(hat(mat::METAL).add(Prim::new(Shape::Cyl(0.012 * s, 0.026 * s, 0.005 * s), M3::rot_x(1.5708), h(-0.012, 0.040, 0.106 * sd), 0.0)).group(117));
                }
                // The lid slopes back over the brow; the jaw is cut to a wedge.
                q.prims.push(block(h(0.066, 0.098, 0.0), r(0.066, 0.0085, 0.086), 0.006 * s, M3::rot_z(-0.34), 0.012 * s));
                for sd in [1.0f32, -1.0] {
                    let n = v3(0.0, -0.80, 0.60 * sd);
                    q = q.cut(Cut::Plane(n, h(0.0, -0.140, 0.026 * sd).dot(n)));
                }
                let n = v3(-0.42, -0.90, 0.0).norm();
                add.push(q.cut(Cut::Plane(n, h(-0.012, -0.070, 0.0).dot(n))).bump(Bump::Maw(s * 0.5), id, o));
                add.push(frame);
                add.push(glass);
            }
            "bandana" => {
                add.push(hat(mat::ACCENT).add(cap(0.012)).slab(h(0.0, 0.060, 0.0), v3(-0.12, 1.0, 0.0).norm(), -0.018 * s, 0.018 * s).bump(Bump::Folds(0.8, 24.0), id, o));
                add.push(hat(mat::ACCENT).add(e(h(-0.118, 0.040, 0.0), r(0.018, 0.020, 0.018), 0.0)).group(116));
            }
            "durag" => {
                let q = hat(mat::ACCENT).add(cap(0.011)).cut(Cut::Plane(v3(0.55, -0.83, 0.0), h(0.070, 0.050, 0.0).dot(v3(0.55, -0.83, 0.0))));
                add.push(q.add(e(h(-0.112, 0.004, 0.0), r(0.022, 0.026, 0.026), 0.010 * s)).bump(Bump::Folds(0.6, 20.0), id, o));
            }
            "captain" => {
                let t = M3::rot_z(0.10);
                add.push(hat(mat::HAT).add(er(h(-0.012, 0.134, 0.0), r(0.142, 0.034, 0.128), t, 0.0)).add(Prim::new(Shape::Cyl(0.030 * s, 0.103 * s, 0.012 * s), t, h(-0.014, 0.092, 0.0), 0.026 * s)));
                add.push(hat(mat::INK).add(Prim::new(Shape::Cyl(0.0170 * s, 0.1085 * s, 0.006 * s), t, h(-0.013, 0.076, 0.0), 0.0)).group(116));
                add.push(hat(mat::ACCENT).add(Prim::new(Shape::Cyl(0.0052 * s, 0.1175 * s, 0.003 * s), t, h(-0.013, 0.0960, 0.0), 0.0)).group(117));
                add.push(hat(mat::INK).add(er(h(0.088, 0.058, 0.0), r(0.064, 0.0085, 0.076), M3::rot_z(-0.36), 0.0)).group(118));
                add.push(hat(mat::METAL).add(er(h(0.114, 0.112, 0.0), r(0.010, 0.023, 0.020), t, 0.0)).group(119).cell(0.0055 * s));
            }
            "souwester" => {
                // Short in front and pulled down over the eyes, and behind as
                // long as a slipway, so that the sea runs off it past the collar.
                let t = M3::rot_z(0.20);
                let q = hat(mat::HAT).add(er(h(-0.016, 0.074 + 0.030 * (cr - 1.0), 0.0), r(0.122, 0.108 + 0.040 * (cr - 1.0), 0.108), t, 0.0)).add(er(h(0.012, 0.128, 0.0), r(0.090, 0.066, 0.084), t, 0.020 * s));
                add.push(q.cut(Cut::Plane(-t.y, -h(-0.010, 0.052, 0.0).dot(t.y))));
                let hole = Cut::Outside(e(h(-0.008, -0.060, 0.0), r(0.094, 0.200, 0.084), 0.0));
                let q = hat(mat::HAT)
                    .add(er(h(0.020, 0.056, 0.0), r(0.158, 0.0135, 0.156), t, 0.0))
                    .add(er(h(-0.165, 0.010, 0.0), r(0.190, 0.0150, 0.162), M3::rot_z(0.36), 0.050 * s))
                    .add(er(h(-0.300, -0.052, 0.0), r(0.100, 0.0130, 0.132), M3::rot_z(0.56), 0.050 * s));
                add.push(q.cut(hole).group(116).cell(0.0078 * s));
                add.push(hat(mat::ACCENT).add(Prim { grow: 0.0060 * s, ..er(h(-0.016, 0.074 + 0.030 * (cr - 1.0), 0.0), r(0.122, 0.108 + 0.040 * (cr - 1.0), 0.108), t, 0.0) }).slab(h(-0.010, 0.066, 0.0), t.y, -0.004 * s, 0.016 * s).group(117));
            }
            "bucket" => {
                let c = h(0.0, 0.054, 0.0);
                add.push(hat(mat::HAT).add(dome(0.116, 0.113, 0.099)).cut(self.above(c.y)));
                let brim = er(h(-0.014, 0.048, 0.0), r(0.160, 0.0125, 0.148), M3::rot_z(0.04), 0.0);
                add.push(hat(mat::HAT).add(brim).cut(Cut::Outside(e(h(-0.010, -0.050, 0.0), r(0.092, 0.200, 0.080), 0.0))).group(116));
                let ax = v3(-0.040, 0.999, 0.0);
                add.push(hat(mat::ACCENT).add(dome(0.119, 0.116, 0.102)).slab(h(-0.014, 0.048, 0.0) + ax * (0.024 * s), ax, -0.012 * s, 0.008 * s).group(117));
            }
            "hood" => {
                // Round on the skull, slumped behind, gathered on the shoulders. Never
                // a peak: a pale pointed hood says one thing only, and not this.
                let m = if l.top == "hoodie" { mat::TOP } else { mat::HAT };
                let q = hat(m)
                    .add(e(h(-0.018, 0.018, 0.0), r(0.122, 0.126, 0.110), 0.0))
                    .add(e(h(-0.098, -0.034, 0.0), r(0.070, 0.082, 0.082), 0.050 * s))
                    .add(e(h(-0.034, -0.118, 0.0), r(0.092, 0.062, 0.116), 0.045 * s))
                    // A rolled lip that keeps the brow in the dark.
                    .add(cone(h(0.066, 0.092, -0.042), h(0.066, 0.092, 0.042), 0.024 * s, 0.024 * s, 0.024 * s));
                let q = q.cut(Cut::Outside(e(h(0.098, -0.020, 0.0), r(0.088, 0.106, 0.068), 0.0)));
                add.push(q.bump(Bump::Folds(0.9, 14.0), id, o).cell(0.0085 * s));
            }
            "helmet" => {
                let c = h(0.0, 0.040, 0.0);
                add.push(hat(mat::HAT).add(dome(0.122, 0.118, 0.105)).cut(self.above(c.y)));
                add.push(hat(mat::ACCENT).add(dome(0.127, 0.123, 0.110)).slab(o, v3(0.0, 0.0, 1.0), -0.017 * s, 0.017 * s).cut(self.above(c.y)).group(116));
                add.push(hat(mat::METAL).add(dome(0.128, 0.126, 0.111)).slab(c, v3(0.0, 1.0, 0.0), -0.003 * s, 0.017 * s).group(117));
                add.push(hat(mat::METAL).add(er(h(0.096, 0.044, 0.0), r(0.060, 0.008, 0.080), M3::rot_z(-0.18), 0.0)).group(118));
            }
            "diver" => {
                // A brass helmet with a round window.
                let c = h(-0.006, 0.010, 0.0);
                let w = c + r(0.118, 0.0, 0.0);
                add.push(hat(mat::METAL).add(e(c, r(0.150, 0.155, 0.145), 0.0)).cut(Cut::Outside(e(w, r(0.060, 0.062, 0.062), 0.0))).cell(0.0090 * s));
                add.push(hat(mat::METAL).add(Prim::new(Shape::Torus(0.066 * s, 0.0155 * s), M3::rot_z(1.5708), w + r(0.014, 0.0, 0.0), 0.0)).group(116));
                add.push(hat(mat::GLOW).add(e(w - r(0.018, 0.0, 0.0), r(0.030, 0.060, 0.060), 0.0)).bump(Bump::Pane, id, o).group(117));
                for i in 0..2 {
                    let y = [-0.022, 0.022][i];
                    add.push(hat(mat::METAL).add(cone(w + r(0.018, y, -0.060), w + r(0.018, y, 0.060), 0.0055 * s, 0.0055 * s, 0.0)).group(118).cell(0.006 * s));
                }
                // The rim the helmet locks into, and under it one bronze collar
                // that lies on the shoulders like a bell.
                add.push(hat(mat::METAL).add(ring(h(-0.010, -0.128, 0.0), v3(0.0, 1.0, 0.0), 0.112 * s, 0.021 * s, 0.0)).group(119).cell(0.0090 * s));
                let c = self.k.neck + self.v(-0.004, 0.004, 0.0);
                let base = c - self.v(0.0, 0.026, 0.0);
                // One dome from the collar to the shoulders, spun like the helmet itself.
                let (o2, r2) = (c - self.v(0.004, 0.100, 0.0), self.v(0.134 * self.b.chest + 0.046, 0.150, 0.166 * self.b.chest + 0.056));
                let bell = Part::new(mat::METAL).add(e(o2, r2, 0.0)).add(cone(base, h(-0.010, -0.150, 0.0), 0.130 * self.s, 0.106 * s, 0.030 * self.s)).cut(self.above(c.y - 0.100 * self.s)).cut(self.below(h(0.0, -0.140, 0.0).y));
                self.put(bell.zone(zone::CHEST).group(120).cell(0.0100 * self.s));
                let mut nuts = Part::new(mat::ACCENT).zone(zone::CHEST).group(121).cell(0.0060 * self.s);
                for i in 0..5 {
                    let (sn, cs) = ((i as f32 - 2.0) * 0.72).sin_cos();
                    let y = 0.024 * self.s;
                    let f = (1.0 - (y / r2.y).powi(2)).sqrt();
                    let at = o2 + v3(cs * r2.x * f, y, sn * r2.z * f);
                    nuts.prims.push(e(at, self.v(0.012, 0.012, 0.012), 0.0).of(zone::CHEST));
                }
                self.put(nuts);
                for sd in [1.0f32, -1.0] {
                    add.push(hat(mat::METAL).add(Prim::new(Shape::Cyl(0.012 * s, 0.042 * s, 0.005 * s), M3::rot_x(1.5708), h(-0.010, 0.030, 0.146 * sd), 0.0)).group(116));
                }
            }
            "lantern" => {
                // A ship's lamp, worn where a head would be. Whatever looks out
                // through the glass is drawn on it. The roof is round and low.
                let cyl = |m: u8, y: f32, half: f32, rad: f32, edge: f32| Part::new(m).add(Prim::new(Shape::Cyl(half * s, rad * s, edge * s), id, h(-0.004, y, 0.0), 0.0)).cell(0.0072 * s);
                add.push(cyl(mat::GLOW, 0.004, 0.068, 0.098, 0.004).bump(Bump::Lamp, id, o).group(119));
                add.push(cyl(mat::HAT, -0.079, 0.018, 0.120, 0.007).group(115));
                add.push(cyl(mat::METAL, -0.108, 0.013, 0.098, 0.006).group(116));
                add.push(cyl(mat::HAT, 0.080, 0.010, 0.130, 0.006).add(e(h(-0.004, 0.084, 0.0), r(0.116, 0.062, 0.116), 0.006 * s)).group(115));
                add.push(cyl(mat::METAL, 0.152, 0.016, 0.046, 0.005).group(116));
                add.push(Part::new(mat::HAT).add(e(h(-0.004, 0.170, 0.0), r(0.062, 0.021, 0.062), 0.0)).group(117).cell(0.0070 * s));
                add.push(Part::new(mat::METAL).add(ring(h(-0.004, 0.222, 0.0), v3(0.0, 0.0, 1.0), 0.036 * s, 0.0075 * s, 0.0)).group(118).cell(0.0060 * s));
                let mut bars = Part::new(mat::METAL).group(118).cell(0.0064 * s);
                for a in [1.20f32, -1.20, 2.25, -2.25] {
                    let (sn, cs) = a.sin_cos();
                    bars.prims.push(cone(h(-0.004 + 0.111 * cs, -0.074, 0.111 * sn), h(-0.004 + 0.111 * cs, 0.080, 0.111 * sn), 0.0075 * s, 0.0075 * s, 0.0));
                }
                add.push(bars);
                // Fed from whatever he has on his back.
                let mut hose = Part::new(mat::LEATHER).group(117).cell(0.0078 * s).bump(Bump::Wrap(0.016), id, o);
                let pts = [h(-0.100, -0.090, 0.040), h(-0.168, -0.130, 0.050), self.ch(-0.215, 0.150, 0.050), self.ch(-0.205, 0.070, 0.040)];
                for (i, w) in pts.windows(2).enumerate() {
                    hose.prims.push(cone(w[0], w[1], 0.0145 * s, 0.0145 * s, 0.002 * s).of(if i == 0 { z } else { zone::CHEST }));
                }
                self.put(hose);
            }
            "bicorne" => {
                // Worn fore and aft: two leaves turned up against the crown and
                // laced along the edge, a point before and a point behind.
                add.push(hat(mat::HAT).add(dome(0.108, 0.104, 0.094)).cut(self.above(h(0.0, 0.046, 0.0).y)));
                for sd in [1.0f32, -1.0] {
                    let t = M3::rot_x(-0.40 * sd);
                    let c = h(-0.014, 0.066, 0.084 * sd);
                    let arch = Cut::Outside(e(h(-0.030, -0.286, 0.0), r(0.560, 0.360, 0.560), 0.0));
                    add.push(hat(mat::HAT).add(er(c, r(0.250, 0.158, 0.026), t, 0.0)).cut(arch).group(116).cell(0.0078 * s));
                    let lace = Part::new(mat::ACCENT).add(er(c, r(0.257, 0.165, 0.029), t, 0.0)).cut(arch).cut(Cut::Outside(er(c, r(0.232, 0.141, 0.120), t, 0.0)));
                    add.push(lace.group(117).cell(0.0070 * s));
                }
                add.push(Part::new(mat::METAL).add(er(h(0.036, 0.112, 0.090), r(0.026, 0.026, 0.012), M3::rot_x(-0.40), 0.0)).group(118).cell(0.0056 * s));
            }
            "fishhead" => {
                // The biggest thing he ever landed, worn as Hercules wore the
                // lion: he looks out of its open jaws, and the rest of it hangs
                // down his back, three fins and a tail.
                let t = M3::rot_z(0.34);
                let bs = self.s;
                let cw = self.b.chest.max(0.8);
                let c = h(-0.020, 0.0, 0.0);
                let mut q = hat(mat::HAT)
                    .add(er(h(0.030, 0.158, 0.0), r(0.250, 0.132, 0.164), t, 0.0))
                    .add(er(h(0.200, 0.226, 0.0), r(0.100, 0.076, 0.116), t, 0.050 * s))
                    .add(er(h(-0.110, 0.034, 0.0), r(0.116, 0.150, 0.158), id, 0.070 * s));
                // The mouth, opened wide, with room in it for a face.
                q = q.cut(Cut::Outside(block(c + M3::rot_z(0.56).apply(r(0.250, -0.150, 0.0)), r(0.250, 0.150, 0.300), 0.004 * s, M3::rot_z(0.56), 0.0)));
                q = q.cut(Cut::Outside(block(c + r(0.300, -0.200, 0.0), r(0.300, 0.200, 0.300), 0.004 * s, id, 0.0)));
                q = q.cut(Cut::Outside(e(h(0.120, -0.020, 0.0), r(0.190, 0.134, 0.112), 0.0)));
                add.push(q.bump(Bump::Fish(0.0), id, o).cell(0.0100 * s));
                // What hangs down the back runs on from it.
                let back = [(h(-0.110, 0.020, 0.0), 0.126 * s), (self.ch(-0.160 * cw, 0.060, 0.0), 0.118 * bs), (self.ch(-0.150 * cw, -0.110, 0.0), 0.094 * bs), (self.pe(-0.180, 0.040, 0.0), 0.058 * bs), (self.pe(-0.255, -0.080, 0.0), 0.026 * bs)];
                let mut pelt = Part::new(mat::HAT).group(115).cell(0.0130 * bs);
                for w in back.windows(2) {
                    pelt.prims.push(cone(w[0].0, w[1].0, w[0].1, w[1].1, 0.030 * bs));
                }
                self.put(pelt.bump(Bump::Fish(1.0), id, self.k.chest).zone(zone::TORSO));
                // Fins are plates with three corners.
                let fin = |a: V3, b: V3, c: V3, z: u8, w: f32| {
                    let m = (a + b + c) * (1.0 / 3.0);
                    let far = (a - m).len().max((b - m).len()).max((c - m).len());
                    let mut p = Part::new(mat::OVER2).add(block(m, v3(far, far, w), 0.0, id, 0.0)).group(118).cell(0.0100 * s);
                    for (u, v, o) in [(a, b, c), (b, c, a), (c, a, b)] {
                        let n = v3(v.y - u.y, u.x - v.x, 0.0).norm();
                        let n = if (o - u).dot(n) > 0.0 { -n } else { n };
                        p.cuts.push(Cut::Plane(n, u.dot(n)));
                    }
                    p.zone(z)
                };
                add.push(fin(h(0.090, 0.270, 0.0), h(-0.150, 0.150, 0.0), h(-0.215, 0.470, 0.0), z, 0.0150 * s));
                self.put(fin(self.ch(-0.190 * cw, 0.150, 0.0), self.ch(-0.200 * cw, -0.030, 0.0), self.ch(-0.200 * cw - 0.225, 0.020, 0.0), zone::CHEST, 0.0140 * bs));
                self.put(fin(self.ch(-0.195 * cw, -0.110, 0.0), self.pe(-0.200, 0.060, 0.0), self.pe(-0.380, 0.070, 0.0), zone::TORSO, 0.0130 * bs));
                let tail = back[4].0;
                self.put(fin(tail + self.v(0.050, 0.050, 0.0), tail + self.v(0.0, -0.060, 0.0), tail + self.v(-0.220, 0.050, 0.0), zone::HIPS, 0.0150 * bs));
                self.put(fin(tail + self.v(0.050, 0.040, 0.0), tail + self.v(-0.060, 0.020, 0.0), tail + self.v(-0.060, -0.245, 0.0), zone::HIPS, 0.0150 * bs));
                // Gill plates, standing out over the shoulders.
                for sd in [1.0f32, -1.0] {
                    let g = M3::rot_y(0.42 * sd).mul(&M3::rot_x(0.30 * sd)).mul(&M3::rot_z(0.12));
                    add.push(hat(mat::HAT).add(er(h(-0.056, -0.020, 0.158 * sd), r(0.100, 0.150, 0.026), g, 0.0)).group(119).cell(0.0100 * s));
                }
                // The gums, and the teeth in them.
                let rim = |a: f32| {
                    let (sn, cs) = a.sin_cos();
                    let x = 0.020 + 0.258 * cs;
                    h(x, 0.002 + 0.628 * (0.020 + x), 0.148 * sn)
                };
                let mut gum = hat(mat::OVER2).group(120).cell(0.0080 * s);
                let mut fang = hat(mat::EYE).group(121).cell(0.0070 * s);
                let n = 14;
                for i in 0..n {
                    let a = |i: usize| (i as f32 / n as f32 - 0.5) * 3.10;
                    gum.prims.push(cone(rim(a(i)), rim(a(i + 1)), 0.0170 * s, 0.0170 * s, 0.002 * s));
                }
                for i in 0..9 {
                    let p = rim((i as f32 - 4.0) * 0.36);
                    let long = if i & 1 == 0 { 0.094 } else { 0.062 };
                    fang.prims.push(cone(p, p + v3(-0.10, -1.0, 0.0).norm() * (long * s), 0.0230 * s, 0.0012 * s, 0.0));
                }
                add.push(gum);
                add.push(fang);
            }
            "drowned" => self.drowned(),
            _ => {}
        }
        if l.has("starfish") {
            // Pinned over the ear that shows.
            let mut q = Part::new(mat::ACCENT).group(129).cell(0.0052 * s);
            let c = h(0.014, 0.066, 0.1215);
            let f = M3::rot_y(0.52).mul(&M3::rot_x(-0.22));
            for i in 0..5 {
                let (sn, cs) = (i as f32 * 1.25664 + 0.20).sin_cos();
                q.prims.push(cone(c, c + f.apply(r(sn * 0.041, cs * 0.041, -0.006)), 0.0125 * s, 0.0052 * s, 0.003 * s));
            }
            add.push(q);
        }
        if l.has("pebbles") {
            self.pebbles();
        }
        if l.has("lens") {
            // A lamp where the near eye was, in a brass ring.
            let f = M3::rot_y(-0.34).mul(&M3::rot_z(-1.5708));
            let c = h(0.084, 0.000, 0.037);
            add.push(Part::new(mat::ACCENT).add(Prim::new(Shape::Cyl(0.0120 * s, 0.0265 * s, 0.004 * s), f, c, 0.0)).group(107).cell(0.0052 * s));
            add.push(Part::new(mat::GLOW).add(er(c + f.y * (0.0095 * s), r(0.0185, 0.0080, 0.0185), f, 0.0)).group(109).cell(0.0050 * s));
            let ax = v3(-0.05, 0.9, -0.34).norm();
            add.push(Part::new(mat::INK).add(cap(0.0095)).slab(h(0.080, 0.014, 0.034), ax, -0.0055 * s, 0.0055 * s).group(107).cell(0.005 * s));
        }
        if l.has("candle") {
            // Stuck to the brim in its own wax, so that both hands are free.
            let (a, b) = (h(0.098, 0.060, 0.046), h(0.100, 0.136, 0.048));
            add.push(Part::new(mat::EYE).add(cone(a, b, 0.0190 * s, 0.0150 * s, 0.0)).add(e(a, r(0.032, 0.012, 0.028), 0.010 * s)).group(127).cell(0.0062 * s));
            add.push(Part::new(mat::GLOW).add(e(b + r(0.0, 0.026, 0.0), r(0.0125, 0.0180, 0.0125), 0.0)).add(cone(b + r(0.0, 0.034, 0.0), b + r(-0.006, 0.068, 0.0), 0.0100 * s, 0.0016 * s, 0.006 * s)).group(128).cell(0.0054 * s));
        }
        for p in add {
            self.put(p.zone(z));
        }
    }

    /// A tail of hair as long as whoever wears it, bound where it would
    /// spread, so that it swells between the ties; then one loaded brush.
    fn whip(&mut self, pts: &[V3], r0: f32, z: u8) {
        let s = self.s;
        let n = pts.len() - 1;
        let at = |t: f32| {
            let x = clamp(t, 0.0, 1.0) * n as f32;
            let i = (x as usize).min(n - 1);
            pts[i].lerp(pts[i + 1], x - i as f32)
        };
        // Eight plaits out of one knot, no two of a length, and a bead on the
        // end of each: black hair is lost on a black page, and the beads are not.
        let mut p = Part::new(mat::HAIR).group(120).cell(0.0074 * s);
        let mut q = Part::new(mat::ACCENT).group(121).cell(0.0074 * s);
        (p.free, q.free) = (true, true);
        for j in 0..8 {
            let a = j as f32 * 0.7854 + 0.3;
            let end = [1.0f32, 0.84, 0.93, 0.78, 0.97, 0.80, 0.90, 0.86][j];
            let way = |t: f32| {
                let x = clamp(t, 0.0, 1.0) * n as f32;
                let i = (x as usize).min(n - 1);
                let d = (pts[i + 1] - pts[i]).norm();
                let side = v3(0.0, 0.0, 1.0);
                let out = side.cross(d).norm();
                // Out of the knot together, and each hangs as it likes.
                let w = r0 * (0.30 + 0.62 * smoothstep(0.02, 0.35, t) + 0.30 * smoothstep(0.55, 1.0, t));
                at(t) + (out * a.sin() * 0.8 + side * a.cos() * 1.15) * (w * (1.0 + 0.22 * (t * 9.0 + j as f32 * 2.1).sin()))
            };
            let m = 24;
            let r = |t: f32| r0 * (0.300 - 0.105 * t) * (1.0 + 0.15 * (t * m as f32 * std::f32::consts::PI).cos());
            for i in 0..m {
                let (u, v) = (end * i as f32 / m as f32, end * (i + 1) as f32 / m as f32);
                p.prims.push(cone(way(u), way(v), r(i as f32 / m as f32), r((i + 1) as f32 / m as f32), 0.0006 * s));
            }
            let (u, v) = (way(end - 0.045), way(end));
            q.prims.push(cone(u, v + (v - u) * 0.35, 0.0165 * s, 0.0150 * s, 0.0));
        }
        self.put(p.zone(z));
        for i in 0..2 {
            let (a, b) = (i as f32 * 0.055, (i + 1) as f32 * 0.055);
            q.prims.push(cone(at(a), at(b), r0 * 0.66, r0 * 0.70, 0.0));
        }
        self.put(q.zone(z));
    }

    /// White water: nine long locks that leave the chin together, break over
    /// the chest, and end each at its own height.
    fn seabeard(&mut self, pts: &[V3], r0: f32, z: u8) {
        let s = self.s;
        let n = pts.len() - 1;
        let mut p = Part::new(mat::BEARD).group(105).cell(0.0096 * s);
        p.free = true;
        // It lies on a chest, not in it.
        let at = |t: f32, side: f32, out: f32| {
            let x = clamp(t, 0.0, 1.0) * n as f32;
            let i = (x as usize).min(n - 1);
            let d = (pts[i + 1] - pts[i]).norm();
            let fore = (v3(1.0, 0.0, 0.0) - d * d.x).norm();
            pts[i].lerp(pts[i + 1], x - i as f32) + fore * out + v3(0.0, 0.0, side)
        };
        for (j, (q, end)) in [(0.0f32, 0.80f32), (0.36, 1.0), (-0.36, 0.92), (0.72, 0.82), (-0.72, 0.76), (1.02, 0.66), (-1.02, 0.60), (1.18, 0.46), (-1.18, 0.42)].into_iter().enumerate() {
            let m = 7;
            let lane = |u: f32| {
                let t = u * end;
                // Out to the full width a hand below the chin, then in again,
                // and every tip flicks to its own side.
                let w = r0 * (0.55 + 0.95 * (t * 2.9 + 0.25).sin().max(0.0)) * q + 0.030 * s * q.signum() * (q != 0.0) as i32 as f32 * smoothstep(0.72, 1.0, u);
                at(t, w, 0.034 * s - 0.085 * s * q * q + 0.018 * s * (u * 5.0 + j as f32).sin() * u + 0.036 * s * smoothstep(0.80, 1.0, u))
            };
            let r = |u: f32| r0 * (0.46 - 0.04 * q.abs()) * (1.0 - u * u * u).max(0.0) + 0.0028 * s;
            for i in 0..m {
                let (a, b) = (i as f32 / m as f32, (i + 1) as f32 / m as f32);
                p.prims.push(cone(lane(a), lane(b), r(a), r(b), 0.0045 * s));
            }
        }
        self.put(p.bump(Bump::Hair(1.0, 75.0), M3::ID, self.k.head).zone(z));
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
