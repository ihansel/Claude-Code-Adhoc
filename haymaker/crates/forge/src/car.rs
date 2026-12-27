//! The Commodore's car: a long saloon with too much chrome, in five states
//! from polished to finished. It lies along X with its nose to +X, and the
//! side that matters is +Z.

use crate::look::mat;
use crate::math::*;
use crate::sdf::*;

fn p(m: u8, g: u8) -> Part {
    Part::new(m).group(g)
}
fn ell(x: f32, y: f32, z: f32) -> Shape {
    Shape::Ellipsoid(v3(x, y, z))
}
fn bx(x: f32, y: f32, z: f32, r: f32) -> Shape {
    Shape::Box(v3(x, y, z), r)
}
fn at(s: Shape, x: f32, y: f32, z: f32) -> Prim {
    Prim::new(s, M3::ID, v3(x, y, z), 0.0)
}
fn melt(s: Shape, x: f32, y: f32, z: f32, k: f32) -> Prim {
    Prim::new(s, M3::ID, v3(x, y, z), k)
}

/// Half its width at the wings.
const W: f32 = 0.60;
const FRONT: f32 = 1.38;
const BACK: f32 = -1.30;

/// `worn` 0 is showroom, 3 is scrap, 4 is what is left of scrap.
pub fn car(worn: u8) -> Vec<Part> {
    let hurt = worn as f32;
    let up = v3(0.0, 1.0, 0.0);
    let axle = M3::rot_x(1.5708);
    let mut v = vec![];

    // What fists leave: shallow bowls, more and deeper every time.
    let bowls = [
        (1, 0.62, 0.70, W, 0.24), (1, -0.55, 0.62, W, 0.22), (1, 1.95, 0.80, 0.42, 0.24),
        (2, -1.65, 0.86, 0.50, 0.30), (2, 0.05, 0.52, W + 0.02, 0.27), (2, 1.20, 0.98, 0.20, 0.34), (2, -2.15, 0.62, 0.30, 0.26),
        (3, 1.70, 1.00, 0.20, 0.44), (3, -1.10, 1.00, 0.30, 0.40), (3, 0.62, 0.95, 0.40, 0.36),
        (1, -1.95, 0.88, 0.40, 0.30), (2, -1.20, 0.95, 0.34, 0.34), (4, -0.90, 0.60, W, 0.40), (4, 0.95, 0.66, W, 0.42), (4, -1.80, 0.98, 0.20, 0.50),
    ];
    let mut body = p(mat::ACCENT, 1)
        .add(at(bx(2.12, 0.20, 0.50, 0.12), 0.0, 0.50, 0.0))
        // Bonnet and boot.
        .add(melt(ell(1.10, 0.27, 0.40), 1.12, 0.74, 0.0, 0.16))
        .add(melt(ell(0.98, 0.24, 0.42), -1.36, 0.74, 0.0, 0.16));
    for s in [1.0f32, -1.0] {
        body = body
            .add(melt(ell(0.86, 0.30, 0.18), FRONT + 0.05, 0.62, (W - 0.12) * s, 0.10))
            .add(melt(ell(0.98, 0.29, 0.18), BACK - 0.05, 0.60, (W - 0.12) * s, 0.10))
            // Fins.
            .add(Prim::new(ell(0.50, 0.17, 0.045), M3::rot_z(-0.24), v3(-1.92, 0.88, (W - 0.13) * s), 0.06))
            .cut(Cut::Outside(Prim::new(Shape::Cyl(0.30, 0.345, 0.02), axle, v3(FRONT, 0.33, W * s), 0.0)))
            .cut(Cut::Outside(Prim::new(Shape::Cyl(0.30, 0.345, 0.02), axle, v3(BACK, 0.33, W * s), 0.0)));
    }
    for (n, x, y, z, r) in bowls {
        if worn >= n {
            body = body.cut(Cut::Carve(at(ell(r * 1.12, r * 0.92, r * 0.56), x, y, z + 0.03), 0.05));
        }
    }
    v.push(body);

    // The roof comes down a little further each time, and leans.
    let (sink, lean) = ([0.0, 0.04, 0.14, 0.26, 0.36][worn as usize], [0.0, 0.03, -0.05, -0.12, -0.17][worn as usize]);
    let tilt = M3::rot_z(lean);
    let o = v3(-0.30, 0.72, 0.0);
    // The greenhouse, in its own frame: a box with its corners planed off.
    let put = |q: V3| o + tilt.apply(q) - v3(0.0, sink, 0.0);
    let inn = |s: Shape, x: f32, y: f32, z: f32, a: f32| Prim::new(s, tilt.mul(&M3::rot_z(a)), put(v3(x, y, z)), 0.0);
    let plane = |x: f32, y: f32, n: V3| {
        let n = tilt.apply(n.norm());
        Cut::Plane(n, n.dot(put(v3(x, y, 0.0))))
    };
    // Windscreen and back window lean; the sides lean in a little.
    let (nose, tail) = (v3(0.78, 0.62, 0.0), v3(-0.62, 0.78, 0.0));
    let sides = |mut q: Part, out: f32| {
        q = q.cut(plane(0.60, 0.33, v3(nose.x, nose.y, 0.0))).cut(plane(-0.62, 0.40, v3(tail.x, tail.y, 0.0)));
        for s in [1.0f32, -1.0] {
            let n = tilt.apply(v3(0.0, 0.26, 0.965 * s).norm());
            q = q.cut(Cut::Plane(n, n.dot(put(v3(0.0, 0.30, (0.455 + out) * s)))));
        }
        q
    };
    let shell = inn(bx(1.16, 0.40, 0.52, 0.15), -0.02, 0.24, 0.0, 0.0);
    let mut top = sides(p(mat::ACCENT, 1).add(shell), 0.0).cut(Cut::Plane(-up, -0.62));
    if worn >= 2 {
        top = top.cut(Cut::Carve(inn(ell(0.40, 0.17, 0.40), 0.16, 0.66, 0.16, 0.0), 0.06));
    }
    if worn >= 3 {
        top = top.cut(Cut::Carve(inn(ell(0.34, 0.20, 0.40), -0.42, 0.62, 0.22, 0.0), 0.06));
    }
    v.push(top);
    if worn < 2 {
        v.push(p(mat::ACCENT, 1).add(inn(ell(0.47, 0.060, 0.40), 0.0, 0.615, 0.0, 0.0)));
    }
    // Glass: black, as glass is at night, with a slash of light across it. The
    // panes lie in the sides, which lean in by this much.
    let slope = 0.263f32;
    let lie = |x: f32, y: f32, hx: f32, hy: f32, a: f32, proud: f32| {
        let z = 0.455 + (0.30 - y) * slope.tan() + proud;
        Prim::new(bx(hx, hy, 0.012, 0.004), tilt.mul(&M3::rot_x(-slope)).mul(&M3::rot_z(a)), put(v3(x, y, z)), 0.0)
    };
    let crush = [1.0, 0.90, 0.66, 0.40, 0.20][worn as usize];
    let frames = [(-0.31, 0.30), (0.32, 0.30)];
    let trim = |mut q: Part, i: usize| {
        // Both follow the line of the post beside them.
        q = if i == 0 { q.cut(plane(-0.52, 0.42, v3(-0.62, 0.78, 0.0))) } else { q.cut(plane(0.46, 0.36, v3(0.78, 0.62, 0.0))) };
        q.cell(0.010)
    };
    for (i, (x, hx)) in frames.into_iter().enumerate() {
        v.push(trim(p(mat::INK, 20).add(lie(x, 0.19 + 0.155 * crush, hx, 0.155 * crush, 0.0, 0.004)), i));
        if worn == 0 {
            for (dx, w) in [(-0.05, 0.042), (0.075, 0.014)] {
                v.push(trim(p(mat::TOP, 21).add(lie(x + dx, 0.345, w, 0.24, -0.5, 0.013)).cut(Cut::Inside(lie(x, 0.345, hx - 0.012, 0.145, 0.0, 0.013))), i));
            }
        } else {
            // Broken panes keep their teeth.
            let teeth = [(-0.17, 0.20, 0.060, 0.5), (0.02, 0.19, 0.075, -0.3), (0.13, 0.48, 0.065, 0.6), (-0.05, 0.50, 0.050, -0.7), (0.19, 0.20, 0.045, 0.2)];
            for &(dx, y, r, a) in &teeth[..6usize.saturating_sub(worn as usize + i)] {
                let tooth = lie(x + dx, y, r, r, 0.785 + a, 0.013);
                v.push(trim(p(mat::TOP, 21).add(tooth).cut(Cut::Inside(lie(x, 0.19 + 0.155 * crush, hx - 0.012, 0.147 * crush, 0.0, 0.013))), i));
            }
        }
    }
    // Windscreen and back window, as far as they show from the side.
    if worn < 3 {
        for (x, y, n, h) in [(0.60, 0.33, nose, 0.19), (-0.62, 0.40, tail, 0.17)] {
            let a = -(n.x / n.y).atan();
            v.push(p(mat::INK, 20).add(inn(bx(h, 0.012, 0.37, 0.006), x, y - 0.03, 0.0, a)));
        }
    }
    // Bright work round the glass, while there is any.
    if worn < 3 {
        for (a, b) in [((-0.86, 0.150), (0.72, 0.150))] {
            v.push(p(mat::METAL, 2).add(Prim::bone(put(v3(a.0, a.1, 0.515)), put(v3(b.0, b.1, 0.515)), 0.013, 0.013, 0.0)));
        }
    }

    // Chrome along the flank, peeling off from the front.
    let strip = [2.0, 1.55, 0.95, 0.0, 0.0][worn as usize];
    if strip > 0.0 {
        v.push(p(mat::METAL, 2).add(at(bx(strip, 0.020, 0.012, 0.006), strip - 1.98, 0.70, W + 0.035)));
    }
    if worn == 1 || worn == 2 {
        let r = 0.45 + 0.2 * hurt;
        v.push(p(mat::METAL, 2).add(Prim::new(bx(r, 0.018, 0.012, 0.006), M3::rot_z(-0.18 * hurt), v3(2.0 * strip - 1.98 + r * 0.95, 0.70 - r * 0.16 * hurt, W + 0.10), 0.0)));
    }
    // Door lines and handles.
    for x in [0.27, -0.42, -0.98] {
        v.push(p(mat::INK, 3).add(at(bx(0.008, 0.19, 0.008, 0.002), x, 0.56, W - 0.065 + if x > -0.9 { 0.0 } else { 0.03 })));
    }
    if worn < 3 {
        for x in [0.12, -0.56] {
            v.push(p(mat::METAL, 4).add(at(bx(0.065, 0.014, 0.018, 0.010), x, 0.755, W - 0.055)));
        }
    }

    // Nose: grille, lamps, bumper. Tail: bumper and lights.
    v.push(p(mat::METAL, 5).add(at(ell(0.09, 0.17, 0.34), 2.10, 0.60, 0.0)).bump(Bump::Ribs(0.02, 90.0), M3::rot_x(0.0), V3::ZERO));
    for s in [1.0f32, -1.0] {
        let dead = worn >= 1 && s > 0.0 || worn >= 3;
        v.push(p(mat::METAL, 6).add(Prim::new(Shape::Cyl(0.06, 0.125, 0.03), M3::rot_z(-1.5708), v3(2.10, 0.72, 0.43 * s), 0.0)));
        v.push(p(if dead { mat::INK } else { mat::GLOW }, 7).add(at(ell(0.05, 0.098, 0.098), 2.155, 0.72, 0.43 * s)));
        if worn < 3 || s < 0.0 {
            v.push(p(mat::LEGS, 7).add(at(ell(0.05, 0.06, 0.05), -2.30, 0.80, (W - 0.13) * s)));
        }
    }
    let drop = [0.0, 0.08, 0.18, 0.26, 0.30][worn as usize];
    v.push(p(mat::METAL, 8).add(Prim::new(bx(0.055, 0.065, W, 0.05), M3::rot_x(drop * 1.1), v3(2.24, 0.36 - drop * 0.5, 0.0), 0.0)));
    v.push(p(mat::METAL, 8).add(Prim::new(bx(0.055, 0.065, W, 0.05), M3::rot_x(-drop * 0.9), v3(-2.26, 0.38 - drop * 0.4, 0.0), 0.0)));
    // Wrapped round the corners.
    v.push(p(mat::METAL, 8).add(at(bx(0.17, 0.055, 0.03, 0.028), 2.10, 0.36 - drop * 0.9, W - 0.01)));
    v.push(p(mat::METAL, 8).add(at(bx(0.17, 0.055, 0.03, 0.028), -2.12, 0.38 - drop * 0.8, W - 0.01)));
    // A little brass anchor for a mascot; it goes first.
    if worn == 0 {
        v.push(p(mat::GLOW, 9).add(Prim::bone(v3(1.98, 0.92, 0.0), v3(1.98, 1.10, 0.0), 0.016, 0.012, 0.0)).add(Prim::bone(v3(1.90, 1.0, 0.0), v3(2.06, 1.0, 0.0), 0.012, 0.012, 0.0)));
    }

    // Wheels: whitewalls and hubcaps. The front one goes flat, then goes.
    for (x, s) in [(FRONT, 1.0f32), (BACK, 1.0), (FRONT, -1.0), (BACK, -1.0)] {
        let near = s > 0.0;
        let (mut c, mut turn) = (v3(x, 0.315, (W - 0.13) * s), axle);
        if near && x > 0.0 && worn >= 2 {
            turn = M3::rot_y(0.35).mul(&M3::rot_z(0.18)).mul(&axle);
            c.y -= 0.03;
        }
        if near && x > 0.0 && worn >= 3 {
            // Lying in the road.
            turn = M3::rot_x(0.12);
            c = v3(1.78, 0.11, W + 0.34);
        }
        if near && x < 0.0 && worn >= 3 {
            turn = M3::rot_x(0.30).mul(&axle);
        }
        v.push(p(mat::INK, 10).add(Prim::new(Shape::Cyl(0.095, 0.315, 0.05), turn, c, 0.0)));
        if near {
            let n = turn.apply(up) * if turn.apply(up).z + turn.apply(up).y > 0.0 { 1.0 } else { -1.0 };
            v.push(p(mat::TOP, 11).add(Prim::new(Shape::Cyl(0.020, 0.232, 0.010), turn, c + n * 0.098, 0.0)));
            v.push(p(mat::METAL, 12).add(Prim::new(Shape::Cyl(0.026, 0.150, 0.016), turn, c + n * 0.112, 0.0)));
            v.push(p(mat::METAL, 13).add(Prim::new(ell(0.075, 0.045, 0.075), turn, c + n * 0.136, 0.0)));
        }
    }

    // And the boot, which is where most people start.
    if worn >= 1 {
        let hinge = v3(-1.02, 0.95, 0.0);
        let r = M3::rot_x(0.30).mul(&M3::rot_z(-[0.0, 0.26, 0.55, 0.95, 1.25][worn as usize]));
        v.push(p(mat::ACCENT, 19).add(Prim::new(ell(0.56, 0.075, 0.40), r, hinge + r.apply(v3(-0.52, 0.0, 0.0)), 0.0)).cut(Cut::Plane(-r.apply(up), -r.apply(up).dot(hinge) + 0.012)));
        v.push(p(mat::INK, 16).add(at(bx(0.40, 0.03, 0.30, 0.02), -1.52, 0.955, 0.02)));
    }
    // The bonnet: sprung at two, up like a sail at three.
    if worn >= 2 {
        let open = [0.42, 0.42, 0.42, 1.05, 1.30][worn as usize];
        let hinge = v3(0.60, 0.97, 0.0);
        let r = M3::rot_z(open);
        // Turned a little to the street, so it is seen and not only its edge.
        let r = M3::rot_x(0.34).mul(&r);
        v.push(p(mat::ACCENT, 14).add(Prim::new(ell(0.66, 0.085, 0.40), r, hinge + r.apply(v3(0.62, 0.0, 0.0)), 0.0)).cut(Cut::Plane(-r.apply(up), -r.apply(up).dot(hinge) + 0.012)));
        // Under it, an engine.
        v.push(p(mat::METAL, 15).add(at(bx(0.36, 0.13, 0.17, 0.03), 1.22, 0.96, 0.0)));
        for i in 0..4 {
            v.push(p(mat::INK, 16).add(at(ell(0.045, 0.05, 0.045), 0.95 + 0.18 * i as f32, 1.09, 0.10)));
        }
    }
    // The near door lets go.
    if worn >= 3 {
        let r = M3::rot_x(-1.18).mul(&M3::rot_y(0.12));
        v.push(p(mat::ACCENT, 17).add(Prim::new(bx(0.34, 0.24, 0.025, 0.02), r, v3(-0.06, 0.16, W + 0.42), 0.0)));
        v.push(p(mat::METAL, 18).add(Prim::new(bx(0.30, 0.016, 0.012, 0.006), r, v3(-0.06, 0.20, W + 0.40), 0.0)));
    }
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_state_is_a_car() {
        for worn in 0..5 {
            let m = crate::scenery::mesh(&car(worn), crate::scenery::Way { row: 0, px: 0.006, wall: false, thing: true });
            let t = m.i.len() / 3;
            assert!((3_000..45_000).contains(&t), "state {worn} takes {t} triangles");
            assert!(m.v.iter().all(|v| v.p.iter().all(|c| c.is_finite() && c.abs() < 3.2)), "state {worn} has something flying off");
        }
    }
}
