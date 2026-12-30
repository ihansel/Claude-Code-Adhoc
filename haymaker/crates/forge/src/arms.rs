//! Blades, hafts and shields: what a fight before gunpowder is fought with.
//!
//! All of them lie along +X with the grip at the origin, like every weapon.
//! Whatever leads a blow is on the -Y side: that is the enemy's side when the
//! thing is held upright.

use crate::look::mat;
use crate::math::*;
use crate::sdf::*;

const X: V3 = v3(1.0, 0.0, 0.0);

fn rod(a: f32, b: f32, r1: f32, r2: f32) -> Prim {
    Prim::bone(v3(a, 0.0, 0.0), v3(b, 0.0, 0.0), r1, r2, 0.0)
}
fn block(c: V3, h: V3, r: f32, turn: f32) -> Prim {
    Prim::new(Shape::Box(h, r), M3::rot_z(turn), c, 0.0)
}
fn ball(c: V3, r: V3) -> Prim {
    Prim::new(Shape::Ellipsoid(r), M3::ID, c, 0.0)
}
/// Leather wound round a grip from `a` to `b`.
fn wound(a: f32, b: f32, r: f32, g: u8) -> Part {
    Part::new(mat::LEATHER).add(rod(a, b, r, r)).bump(Bump::Ribs(0.006, 200.0), M3::along(X, X), V3::ZERO).group(g)
}
/// A straight two-edged blade from `a` to a point at `b`, `w` broad either
/// side of the middle, with the fuller down it that makes it read as steel.
fn blade(a: f32, b: f32, w: f32, g: u8) -> Vec<Part> {
    let (h, t) = ((b - a) * 0.5, 0.0085);
    let mut p = Part::new(mat::METAL).add(Prim::new(Shape::Box(v3(h, w, t), 0.003), M3::ID, v3(a + h, 0.0, 0.0), 0.0));
    for s in [1.0f32, -1.0] {
        // It narrows all the way, and then comes to a point.
        for (dx, dy, x) in [(w * 0.30, 2.0 * h, a), (w * 0.80, w * 3.2, b - w * 3.2)] {
            let n = v3(dx, dy * s, 0.0).norm();
            p = p.cut(Cut::Plane(n, v3(x, w * if x > a { 0.80 } else { 1.0 } * s, 0.0).dot(n)));
        }
    }
    let groove = |z: f32| Part::new(mat::INK).add(Prim::new(Shape::Box(v3(h * 0.56, w * 0.13, 0.002), 0.001), M3::ID, v3(a + h * 0.62, 0.0, z), 0.0)).group(g + 1).cell(0.006);
    vec![p.group(g).cell(0.0075), groove(t), groove(-t)]
}
/// The bar that keeps another man's sword off the knuckles, at `x`.
fn guard(x: f32, w: f32, r: f32, droop: f32) -> Part {
    let tip = |s: f32| v3(x + droop, w * s, 0.0);
    let arm = |s: f32| Prim::bone(v3(x, 0.0, 0.0), tip(s), r, r * 0.82, 0.004);
    Part::new(mat::ACCENT).add(arm(1.0)).add(arm(-1.0)).add(ball(tip(1.0), v3(r, r, r) * 1.35)).add(ball(tip(-1.0), v3(r, r, r) * 1.35)).group(5).cell(0.0075)
}

pub fn sword() -> Vec<Part> {
    let mut v = blade(0.09, 0.84, 0.036, 1);
    v.extend([guard(0.085, 0.125, 0.017, 0.012), wound(-0.075, 0.075, 0.0205, 6), Part::new(mat::ACCENT).add(ball(v3(-0.102, 0.0, 0.0), v3(0.034, 0.036, 0.026))).group(7)]);
    v
}
/// For two hands: as long as whoever swings it is tall to the chin.
pub fn greatsword() -> Vec<Part> {
    let mut v = blade(0.16, 1.36, 0.046, 1);
    // The lugs above the guard, for a hand that wants to be nearer.
    v.push(Part::new(mat::METAL).add(block(v3(0.27, 0.0, 0.0), v3(0.022, 0.072, 0.008), 0.004, 0.0)).group(4).cell(0.0075));
    v.extend([guard(0.145, 0.185, 0.020, 0.030), wound(-0.24, 0.135, 0.0225, 6), Part::new(mat::ACCENT).add(ball(v3(-0.275, 0.0, 0.0), v3(0.042, 0.040, 0.034))).group(7)]);
    v
}
pub fn dagger() -> Vec<Part> {
    let mut v = blade(0.075, 0.40, 0.026, 1);
    v.extend([guard(0.070, 0.060, 0.013, 0.0), wound(-0.060, 0.062, 0.0185, 6), Part::new(mat::ACCENT).add(ball(v3(-0.080, 0.0, 0.0), v3(0.022, 0.030, 0.024))).group(7)]);
    v
}

/// The head of an axe on a haft along X at `x`: `r` from the haft to the edge,
/// which is on the side of `s`.
fn bit(x: f32, r: f32, s: f32, g: u8) -> Part {
    let c = v3(x, r * 0.46 * s, 0.0);
    // A plate, bitten out above and below so that the edge flares.
    let bite = |d: f32| Cut::Outside(Prim::new(Shape::Cyl(0.2, r * 0.74, 0.0), M3::rot_x(1.5708), v3(x + d * r * 1.10, r * 0.26 * s, 0.0), 0.0));
    let edge = Cut::Inside(Prim::new(Shape::Cyl(0.2, r * 1.02, 0.0), M3::rot_x(1.5708), v3(x, 0.0, 0.0), 0.0));
    Part::new(mat::METAL).add(Prim::new(Shape::Box(v3(r * 0.86, r * 0.60, 0.012), 0.004), M3::ID, c, 0.0)).cut(bite(1.0)).cut(bite(-1.0)).cut(edge).group(g).cell(0.0085)
}
pub fn axe() -> Vec<Part> {
    vec![
        Part::new(mat::WOOD).add(rod(-0.24, 0.72, 0.0215, 0.0235)),
        bit(0.60, 0.235, -1.0, 1),
        // The poll behind it, for shields.
        Part::new(mat::METAL).add(block(v3(0.60, 0.048, 0.0), v3(0.036, 0.040, 0.024), 0.006, 0.0)).group(2).cell(0.008),
        Part::new(mat::ACCENT).add(rod(0.52, 0.55, 0.031, 0.031)).add(rod(0.65, 0.68, 0.031, 0.031)).group(3),
        wound(-0.20, 0.06, 0.0265, 6),
    ]
}
pub fn mace() -> Vec<Part> {
    let mut v = vec![Part::new(mat::METAL).add(rod(-0.13, 0.62, 0.0175, 0.0175)), wound(-0.12, 0.09, 0.0245, 6), Part::new(mat::ACCENT).add(ball(v3(-0.15, 0.0, 0.0), v3(0.026, 0.032, 0.032))).group(7)];
    // Seven flanges, so that one of them always shows its edge.
    let mut head = Part::new(mat::METAL).add(rod(0.50, 0.66, 0.036, 0.036)).group(2).cell(0.0085);
    for i in 0..7 {
        let f = M3::rot_x(i as f32 * std::f32::consts::TAU / 7.0);
        let q = |x: f32, r: f32| v3(x, 0.0, 0.0) + f.y * r;
        for (a, b) in [(q(0.485, 0.030), q(0.565, 0.098)), (q(0.565, 0.098), q(0.665, 0.040))] {
            head.prims.push(Prim::bone(a, b, 0.0125, 0.0105, 0.003));
        }
        head.prims.push(Prim::new(Shape::Box(v3(0.060, 0.030, 0.0085), 0.004), f, q(0.570, 0.052), 0.003));
    }
    v.extend([head, Part::new(mat::ACCENT).add(rod(0.66, 0.715, 0.030, 0.006)).group(3).cell(0.008)]);
    v
}
/// A leaf-shaped head from `a` to `b`.
fn leaf(a: f32, b: f32, w: f32) -> Part {
    let n = |x: f32, y: f32| v3(x, y, 0.0).norm();
    let (m, h) = (mix(a, b, 0.34), (b - a) * 0.5);
    let mut p = Part::new(mat::METAL).add(Prim::new(Shape::Box(v3(h, w, 0.012), 0.004), M3::ID, v3(a + h, 0.0, 0.0), 0.0)).group(1).cell(0.0080);
    for s in [1.0f32, -1.0] {
        for q in [n(w, (b - m) * s), n(-w * 0.75, (m - a) * s)] {
            p = p.cut(Cut::Plane(q, v3(m, w * s, 0.0).dot(q)));
        }
    }
    p
}
pub fn spear() -> Vec<Part> {
    vec![
        Part::new(mat::WOOD).add(rod(-0.92, 0.94, 0.0205, 0.0205)),
        leaf(0.98, 1.30, 0.062),
        Part::new(mat::METAL).add(rod(0.90, 1.16, 0.030, 0.012)).group(2).cell(0.008),
        Part::new(mat::METAL).add(rod(-0.92, -1.02, 0.026, 0.008)).group(3),
        // A twist of red cloth, that the blood stops there.
        Part::new(mat::ACCENT).add(rod(0.83, 0.90, 0.040, 0.030)).add(Prim::bone(v3(0.85, -0.02, 0.0), v3(0.73, -0.075, 0.012), 0.020, 0.007, 0.01)).add(Prim::bone(v3(0.85, 0.02, 0.0), v3(0.75, 0.066, -0.010), 0.018, 0.006, 0.01)).group(4).cell(0.0075),
        wound(-0.14, 0.14, 0.0260, 6),
    ]
}
/// A spear with an axe on it.
pub fn halberd() -> Vec<Part> {
    let mut v = spear();
    v.retain(|p| p.line_group != 4);
    // The beak at the back, that takes a man off his horse.
    let beak = Part::new(mat::METAL).add(Prim::bone(v3(0.80, 0.02, 0.0), v3(0.75, 0.185, 0.0), 0.026, 0.004, 0.0)).group(5).cell(0.008);
    v.extend([bit(0.80, 0.225, -1.0, 4), beak, Part::new(mat::ACCENT).add(rod(0.70, 0.73, 0.030, 0.030)).add(rod(0.87, 0.90, 0.030, 0.030)).group(7)]);
    v
}
/// Pitch on a stick, burning. Hold it by the end.
pub fn torch() -> Vec<Part> {
    let up = |x: f32, y: f32, z: f32| v3(x, y, z);
    vec![
        Part::new(mat::WOOD).add(rod(-0.14, 0.40, 0.0180, 0.0255)),
        Part::new(mat::LEATHER).add(rod(0.36, 0.49, 0.042, 0.050)).bump(Bump::Wrap(0.026), M3::along(X, X), V3::ZERO).group(1),
        Part::new(mat::METAL).add(rod(0.345, 0.365, 0.046, 0.046)).group(2),
        Part::new(mat::GLOW)
            .add(ball(up(0.545, 0.0, 0.0), v3(0.085, 0.066, 0.066)))
            .add(Prim::bone(up(0.58, 0.0, 0.0), up(0.80, 0.035, 0.0), 0.052, 0.004, 0.03))
            .add(Prim::bone(up(0.55, 0.035, 0.012), up(0.70, 0.090, 0.0), 0.034, 0.003, 0.02))
            .add(Prim::bone(up(0.55, -0.035, 0.0), up(0.685, -0.062, 0.010), 0.034, 0.003, 0.02))
            .group(3),
    ]
}

/// What is painted on a shield, and how it is cut.
pub struct Shield {
    /// Round, with a boss; otherwise flat across the top and pointed below.
    pub round: bool,
    /// Where its middle is, which way is up on it (X) and out of its face (Y).
    pub at: V3,
    pub turn: M3,
    pub size: f32,
    /// How much of a fight it has seen: 0 none, 1 hacked, 2 nearly through.
    pub worn: usize,
    /// Its field, and what is painted on that.
    pub field: u8,
    pub charge: u8,
}
impl Shield {
    /// Held by a grip at the origin, upright when the grip points up, its face
    /// to the enemy: the way a door is carried.
    pub fn held(round: bool, worn: usize) -> Shield {
        let turn = M3 { x: X, y: v3(0.0, -0.80, 0.60), z: v3(0.0, 0.60, 0.80) };
        Shield { round, at: turn.y * 0.105 + v3(if round { 0.0 } else { -0.03 }, 0.0, 0.0), turn, size: 1.0, worn, field: mat::ACCENT, charge: mat::TOP }
    }
    /// Boards, rim, paint and iron.
    pub fn parts(&self) -> Vec<Part> {
        let (s, f, c) = (self.size, self.turn, self.at);
        let at = |x: f32, n: f32, z: f32| c + f.apply(v3(x, n, z) * s);
        // A disc right through the shield, `r` across: what the outline is cut with.
        let disc = |x: f32, z: f32, r: f32| Prim::new(Shape::Cyl(0.5 * s, r * s, 0.0), f, at(x, 0.0, z), 0.0);
        let bar = |x: f32, z: f32, hx: f32, hz: f32, a: f32| Prim::new(Shape::Box(v3(hx, 0.5, hz) * s, 0.0), f.mul(&M3::rot_y(a)), at(x, 0.0, z), 0.0);
        // The face is a slice off a great flat egg, so that it turns a blow.
        let bowl = |g: f32| {
            let r = v3(0.80, 0.150, if self.round { 0.80 } else { 0.56 });
            let egg = |k: f32| Prim::new(Shape::Ellipsoid((r + v3(k, k, k)) * s), f, at(0.0, -0.128, 0.0), 0.0);
            (egg(g), Cut::Outside(egg(g - 0.030)))
        };
        let cut = |p: Part| if self.round { p.cut(Cut::Inside(disc(0.0, 0.0, 0.335))) } else { p.cut(Cut::Inside(disc(0.10, 0.32, 0.62))).cut(Cut::Inside(disc(0.10, -0.32, 0.62))).cut(Cut::Plane(f.x, at(0.36, 0.0, 0.0).dot(f.x))) };
        // How far out the face is there.
        let r = v3(0.80, 0.150, if self.round { 0.80 } else { 0.56 });
        let on = |x: f32, z: f32| at(x, r.y * (1.0 - (x / r.x).powi(2) - (z / r.z).powi(2)).max(0.0).sqrt() - 0.128, z);
        // Where edges have come down on it. Both sides show the same wounds.
        let bite = |p: Part| {
            let at_: [(f32, f32, f32, f32); 4] = if self.round { [(0.27, 0.22, 0.075, 0.6), (-0.10, 0.34, 0.090, -0.3), (0.33, -0.14, 0.085, -0.5), (-0.30, -0.20, 0.110, 0.5)] } else { [(0.36, 0.15, 0.085, 0.3), (0.05, 0.31, 0.070, -0.4), (0.33, -0.24, 0.120, -0.7), (-0.16, -0.24, 0.080, 0.5)] };
            at_.iter().take([0, 2, 4][self.worn.min(2)]).fold(p, |p, (x, z, r, a)| p.cut(Cut::Outside(bar(*x, *z, r * 0.34, *r, *a))))
        };
        let (out, back) = bowl(0.0);
        let mut face = bite(cut(Part::new(self.field).add(out).cut(back))).cell(0.0110 * s);
        // Painted: quarters on a round one, a chevron on the other.
        if self.round {
            face = face.decal(bar(0.25, 0.25, 0.25, 0.25, 0.0), self.charge).decal(bar(-0.25, -0.25, 0.25, 0.25, 0.0), self.charge);
        } else {
            for z in [1.0f32, -1.0] {
                face = face.decal(bar(-0.055, 0.105 * z, 0.045, 0.185, 0.62 * z), self.charge);
            }
        }
        // The rim is a tube bent round the edge.
        let mut edge: Vec<V3> = if self.round {
            (0..=24).map(|i| (i as f32 * std::f32::consts::TAU / 24.0).sin_cos()).map(|(a, b)| on(a * 0.332, b * 0.332)).collect()
        } else {
            // From the top corner down to the point, on one side and up the other.
            let side = |i: usize, z: f32| {
                let x = mix(0.352, -0.424, i as f32 / 8.0);
                on(x, ((0.62f32.powi(2) - (x - 0.10).powi(2)).sqrt() - 0.32).max(0.0) * z)
            };
            (0..=8).map(|i| side(i, 1.0)).chain((0..8).rev().map(|i| side(i, -1.0))).collect()
        };
        if !self.round {
            edge.extend([on(0.352, 0.0), edge[0]]);
        }
        let rim = edge.windows(2).fold(Part::new(mat::METAL), |p, w| p.add(Prim::bone(w[0], w[1], 0.0165 * s, 0.0165 * s, 0.0)));
        let mut v = vec![face.group(1), bite(rim).group(2).cell(0.0085 * s)];
        if self.round {
            v.push(Part::new(mat::METAL).add(Prim::new(Shape::Ellipsoid(v3(0.088, 0.070, 0.088) * s), f, at(0.0, 0.016, 0.0), 0.0)).group(3).cell(0.0095 * s));
        }
        let nails: Vec<V3> = if self.round { (0..8).map(|i| (i as f32 * 0.7854 + 0.39).sin_cos()).map(|(a, b)| v3(a * 0.285, 0.0, b * 0.285)).collect() } else { [(0.300, 0.0), (0.300, 0.185), (0.300, -0.185), (0.06, 0.245), (0.06, -0.245), (-0.21, 0.165), (-0.21, -0.165)].map(|(x, z)| v3(x, 0.0, z)).to_vec() };
        for q in nails.iter().skip(self.worn * 2) {
            v.push(Part::new(mat::METAL).add(Prim::new(Shape::Ellipsoid(v3(0.0140, 0.0120, 0.0140) * s), f, on(q.x, q.z), 0.0)).group(4).cell(0.0070 * s));
        }
        if self.worn == 2 {
            // Somebody's arrow, that nobody has had the time to pull out.
            let (a, b) = (at(0.12, 0.0, -0.08), at(0.24, 0.42, -0.17));
            v.push(Part::new(mat::WOOD).add(Prim::bone(a, b, 0.0080 * s, 0.0080 * s, 0.0)).group(8).cell(0.0070 * s));
            v.push(Part::new(self.charge).add(Prim::bone(a.lerp(b, 0.80), b, 0.022 * s, 0.014 * s, 0.0)).group(9).cell(0.0070 * s));
        }
        v
    }
}
/// A shield as a thing: with the grip behind it.
pub fn shield(round: bool, worn: usize) -> Vec<Part> {
    let mut v = Shield::held(round, worn).parts();
    v.push(Part::new(mat::LEATHER).add(rod(-0.09, 0.09, 0.022, 0.022)).group(7));
    v
}

/// A coffer with iron on it and a lid like a barrel. Stands on the ground.
pub fn chest() -> Vec<Part> {
    let y = v3(0.0, 1.0, 0.0);
    let lid = Prim::new(Shape::Cyl(0.275, 0.185, 0.012), M3::rot_z(1.5708), v3(0.0, 0.235, 0.0), 0.0);
    let body = Prim::new(Shape::Box(v3(0.275, 0.120, 0.185), 0.012), M3::ID, v3(0.0, 0.120, 0.0), 0.0);
    let mut v = vec![
        Part::new(mat::WOOD).add(body).bump(Bump::Slat(0.08, 0.2), M3::ID, V3::ZERO),
        Part::new(mat::WOOD).add(lid).cut(Cut::Plane(-y, -0.245)).bump(Bump::Slat(0.08, 0.2), M3::ID, V3::ZERO).group(1),
        Part::new(mat::INK).add(Prim { grow: -0.004, ..body }).slab(v3(0.0, 0.2425, 0.0), y, -0.012, 0.004).group(8),
    ];
    for x in [-0.215f32, 0.0, 0.215] {
        v.push(Part::new(mat::METAL).shell(&[body], 0.010).slab(v3(x, 0.0, 0.0), X, -0.024, 0.024).cut(Cut::Plane(y, 0.236)).group(2));
        v.push(Part::new(mat::METAL).shell(&[lid], 0.010).slab(v3(x, 0.0, 0.0), X, -0.024, 0.024).cut(Cut::Plane(-y, -0.249)).group(3));
    }
    v.push(Part::new(mat::ACCENT).add(block(v3(0.0, 0.215, 0.196), v3(0.040, 0.048, 0.014), 0.006, 0.0)).decal(ball(v3(0.0, 0.212, 0.21), v3(0.011, 0.018, 0.03)), mat::INK).group(4).cell(0.0085));
    v
}
/// A joint of meat, bone and all.
pub fn ham() -> Vec<Part> {
    vec![
        Part::new(mat::ACCENT).add(Prim::new(Shape::Ellipsoid(v3(0.150, 0.105, 0.100)), M3::rot_z(0.30), v3(-0.04, 0.115, 0.0), 0.0)).add(Prim::bone(v3(0.03, 0.150, 0.0), v3(0.130, 0.195, 0.0), 0.066, 0.034, 0.04)),
        Part::new(mat::TOP).add(Prim::bone(v3(0.12, 0.190, 0.0), v3(0.215, 0.232, 0.0), 0.0175, 0.0165, 0.0)).add(ball(v3(0.226, 0.250, 0.0), v3(0.022, 0.022, 0.020))).add(ball(v3(0.236, 0.222, 0.0), v3(0.020, 0.020, 0.020))).group(1).cell(0.0075),
    ]
}
