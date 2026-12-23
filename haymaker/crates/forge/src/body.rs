//! The tailor: turns a [`Look`] and a solved skeleton into sculpted parts.

use crate::look::{mat, Look};
use crate::math::*;
use crate::rig::*;
use crate::sdf::*;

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
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ChainKind {
    Hair,
    Braid,
    Cloth,
    Coat,
}
#[derive(Clone, Copy, Debug)]
pub enum Anchor {
    Head,
    Neck,
    Pelvis,
}
impl ChainSpec {
    pub fn root(&self, k: &Skel) -> (V3, V3) {
        let (o, m) = match self.anchor {
            Anchor::Head => (k.head, &k.rh),
            Anchor::Neck => (k.neck, &k.rc),
            Anchor::Pelvis => (k.pelvis, &k.rp),
        };
        (o + m.apply(self.at * k.s), m.apply(self.dir).norm())
    }
}

pub fn chains(l: &Look) -> Vec<ChainSpec> {
    let mut v = vec![];
    let h = l.build.head;
    match l.hair.as_str() {
        "ponytail" => v.push(ChainSpec {
            kind: ChainKind::Hair, anchor: Anchor::Head, at: v3(-0.12, 0.075, 0.0) * h, dir: v3(-1.0, 0.1, 0.0), segs: 6, len: 0.070, stiff: 0.022,
        }),
        "braid" => v.push(ChainSpec {
            kind: ChainKind::Braid, anchor: Anchor::Head, at: v3(-0.105, 0.03, 0.0) * h, dir: v3(-1.0, -0.3, 0.0), segs: 9, len: 0.062, stiff: 0.02,
        }),
        "long" => {
            for z in [-0.05, 0.0, 0.055] {
                v.push(ChainSpec {
                    kind: ChainKind::Hair, anchor: Anchor::Head, at: v3(-0.07, 0.0, z) * h, dir: v3(-0.5, -1.0, z * 4.0), segs: 5, len: 0.062, stiff: 0.12,
                });
            }
        }
        _ => {}
    }
    if l.hat == "bandana" {
        for z in [0.012, -0.02] {
            v.push(ChainSpec {
                kind: ChainKind::Cloth, anchor: Anchor::Head, at: v3(-0.108, 0.035, z) * h, dir: v3(-1.0, -0.2, z * 5.0), segs: 5, len: 0.05, stiff: 0.05,
            });
        }
    }
    if l.has("scarf") {
        for (z, n) in [(0.03, 7), (-0.02, 6)] {
            v.push(ChainSpec {
                kind: ChainKind::Cloth, anchor: Anchor::Neck, at: v3(-0.09, 0.03, z), dir: v3(-1.0, -0.4, z * 4.0), segs: n, len: 0.075, stiff: 0.04,
            });
        }
    }
    if l.over == "coat" {
        for (x, z) in [(-0.11, 0.10), (-0.13, 0.0), (-0.11, -0.10), (0.05, 0.165), (0.05, -0.165)] {
            v.push(ChainSpec {
                kind: ChainKind::Coat, anchor: Anchor::Pelvis, at: v3(x, 0.02, z), dir: v3(x * 1.6, -1.0, z * 1.2), segs: 5, len: 0.105, stiff: 0.16,
            });
        }
    }
    v
}

/// Mirrors a shoulder-side offset.
fn side(v: V3, s: f32) -> V3 {
    v3(v.x, v.y, v.z * s)
}

/// Everything the baker needs for one frame.
pub struct Sculpt {
    pub parts: Vec<Part>,
    pub face: Face,
}

/// Where the features sit, so the baker can set them on the pixel grid by hand
/// (as it were) when the head is only a couple of dozen pixels tall.
#[derive(Clone, Copy, Debug)]
pub struct Face {
    pub show: bool,
    pub eyes: [(V3, V3); 2],
    pub mouth: [V3; 3],
    pub fwd: V3,
    pub up: V3,
    pub fem: bool,
    pub shut: f32,
    pub open: f32,
    pub anger: f32,
    pub brow: u8,
    pub hide_mouth: bool,
    pub hide_near: bool,
}

pub fn sculpt(l: &Look, k: &Skel, chain: &[(ChainSpec, Vec<V3>)]) -> Sculpt {
    let mut parts = sculpt_parts(l, k, chain);
    for p in &mut parts {
        p.finish();
    }
    let s = k.s * l.build.head * HEAD;
    let h = |v: V3| k.head + k.rh.apply(v * s);
    let eye = |sd: f32| (h(v3(0.081, 0.004, 0.036 * sd)), k.rh.apply(v3(0.88, 0.0, 0.42 * sd)).norm());
    let face = Face {
        show: !(l.has("shades") || l.has("gasmask") || (l.has("goggles") && l.has("mask"))),
        eyes: [eye(1.0), eye(-1.0)],
        mouth: [h(v3(0.083, -0.060, 0.026)), h(v3(0.094, -0.060, 0.0)), h(v3(0.083, -0.060, -0.026))],
        fwd: k.rh.x,
        up: k.rh.y,
        fem: l.build.bust > 0.0,
        shut: k.face.y,
        open: k.face.x,
        anger: k.face.z,
        brow: if l.hair == "bald" || l.has("bigbeard") { mat::BEARD } else { mat::HAIR },
        hide_mouth: l.has("mask") || l.has("bigbeard"),
        hide_near: l.has("eyepatch"),
    };
    Sculpt { parts, face }
}

/// Heads are drawn a touch large, as arcade sprites do, so faces read.
const HEAD: f32 = 1.16;

fn sculpt_parts(l: &Look, k: &Skel, chain: &[(ChainSpec, Vec<V3>)]) -> Vec<Part> {
    let b = &l.build;
    let s = k.s;
    let mu = b.muscle;
    let mut parts: Vec<Part> = Vec::with_capacity(40);
    let ch = |v: V3| k.chest + k.rc.apply(v * s);
    let pe = |v: V3| k.pelvis + k.rp.apply(v * s);
    let ell = |x: f32, y: f32, z: f32| Shape::Ellipsoid(v3(x * s, y * s, z * s));
    let (cw, ww, hw) = (b.chest, b.waist, b.hips);

    // ---- torso -----------------------------------------------------------
    let mut torso: Vec<Prim> = vec![
        Prim::new(ell(0.128 * cw, 0.170 * b.torso_len, 0.172 * cw), k.rc, ch(v3(-0.006, 0.015, 0.0)), 0.0),
        Prim::new(ell(0.092 * cw, 0.080, 0.205 * b.shoulders), k.rc, ch(v3(-0.018, 0.105 * b.torso_len, 0.0)), 0.06 * s),
        Prim::bone(pe(v3(0.0, 0.02, 0.0)), ch(v3(0.0, -0.05, 0.0)), 0.108 * s * ww, 0.116 * s * ww, 0.09 * s),
        Prim::new(ell(0.114, 0.095, 0.142 * hw), k.rp, pe(v3(0.0, 0.0, 0.0)), 0.07 * s),
    ];
    for sd in [1.0, -1.0] {
        // Lats flare the V, pecs and glutes round it off.
        torso.push(Prim::new(ell(0.066, 0.125, 0.055), k.rc, ch(side(v3(-0.035, 0.005, 0.128 * cw * (0.8 + 0.2 * mu)), sd)), 0.06 * s));
        if b.bust > 0.0 {
            let r = 0.060 * (0.7 + 0.5 * b.bust);
            torso.push(Prim::new(ell(r, r * 1.02, r * 1.08), k.rc, ch(side(v3(0.082 * cw + 0.012, 0.030, 0.070), sd)), 0.035 * s));
        } else {
            torso.push(Prim::new(ell(0.056, 0.064, 0.086 * cw), k.rc, ch(side(v3(0.084 * cw, 0.066, 0.080 * cw), sd)), 0.030 * s / (0.5 + 0.5 * mu)));
        }
        torso.push(Prim::new(ell(0.080, 0.088, 0.076), k.rp, pe(side(v3(-0.052, -0.055, 0.070 * hw), sd)), 0.05 * s));
        let shp = if sd > 0.0 { k.arm_r.a } else { k.arm_l.a };
        torso.push(Prim::bone(k.neck + k.rc.apply(v3(-0.03, 0.045, 0.02 * sd) * s), shp + k.rc.y * (0.035 * s), 0.046 * s * (0.6 + 0.4 * mu), 0.036 * s, 0.05 * s));
    }
    if b.belly > 0.0 {
        let q = b.belly;
        let c = k.pelvis.lerp(k.chest, 0.48) + k.rc.x * ((0.030 + 0.045 * q) * s);
        torso.push(Prim::new(ell(0.115 + 0.065 * q, 0.140 + 0.035 * q, 0.140 + 0.050 * q), k.rc, c, 0.09 * s));
    }
    let bare_mid = l.top == "bare" || l.top == "crop";
    let mut skin_torso = Part::new(mat::SKIN).all(&torso).group(1);
    if b.belly < 0.4 && mu > 0.4 && bare_mid {
        for (i, y) in [0.30, 0.50, 0.70].iter().enumerate() {
            for sd in [1.0, -1.0] {
                let c = k.pelvis.lerp(k.chest, *y) + k.rc.apply(side(v3(0.088 * ww + 0.008 * i as f32, 0.0, 0.034), sd) * s);
                skin_torso.prims.push(Prim::new(ell(0.030, 0.029, 0.033), k.rc, c, 0.012 * s));
            }
        }
    }
    let neck_r = 0.056 * s * b.neck;
    let neck_b = k.neck + k.rc.apply(v3(-0.018, -0.02, 0.0) * s);
    let neck_t = k.head + k.rh.apply(v3(-0.030, -0.045, 0.0) * s);
    skin_torso.prims.push(Prim::bone(neck_b, neck_t, neck_r * 1.12, neck_r * 0.95, 0.03 * s));
    if l.has("tattoo") {
        for (x, y, z, r) in [(0.10, 0.09, 0.10, 0.045), (0.09, 0.03, 0.12, 0.035), (0.06, 0.13, 0.15, 0.04)] {
            skin_torso = skin_torso.decal(Prim::new(Shape::Torus(r * s, 0.010 * s), k.rc.mul(&M3::rot_z(1.4)), ch(v3(x, y, z)), 0.0), mat::INK);
        }
    }
    parts.push(skin_torso);

    // ---- limbs -----------------------------------------------------------
    let limb_arm = |a: &Limb, sd: f32| -> (Vec<Prim>, Vec<Prim>, M3, M3) {
        let (ar, fr) = (b.arms, b.forearms);
        let up = M3::along(a.b - a.a, k.rc.x);
        let lo = M3::along(a.c - a.b, a.a - a.b);
        let lu = (a.b - a.a).len();
        let lf = (a.c - a.b).len();
        // Direction the elbow folds towards: where the biceps lives.
        let fold = {
            let d = a.c - a.b;
            let y = (a.b - a.a).norm();
            let f = d - y * d.dot(y);
            if f.len() < 0.02 { k.rc.x } else { f.norm() }
        };
        let q = 0.45 + 0.55 * mu;
        let upper = vec![
            Prim::new(ell(0.071 * ar, 0.086 * ar, 0.070 * ar), up, a.a + up.y * (0.022 * s) + k.rc.apply(v3(0.0, 0.004, 0.008 * sd) * s), 0.0),
            Prim::bone(a.a, a.b, 0.053 * ar * s, 0.043 * ar * s, 0.03 * s),
            Prim::new(ell(0.043 * ar * q, 0.080, 0.045 * ar * q), M3::along(up.y, fold), a.a + up.y * (lu * 0.56) + fold * (0.024 * ar * s * q), 0.018 * s),
            Prim::new(ell(0.038 * ar * q, 0.090, 0.044 * ar * q), M3::along(up.y, fold), a.a + up.y * (lu * 0.50) - fold * (0.026 * ar * s * q), 0.018 * s),
        ];
        let fore = vec![
            Prim::bone(a.b, a.c, 0.043 * fr * s, 0.031 * fr * s, 0.02 * s),
            Prim::new(ell(0.047 * fr, 0.092, 0.050 * fr), lo, a.b + lo.y * (lf * 0.34) + fold * (0.004 * s), 0.02 * s),
        ];
        (upper, fore, up, lo)
    };
    for (i, (a, sd, grip)) in [(k.arm_l, -1.0f32, k.grip_l), (k.arm_r, 1.0f32, k.grip_r)].into_iter().enumerate() {
        let g = 2 + i as u8;
        let (upper, fore, up, lo) = limb_arm(&a, sd);
        let lu = (a.b - a.a).len();
        let lf = (a.c - a.b).len();
        let mut p = Part::new(mat::SKIN).all(&upper).all(&fore).group(g);
        if l.has("tattoo") && sd > 0.0 {
            for t in [0.40, 0.58, 0.76] {
                p = p.decal(Prim::new(Shape::Torus(0.052 * s * b.arms, 0.012 * s), up.mul(&M3::rot_z(0.25)), a.a + up.y * (lu * t), 0.0), mat::INK);
            }
        }
        parts.push(p);

        // Hands: a knuckled fist or an open palm.
        let hs = b.hands * s;
        let mut hand: Vec<Prim> = vec![];
        let e = &a.end;
        let at = |v: V3| a.c + e.apply(v * hs);
        if grip > 0.5 {
            hand.push(Prim::new(Shape::Box(v3(0.043, 0.047, 0.043) * hs, 0.022 * hs), *e, at(v3(0.0, 0.048, 0.0)), 0.0));
            for j in 0..4 {
                let y = -0.030 + 0.020 * j as f32;
                hand.push(Prim::new(Shape::Ellipsoid(v3(0.0125, 0.021, 0.021) * hs), *e, at(v3(y, 0.086, 0.004 * sd)), 0.006 * hs));
            }
            hand.push(Prim::bone(at(v3(0.036, 0.028, 0.026 * sd)), at(v3(0.024, 0.072, 0.040 * sd)), 0.017 * hs, 0.015 * hs, 0.006 * hs));
        } else {
            hand.push(Prim::new(Shape::Box(v3(0.043, 0.046, 0.019) * hs, 0.016 * hs), *e, at(v3(0.0, 0.050, 0.0)), 0.0));
            for j in 0..4 {
                let x = -0.032 + 0.0215 * j as f32;
                let sp = x * 0.45;
                let len = [0.055, 0.068, 0.072, 0.060][j];
                hand.push(Prim::bone(at(v3(x, 0.088, 0.0)), at(v3(x + sp, 0.088 + len, -0.018 * sd)), 0.0125 * hs, 0.0105 * hs, 0.004 * hs));
            }
            hand.push(Prim::bone(at(v3(0.036, 0.030, 0.0)), at(v3(0.078, 0.075, 0.012 * sd)), 0.016 * hs, 0.012 * hs, 0.01 * hs));
        }
        let hm = match l.hands.as_str() {
            "gloves" | "wraps" => mat::GLOVE,
            _ => mat::SKIN,
        };
        let mut hp = Part::new(hm).all(&hand).group(if hm == mat::SKIN { g } else { g + 10 });
        if l.hands == "fingerless" {
            hp = hp.decal(Prim::new(Shape::Box(v3(0.08, 0.040, 0.08) * hs, 0.0), *e, at(v3(0.0, 0.030, 0.0)), 0.0), mat::GLOVE);
        }
        parts.push(hp);
        let cuff = |m: u8, from: f32, to: f32, grow: f32| {
            Part::new(m).shell(&fore, grow * s).slab(a.b, lo.y, lf * from, lf * to).group(g + 20)
        };
        match l.hands.as_str() {
            "wraps" => parts.push(cuff(mat::GLOVE, 0.52, 1.04, 0.0055).bump(Bump::Ribs(0.0016, 230.0), lo.mul(&M3::rot_z(0.35)), a.b)),
            "gloves" => parts.push(cuff(mat::GLOVE, 0.60, 1.05, 0.012)),
            "fingerless" => parts.push(cuff(mat::GLOVE, 0.86, 1.05, 0.007)),
            _ => {}
        }
        if l.has("bracers") {
            parts.push(cuff(mat::METAL, 0.30, 0.92, 0.014));
        }

        // Sleeves.
        let slv = |m: u8, len: f32, grow: f32, bump: f32| -> Vec<Part> {
            let mut v = vec![];
            let ul = (len * 2.0).min(1.0);
            let mut p = Part::new(m).shell(&upper, grow * s);
            if len > 0.5 {
                let fl = (len - 0.5) * 2.0;
                p = p.shell(&fore, (grow * 0.9) * s).cut(Cut::Plane(lo.y, a.b.dot(lo.y) + lf * fl));
            } else {
                p = p.cut(Cut::Plane(up.y, a.a.dot(up.y) + lu * ul));
            }
            v.push(p.bump(Bump::Folds(bump * 2.4, 15.0), up, a.a).group(g + 30));
            if len > 0.5 && len < 0.95 {
                let c = a.b + lo.y * (lf * (len - 0.5) * 2.0);
                v.push(Part::new(m).shell(&fore, (grow + 0.009) * s).slab(c, lo.y, -0.035 * s, 0.012 * s).group(g + 40));
            }
            v
        };
        match l.top.as_str() {
            "tee" => parts.extend(slv(mat::TOP, 0.30, 0.012, 0.004)),
            "longsleeve" => parts.extend(slv(mat::TOP, 0.98, 0.009, 0.004)),
            _ => {}
        }
        if matches!(l.over.as_str(), "jacket" | "coat") && l.sleeve > 0.0 {
            parts.extend(slv(mat::OVER, l.sleeve, 0.020, 0.0055));
        }
        if (sd > 0.0 && l.has("padr")) || (sd < 0.0 && l.has("padl")) {
            let c = a.a + k.rc.apply(v3(0.0, 0.030, 0.030 * sd) * s);
            let sh = Prim::new(ell(0.112, 0.096, 0.104), k.rc, c, 0.0);
            parts.push(Part::new(mat::METAL).add(sh).cut(Cut::Plane(-k.rc.y, -(c.dot(k.rc.y) - 0.038 * s))).group(g + 50));
            parts.push(Part::new(mat::LEATHER).shell(&[sh], 0.007 * s).slab(c, k.rc.y, -0.050 * s, -0.026 * s).group(g + 51));
        }
    }

    // ---- shirts ----------------------------------------------------------
    let shell_torso = |m: u8, grow: f32| Part::new(m).shell(&torso, grow * s);
    let waist_line = k.pelvis + k.rp.y * (0.045 * s);
    let below_neck = |p: Part, drop: f32| {
        let n = (k.rc.y * 0.92 + k.rc.x * 0.38).norm();
        let c = k.neck + k.rc.apply(v3(0.0, -drop, 0.0) * s);
        p.cut(Cut::Plane(n, c.dot(n)))
    };
    let hole = |a: &Limb, sd: f32, r: f32| {
        Cut::Outside(Prim::new(ell(r * 1.7, r * 1.45, r), k.rc, a.a + k.rc.apply(v3(0.0, 0.010, 0.046 * sd) * s), 0.0))
    };
    match l.top.as_str() {
        "tank" => {
            let mut p = below_neck(shell_torso(mat::TOP, 0.0065), 0.012);
            p = p.cut(hole(&k.arm_r, 1.0, 0.078)).cut(hole(&k.arm_l, -1.0, 0.078));
            p = p.cut(Cut::Outside(Prim::new(ell(0.11, 0.105, 0.062), k.rc, k.neck + k.rc.apply(v3(0.055, -0.012, 0.0) * s), 0.0)));
            parts.push(p.cut(Cut::Plane(-k.rp.y, -(waist_line.dot(k.rp.y) - 0.02 * s))).bump(Bump::Folds(0.010, 12.0), k.rc, k.chest).group(40));
        }
        "crop" => {
            let mut p = below_neck(shell_torso(mat::TOP, 0.008), 0.015);
            p = p.cut(hole(&k.arm_r, 1.0, 0.074)).cut(hole(&k.arm_l, -1.0, 0.074));
            let c = k.chest - k.rc.y * (0.045 * s);
            p = p.cut(Cut::Outside(Prim::new(ell(0.10, 0.090, 0.055), k.rc, k.neck + k.rc.apply(v3(0.060, -0.012, 0.0) * s), 0.0)));
            parts.push(p.cut(Cut::Plane(-k.rc.y, -c.dot(k.rc.y))).group(40));
            parts.push(shell_torso(mat::TOP2, 0.011).slab(c, k.rc.y, -0.016 * s, 0.010 * s).group(41));
        }
        "tee" | "longsleeve" => {
            let p = below_neck(shell_torso(mat::TOP, 0.009), -0.010);
            let p = p.cut(Cut::Plane(-k.rp.y, -(waist_line.dot(k.rp.y) - 0.035 * s)));
            let mut p = p.bump(Bump::Folds(0.012, 11.0), k.rc, k.chest).group(40);
            if l.has("stripes") {
                for i in 0..7 {
                    let y = 0.115 - 0.052 * i as f32;
                    p = p.decal(Prim::new(Shape::Box(v3(0.4, 0.0125, 0.4) * s, 0.0), k.rc, ch(v3(0.0, y, 0.0)), 0.0), mat::TOP2);
                }
            }
            parts.push(p);
        }
        _ => {}
    }
    if l.has("suspenders") {
        for sd in [1.0f32, -1.0] {
            let c = ch(v3(0.0, 0.0, 0.088 * cw * sd));
            let p = shell_torso(mat::LEATHER, 0.0135).slab(c, k.rc.z, -0.017 * s, 0.017 * s);
            parts.push(p.cut(Cut::Plane(-k.rp.y, -waist_line.dot(k.rp.y))).cut(Cut::Plane(k.rc.y, (k.neck + k.rc.y * (0.01 * s)).dot(k.rc.y))).group(42));
        }
    }
    if l.has("apron") {
        let p = shell_torso(mat::LEATHER, 0.016).cut(Cut::Plane(-k.rc.x, -(k.chest.dot(k.rc.x) + 0.015 * s)));
        let p = p.cut(Cut::Plane(k.rc.y, ch(v3(0.0, 0.085, 0.0)).dot(k.rc.y))).slab(k.chest, k.rc.z, -0.135 * s, 0.135 * s);
        parts.push(p.bump(Bump::Folds(0.004, 9.0), k.rc, k.chest).group(43));
        let fl = Prim::new(Shape::Box(v3(0.012, 0.17, 0.13) * s, 0.01 * s), k.rp, pe(v3(0.135 + 0.09 * b.belly, -0.14, 0.0)), 0.0);
        parts.push(Part::new(mat::LEATHER).add(fl).bump(Bump::Folds(0.006, 9.0), k.rp, k.pelvis).group(43));
    }

    // ---- outer layer -----------------------------------------------------
    if matches!(l.over.as_str(), "vest" | "jacket" | "coat" | "lifevest") {
        let puffy = l.over == "lifevest";
        let grow = if puffy { 0.036 } else { 0.022 };
        // An open front: carve a wedge out of the chest side.
        let open = |p: Part, w: f32| {
            let c = ch(v3(0.16, -0.14, 0.0));
            p.cut(Cut::Outside(Prim::new(ell(0.13, 0.42, w), k.rc, c, 0.0)))
        };
        let hem = if l.over == "coat" { -0.03 } else { 0.035 };
        let mut p = below_neck(shell_torso(mat::OVER, grow), -0.010);
        p = open(p, if puffy { 0.030 } else { 0.070 });
        if l.over != "jacket" && l.over != "coat" {
            p = p.cut(hole(&k.arm_r, 1.0, 0.066)).cut(hole(&k.arm_l, -1.0, 0.066));
        }
        p = p.cut(Cut::Plane(-k.rp.y, -(k.pelvis.dot(k.rp.y) + hem * s)));
        p = p.bump(if puffy { Bump::Ribs(0.010, 62.0) } else { Bump::Folds(0.016, 11.0) }, k.rc, k.chest);
        parts.push(p.group(44));
        if !puffy {
            // Hem band and collar.
            let c = k.pelvis + k.rp.y * ((hem + 0.012) * s);
            if l.over != "coat" {
                parts.push(open(shell_torso(mat::OVER2, grow + 0.005), 0.070).slab(c, k.rp.y, -0.022 * s, 0.022 * s).group(45));
            }
            let nc = k.neck + k.rc.apply(v3(-0.012, 0.018, 0.0) * s);
            let col = Prim::new(Shape::Torus(0.082 * s * b.neck.max(0.9), 0.024 * s), k.rc.mul(&M3::rot_z(-0.30)), nc, 0.0);
            parts.push(Part::new(mat::OVER2).add(col).cut(Cut::Plane(k.rc.x, nc.dot(k.rc.x) + 0.028 * s)).group(46));
        } else {
            for y in [0.05, -0.08] {
                parts.push(shell_torso(mat::LEATHER, grow + 0.004).slab(ch(v3(0.0, y, 0.0)), k.rc.y, -0.012 * s, 0.012 * s).group(45));
            }
        }
    }

    // ---- legs ------------------------------------------------------------
    let leg_len = match l.legs.as_str() {
        "shorts" => 0.42,
        _ => 1.0,
    };
    let loose: f32 = match l.legs.as_str() {
        "cargo" => 0.020,
        "tights" => 0.004,
        "shorts" => 0.022,
        "overalls" => 0.018,
        _ => 0.011,
    };
    // Trousers' seat.
    let hips = &torso[2..4];
    let mut seat = Part::new(mat::LEGS).shell(hips, loose.max(0.009) * s);
    for p in torso.iter().filter(|p| matches!(p.shape, Shape::Ellipsoid(r) if (r.x - 0.080 * s).abs() < 1e-5)) {
        seat.prims.push(Prim { grow: loose.max(0.009) * s, ..*p });
    }
    let tuck = match l.shoes.as_str() {
        "boots" => 0.60,
        "waders" => 0.12,
        _ => 0.97,
    };
    let mut thighs: Vec<Prim> = vec![];
    let mut legs_out: Vec<Part> = vec![];
    for (i, (g0, sd)) in [(k.leg_l, -1.0f32), (k.leg_r, 1.0f32)].into_iter().enumerate() {
        let gid = 60 + i as u8;
        let (t, c) = (b.thighs, b.calves);
        let up = M3::along(g0.b - g0.a, k.rp.x);
        let lo = M3::along(g0.c - g0.b, g0.end.x);
        let lu = (g0.b - g0.a).len();
        let lf = (g0.c - g0.b).len();
        let bend = {
            // Shin points back when the knee bends; the calf sits behind it.
            let d = (g0.a - g0.b).norm() + (g0.c - g0.b).norm();
            if d.len() < 0.03 { g0.end.x } else { -d.norm() }
        };
        let q = 0.45 + 0.55 * mu;
        let thigh = vec![
            Prim::bone(g0.a, g0.b, 0.088 * t * s, 0.054 * t * s, 0.0),
            Prim::new(ell(0.052 * t * q, 0.145, 0.066 * t), M3::along(up.y, bend), g0.a + up.y * (lu * 0.48) + bend * (0.036 * t * s * q), 0.03 * s),
            Prim::new(ell(0.050 * t, 0.120, 0.058 * t), M3::along(up.y, bend), g0.a + up.y * (lu * 0.40) - bend * (0.036 * t * s), 0.03 * s),
        ];
        let calf = vec![
            Prim::bone(g0.b, g0.c, 0.052 * c * s, 0.034 * c * s, 0.02 * s),
            Prim::new(ell(0.044 * c * q, 0.100, 0.047 * c * q), M3::along(lo.y, bend), g0.b + lo.y * (lf * 0.33) - bend * (0.022 * c * s), 0.02 * s),
            Prim::new(ell(0.034 * t, 0.042, 0.038 * t), up, g0.b + bend * (0.016 * s), 0.02 * s),
        ];
        thighs.push(Prim { grow: loose * s, ..thigh[0] });
        legs_out.push(Part::new(mat::SKIN).all(&thigh).all(&calf).group(gid));

        let amp = if l.legs == "tights" { 0.0 } else { 0.015 };
        let (m2, cutlen) = (mat::LEGS, leg_len);
        let mut p = Part::new(m2).shell(&thigh, loose * s);
        if cutlen < 0.5 {
            // Shorts flare at the hem.
            p.prims.push(Prim { k: 0.03 * s, ..Prim::bone(g0.a + up.y * (lu * 0.25), g0.a + up.y * (lu * 0.92), 0.090 * t * s, 0.096 * t * s, 0.03 * s) });
            p = p.cut(Cut::Plane(up.y, g0.a.dot(up.y) + lu * cutlen * 2.0));
        } else {
            p = p.shell(&calf, loose * 1.1 * s);
            if l.legs == "jeans" || l.legs == "cargo" || l.legs == "overalls" {
                // Cloth stacks up over the boot.
                let (t0, t1) = (tuck - 0.28, tuck - 0.04);
                p.prims.push(Prim::bone(g0.b + lo.y * (lf * t0), g0.b + lo.y * (lf * t1), 0.056 * c * s, 0.066 * c * s, 0.03 * s));
            }
            p = p.cut(Cut::Plane(lo.y, g0.b.dot(lo.y) + lf * tuck));
        }
        p = p.bump(if amp > 0.0 { Bump::Folds(amp, 15.0) } else { Bump::None }, up, g0.a).group(62);
        if l.has("stripe") {
            for (o, f, len) in [(g0.a, &up, lu), (g0.b, &lo, lf)] {
                p = p.decal(Prim::new(Shape::Box(v3(0.020 * s, len * 0.55, 0.12 * s), 0.0), M3::along(f.y, k.rp.x), o + f.y * (len * 0.5) + k.rp.z * (0.10 * sd * s), 0.0), mat::LEGS2);
            }
        }
        legs_out.push(p);
        if l.legs == "cargo" {
            let c0 = g0.a + up.y * (lu * 0.66) + k.rp.z * (0.080 * t * s * sd);
            let f = M3::along(-up.y, k.rp.x);
            legs_out.push(Part::new(mat::LEGS).add(Prim::new(Shape::Box(v3(0.050, 0.056, 0.024) * s, 0.012 * s), f, c0, 0.0)).group(63));
            legs_out.push(Part::new(mat::LEGS2).add(Prim::new(Shape::Box(v3(0.052, 0.014, 0.028) * s, 0.008 * s), f, c0 + f.y * (0.043 * s), 0.0)).group(64));
        }
        if l.has("kneepads") {
            let c0 = g0.b + bend * (0.036 * s);
            legs_out.push(Part::new(mat::METAL).add(Prim::new(ell(0.038, 0.062, 0.054), M3::along(-(up.y + lo.y).norm(), bend), c0, 0.0)).group(65));
            legs_out.push(Part::new(mat::LEATHER).shell(&calf, (loose + 0.006) * s).slab(g0.b, lo.y, 0.030 * s, 0.050 * s).group(66));
        }

        // Shoes.
        let fs = b.feet * s;
        let f = &g0.end;
        let fa = |v: V3| g0.c + f.apply(v * fs);
        let foot = [
            Prim::bone(fa(v3(-0.030, -0.030, 0.0)), fa(v3(0.090, -0.040, 0.0)), 0.044 * fs, 0.036 * fs, 0.0),
            Prim::new(Shape::Ellipsoid(v3(0.062, 0.034, 0.050) * fs), *f, fa(v3(0.120, -0.040, 0.004)), 0.03 * fs),
            Prim::bone(fa(v3(-0.005, 0.02, 0.0)), fa(v3(0.05, -0.02, 0.0)), 0.044 * fs, 0.040 * fs, 0.03 * fs),
        ];
        let sole = Prim::new(Shape::Box(v3(0.112, 0.0125, 0.050) * fs, 0.012 * fs), *f, fa(v3(0.060, -0.064, 0.002)), 0.0);
        match l.shoes.as_str() {
            "bare" => legs_out.push(Part::new(mat::SKIN).all(&foot).group(gid)),
            kind => {
                let top = match kind {
                    "boots" => 0.40,
                    "waders" => 0.92,
                    _ => 0.14,
                };
                let g = if kind == "sneakers" { 0.010 } else { 0.018 };
                let mut p = Part::new(mat::SHOE).shell(&foot, g * fs);
                p = p.shell(&calf, (g + if kind == "waders" { 0.014 } else { 0.007 }) * s);
                p = p.cut(Cut::Plane(-lo.y, -(g0.c.dot(lo.y) - lf * top)));
                p = p.group(67 + i as u8);
                if kind == "sneakers" {
                    p = p.decal(Prim::new(Shape::Ellipsoid(v3(0.040, 0.05, 0.08) * fs), *f, fa(v3(0.165, -0.04, 0.0)), 0.0), mat::SOLE);
                    p = p.decal(Prim::new(Shape::Box(v3(0.012, 0.06, 0.2) * fs, 0.0), f.mul(&M3::rot_z(0.5)), fa(v3(0.035, -0.01, 0.0)), 0.0), mat::ACCENT);
                }
                legs_out.push(p);
                legs_out.push(Part::new(mat::SOLE).add(sole).group(69));
                if kind != "sneakers" {
                    let c0 = g0.c - lo.y * (lf * (top - 0.03));
                    legs_out.push(Part::new(if kind == "waders" { mat::SOLE } else { mat::LEATHER }).shell(&calf, (g + if kind == "waders" { 0.021 } else { 0.014 }) * s).slab(c0, lo.y, -0.018 * s, 0.014 * s).group(70));
                }
            }
        }
    }
    seat.prims.extend(thighs.iter().map(|p| {
        // Only the top of each thigh joins the seat.
        let mut q = *p;
        if let Shape::Cone(h, a, b) = q.shape {
            q.shape = Shape::Cone(h * 0.35, a, mix(a, b, 0.35));
        }
        q.k = 0.03 * s;
        q
    }));
    let seat = seat.cut(Cut::Plane(k.rp.y, waist_line.dot(k.rp.y)));
    parts.push(seat.bump(Bump::Folds(if l.legs == "tights" { 0.0 } else { 0.005 }, 14.0), k.rp, k.pelvis).group(62));
    parts.extend(legs_out);
    if l.legs == "overalls" {
        let p = shell_torso(mat::LEGS, 0.015).cut(Cut::Plane(k.rc.y, ch(v3(0.0, 0.060, 0.0)).dot(k.rc.y)));
        let p = p.cut(Cut::Plane(-k.rc.x, -(k.chest.dot(k.rc.x) - 0.03 * s))).slab(k.chest, k.rc.z, -0.128 * s, 0.128 * s);
        parts.push(p.bump(Bump::Folds(0.004, 10.0), k.rc, k.chest).group(62));
        for sd in [1.0f32, -1.0] {
            let p = shell_torso(mat::LEGS, 0.0155).slab(ch(v3(0.0, 0.0, 0.092 * sd)), k.rc.z, -0.022 * s, 0.022 * s);
            parts.push(p.cut(Cut::Plane(-k.rp.y, -waist_line.dot(k.rp.y))).group(42));
            parts.push(Part::new(mat::METAL).add(Prim::new(ell(0.014, 0.018, 0.018), k.rc, ch(v3(0.135 * cw + 0.016 + b.belly * 0.015, 0.048, 0.092 * sd)), 0.0)).group(71));
        }
    }
    if l.has("belt") {
        parts.push(Part::new(mat::BELT).shell(&torso, (loose.max(0.009) + 0.007) * s).slab(waist_line, k.rp.y, -0.021 * s, 0.019 * s).group(72));
        let bx = 0.112 * ww + loose + 0.012 + if b.belly > 0.0 { 0.035 * b.belly } else { 0.0 };
        parts.push(Part::new(mat::METAL).add(Prim::new(Shape::Box(v3(0.016, 0.026, 0.034) * s, 0.008 * s), k.rp, waist_line + k.rp.x * (bx * s), 0.0)).group(73));
    }
    if l.has("satchel") {
        let c = pe(v3(-0.06, -0.06, 0.185 * hw));
        parts.push(Part::new(mat::LEATHER).add(Prim::new(Shape::Box(v3(0.105, 0.080, 0.038) * s, 0.020 * s), k.rp, c, 0.0)).group(74));
        parts.push(Part::new(mat::ACCENT).add(Prim::new(Shape::Box(v3(0.108, 0.040, 0.043) * s, 0.018 * s), k.rp, c + k.rp.y * (0.038 * s), 0.0)).group(75));
        let ax = (k.rc.z * 0.62 + k.rc.y * -0.78).norm();
        parts.push(shell_torso(mat::LEATHER, 0.0145).slab(ch(v3(0.0, 0.02, 0.0)), ax, -0.017 * s, 0.017 * s).group(76));
    }
    if l.has("chain") {
        let nc = k.neck + k.rc.apply(v3(0.030, -0.030, 0.0) * s);
        parts.push(Part::new(mat::METAL).add(Prim::new(Shape::Torus(0.094 * s, 0.0095 * s), k.rc.mul(&M3::rot_z(-0.75)), nc, 0.0)).bump(Bump::Ribs(0.004, 180.0), k.rc, nc).group(77));
    }
    if l.has("tank") {
        for sd in [1.0f32, -1.0] {
            parts.push(Part::new(mat::METAL).add(Prim::bone(ch(v3(-0.175, -0.13, 0.055 * sd)), ch(v3(-0.165, 0.12, 0.055 * sd)), 0.052 * s, 0.052 * s, 0.0)).group(78));
        }
        parts.push(Part::new(mat::ACCENT).add(Prim::new(Shape::Box(v3(0.055, 0.018, 0.115) * s, 0.01 * s), k.rc, ch(v3(-0.17, 0.02, 0.0)), 0.0)).group(79));
    }
    if l.has("scarf") {
        let nc = k.neck + k.rc.apply(v3(-0.004, 0.018, 0.0) * s);
        let t = Prim::new(Shape::Torus(0.078 * s, 0.030 * s), k.rc.mul(&M3::rot_z(-0.25)), nc, 0.0);
        let t2 = Prim::new(Shape::Torus(0.080 * s, 0.024 * s), k.rc.mul(&M3::rot_z(-0.45)), nc - k.rc.y * (0.030 * s), 0.01 * s);
        parts.push(Part::new(mat::ACCENT).add(t).add(t2).bump(Bump::Folds(0.006, 20.0), k.rc, nc).group(80));
    }

    head(l, k, &mut parts);

    // ---- hanging things ---------------------------------------------------
    let mut coat: Vec<&Vec<V3>> = vec![];
    for (spec, pts) in chain {
        match spec.kind {
            ChainKind::Coat => coat.push(pts),
            kind => {
                let m = match kind {
                    ChainKind::Cloth => mat::ACCENT,
                    _ => mat::HAIR,
                };
                let mut p = Part::new(m);
                let n = pts.len() - 1;
                for i in 0..n {
                    let t = i as f32 / n as f32;
                    let u = (i + 1) as f32 / n as f32;
                    let r = |t: f32| match kind {
                        ChainKind::Hair => (0.036 * (1.0 - t).powf(0.6) + 0.006 + 0.020 * (t * 3.1).sin().max(0.0)) * s,
                        ChainKind::Braid => 0.029 * (1.0 - 0.45 * t) * s,
                        _ => (0.017 + 0.012 * t) * s,
                    };
                    if kind == ChainKind::Braid {
                        let d = (pts[i + 1] - pts[i]).norm();
                        p.prims.push(Prim::new(Shape::Ellipsoid(v3(r(t), spec.len * 0.62 * s, r(t))), M3::along(d, v3(1.0, 0.0, 0.0)), pts[i].lerp(pts[i + 1], 0.5), 0.005 * s));
                    } else {
                        p.prims.push(Prim::bone(pts[i], pts[i + 1], r(t), r(u), 0.02 * s));
                    }
                }
                if kind == ChainKind::Hair {
                    p = p.bump(Bump::Hair(0.016, 90.0), k.rh, k.head);
                }
                parts.push(p.group(81));
                if kind != ChainKind::Cloth {
                    parts.push(Part::new(mat::ACCENT).add(Prim::new(Shape::Torus(0.024 * s, 0.013 * s), M3::along(pts[1] - pts[0], v3(1.0, 0.0, 0.0)), pts[0].lerp(pts[1], 0.35), 0.0)).group(82));
                    if kind == ChainKind::Braid {
                        parts.push(Part::new(mat::ACCENT).add(Prim::new(ell(0.022, 0.020, 0.022), M3::ID, pts[n], 0.0)).group(82));
                    }
                }
            }
        }
    }
    if !coat.is_empty() {
        let mut p = Part::new(mat::OVER);
        for pts in &coat {
            for i in 0..pts.len() - 1 {
                let r = 0.040 + 0.007 * i as f32;
                let f = M3::along(pts[i + 1] - pts[i], k.rp.x);
                let c = pts[i].lerp(pts[i + 1], 0.5);
                let h = (pts[i + 1] - pts[i]).len() * 0.62;
                p.prims.push(Prim::new(Shape::Ellipsoid(v3(0.026 * s, h, (r + 0.022) * s)), f, c, 0.05 * s));
            }
        }
        parts.push(p.bump(Bump::Folds(0.008, 10.0), k.rp, k.pelvis).group(44));
    }
    parts
}

fn head(l: &Look, k: &Skel, parts: &mut Vec<Part>) {
    let b = &l.build;
    let s = k.s * b.head * HEAD;
    let h = |v: V3| k.head + k.rh.apply(v * s);
    let ell = |x: f32, y: f32, z: f32| Shape::Ellipsoid(v3(x * s, y * s, z * s));
    let rh = &k.rh;
    let (mouth, shut, brow) = (k.face.x, k.face.y, k.face.z);
    let j = b.jaw;
    let fem = b.bust > 0.0;
    let mut p = Part::new(mat::SKIN).group(1);
    let jaw_drop = 0.020 * mouth;
    p = p
        .add(Prim::new(ell(0.090, 0.096, 0.080), *rh, h(v3(-0.010, 0.032, 0.0)), 0.0))
        .add(Prim::new(ell(0.066, 0.062, 0.064 * (0.6 + 0.4 * j)), *rh, h(v3(0.022, -0.045, 0.0)), 0.045 * s))
        .add(Prim::new(Shape::Box(v3(0.052, 0.024, 0.042 * j) * s, 0.018 * s), rh.mul(&M3::rot_z(0.22)), h(v3(0.018, -0.082 - jaw_drop, 0.0)), 0.035 * s))
        .add(Prim::new(ell(0.022 * j, 0.021, 0.024 * j), *rh, h(v3(0.070, -0.096 - jaw_drop, 0.0)), 0.022 * s));
    for sd in [1.0f32, -1.0] {
        p = p
            .add(Prim::new(ell(0.026, 0.022, 0.024), *rh, h(v3(0.060, -0.020, 0.044 * sd)), 0.025 * s))
            .add(Prim::new(ell(0.018, 0.030, 0.012), rh.mul(&M3::rot_z(0.2)), h(v3(-0.018, -0.004, 0.081 * sd)), 0.006 * s));
    }
    // Brow ridge and nose carry most of the likeness at sprite size.
    if !fem {
        p = p.add(Prim::bone(h(v3(0.080, 0.024, -0.040)), h(v3(0.080, 0.024, 0.040)), 0.0145 * s, 0.0145 * s, 0.012 * s));
    }
    let n = b.nose;
    p = p
        .add(Prim::bone(h(v3(0.084, 0.014, 0.0)), h(v3(0.106 + 0.006 * n, -0.024, 0.0)), 0.009 * s, 0.0145 * s * n, 0.010 * s))
        .add(Prim::new(ell(0.013, 0.008, 0.021), *rh, h(v3(0.087, -0.060, 0.0)), 0.008 * s));
    // Face paint: whites, pupils, brows, mouth.
    for sd in [1.0f32, -1.0] {
        if shut < 0.5 {
            let eh = if fem { 0.0135 } else { 0.0105 };
            p = p.decal(Prim::new(ell(0.040, eh, 0.0190), *rh, h(v3(0.082, 0.0025, 0.036 * sd)), 0.0), mat::EYE);
            p = p.decal(Prim::new(ell(0.050, eh, 0.0088), *rh, h(v3(0.090, 0.0025, 0.0315 * sd + 0.001)), 0.0), mat::PUPIL);
            if fem {
                p = p.decal(Prim::new(ell(0.045, 0.0045, 0.0230), rh.mul(&M3::rot_x(-0.15 * sd)), h(v3(0.080, 0.0145, 0.038 * sd)), 0.0), mat::PUPIL);
            }
        } else {
            p = p.decal(Prim::new(ell(0.040, 0.0045, 0.0210), rh.mul(&M3::rot_x(0.25 * sd)), h(v3(0.082, 0.001, 0.036 * sd)), 0.0), mat::PUPIL);
        }
        let tilt = (0.16 + 0.42 * brow) * sd;
        let by = if fem { 0.031 } else { 0.0255 };
        p = p.decal(Prim::new(ell(0.040, if fem { 0.0055 } else { 0.0090 }, 0.0270), rh.mul(&M3::rot_x(-tilt)), h(v3(0.084, by - 0.004 * brow, 0.037 * sd)), 0.0), if l.hair == "bald" || l.has("bigbeard") { mat::BEARD } else { mat::HAIR });
    }
    if mouth > 0.25 {
        p = p.decal(Prim::new(ell(0.040, 0.007 + 0.014 * mouth, 0.026), *rh, h(v3(0.082, -0.060 - 0.008 * mouth, 0.0)), 0.0), mat::PUPIL);
        p = p.decal(Prim::new(ell(0.050, 0.0055, 0.022), *rh, h(v3(0.082, -0.0535, 0.0)), 0.0), mat::EYE);
    } else {
        p = p.decal(Prim::new(ell(0.040, if fem { 0.0085 } else { 0.0045 }, if fem { 0.020 } else { 0.026 }), *rh, h(v3(0.084, -0.0595, 0.0)), 0.0), mat::LIP);
    }
    if l.has("scar") {
        p = p.decal(Prim::new(ell(0.05, 0.040, 0.0055), rh.mul(&M3::rot_x(0.35)), h(v3(0.075, -0.004, 0.046)), 0.0), mat::LIP);
    }
    if l.has("warpaint") {
        p = p.decal(Prim::new(Shape::Box(v3(0.08, 0.0125, 0.09) * s, 0.0), *rh, h(v3(0.075, 0.0025, 0.0)), 0.0), mat::ACCENT);
        for sd in [1.0f32, -1.0] {
            p.decals.push(Decal { vol: Prim::new(ell(0.050, 0.0095, 0.0170), *rh, h(v3(0.090, 0.0025, 0.036 * sd)), 0.0), mat: mat::EYE });
            p.decals.push(Decal { vol: Prim::new(ell(0.050, 0.0095, 0.0085), *rh, h(v3(0.090, 0.0025, 0.0325 * sd)), 0.0), mat: mat::PUPIL });
        }
    }
    parts.push(p);

    // ---- hair --------------------------------------------------------------
    let cap = Prim::new(ell(0.101, 0.103, 0.090), *rh, h(v3(-0.016, 0.038, 0.0)), 0.0);
    // Hairline: keep what is above and behind the brow.
    let line = |p: Part, fx: f32, fy: f32| {
        let n = (rh.x * 0.80 - rh.y * 0.60).norm();
        p.cut(Cut::Plane(n, h(v3(fx, fy, 0.0)).dot(n)))
    };
    let strands = |p: Part, a: f32| p.bump(Bump::Hair(a * 2.8, 75.0), *rh, k.head);
    let covered = matches!(l.hat.as_str(), "beanie" | "captain" | "hood" | "souwester" | "helmet" | "cap");
    let hp = Part::new(mat::HAIR).group(90);
    match l.hair.as_str() {
        "bald" => {}
        "flattop" => {
            let mut q = line(hp.add(cap), 0.066, 0.055);
            q = q.add(Prim::new(Shape::Box(v3(0.088, 0.045, 0.074) * s, 0.018 * s), rh.mul(&M3::rot_z(0.10)), h(v3(-0.012, 0.118, 0.0)), 0.02 * s));
            parts.push(strands(q, 0.004));
        }
        "slick" | "ponytail" | "braid" | "undercut" => {
            let mut q = line(hp.add(cap), 0.074, 0.062);
            q = q.add(Prim::new(ell(0.085, 0.042, 0.060), rh.mul(&M3::rot_z(-0.25)), h(v3(-0.030, 0.108, 0.0)), 0.03 * s));
            if l.hair == "ponytail" || l.hair == "braid" {
                // Fringe swept to the near side.
                q = q.add(Prim::bone(h(v3(0.062, 0.098, -0.02)), h(v3(0.080, 0.030, 0.070)), 0.028 * s, 0.010 * s, 0.02 * s));
                q = q.add(Prim::bone(h(v3(0.030, 0.075, 0.074)), h(v3(0.040, -0.035, 0.084)), 0.018 * s, 0.007 * s, 0.02 * s));
            }
            parts.push(strands(q, 0.007));
        }
        "mohawk" => {
            let mut q = hp;
            for i in 0..6 {
                let a = 0.75 - i as f32 * 0.42;
                let d = v3(a.sin(), a.cos(), 0.0);
                q = q.add(Prim::bone(h(v3(-0.012, 0.032, 0.0) + d * 0.082), h(v3(-0.012, 0.032, 0.0) + d * (0.170 - 0.010 * i as f32) + v3(-0.030, 0.0, 0.0)), 0.026 * s, 0.009 * s, 0.018 * s));
            }
            parts.push(strands(q, 0.006));
        }
        "bob" | "long" => {
            let mut q = line(hp.add(cap), 0.074, 0.050);
            q = q.add(Prim::new(ell(0.074, 0.100, 0.094), *rh, h(v3(-0.042, -0.030, 0.0)), 0.03 * s));
            q = q.add(Prim::bone(h(v3(0.050, 0.092, 0.03)), h(v3(0.050, -0.055, 0.084)), 0.030 * s, 0.012 * s, 0.02 * s));
            q = q.cut(Cut::Outside(Prim::new(ell(0.062, 0.095, 0.070), *rh, h(v3(0.088, -0.040, 0.0)), 0.0)));
            parts.push(strands(q, 0.007));
        }
        "curly" => {
            let mut q = line(hp.add(cap), 0.070, 0.048);
            let mut r = Rng::new(11);
            for _ in 0..26 {
                let d = v3(r.range(-1.0, 0.75), r.range(-0.25, 1.0), r.range(-1.0, 1.0)).norm();
                if d.x > 0.35 && d.y < 0.45 {
                    continue;
                }
                q = q.add(Prim::new(ell(0.034, 0.034, 0.034), *rh, h(v3(-0.016, 0.040, 0.0) + d.mul_el(v3(0.100, 0.104, 0.090))), 0.008 * s));
            }
            parts.push(q);
        }
        _ => {
            let mut q = line(hp.add(cap), 0.070, 0.054);
            if !covered {
                let mut r = Rng::new(5);
                for i in 0..13 {
                    let a = 0.95 - i as f32 * 0.16;
                    let z = if i % 2 == 0 { 0.030 } else { -0.026 } + r.range(-0.012, 0.012);
                    let d = v3(a.sin(), a.cos(), z * 5.0).norm();
                    q = q.add(Prim::bone(h(v3(-0.014, 0.034, z) + d * 0.080), h(v3(-0.014, 0.034, z) + d * 0.122 + v3(0.026, 0.004, 0.0)), 0.026 * s, 0.007 * s, 0.014 * s));
                }
            }
            parts.push(strands(q, 0.006));
        }
    }

    // ---- facial hair and eyewear ---------------------------------------------
    let beard = |grow: f32| {
        let chin = [
            Prim::new(ell(0.066, 0.056, 0.063), *rh, h(v3(0.022, -0.055 - jaw_drop, 0.0)), 0.0),
            Prim::new(Shape::Box(v3(0.054, 0.026, 0.046) * s, 0.018 * s), rh.mul(&M3::rot_z(0.22)), h(v3(0.018, -0.084 - jaw_drop, 0.0)), 0.03 * s),
            Prim::new(ell(0.026, 0.024, 0.030), *rh, h(v3(0.070, -0.096 - jaw_drop, 0.0)), 0.02 * s),
        ];
        let q = Part::new(mat::BEARD).shell(&chin, grow * s).group(91);
        let q = q.cut(Cut::Outside(Prim::new(ell(0.060, 0.030, 0.052), *rh, h(v3(0.090, -0.026, 0.0)), 0.0)));
        let q = q.cut(Cut::Outside(Prim::new(ell(0.030, 0.009 + 0.012 * mouth, 0.024), *rh, h(v3(0.098, -0.062 - 0.006 * mouth, 0.0)), 0.0)));
        q.cut(Cut::Plane(rh.y, h(v3(0.0, -0.010, 0.0)).dot(rh.y)))
    };
    if l.has("beard") || l.has("stubble") {
        let mut q = beard(if l.has("stubble") { 0.003 } else { 0.010 });
        if l.has("beard") {
            q = q.bump(Bump::Hair(0.014, 90.0), *rh, k.head);
        } else {
            q.line_group = 1;
        }
        parts.push(q);
    }
    if l.has("bigbeard") {
        let mut q = beard(0.018);
        q = q.add(Prim::bone(h(v3(0.050, -0.090, 0.0)), h(v3(0.066, -0.205, 0.0)), 0.062 * s, 0.022 * s, 0.04 * s));
        parts.push(q.bump(Bump::Hair(0.025, 70.0), *rh, k.head));
    }
    if l.has("moustache") || l.has("bigbeard") {
        let mut q = Part::new(mat::BEARD).group(92);
        for sd in [1.0f32, -1.0] {
            q = q.add(Prim::bone(h(v3(0.100, -0.047, 0.004 * sd)), h(v3(0.072, -0.072, 0.052 * sd)), 0.0145 * s, 0.007 * s, 0.008 * s));
        }
        parts.push(q);
    }
    if l.has("shades") {
        let mut q = Part::new(mat::INK).group(93);
        for sd in [1.0f32, -1.0] {
            q = q.add(Prim::new(Shape::Box(v3(0.012, 0.017, 0.027) * s, 0.008 * s), rh.mul(&M3::rot_y(-0.35 * sd)), h(v3(0.091, 0.002, 0.036 * sd)), 0.004 * s));
            q = q.add(Prim::bone(h(v3(0.078, 0.006, 0.062 * sd)), h(v3(-0.010, 0.008, 0.084 * sd)), 0.006 * s, 0.006 * s, 0.002 * s));
        }
        parts.push(q);
    }
    if l.has("goggles") {
        let up = if l.has("mask") || l.has("gasmask") { 0.004 } else { 0.066 };
        let band = Prim::new(ell(0.106, 0.103, 0.089), *rh, h(v3(-0.015, 0.036, 0.0)), 0.0);
        let ax = (rh.y - rh.x * if up > 0.05 { 0.22 } else { 0.0 }).norm();
        parts.push(Part::new(mat::LEATHER).shell(&[band], 0.009 * s).slab(h(v3(0.0, up - 0.002, 0.0)), ax, -0.013 * s, 0.013 * s).group(94));
        for sd in [1.0f32, -1.0] {
            let c = h(v3(0.088 - up * 0.22, up + 0.004, 0.036 * sd));
            let f = rh.mul(&M3::rot_y(-0.40 * sd)).mul(&M3::rot_z(-1.5708 + up * 3.0));
            parts.push(Part::new(mat::METAL).add(Prim::new(Shape::Cyl(0.015 * s, 0.030 * s, 0.005 * s), f, c, 0.0)).group(95));
            parts.push(Part::new(mat::GLOW).add(Prim::new(ell(0.022, 0.018, 0.022), f, c + f.y * (0.006 * s), 0.0)).group(96));
        }
    }
    if l.has("eyepatch") {
        parts.push(Part::new(mat::INK).add(Prim::new(ell(0.016, 0.022, 0.024), *rh, h(v3(0.084, 0.0, 0.040)), 0.0)).group(93));
        let band = Prim::new(ell(0.103, 0.102, 0.086), *rh, h(v3(-0.012, 0.032, 0.0)), 0.0);
        let ax = (rh.y * 0.9 - rh.z * 0.30 - rh.x * 0.05).norm();
        parts.push(Part::new(mat::INK).shell(&[band], 0.004 * s).slab(h(v3(0.080, 0.012, 0.034)), ax, -0.006 * s, 0.006 * s).group(93));
    }
    if l.has("mask") {
        let jawp = [
            Prim::new(ell(0.070, 0.066, 0.066), *rh, h(v3(0.024, -0.048, 0.0)), 0.0),
            Prim::new(ell(0.036, 0.036, 0.040), *rh, h(v3(0.076, -0.052, 0.0)), 0.03 * s),
            Prim::new(ell(0.050, 0.040, 0.054), *rh, h(v3(0.020, -0.092, 0.0)), 0.03 * s),
        ];
        let q = Part::new(mat::ACCENT).shell(&jawp, 0.010 * s).cut(Cut::Plane(rh.y, h(v3(0.0, -0.018, 0.0)).dot(rh.y)));
        parts.push(q.bump(Bump::Folds(0.004, 26.0), *rh, k.head).group(97));
    }
    if l.has("gasmask") {
        // One rubber shell over the whole face, two lit lenses, one filter can.
        let q = Part::new(mat::LEATHER)
            .add(Prim::new(ell(0.094, 0.090, 0.082), *rh, h(v3(0.016, 0.004, 0.0)), 0.0))
            .add(Prim::new(ell(0.060, 0.062, 0.062), *rh, h(v3(0.044, -0.058, 0.0)), 0.03 * s))
            .cut(Cut::Plane(-rh.x, -h(v3(0.004, 0.0, 0.0)).dot(rh.x)));
        parts.push(q.group(97));
        for sd in [1.0f32, -1.0] {
            let f = rh.mul(&M3::rot_y(-0.55 * sd)).mul(&M3::rot_z(-1.5708));
            let c = h(v3(0.092, 0.010, 0.040 * sd));
            parts.push(Part::new(mat::METAL).add(Prim::new(Shape::Cyl(0.010 * s, 0.031 * s, 0.004 * s), f, c, 0.0)).group(95));
            parts.push(Part::new(mat::GLOW).add(Prim::new(ell(0.023, 0.015, 0.023), f, c + f.y * (0.006 * s), 0.0)).group(96));
        }
        let c = h(v3(0.120, -0.062, 0.018));
        let f = rh.mul(&M3::rot_y(-0.2)).mul(&M3::rot_z(-1.25));
        parts.push(Part::new(mat::METAL).add(Prim::new(Shape::Cyl(0.030 * s, 0.032 * s, 0.006 * s), f, c, 0.0)).group(98));
        parts.push(Part::new(mat::INK).add(Prim::new(Shape::Cyl(0.006 * s, 0.023 * s, 0.003 * s), f, c + f.y * (0.030 * s), 0.0)).group(99));
    }

    // ---- hats --------------------------------------------------------------
    match l.hat.as_str() {
        "beanie" => {
            let dome = Prim::new(ell(0.110, 0.108, 0.093), *rh, h(v3(-0.018, 0.042, 0.0)), 0.0);
            let ax = (rh.y - rh.x * -0.20).norm();
            let c = h(v3(0.0, 0.050, 0.0));
            let top = Prim::new(ell(0.050, 0.045, 0.048), *rh, h(v3(-0.060, 0.132, 0.0)), 0.05 * s);
            parts.push(Part::new(mat::HAT).shell(&[dome], 0.006 * s).add(top).cut(Cut::Plane(-ax, -c.dot(ax))).bump(Bump::Ribs(0.003, 190.0), rh.mul(&M3::rot_x(1.57)), k.head).group(100));
            parts.push(Part::new(mat::HAT).shell(&[dome], 0.015 * s).slab(c, ax, -0.018 * s, 0.020 * s).bump(Bump::Ribs(0.003, 190.0), rh.mul(&M3::rot_x(1.57)), k.head).group(101));
        }
        "cap" => {
            let dome = Prim::new(ell(0.112, 0.106, 0.094), *rh, h(v3(-0.018, 0.040, 0.0)), 0.0);
            let c = h(v3(0.0, 0.052, 0.0));
            parts.push(Part::new(mat::HAT).shell(&[dome], 0.004 * s).cut(Cut::Plane(-rh.y, -c.dot(rh.y))).group(100));
            parts.push(Part::new(mat::ACCENT).add(Prim::new(ell(0.078, 0.011, 0.074), rh.mul(&M3::rot_z(-0.16)), h(v3(0.110, 0.058, 0.0)), 0.0)).group(101));
        }
        "bandana" => {
            let dome = Prim::new(ell(0.101, 0.103, 0.090), *rh, h(v3(-0.016, 0.038, 0.0)), 0.0);
            let ax = (rh.y - rh.x * 0.10).norm();
            parts.push(Part::new(mat::ACCENT).shell(&[dome], 0.007 * s).slab(h(v3(0.0, 0.054, 0.0)), ax, -0.016 * s, 0.018 * s).bump(Bump::Folds(0.003, 24.0), *rh, k.head).group(100));
            parts.push(Part::new(mat::ACCENT).add(Prim::new(ell(0.020, 0.022, 0.020), *rh, h(v3(-0.126, 0.036, 0.0)), 0.0)).group(101));
        }
        "captain" => {
            let c = h(v3(-0.014, 0.078, 0.0));
            let tilt = rh.mul(&M3::rot_z(0.10));
            parts.push(Part::new(mat::HAT).add(Prim::new(ell(0.142, 0.036, 0.128), tilt, h(v3(-0.010, 0.128, 0.0)), 0.0)).add(Prim::new(Shape::Cyl(0.030 * s, 0.100 * s, 0.012 * s), tilt, c, 0.03 * s)).group(100));
            parts.push(Part::new(mat::INK).add(Prim::new(Shape::Cyl(0.017 * s, 0.107 * s, 0.006 * s), tilt, h(v3(-0.013, 0.066, 0.0)), 0.0)).group(101));
            parts.push(Part::new(mat::INK).add(Prim::new(ell(0.066, 0.010, 0.076), rh.mul(&M3::rot_z(-0.38)), h(v3(0.092, 0.050, 0.0)), 0.0)).group(102));
            parts.push(Part::new(mat::METAL).add(Prim::new(ell(0.012, 0.024, 0.022), tilt, h(v3(0.110, 0.094, 0.0)), 0.0)).group(103));
        }
        "souwester" => {
            let dome = Prim::new(ell(0.116, 0.112, 0.098), *rh, h(v3(-0.016, 0.040, 0.0)), 0.0);
            let c = h(v3(0.0, 0.050, 0.0));
            parts.push(Part::new(mat::HAT).add(dome).cut(Cut::Plane(-rh.y, -c.dot(rh.y))).group(100));
            let brim = Prim::new(ell(0.175, 0.016, 0.140), rh.mul(&M3::rot_z(0.26)), h(v3(-0.045, 0.040, 0.0)), 0.0);
            parts.push(Part::new(mat::HAT).add(brim).cut(Cut::Outside(Prim::new(ell(0.095, 0.2, 0.082), *rh, h(v3(-0.004, -0.05, 0.0)), 0.0))).group(101));
        }
        "hood" => {
            let c = h(v3(-0.018, 0.020, 0.0));
            let q = Part::new(mat::OVER).add(Prim::new(ell(0.124, 0.134, 0.108), *rh, c, 0.0)).add(Prim::new(ell(0.080, 0.070, 0.110), *rh, h(v3(-0.040, -0.110, 0.0)), 0.05 * s));
            let q = q.cut(Cut::Outside(Prim::new(ell(0.085, 0.105, 0.072), *rh, h(v3(0.090, -0.012, 0.0)), 0.0)));
            parts.push(q.bump(Bump::Folds(0.005, 14.0), *rh, k.head).group(100));
        }
        "helmet" => {
            let dome = Prim::new(ell(0.122, 0.118, 0.104), *rh, h(v3(-0.014, 0.040, 0.0)), 0.0);
            let c = h(v3(0.0, 0.036, 0.0));
            parts.push(Part::new(mat::HAT).add(dome).cut(Cut::Plane(-rh.y, -c.dot(rh.y))).group(100));
            parts.push(Part::new(mat::ACCENT).shell(&[dome], 0.005 * s).slab(h(v3(0.0, 0.0, 0.0)), rh.z, -0.016 * s, 0.016 * s).cut(Cut::Plane(-rh.y, -c.dot(rh.y))).group(101));
            parts.push(Part::new(mat::METAL).shell(&[dome], 0.007 * s).slab(c, rh.y, -0.002 * s, 0.016 * s).group(102));
        }
        _ => {}
    }
}
