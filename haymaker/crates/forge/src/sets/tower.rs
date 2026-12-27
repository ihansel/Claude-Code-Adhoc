//! Inside the Calder Light: the shaft and its winding stair, the platform the
//! oil used to come up on, the lamp room, and the lamp.

use super::*;

/// How tall one piece of the shaft is, metres; the next one stands on it.
const TALL: f32 = 6.0;
/// The tower's inside wall: its radius, and how far behind the platform the
/// back of it is.
const ROUND: f32 = 7.4;
const BACK: f32 = 3.3;

/// A place on the inside wall: `a` radians round from the back, `off` metres
/// in from it.
fn on(c: f32, a: f32, y: f32, off: f32) -> V3 {
    let r = ROUND - off;
    v(c + a.sin() * r, y, ROUND - BACK - a.cos() * r)
}
/// The way the wall faces there.
fn face(a: f32) -> M3 {
    M3::rot_y(-a)
}

fn ring(b: &mut B, m: u8, c: f32, y0: f32, y1: f32, off: f32, deep: f32, bump: Bump) {
    let n = 13;
    let da = 2.5 / n as f32;
    for i in 0..n {
        let a = (i as f32 + 0.5) * da - 1.25;
        let w = (ROUND - off) * (da * 0.5).tan() + 0.02;
        b.tilt(m, on(c, a, (y0 + y1) * 0.5, off - deep * 0.5), v(w, (y1 - y0) * 0.5, deep * 0.5), face(a)).bump = bump;
    }
}

/// One turn of the shaft. `kind`: landing, window or works.
pub(super) fn shaft(b: &mut B, p: &Piece) {
    let c = b.w * 0.5;
    ring(b, WALL, c, 0.0, TALL, 0.0, 0.3, Bump::Brick(0.62, 0.27));
    ring(b, STONE, c, 0.0, 0.26, 0.10, 0.2, Bump::Tile(0.8, 0.3));
    // The stair goes up round the wall, left to right, and comes back over
    // your shoulder.
    let n = 26;
    let at = |k: f32| (k / n as f32 * 2.3 - 1.15, k / n as f32 * TALL);
    for k in 0..n {
        let (a, y) = at(k as f32 + 0.5);
        b.tilt(STONE, on(c, a, y, 0.52), v(0.40, 0.055, 0.52), face(a));
        if k % 3 == 0 {
            b.rod(IRON, on(c, a, y, 0.98), on(c, a, y + 0.86, 0.98), 0.020);
            b.rod(IRON, on(c, a, y - 0.06, 0.10), on(c, a, y - 0.42, 0.06), 0.030);
        }
    }
    let rail: Vec<Prim> = (0..n)
        .map(|k| {
            let ((a, y), (d, z)) = (at(k as f32 + 0.5), at(k as f32 + 1.5));
            Prim::bone(on(c, a, y + 0.86, 0.98), on(c, d, z + 0.86, 0.98), 0.030, 0.030, 0.0)
        })
        .collect();
    b.push(Part::new(IRON).all(&rail));
    let say = p.str("sign", "");
    match p.str("kind", "window") {
        "landing" => {
            // A floor of the tower: a gallery, a door, a lamp and its number.
            for i in 0..4 {
                let a = 0.10 + i as f32 * 0.17;
                b.tilt(WOOD, on(c, a, 0.62, 0.52), v(0.62, 0.05, 0.52), face(a)).bump = Bump::Board(0.16);
                b.rod(IRON, on(c, a, 0.62, 1.0), on(c, a, 1.50, 1.0), 0.022);
            }
            for k in 0..3 {
                let a = 0.10 + k as f32 * 0.17;
                b.rod(IRON, on(c, a, 1.50, 1.0), on(c, a + 0.17, 1.50, 1.0), 0.028);
            }
            let a = 0.36;
            b.tilt(STONE, on(c, a, 1.72, 0.03), v(0.66, 1.12, 0.06), face(a));
            b.tilt(WOOD2, on(c, a, 1.66, 0.08), v(0.50, 1.00, 0.05), face(a)).bump = Bump::Board(0.17);
            b.tilt(IRON, on(c, a, 2.20, 0.14), v(0.44, 0.045, 0.02), face(a));
            b.tilt(IRON, on(c, a, 1.16, 0.14), v(0.44, 0.045, 0.02), face(a));
            // Hung over the door, and hanging from it for a hundred years.
            let l = on(c, 0.02, 3.05, 0.62);
            b.rod(IRON, on(c, 0.02, 3.42, 0.0), l + v(0.0, 0.40, 0.0), 0.026);
            b.lantern(l.x, l.y, l.z, LAMP);
        }
        "works" => {
            // The clock that turned the lamp: wheels, a drum, and the weight
            // that drove it.
            for (x, y, r, m) in [(-0.34, 3.6, 1.05, PAPER), (-0.12, 2.35, 0.62, TRIM), (-0.54, 2.05, 0.42, PAPER)] {
                let at = on(c, x, y, 0.16);
                let turn = face(x);
                b.push(Part::new(m).add(Prim::new(Shape::Cyl(0.05, r, 0.01), turn.mul(&M3::rot_x(90.0 * DEG)), at, 0.0)));
                b.push(Part::new(DARK).add(Prim::new(Shape::Cyl(0.055, r * 0.70, 0.0), turn.mul(&M3::rot_x(90.0 * DEG)), at, 0.0)));
                for k in 0..3 {
                    b.push(Part::new(m).add(Prim::new(Shape::Box(v(r * 0.74, r * 0.085, 0.062), 0.0), turn.mul(&M3::rot_z(k as f32 * 60.0 * DEG + r)), at, 0.0)));
                }
                b.push(Part::new(IRON).add(Prim::new(Shape::Cyl(0.10, r * 0.16, 0.01), turn.mul(&M3::rot_x(90.0 * DEG)), at, 0.0)));
                let teeth = (r * 22.0) as i32;
                for k in 0..teeth {
                    let g = k as f32 / teeth as f32 * std::f32::consts::TAU;
                    let q = turn.mul(&M3::rot_z(g));
                    b.push(Part::new(m).add(Prim::new(Shape::Box(v(0.055, 0.050, 0.05), 0.0), q, at + q.x * (r + 0.03), 0.0)));
                }
            }
            for x in [0.30f32, 0.42] {
                b.rod(IRON, on(c, x, 0.0, 0.7), on(c, x, TALL, 0.7), 0.024);
            }
            let w = on(c, 0.36, 2.6, 0.7);
            b.push(Part::new(IRON).add(Prim::new(Shape::Cyl(0.62, 0.33, 0.03), M3::ID, w, 0.0)));
            b.push(Part::new(RED).add(Prim::new(Shape::Cyl(0.09, 0.345, 0.0), M3::ID, w + v(0.0, 0.32, 0.0), 0.0)));
            b.push(Part::new(IRON).add(Prim::new(Shape::Torus(0.13, 0.035), M3::rot_x(90.0 * DEG), w + v(0.0, 0.74, 0.0), 0.0)));
        }
        _ => {
            // A deep window with the storm in it.
            for (a, y, s) in [(-0.30f32, 3.55, 1.0f32), (0.52, 2.1, 0.82)] {
                b.tilt(STONE, on(c, a, y, 0.03), v(0.62 * s, 1.02 * s, 0.07), face(a));
                b.push(Part::new(STONE).add(Prim::new(Shape::Cyl(0.07, 0.62 * s, 0.0), face(a).mul(&M3::rot_x(90.0 * DEG)), on(c, a, y + 1.02 * s, 0.03), 0.0)));
                b.tilt(ICE, on(c, a, y, 0.08), v(0.44 * s, 0.92 * s, 0.045), face(a));
                b.push(Part::new(ICE).add(Prim::new(Shape::Cyl(0.045, 0.44 * s, 0.0), face(a).mul(&M3::rot_x(90.0 * DEG)), on(c, a, y + 0.94 * s, 0.08), 0.0)));
                b.tilt(DARK, on(c, a, y + 0.18, 0.13), v(0.035, 1.16 * s, 0.03), face(a));
                for h in [-0.36f32, 0.34, 1.0] {
                    b.tilt(DARK, on(c, a, y + h * s, 0.13), v(0.44 * s, 0.032, 0.03), face(a));
                }
                b.tilt(STONE, on(c, a, y - 1.04 * s, 0.14), v(0.74 * s, 0.07, 0.17), face(a));
            }
        }
    }
    if !say.is_empty() {
        // Whitewashed onto the brick so that you knew how far was left.
        let a = p.num("at", -0.52);
        let (m, o) = (face(a), on(c, a, p.num("up", 2.0), 0.02));
        let u = 1.05 / 6.0;
        let x0 = -letter::measure(say) * u * 0.5;
        for (s, t) in letter::segments(say) {
            let q = |k: [f32; 2]| o + m.x * (x0 + k[0] * u) + v(0.0, k[1] * u, 0.0);
            b.push(Part::new(PAPER).add(Prim::bone(q(s), q(t), 0.085, 0.085, 0.0))).line_group = 251;
        }
    }
}

/// The platform: a steel frame, posts and wheels, and nothing at the sides.
pub(super) fn hoist(b: &mut B, p: &Piece) {
    let w = b.w;
    let (z0, z1) = (-0.10, 4.6);
    // The frame it sits in, painted for people who look where they are going.
    for x in [0.0, w] {
        let s = if x > 0.0 { 1.0 } else { -1.0 };
        b.bx(IRON, [x - 0.10, -0.42, z0], [x + 0.10, if p.flag("home") { -0.02 } else { 0.035 }, z1]);
        // Home, and flush with the floor: nothing to warn anybody of.
        for i in 0..if p.flag("home") { 0 } else { 12 } {
            let z = z0 + 0.10 + i as f32 * 0.40;
            b.bx(if i % 2 == 0 { RED } else { PAPER }, [x - 0.115, -0.13, z], [x + 0.115, 0.045, z + 0.38]);
        }
        for i in 0..4 {
            b.rod(IRON, v(x + s * 0.02, -0.40, z0 + 0.3 + i as f32 * 1.3), v(x - s * 0.7, -1.2, z0 + 0.6 + i as f32 * 1.3), 0.05);
        }
        // Posts, a wheel at the head of each, and the rope that does the work.
        let px = x - s * 0.02;
        b.bx(IRON, [px - 0.10, 0.0, z0 - 0.22], [px + 0.10, 4.05, z0 - 0.02]);
        for k in 0..5 {
            let y = 0.25 + k as f32 * 0.78;
            b.rod(IRON, v(px - s * 0.09, y, z0 - 0.12), v(px - s * 0.52, y + 0.0, z0 - 0.12), 0.020);
            b.rod(IRON, v(px - s * 0.52, y, z0 - 0.12), v(px - s * 0.09, y + 0.78, z0 - 0.12), 0.020);
        }
        b.bx(IRON, [px - s * 0.52 - 0.04, 0.0, z0 - 0.18], [px - s * 0.52 + 0.04, 4.05, z0 - 0.06]);
        let hub = v(px - s * 0.28, 3.62, z0 + 0.02);
        b.push(Part::new(RED).add(Prim::new(Shape::Cyl(0.05, 0.36, 0.01), M3::rot_x(90.0 * DEG), hub, 0.0)));
        b.push(Part::new(IRON).add(Prim::new(Shape::Cyl(0.06, 0.25, 0.0), M3::rot_x(90.0 * DEG), hub, 0.0)));
        b.push(Part::new(RED).add(Prim::new(Shape::Cyl(0.07, 0.09, 0.0), M3::rot_x(90.0 * DEG), hub, 0.0)));
        b.rod(ROPE, hub + v(-0.36, 0.0, 0.0), hub + v(-0.36, 4.0, 0.0), 0.030);
        b.rod(ROPE, hub + v(0.36, 0.0, 0.0), hub + v(0.36, 4.0, 0.0), 0.030);
    }
    // A chain between them, at a height that has never stopped anybody.
    b.bx(IRON, [0.0, -0.42, z0 - 0.14], [w, 0.03, z0]);
    b.cable(IRON, v(0.52, 0.98, z0 - 0.06), v(w * 0.5, 0.92, z0 - 0.06), 0.13, 0.026);
    b.cable(IRON, v(w * 0.5, 0.92, z0 - 0.06), v(w - 0.52, 0.98, z0 - 0.06), 0.13, 0.026);
    b.rod(IRON, v(w * 0.5, 0.0, z0 - 0.06), v(w * 0.5, 1.0, z0 - 0.06), 0.034);
    // The beam overhead and one lamp on it.
    b.bx(IRON, [-0.1, 4.0, z0 - 0.24], [w + 0.1, 4.24, z0]);
    b.lantern(0.78, 2.36, z0 + 0.16, LAMP);
    b.rod(IRON, v(0.52, 2.78, z0 - 0.06), v(0.78, 2.78, z0 + 0.16), 0.024);
    // The lever, and a sign nobody has read.
    b.bx(IRON, [w - 0.98, 0.0, z0 - 0.10], [w - 0.72, 0.72, z0 + 0.06]);
    b.rod(PAPER, v(w - 0.85, 0.70, z0 + 0.02), v(w - 1.04, 1.16, z0 + 0.06), 0.026);
    b.ball(RED, v(w - 1.05, 1.20, z0 + 0.06), v(0.07, 0.07, 0.07));
}

/// The top of the tower: glass all round, a gallery outside, and the sea.
pub(super) fn lamproom(b: &mut B, _p: &Piece) {
    let c = b.w * 0.5;
    // The wall under the glass, and the floor either side of the well.
    ring(b, WALL, c, -TALL, 0.72, 0.0, 0.3, Bump::Board(0.24));
    ring(b, TRIM, c, 0.68, 0.84, 0.10, 0.24, Bump::None);
    let (l, r) = (_p.num("from", 60.0) / SET_PPM, _p.num("to", 580.0) / SET_PPM);
    for (x0, x1) in [(-3.4, l - 0.11), (r + 0.11, b.w + 3.4)] {
        b.bx(WOOD, [x0, -0.34, -BACK], [x1, -0.004, 4.6]).bump = Bump::Board(0.24);
    }
    b.bx(WOOD, [l - 0.11, -0.34, -BACK], [r + 0.11, -0.004, -0.36]).bump = Bump::Board(0.24);
    // Astragals: tall lozenges of iron, as they are in every real one.
    let n = 10;
    let da = 2.4 / n as f32;
    for i in 0..=n {
        let a = i as f32 * da - 1.2;
        b.rod(IRON, on(c, a, 0.8, 0.10), on(c, a, 5.4, 0.10), 0.045);
        if i < n {
            for (y0, y1) in [(0.84, 3.0), (3.0, 5.2)] {
                b.rod(IRON, on(c, a, y0, 0.10), on(c, a + da, y1, 0.10), 0.026);
                b.rod(IRON, on(c, a + da, y0, 0.10), on(c, a, y1, 0.10), 0.026);
            }
        }
    }
    for y in [3.0f32, 5.2] {
        ring(b, IRON, c, y - 0.035, y + 0.035, 0.06, 0.08, Bump::None);
    }
    // The gallery rail outside.
    for i in 0..=n * 2 {
        let a = i as f32 * da * 0.5 - 1.2;
        b.rod(IRON, on(c, a, 0.0, -1.3), on(c, a, 1.18, -1.3), 0.018);
    }
    // What the lamp stands on: a drum on rollers, brass-bound.
    let z = -1.95;
    b.push(Part::new(TRIM).add(Prim::new(Shape::Cyl(0.42, 1.02, 0.02), M3::ID, v(c, 0.42, z), 0.0)));
    b.push(Part::new(PAPER).add(Prim::new(Shape::Cyl(0.045, 1.16, 0.01), M3::ID, v(c, 0.86, z), 0.0)));
    b.push(Part::new(PAPER).add(Prim::new(Shape::Cyl(0.045, 1.10, 0.01), M3::ID, v(c, 0.05, z), 0.0)));
    for i in 0..9 {
        let a = (i as f32 - 4.0) * 0.34;
        b.bx(IRON, [c + a.sin() * 1.02 - 0.03, 0.08, z + a.cos() * 1.02 - 0.03], [c + a.sin() * 1.02 + 0.03, 0.82, z + a.cos() * 1.02 + 0.03]);
    }
    // A keeper's chair, a kettle, the log.
    let k = c - 3.1;
    b.bx(WOOD2, [k - 0.24, 0.40, -1.30], [k + 0.24, 0.47, -0.86]);
    for (x, d) in [(-0.21, -1.27), (0.21, -1.27), (-0.21, -0.89), (0.21, -0.89)] {
        b.rod(WOOD2, v(k + x, 0.0, d), v(k + x, 0.42, d), 0.028);
    }
    b.bx(WOOD2, [k - 0.24, 0.72, -1.30], [k + 0.24, 1.06, -1.25]);
    b.rod(WOOD2, v(k - 0.21, 0.42, -1.28), v(k - 0.21, 1.10, -1.28), 0.028);
    b.rod(WOOD2, v(k + 0.21, 0.42, -1.28), v(k + 0.21, 1.10, -1.28), 0.028);
    let t = c + 3.1;
    b.bx(WOOD, [t - 0.52, 0.70, -1.45], [t + 0.52, 0.77, -0.90]);
    for x in [-0.46, 0.46] {
        b.rod(WOOD, v(t + x, 0.0, -1.18), v(t + x, 0.72, -1.18), 0.04);
    }
    b.ball(RED, v(t - 0.18, 0.88, -1.14), v(0.15, 0.13, 0.15));
    b.push(Part::new(IRON).add(Prim::new(Shape::Torus(0.10, 0.016), M3::rot_x(90.0 * DEG), v(t - 0.18, 1.02, -1.14), 0.0)));
    b.bx(PAPER, [t + 0.10, 0.77, -1.32], [t + 0.44, 0.83, -1.04]);
}

/// The lamp: rings of cut glass in a brass cage, an eye on each side. It
/// stands on its own middle, so that it can turn.
pub(super) fn lens(b: &mut B, p: &Piece) {
    let glow = p.flag("lit");
    let (glass, eye) = if glow { (LAMP, LAMP) } else { (ICE, STEEL) };
    // A beehive: every ring its own height and lean.
    let n = 11;
    for i in 0..n {
        let t = i as f32 / (n - 1) as f32 * 2.0 - 1.0;
        let r = 0.88 * (1.0 - t.abs().powf(2.6) * 0.52);
        let y = 1.30 + t * 1.18;
        b.push(Part::new(if i % 2 == 0 { glass } else { ICE }).add(Prim::new(Shape::Cyl(0.082, r, 0.03), M3::ID, v(0.0, y, 0.0), 0.0)));
        b.push(Part::new(INK).add(Prim::new(Shape::Cyl(0.016, r - 0.02, 0.0), M3::ID, v(0.0, y + 0.108, 0.0), 0.0)));
    }
    for s in [0.0f32, 180.0] {
        let m = M3::rot_y(s * DEG);
        let at = |x: f32, y: f32, z: f32| m.apply(v(x, 0.0, z)) + v(0.0, y, 0.0);
        for (i, r) in [0.62f32, 0.49, 0.36, 0.23].into_iter().enumerate() {
            b.push(Part::new(if i % 2 == 0 { INK } else { glass }).add(Prim::new(Shape::Cyl(0.03 + i as f32 * 0.016, r, 0.01), m.mul(&M3::rot_x(90.0 * DEG)), at(0.0, 1.30, 0.88), 0.0)));
        }
        b.push(Part::new(eye).add(Prim::new(Shape::Ellipsoid(v(0.19, 0.19, 0.11)), m, at(0.0, 1.30, 0.94), 0.0)));
    }
    // The cage.
    for i in 0..8 {
        let a = (i as f32 + 0.5) * 45.0 * DEG;
        let q = |r: f32, y: f32| v(a.sin() * r, y, a.cos() * r);
        for (r0, y0, r1, y1) in [(0.62f32, 0.10f32, 0.93f32, 0.72f32), (0.93, 0.72, 0.95, 1.88), (0.95, 1.88, 0.62, 2.50)] {
            b.rod(PAPER, q(r0, y0), q(r1, y1), 0.034);
        }
    }
    b.cy(PAPER, v(0.0, 0.05, 0.0), 0.06, 0.78);
    b.cy(PAPER, v(0.0, 2.56, 0.0), 0.06, 0.70);
    b.push(Part::new(PAPER).add(Prim::bone(v(0.0, 2.60, 0.0), v(0.0, 3.05, 0.0), 0.42, 0.08, 0.0)));
}
