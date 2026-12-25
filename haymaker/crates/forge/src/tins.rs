//! Tins big enough to have somebody in, the lid that comes off them, a tin that
//! has been left too long, and the knife for all of it.

use crate::look::mat;
use crate::math::*;
use crate::sdf::*;

fn p(m: u8, g: u8) -> Part {
    Part::new(m).group(g).cell(0.012)
}
fn ell(x: f32, y: f32, z: f32) -> Shape {
    Shape::Ellipsoid(v3(x, y, z))
}
fn at(s: Shape, x: f32, y: f32, z: f32) -> Prim {
    Prim::new(s, M3::ID, v3(x, y, z), 0.0)
}
fn slat(w: f32, h: f32, x: f32, y: f32, z: f32, a: f32) -> Prim {
    Prim::new(Shape::Box(v3(w, h, 0.14), 0.0), M3::rot_z(a), v3(x, y, z), 0.0)
}

/// How wide and how tall the big one is.
pub const R: f32 = 0.47;
pub const H: f32 = 1.16;

/// The can itself, open at the top, with rings pressed into it.
fn can() -> Vec<Part> {
    let mut v = vec![p(mat::METAL, 1).add(at(Shape::Cyl(H * 0.5, R, 0.012), 0.0, H * 0.5, 0.0))];
    for y in [0.028, H - 0.028] {
        v.push(p(mat::METAL, 2).add(at(Shape::Torus(R + 0.004, 0.030), 0.0, y, 0.0)));
    }
    v
}
/// The paper round it, with a pale band for the name; and on the front, printed
/// fine, a black oval for the portrait.
fn paper() -> (Vec<Part>, Part) {
    let y = H * 0.5;
    let tube = |g: f32| at(Shape::Cyl(H * 0.5 - 0.09, R + g, 0.004), 0.0, y, 0.0);
    let band = |h: f32, y: f32| p(mat::TOP, 3).add(at(Shape::Cyl(h, R + 0.013, 0.002), 0.0, y, 0.0));
    let round = vec![p(mat::ACCENT, 3).add(tube(0.010)), band(0.085, NAME), band(0.022, 0.125)];
    let front = p(mat::TOP, 3).fine(0.0095).add(tube(0.020)).cut(Cut::Inside(at(ell(0.345, 0.350, 0.60), 0.0, FACE, R))).cut(Cut::Plane(v3(0.0, 0.0, -1.0), -0.20)).decal(at(ell(0.318, 0.324, 0.50), 0.0, FACE, R), mat::INK);
    (round, front)
}
/// How far up the name goes, and the middle of the portrait.
pub const NAME: f32 = H - 0.215;
const FACE: f32 = 0.485;

/// One of the gang: any one. Two crosses and a tongue.
pub fn bigtin() -> Vec<Part> {
    let (round, mut l) = paper();
    l = l.decal(at(ell(0.225, 0.250, 0.30), 0.0, FACE, R), mat::TOP);
    for s in [-1.0f32, 1.0] {
        for a in [0.78f32, -0.78] {
            l = l.decal(slat(0.082, 0.022, s * 0.098, FACE + 0.062, R, a), mat::INK);
        }
    }
    l = l.decal(slat(0.125, 0.018, 0.0, FACE - 0.085, R, 0.0), mat::INK).decal(at(ell(0.052, 0.085, 0.30), 0.045, FACE - 0.148, R), mat::ACCENT);
    let mut v = can();
    v.extend(round);
    v.push(l);
    v
}

/// Hers. The bun, the knives and the spectacles, and nothing else is needed.
pub fn matin() -> Vec<Part> {
    let (round, mut l) = paper();
    let bun = FACE + 0.105;
    for i in 0..5 {
        let a = (i as f32 - 2.0) * 0.50;
        let (s, c) = a.sin_cos();
        l = l.decal(slat(0.017, 0.070, s * 0.150, bun + c * 0.150, R, -a), mat::TOP);
    }
    l = l.decal(at(ell(0.098, 0.088, 0.30), 0.0, bun, R), mat::TOP);
    // Her front, and the collar.
    l = l.decal(at(ell(0.200, 0.140, 0.30), 0.0, FACE - 0.310, R), mat::ACCENT);
    l = l.decal(at(ell(0.158, 0.172, 0.30), 0.0, FACE - 0.088, R), mat::INK).decal(at(ell(0.142, 0.156, 0.30), 0.0, FACE - 0.088, R), mat::TOP);
    for s in [-1.0f32, 1.0] {
        l = l.decal(at(ell(0.074, 0.074, 0.30), s * 0.076, FACE - 0.052, R), mat::INK).decal(slat(0.040, 0.012, s * 0.080, FACE - 0.030, R, s * -0.35), mat::TOP);
    }
    l = l.decal(at(ell(0.017, 0.050, 0.30), 0.0, FACE - 0.130, R), mat::INK).decal(slat(0.056, 0.011, 0.0, FACE - 0.196, R, 0.0), mat::INK);
    let mut v = can();
    v.extend(round);
    v.push(l);
    v
}

/// The lid, middle at the origin, lying flat.
pub fn lid() -> Vec<Part> {
    let mut v = vec![p(mat::METAL, 1).add(at(Shape::Cyl(0.016, R - 0.020, 0.006), 0.0, 0.0, 0.0))];
    for r in [0.18, 0.32] {
        v.push(p(mat::INK, 2).add(at(Shape::Torus(r, 0.014), 0.0, 0.010, 0.0)));
    }
    v.push(p(mat::METAL, 3).add(at(Shape::Torus(R - 0.020, 0.020), 0.0, 0.0, 0.0)));
    v
}

/// Six weeks past its date and round as a drum. It lies on its side with its
/// axis along Z, and the end of it has the bones of a fish on.
pub fn blown() -> Vec<Part> {
    let along = M3::rot_x(1.5708);
    let turn = |s: Shape, z: f32| Prim::new(s, along, v3(0.0, 0.0, z), 0.0);
    let mut v = vec![
        p(mat::METAL, 1).add(turn(Shape::Cyl(0.17, 0.235, 0.012), 0.0)).add(Prim { k: 0.03, ..at(ell(0.215, 0.215, 0.285), 0.0, 0.0, 0.0) }),
        p(mat::ACCENT, 2).add(turn(Shape::Cyl(0.112, 0.246, 0.006), 0.0)).decal(at(Shape::Box(v3(0.06, 1.0, 1.0), 0.0), 0.0, 0.0, 0.0), mat::TOP),
    ];
    for z in [-0.160, 0.160] {
        v.push(p(mat::METAL, 3).add(turn(Shape::Torus(0.236, 0.020), z)));
    }
    // The bones: drawn in ink on the swollen end, which is painted for it.
    let z = 0.25;
    let mut end = p(mat::TOP, 4).fine(0.0085).shell(&[at(ell(0.215, 0.215, 0.285), 0.0, 0.0, 0.0)], 0.012).cut(Cut::Plane(v3(0.0, 0.0, -1.0), -0.150));
    end = end.decal(slat(0.115, 0.011, -0.020, 0.0, z, 0.0), mat::INK).decal(at(ell(0.052, 0.062, 0.30), 0.112, 0.0, z), mat::INK).decal(at(ell(0.017, 0.017, 0.30), 0.122, 0.014, z), mat::TOP);
    for (x, h) in [(0.030, 0.078), (-0.026, 0.066), (-0.080, 0.046)] {
        end = end.decal(slat(0.0095, h, x, 0.0, z, 0.20), mat::INK);
    }
    for a in [0.8f32, -0.8] {
        end = end.decal(slat(0.046, 0.013, -0.158, a.signum() * 0.030, z, -a), mat::INK);
    }
    v.push(end);
    v
}

/// The long one. One cut of the grinder made it, and forty years at the block.
/// White, so that it reads across a room, with the steel only at the back of it.
pub fn filleter() -> Vec<Part> {
    let blade = Prim::new(Shape::Box(v3(0.270, 0.060, 0.012), 0.0), M3::ID, v3(0.340, 0.010, 0.0), 0.0);
    vec![
        p(mat::TOP, 1).fine(0.0065).add(blade).cut(Cut::Plane(v3(0.42, 0.907, 0.0).norm(), 0.236)).decal(at(Shape::Box(v3(0.4, 0.013, 0.1), 0.0), 0.33, 0.050, 0.0), mat::METAL),
        p(mat::INK, 2).add(rod(v3(-0.075, 0.0, 0.0), v3(0.050, 0.0, 0.0), 0.026, 0.022)),
        p(mat::ACCENT, 3).add(at(Shape::Box(v3(0.013, 0.052, 0.022), 0.006), 0.066, 0.0, 0.0)),
    ]
}
fn rod(a: V3, b: V3, r1: f32, r2: f32) -> Prim {
    Prim::bone(a, b, r1, r2, 0.0)
}

/// A hand in a red rubber glove, palm down, the wrist at the origin and the
/// fingers along +X: all that is ever seen of whoever is still in the tin.
pub fn glove() -> Vec<Part> {
    let mut v = vec![
        p(mat::ACCENT, 1).add(rod(v3(-0.30, -0.20, 0.0), v3(-0.02, 0.0, 0.0), 0.052, 0.046)).add(Prim { k: 0.03, ..at(ell(0.070, 0.032, 0.058), 0.055, 0.004, 0.0) }),
        p(mat::ACCENT, 2).add(Prim::new(Shape::Torus(0.052, 0.020), M3::rot_z(-0.95), v3(-0.10, -0.055, 0.0), 0.0)),
    ];
    for i in 0..4 {
        let z = (i as f32 - 1.5) * 0.030;
        let l = [0.075, 0.095, 0.090, 0.070][i];
        v.push(p(mat::ACCENT, 3 + i as u8).cell(0.009).add(rod(v3(0.095, 0.010, z), v3(0.095 + l * 0.55, 0.012, z * 1.1), 0.0185, 0.0175)).add(rod(v3(0.095 + l * 0.55, 0.012, z * 1.1), v3(0.095 + l, -0.028, z * 1.1), 0.0175, 0.016)));
    }
    v.push(p(mat::ACCENT, 8).cell(0.009).add(rod(v3(0.030, 0.0, 0.055), v3(0.085, -0.018, 0.090), 0.020, 0.017)));
    v
}
