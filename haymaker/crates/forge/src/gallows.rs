//! A wrecker's tools: a gallows of ship's timber to carry over the shoulder,
//! the lamp that hangs from it, and what comes to the lamp.

use crate::look::mat;
use crate::math::*;
use crate::sdf::*;

fn p(m: u8, g: u8) -> Part {
    Part::new(m).group(g)
}
fn ell(x: f32, y: f32, z: f32) -> Shape {
    Shape::Ellipsoid(v3(x, y, z))
}
fn at(s: Shape, x: f32, y: f32, z: f32) -> Prim {
    Prim::new(s, M3::ID, v3(x, y, z), 0.0)
}
fn rod(a: V3, b: V3, r1: f32, r2: f32) -> Prim {
    Prim::bone(a, b, r1, r2, 0.0)
}
/// A squared timber from one place to another, `w` thick each way.
fn beam(a: V3, b: V3, w: f32, d: f32) -> Prim {
    let v = b - a;
    Prim::new(Shape::Box(v3(w, v.len() * 0.5, d), 0.007), M3::along(v, v3(0.0, 0.0, 1.0)), a.lerp(b, 0.5), 0.0)
}
/// Fat that has run off the underside of something and set.
fn fat(q: &mut Part, x: f32, y: f32, z: f32, way: V3, long: f32, r: f32) {
    let a = v3(x, y, z);
    q.prims.push(rod(a, a + way * long, r, r * 0.45));
    q.prims.push(Prim::new(ell(r * 0.8, r * 0.8, r * 0.8), M3::ID, a + way * long, 0.0));
}

/// Where the lamp hangs, from the grip: along the post, and out.
pub const HOOK: [f32; 2] = [1.52, -1.20];
/// The foot of the post, behind the hand, and its head.
const FOOT: f32 = -1.05;
const TOP: f32 = 1.72;

/// The post lies along +X with the grip at the origin, and the arm goes off it
/// to -Y: held upright, it reaches out in front. `burnt` has been a torch.
pub fn gallows(burnt: bool) -> Vec<Part> {
    let wood = |g: u8| p(if burnt { mat::INK } else { mat::WOOD }, g).fine(0.016);
    let grain = |r: M3| (Bump::Hair(0.02, 60.0), r);
    let (arm, w) = (HOOK[0] + 0.045, 0.046);
    let (b, f) = grain(M3::rot_z(1.5708));
    let mut v = vec![
        // The post was a deck beam once: it is not quite straight.
        p(mat::WOOD, 1).add(beam(v3(FOOT, 0.012, 0.0), v3(0.30, -0.006, 0.0), w, w)).bump(b, f, V3::ZERO),
        wood(2).add(beam(v3(0.28, -0.006, 0.0), v3(TOP, 0.020, 0.0), w * 0.98, w * 0.98)).cut(Cut::Plane(v3(0.86, -0.50, 0.0).norm(), 1.478)).bump(b, f, V3::ZERO),
        // The arm, heavier than it need be, and hewn to a point behind.
        wood(3).add(beam(v3(arm - 0.012, 0.27, 0.0), v3(arm + 0.030, -1.35, 0.0), 0.050, 0.043)).cut(Cut::Plane(v3(0.52, 0.85, 0.0).norm(), 0.988)).cut(Cut::Plane(v3(-0.55, -0.83, 0.0).norm(), 0.234)).bump(Bump::Hair(0.02, 60.0), M3::ID, V3::ZERO),
        // And the strut, which is how you know what it is.
        wood(4).add(beam(v3(0.96, 0.0, 0.0), v3(arm, -0.58, 0.0), 0.036, 0.034)).bump(Bump::Hair(0.02, 60.0), M3::rot_z(0.76), V3::ZERO),
        // Iron, where it was mended.
        p(mat::METAL, 5).add(beam(v3(arm - 0.13, 0.008, 0.0), v3(arm + 0.10, 0.012, 0.0), 0.054, 0.054)),
        p(mat::METAL, 6).add(beam(v3(FOOT - 0.02, 0.012, 0.0), v3(FOOT + 0.10, 0.012, 0.0), 0.054, 0.054)),
        // Rope for the hands.
        p(mat::LEATHER, 7).add(rod(v3(-0.17, 0.0, 0.0), v3(0.17, -0.002, 0.0), 0.060, 0.060)).bump(Bump::Wrap(0.026), M3::rot_z(1.5708), V3::ZERO),
        // The hook in the end of the arm.
        p(mat::METAL, 8).add(Prim::new(Shape::Torus(0.036, 0.0105), M3::rot_x(1.5708), v3(HOOK[0] - 0.030, HOOK[1], 0.0), 0.0)),
    ];
    let mut nails = p(mat::METAL, 9);
    for (x, y) in [(arm - 0.09, 0.008), (arm + 0.06, 0.010), (1.03, -0.052), (arm - 0.03, -0.50)] {
        for s in [-1.0f32, 1.0] {
            nails.prims.push(at(ell(0.017, 0.017, 0.012), x, y, s * 0.052));
        }
    }
    v.push(nails);
    if burnt {
        // What the fire has got to: embers along the grain.
        let mut hot = p(mat::GLOW, 12);
        for (i, y) in [0.10f32, -0.24, -0.42, -0.68, -0.86, -1.04].into_iter().enumerate() {
            let s = if i % 2 == 0 { 1.0 } else { -1.0 };
            hot.prims.push(Prim::new(ell(0.012, 0.062 - 0.005 * (i % 3) as f32, 0.010), M3::rot_z(0.12 * s), v3(arm + 0.018 * s, y, 0.043), 0.0));
        }
        for x in [0.62f32, 0.78, 1.02, 1.20] {
            hot.prims.push(at(ell(0.060, 0.011, 0.010), x, 0.012, 0.046));
        }
        v.push(hot);
    } else {
        // Every night he has stood there, a little more of this.
        let mut run = p(mat::EYE, 10);
        let down = v3(-1.0, 0.0, 0.0);
        for (y, l, r) in [(-1.29f32, 0.09f32, 0.016f32), (-1.06, 0.17, 0.019), (-0.80, 0.07, 0.014), (-0.66, 0.12, 0.017), (-0.36, 0.08, 0.015), (0.16, 0.13, 0.017)] {
            fat(&mut run, arm - 0.034, y, 0.026, down, l, r);
            run.prims.push(rod(v3(arm + 0.046, y - 0.02, 0.012), v3(arm - 0.034, y, 0.034), r * 1.3, r));
        }
        v.push(run);
        v.push(p(mat::EYE, 11).fine(0.011).add(Prim::new(ell(0.022, 0.175, 0.046), M3::ID, v3(arm + 0.058, -1.04, 0.0), 0.0)).add(Prim::new(ell(0.018, 0.105, 0.043), M3::ID, v3(arm + 0.052, -0.62, 0.0), 0.012)));
    }
    v
}

/// A ship's riding lamp as big as a bucket, hung by the ring at the origin.
/// Shut, two slits of it are left.
pub fn lamp(open: bool) -> Vec<Part> {
    const R: f32 = 0.196;
    let cyl = |m: u8, g: u8, y: f32, h: f32, r: f32| p(m, g).add(at(Shape::Cyl(h, r, 0.006), 0.0, y, 0.0));
    let mut v = vec![
        p(mat::METAL, 1).add(Prim::new(Shape::Torus(0.036, 0.0095), M3::rot_x(1.5708), v3(0.0, -0.030, 0.0), 0.0)),
        // Roof, chimney, and the pan the oil is in.
        p(mat::OVER, 2).fine(0.0105).add(at(ell(R * 1.22, 0.130, R * 1.22), 0.0, -0.212, 0.0)).cut(Cut::Plane(v3(0.0, -1.0, 0.0), 0.218)),
        cyl(mat::METAL, 3, -0.092, 0.034, 0.060),
        cyl(mat::OVER, 4, -0.226, 0.017, R * 1.26),
        cyl(mat::OVER, 5, -0.612, 0.036, R * 1.16),
        cyl(mat::METAL, 6, -0.660, 0.016, R * 0.84),
    ];
    if open {
        v.push(cyl(mat::GLOW, 7, -0.412, 0.170, R * 0.94));
        let mut bars = p(mat::METAL, 8);
        for i in 0..6 {
            let (s, c) = (0.30 + i as f32 * 1.0472).sin_cos();
            bars.prims.push(rod(v3(c * R * 1.02, -0.24, s * R * 1.02), v3(c * R * 1.02, -0.59, s * R * 1.02), 0.0100, 0.0100));
        }
        v.push(bars);
        // The shutters are folded away behind.
        for s in [-1.0f32, 1.0] {
            v.push(p(mat::OVER, 9).add(Prim::new(Shape::Box(v3(0.080, 0.166, 0.0070), 0.004), M3::rot_y(0.95 * s), v3(s * R * 0.96, -0.412, -R * 0.80), 0.0)));
        }
    } else {
        v.push(cyl(mat::OVER, 7, -0.412, 0.174, R * 1.03));
        // Slats, and the two that never did close.
        for i in 0..5 {
            v.push(p(mat::OVER, 9 + (i % 2) as u8).add(at(Shape::Torus(R * 1.02, 0.0140), 0.0, -0.278 - 0.0665 * i as f32, 0.0)));
        }
        let mut slit = p(mat::GLOW, 12);
        for a in [0.86f32, 2.28, -0.86, -2.28] {
            // Two in front and two behind, drawn down like a pair of eyes.
            for k in 0..4 {
                let f = |t: f32| {
                    let (s, c) = (a + (t - 0.5) * 0.74).sin_cos();
                    let tilt = if c > 0.0 { t - 0.5 } else { 0.5 - t } * if a > 0.0 { 1.0 } else { -1.0 };
                    v3(c * R * 1.055, -0.376 - 0.050 * tilt, s * R * 1.055)
                };
                slit.prims.push(rod(f(k as f32 / 4.0), f((k + 1) as f32 / 4.0), 0.0180, 0.0180));
            }
        }
        v.push(slit);
    }
    let mut run = p(mat::EYE, 13);
    for (a, l) in [(0.5f32, 0.060f32), (1.3, 0.110), (2.2, 0.045), (3.4, 0.080), (4.4, 0.120), (5.5, 0.055)] {
        let (s, c) = a.sin_cos();
        fat(&mut run, c * R * 1.12, -0.636, s * R * 1.12, v3(0.0, -1.0, 0.0), l * 1.2, 0.0155);
    }
    v.push(run);
    v
}

/// A link of the chain it hangs on, a hand long.
pub fn link() -> Vec<Part> {
    let q = |x: f32| [v3(x, -0.012, 0.0), v3(x, -0.078, 0.0)];
    let (l, r) = (q(-0.020), q(0.020));
    vec![p(mat::METAL, 1).all(&[rod(l[0], l[1], 0.0085, 0.0085), rod(r[0], r[1], 0.0085, 0.0085), rod(l[0], v3(0.0, 0.006, 0.0), 0.0085, 0.0085), rod(r[0], v3(0.0, 0.006, 0.0), 0.0085, 0.0085), rod(l[1], v3(0.0, -0.096, 0.0), 0.0085, 0.0085), rod(r[1], v3(0.0, -0.096, 0.0), 0.0085, 0.0085)])]
}
