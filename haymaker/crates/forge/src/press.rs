//! The canning press: a shark's head in riveted steel on the end of a ram, the
//! jaw it closes on, and what comes out of it. The mouth faces -X.

use crate::look::mat;
use crate::math::*;
use crate::sdf::*;

fn p(m: u8, g: u8) -> Part {
    Part::new(m).group(g).cell(0.013)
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
const UP: V3 = V3 { x: 0.0, y: 1.0, z: 0.0 };

/// Half its width at a place along it: the plan of a snout.
fn wide(x: f32) -> f32 {
    let t = ((x + 1.18) / 1.0).clamp(0.0, 1.0);
    0.62 * (t * (2.0 - t)).max(0.0).sqrt()
}

/// Where the side of it is, going in from outside at a height.
fn side(of: &[Prim], x: f32, y: f32) -> f32 {
    let mut p = Part::new(0).all(of);
    p.finish();
    let mut z = 1.2;
    while z > 0.0 && p.dist(v3(x, y, z)) > 0.004 {
        z -= 0.004;
    }
    z
}

/// The part that moves. Its gums are at y = 0.
pub fn head() -> Vec<Part> {
    let skull = at(ell(0.86, 0.60, 0.66), 0.12, 0.22, 0.0);
    let nose = Prim { k: 0.26, ..rod(v3(-0.30, 0.26, 0.0), v3(-1.02, 0.34, 0.0), 0.50, 0.17) };
    let neck = Prim { k: 0.12, ..at(Shape::Cyl(0.22, 0.42, 0.05), 0.22, 0.78, 0.0) };
    let whole = [skull, nose, neck];
    let mut v = vec![
        // Steel above, cream under the eye, as sharks are.
        p(mat::METAL, 1)
            .all(&whole)
            .cut(Cut::Plane(v3(0.0, -1.0, 0.0), -0.02)),
        p(mat::TOP, 8).shell(&whole[..2], 0.012).slab(V3::ZERO, UP, 0.0, 0.215),
        // Where the plates meet.
        p(mat::INK, 9).cell(0.008).shell(&whole[..2], 0.012).slab(v3(-0.30, 0.0, 0.0), v3(0.94, 0.34, 0.0), -0.016, 0.016).cut(Cut::Plane(v3(0.0, -1.0, 0.0), -0.215)),
        p(mat::INK, 9).cell(0.008).shell(&whole[..2], 0.012).slab(v3(0.44, 0.0, 0.0), v3(0.98, -0.20, 0.0), -0.016, 0.016).cut(Cut::Plane(v3(0.0, -1.0, 0.0), -0.215)),
        // Gums, and the roof of its mouth.
        p(mat::ACCENT, 2).shell(&whole[..2], 0.022).slab(V3::ZERO, UP, -0.05, 0.055),
        p(mat::INK, 3).shell(&whole[..2], -0.10).slab(V3::ZERO, UP, -0.07, 0.02),
        // The ram.
        p(mat::METAL, 4).add(at(Shape::Cyl(1.9, 0.17, 0.01), 0.22, 2.7, 0.0)),
        p(mat::ACCENT, 5).add(at(Shape::Cyl(0.085, 0.30, 0.02), 0.22, 1.06, 0.0)),
        p(mat::INK, 6).add(at(Shape::Cyl(0.030, 0.35, 0.01), 0.22, 1.17, 0.0)),
        // Its fin, bolted on.
        p(mat::METAL, 7)
            .add(Prim::new(ell(0.42, 0.62, 0.050), M3::rot_z(-0.55), v3(0.66, 0.78, 0.0), 0.0))
            .cut(Cut::Plane(v3(1.0, 0.12, 0.0), 0.98))
            .cut(Cut::Plane(v3(0.0, -1.0, 0.0), -0.52)),
    ];
    for s in [-1.0f32, 1.0] {
        // Teeth down each side, and no two the same length.
        for i in 0..9 {
            let x = -0.98 + 0.205 * i as f32;
            let z = s * (wide(x) - 0.05).max(0.04);
            let l = [0.17, 0.25, 0.21, 0.27, 0.20, 0.25, 0.19, 0.22, 0.15][i];
            v.push(p(mat::TOP, 10 + (i % 2) as u8 + if s > 0.0 { 2 } else { 0 }).cell(0.009).add(rod(v3(x, 0.0, z), v3(x - 0.02, -l, z * 0.97), 0.085, 0.004)));
        }
        // An eye that has seen the accounts.
        let e = v3(-0.44, 0.40, s * side(&whole, -0.44, 0.40));
        v.push(p(mat::INK, 15).cell(0.010).add(Prim::new(ell(0.245, 0.200, 0.060), M3::rot_z(0.2), e, 0.0)));
        v.push(p(mat::GLOW, 16).cell(0.008).add(Prim::new(ell(0.200, 0.155, 0.100), M3::rot_z(0.2), e, 0.0)));
        v.push(p(mat::INK, 17).cell(0.007).add(at(ell(0.050, 0.085, 0.050), e.x - 0.045, e.y - 0.01, e.z + s * 0.075)));
        v.push(p(mat::METAL, 20).cell(0.010).add(Prim::new(Shape::Box(v3(0.27, 0.042, 0.10), 0.02), M3::rot_z(0.50), e + v3(0.0, 0.150, s * 0.01), 0.0)));
        // Gills, and rivets along the plates.
        for i in 0..3 {
            v.push(p(mat::INK, 18).cell(0.010).add(Prim::new(ell(0.022, 0.17, 0.03), M3::rot_z(-0.2), v3(0.52 + 0.12 * i as f32, 0.40 - 0.02 * i as f32, s * (0.55 - 0.055 * i as f32)), 0.0)));
        }
        for i in 0..6 {
            let a = 0.22 + 0.16 * i as f32;
            for x in [-0.30f32, 0.44] {
                let r = if x < 0.0 { 0.60 } else { 0.62 };
                v.push(p(mat::TOP2, 19).cell(0.008).add(at(ell(0.022, 0.022, 0.022), x, 0.24 + r * a.sin() * 0.92, s * r * a.cos() * 0.98)));
            }
        }
    }
    // Right at the front, two more.
    for z in [-0.08f32, 0.08] {
        v.push(p(mat::TOP, 14).cell(0.009).add(rod(v3(-1.12, 0.02, z), v3(-1.15, -0.17, z), 0.070, 0.004)));
    }
    v
}

/// What it closes on: a bed plate at the end of the belt, with the other row
/// of teeth.
pub fn jaw() -> Vec<Part> {
    let mut v = vec![
        p(mat::INK, 1).add(at(Shape::Box(v3(0.98, 0.045, 0.66), 0.01), -0.06, 0.045, 0.0)),
        p(mat::ACCENT, 2).add(at(Shape::Box(v3(0.86, 0.020, 0.50), 0.01), -0.08, 0.098, 0.0)),
    ];
    for s in [-1.0f32, 1.0] {
        for i in 0..8 {
            let x = -0.86 + 0.225 * i as f32;
            v.push(p(mat::TOP, 3 + (i % 2) as u8).cell(0.009).add(rod(v3(x, 0.08, s * 0.60), v3(x, 0.08 + [0.13, 0.17, 0.14, 0.18][i % 4], s * 0.58), 0.075, 0.004)));
        }
    }
    v
}

/// Somebody, tinned. The label has a portrait on it.
pub fn tin() -> Vec<Part> {
    let body = at(Shape::Cyl(0.155, 0.150, 0.010), 0.0, 0.165, 0.0);
    let front = |s: Shape, x: f32, y: f32| at(s, x, y, 0.15);
    let mut v = vec![
        p(mat::METAL, 1).cell(0.006).add(body).add(at(Shape::Torus(0.150, 0.014), 0.0, 0.014, 0.0)).add(at(Shape::Torus(0.150, 0.014), 0.0, 0.318, 0.0)),
        p(mat::METAL, 2).cell(0.006).add(at(Shape::Cyl(0.006, 0.120, 0.002), 0.0, 0.322, 0.0)),
    ];
    let mut label = p(mat::ACCENT, 3)
        .cell(0.005)
        .add(Prim { grow: 0.004, ..body })
        .slab(v3(0.0, 0.165, 0.0), UP, -0.115, 0.115)
        .decal(at(Shape::Box(v3(1.0, 0.016, 1.0), 0.0), 0.0, 0.076, 0.0), mat::TOP)
        .decal(front(ell(0.082, 0.086, 0.10), 0.0, 0.180), mat::TOP);
    // Two crosses and a tongue.
    for s in [-1.0f32, 1.0] {
        for a in [0.78f32, -0.78] {
            label = label.decal(Prim::new(Shape::Box(v3(0.024, 0.006, 0.10), 0.0), M3::rot_z(a), v3(s * 0.034, 0.200, 0.15), 0.0), mat::INK);
        }
    }
    v.push(label.decal(front(Shape::Box(v3(0.040, 0.006, 0.10), 0.0), 0.0, 0.146), mat::INK).decal(front(ell(0.016, 0.022, 0.10), 0.018, 0.130), mat::ACCENT));
    v
}
