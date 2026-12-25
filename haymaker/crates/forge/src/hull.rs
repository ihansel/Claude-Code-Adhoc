//! The front end of a ship, seen from where nobody wants to be: head on, as
//! tall as the page, with its name on both sides and its anchors for eyes.

use crate::letter;
use crate::look::mat;
use crate::math::*;
use crate::sdf::*;

/// Metres from the keel to the rail.
pub const TALL: f32 = 4.75;
/// Middles of the two round sides: how far across, and how far back.
const ACROSS: f32 = 5.0;
const BACK: f32 = 3.0;
/// The round of a side at the keel, and what a metre up adds to it: she
/// flares, so the stem comes forward as it goes up.
const KEEL: f32 = 5.83;
const FLARE: f32 = 0.20;

fn round(y: f32) -> f32 {
    KEEL + FLARE * y
}
/// Where the stem is at a height.
fn stem(y: f32) -> f32 {
    (round(y).powi(2) - ACROSS * ACROSS).sqrt() - BACK
}
/// A place on the port side (`s` 1) or the starboard side (-1), `x` metres out
/// from the stem and `y` up.
fn skin(s: f32, x: f32, y: f32, out: f32) -> V3 {
    let r = round(y) + out;
    v3(s * x, y, (r * r - (x + ACROSS).powi(2)).max(0.0).sqrt() - BACK)
}
/// The same, by how far it is in front of the foot of the stem.
fn rail(s: f32, y: f32, z: f32) -> V3 {
    v3(s * ((round(y).powi(2) - (z + BACK).powi(2)).max(0.0).sqrt() - ACROSS), y, z)
}
fn rod(a: V3, b: V3, r1: f32, r2: f32) -> Prim {
    Prim::bone(a, b, r1, r2, 0.0)
}
fn p(m: u8, g: u8) -> Part {
    Part::new(m).group(g)
}

/// It stands on its keel at the origin and looks out along +Z.
pub fn bow(name: &str) -> Vec<Part> {
    let up = v3(0.0, 1.0, 0.0);
    let side = |s: f32| {
        // A cone with round ends, long enough that the ends are out of it.
        let cos = 1.0 / (1.0 + FLARE * FLARE).sqrt();
        let (y0, h) = (-0.4, TALL + 3.0);
        let r = cos * round(y0);
        rod(v3(s * -ACROSS, y0, -BACK), v3(s * -ACROSS, y0 + h, -BACK), r, r + h * FLARE * cos)
    };
    // Each strake is a slice of the same shape in its own colour.
    let slice = |m: u8, g: u8, y0: f32, y1: f32| {
        let block = Prim::new(Shape::Box(v3(2.4, (y1 - y0) * 0.5 + 0.2, 2.4), 0.0), M3::ID, v3(0.0, (y0 + y1) * 0.5, -0.9), 0.0);
        p(m, g).add(block).cut(Cut::Inside(side(1.0))).cut(Cut::Inside(side(-1.0))).slab(v3(0.0, 0.0, 0.0), up, y0, y1).fine(0.075)
    };
    let mut v = vec![
        slice(mat::TOP, 1, -0.10, 1.02),
        slice(mat::EYE, 2, 1.02, 1.13),
        slice(mat::OVER, 3, 1.13, 4.12).bump(Bump::Slat(0.27, 0.35), M3::ID, V3::ZERO),
        slice(mat::EYE, 4, 4.12, 4.26),
        slice(mat::OVER, 5, 4.26, TALL),
    ];
    // The stem: a bar of iron, bright where it has been used.
    let mut bar = p(mat::METAL, 6);
    for i in 0..9 {
        let at = |i: i32| { let y = TALL * 1.02 * i as f32 / 9.0; v3(0.0, y, stem(y) - 0.03) };
        bar.prims.push(rod(at(i), at(i + 1), 0.085, 0.085));
    }
    v.push(bar);
    for s in [1.0f32, -1.0] {
        let mut top = p(mat::WOOD, 7);
        for i in 0..8 {
            let z = |i: i32| stem(TALL) - 0.02 - 0.42 * i as f32;
            top.prims.push(rod(rail(s, TALL, z(i)), rail(s, TALL, z(i + 1)), 0.080, 0.080));
        }
        v.push(top);
        // Her eyes: an anchor either side, in a hole that weeps.
        let (x, y) = (0.56, 1.80);
        let q = |dx: f32, dy: f32, out: f32| skin(s, x + dx, y + dy, out);
        v.push(p(mat::INK, 8).add(Prim::new(Shape::Ellipsoid(v3(0.17, 0.20, 0.30)), M3::ID, q(0.0, 0.10, -0.12), 0.0)));
        let mut a = p(mat::METAL, 9);
        a.prims.push(rod(q(0.0, 0.18, 0.05), q(0.0, -0.46, 0.09), 0.050, 0.062));
        a.prims.push(rod(q(-0.13, 0.12, 0.09), q(0.15, 0.12, 0.09), 0.036, 0.036));
        for d in [1.0f32, -1.0] {
            a.prims.push(rod(q(0.0, -0.46, 0.09), q(0.17 * d, -0.34, 0.10), 0.062, 0.050));
            a.prims.push(rod(q(0.17 * d, -0.34, 0.10), q(0.23 * d, -0.10, 0.10), 0.078, 0.016));
        }
        v.push(a);
        let mut rust = p(mat::ACCENT, 10);
        for (dx, l, r) in [(-0.10f32, 0.14f32, 0.022f32), (0.01, 0.17, 0.032), (0.11, 0.12, 0.020)] {
            rust.prims.push(rod(q(dx, -0.48, 0.004), q(dx, -0.48 - l, 0.004), r, r * 0.3));
        }
        v.push(rust);
        // Her name, as wide as the page sees it: from the stem on her port side,
        // to it on the other.
        let (cap, x0, x1) = (0.46, 0.17, 1.14);
        let long = letter::measure(name).max(1.0);
        let mut n = p(mat::EYE, 11);
        for (a, b) in letter::segments(name) {
            let w = |c: [f32; 2]| {
                let t = if s < 0.0 { 1.0 - c[0] / long } else { c[0] / long };
                skin(s, x0 + (x1 - x0) * t, 2.16 + c[1] / 6.0 * cap, 0.012)
            };
            for k in 0..3 {
                let m = |k: i32| { let t = k as f32 / 3.0; w([mix(a[0], b[0], t), mix(a[1], b[1], t)]) };
                n.prims.push(rod(m(k), m(k + 1), 0.040, 0.040));
            }
        }
        v.push(n);
        // Where she has been.
        let mut weed = p(mat::BEARD, 12);
        for (i, x) in [0.10f32, 0.25, 0.44, 0.66, 0.86].into_iter().enumerate() {
            let l = [0.40f32, 0.26, 0.52, 0.30, 0.44][i];
            weed.prims.push(rod(skin(s, x, 1.10, 0.01), skin(s, x + 0.03, 1.10 - l, 0.02), 0.050, 0.014));
        }
        v.push(weed);
    }
    // Lamps at sea are so that others can see you: red to port, green to starboard.
    for (s, m) in [(1.0f32, mat::GLOW), (-1.0, mat::LIP)] {
        let at = lamp(s);
        v.push(p(mat::METAL, 15).add(rod(at - v3(0.0, 0.22, 0.05), at + v3(0.0, 0.17, -0.05), 0.10, 0.10)));
        v.push(p(m, 16).add(Prim::new(Shape::Ellipsoid(v3(0.12, 0.14, 0.12)), M3::ID, at + v3(0.0, 0.0, 0.05), 0.0)));
    }
    v
}
/// Where her two lamps are.
pub fn lamp(s: f32) -> V3 {
    skin(s, 1.30, 3.15, 0.10)
}

/// What is left of a man made of tallow: a pool of it, his hat, and a wick.
pub fn puddle() -> Vec<Part> {
    let e = |x: f32, y: f32, z: f32, a: f32, b: f32, c: f32, k: f32| Prim::new(Shape::Ellipsoid(v3(a, b, c)), M3::ID, v3(x, y, z), k);
    let hat = |g: f32| Prim::new(Shape::Ellipsoid(v3(0.33 + g, 0.13 + g, 0.29 + g)), M3::rot_z(-0.10), v3(0.02, 0.055, 0.0), 0.0);
    let mut pool = p(mat::EYE, 1).fine(0.022).add(e(0.0, 0.0, 0.0, 0.62, 0.045, 0.34, 0.0));
    for (x, z, r) in [(-0.52f32, 0.10f32, 0.24f32), (0.58, 0.06, 0.26), (0.30, 0.24, 0.24), (-0.30, 0.26, 0.20), (0.86, 0.14, 0.12), (-0.80, 0.02, 0.10)] {
        pool.prims.push(e(x, 0.0, z, r, 0.036, r * 0.55, 0.05));
    }
    let mut run = p(mat::EYE, 4).fine(0.014).add(e(-0.03, 0.262, 0.0, 0.085, 0.028, 0.08, 0.0));
    for (a, r) in [(0.4f32, 0.022f32), (1.5, 0.028), (2.4, 0.020), (3.9, 0.024), (5.3, 0.024)] {
        let (s, c) = a.sin_cos();
        run.prims.push(Prim::bone(v3(-0.03 + 0.05 * c, 0.262, 0.05 * s), v3(0.0 + 0.20 * c, 0.175, 0.18 * s), r, r, 0.014));
        run.prims.push(Prim::bone(v3(0.0 + 0.20 * c, 0.175, 0.18 * s), v3(0.02 + 0.34 * c, 0.050, 0.30 * s), r, r * 1.3, 0.014));
    }
    vec![
        pool,
        p(mat::HAT, 2).fine(0.016).add(hat(0.0)).cut(Cut::Plane(v3(0.0, -1.0, 0.0), -0.02)),
        p(mat::HAT, 3).fine(0.016).add(e(-0.02, 0.185, 0.0, 0.150, 0.085, 0.140, 0.0)).add(e(-0.06, 0.225, 0.01, 0.085, 0.05, 0.09, 0.04)),
        run,
        // Still warm.
        p(mat::EYE, 5).add(Prim::bone(v3(-0.03, 0.27, 0.0), v3(-0.028, 0.37, 0.0), 0.042, 0.038, 0.0)),
        p(mat::INK, 6).add(Prim::bone(v3(-0.028, 0.37, 0.0), v3(-0.015, 0.425, 0.0), 0.009, 0.006, 0.0)),
        p(mat::GLOW, 7).add(e(-0.013, 0.432, 0.0, 0.013, 0.013, 0.013, 0.0)),
    ]
}
