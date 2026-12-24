//! The Mermaid Room: velvet, brass, a shell the size of a tram and a band.

use super::*;

/// A curtain hanging in pleats, all one piece of cloth.
fn velvet(b: &mut B, m: u8, x0: f32, x1: f32, y0: f32, y1: f32, z: f32) {
    let n = ((x1 - x0) / 0.21).max(2.0) as i32;
    let step = (x1 - x0) / n as f32;
    let mut p = Part::new(m);
    for i in 0..=n {
        let x = x0 + i as f32 * step;
        let (deep, lean) = (b.r.range(-0.03, 0.05), b.r.range(-0.04, 0.04));
        let r = step * b.r.range(0.46, 0.66);
        p = p.add(Prim::bone(v(x + lean, y0 + r * 0.6, z + deep + 0.03), v(x, y1, z), r * 1.12, r * 0.72, 0.012));
    }
    b.push(p.slab(v(0.0, y0, 0.0), v(0.0, 1.0, 0.0), 0.0, y1 - y0));
}
/// Cloth looped between two points, with a gold edge.
fn swag(b: &mut B, x0: f32, x1: f32, y: f32, z: f32, drop: f32) {
    let c = (x0 + x1) * 0.5;
    let h = (x1 - x0) * 0.5;
    for i in 0..4 {
        let d = drop * (1.0 - i as f32 * 0.24);
        let n = 9;
        let at = |i: i32| {
            let t = i as f32 / n as f32 * 2.0 - 1.0;
            v(c + t * h * (1.0 - 0.02 * d), y - d * (1.0 - t * t), z + 0.05 * (1.0 - t * t))
        };
        let ps: Vec<Prim> = (0..n).map(|k| Prim::bone(at(k), at(k + 1), 0.085, 0.085, 0.02)).collect();
        b.push(Part::new(CLOTH).all(&ps));
        if i == 0 {
            let low = v(0.0, -0.085, 0.03);
            let ps: Vec<Prim> = (0..n).map(|k| Prim::bone(at(k) + low, at(k + 1) + low, 0.026, 0.026, 0.0)).collect();
            b.push(Part::new(PAPER).all(&ps));
        }
    }
}
/// Papered wall over a panelled dado, with a brass line between.
fn parlour(b: &mut B, x0: f32, x1: f32) {
    b.wall(WALL, x0, 1.02, x1, 3.95, 0.0, Bump::Tile(0.36, 0.62));
    b.wall(TRIM, x0, 0.0, x1, 1.02, 0.02, Bump::None);
    b.bx(PAPER, [x0, 0.99, 0.0], [x1, 1.06, 0.07]);
    b.bx(TRIM, [x0, 0.0, 0.0], [x1, 0.16, 0.06]);
    let n = ((x1 - x0) / 0.72).max(1.0) as i32;
    let s = (x1 - x0) / n as f32;
    for i in 0..n {
        let x = x0 + (i as f32 + 0.5) * s;
        b.bx(DARK, [x - s * 0.38, 0.26, 0.0], [x + s * 0.38, 0.88, 0.035]);
        b.bx(TRIM, [x - s * 0.33, 0.31, 0.0], [x + s * 0.33, 0.83, 0.045]);
    }
}
/// A shaded lamp for a wall or a table.
fn shade(b: &mut B, x: f32, y: f32, z: f32) {
    b.rod(PAPER, v(x, y - 0.22, z), v(x, y, z), 0.018);
    b.push(Part::new(LAMP).add(Prim::bone(v(x, y - 0.02, z), v(x, y + 0.13, z), 0.14, 0.07, 0.0)).slab(v(0.0, y, 0.0), v(0.0, 1.0, 0.0), -0.04, 0.15));
}
fn bottle(b: &mut B, x: f32, y: f32, z: f32, h: f32, m: u8) {
    b.cy(m, v(x, y + h * 0.32, z), h * 0.32, h * 0.17);
    b.push(Part::new(m).add(Prim::bone(v(x, y + h * 0.62, z), v(x, y + h * 0.78, z), h * 0.15, h * 0.055, 0.0)));
    b.cy(m, v(x, y + h * 0.88, z), h * 0.11, h * 0.052);
    b.bx(PAPER, [x - h * 0.13, y + h * 0.18, z + h * 0.12], [x + h * 0.13, y + h * 0.44, z + h * 0.185]);
}
/// Somebody in the band: a dinner jacket, a shirt front, no opinion.
fn player(b: &mut B, x: f32, y: f32, z: f32, lean: f32) {
    let hip = v(x, y, z);
    let neck = v(x + lean, y + 0.56, z);
    b.push(Part::new(INK).add(Prim::bone(hip, neck, 0.17, 0.21, 0.0)).add(Prim::bone(neck + v(-0.19, -0.04, 0.0), hip + v(-0.26, 0.20, 0.16), 0.08, 0.06, 0.05)).add(Prim::bone(neck + v(0.19, -0.04, 0.0), hip + v(0.27, 0.24, 0.18), 0.08, 0.06, 0.05)));
    b.tilt(PAPER, neck + v(0.0, -0.14, 0.19), v(0.055, 0.15, 0.02), M3::rot_z(-lean * 0.6));
    b.tilt(RED, neck + v(0.0, 0.0, 0.215), v(0.07, 0.028, 0.02), M3::ID);
    b.ball(FRUIT, neck + v(lean * 0.4, 0.24, 0.03), v(0.10, 0.135, 0.11));
    b.ball(INK, neck + v(lean * 0.4, 0.31, 0.0), v(0.112, 0.085, 0.115));
}

/// Curtain wall. `sign` hangs on it in lights.
pub(super) fn drape(b: &mut B, p: &Piece) {
    let w = b.w;
    b.wall(DARK, 0.0, 0.0, w, 3.95, -0.16, Bump::None);
    velvet(b, CLOTH, 0.05, w - 0.05, 0.06, 3.3, -0.02);
    b.bx(PAPER, [0.0, 0.10, 0.09], [w, 0.17, 0.13]);
    let n = (w / 1.5).max(1.0) as i32;
    let s = w / n as f32;
    for i in 0..n {
        swag(b, i as f32 * s, (i + 1) as f32 * s, 2.86, 0.12, 0.44);
    }
    for i in 0..=n {
        // Tassels where the loops meet.
        let x = (i as f32 * s).clamp(0.08, w - 0.08);
        b.ball(PAPER, v(x, 2.80, 0.24), v(0.075, 0.075, 0.075));
        b.push(Part::new(PAPER).add(Prim::bone(v(x, 2.72, 0.24), v(x, 2.42, 0.24), 0.03, 0.07, 0.0)));
    }
    if !p.str("sign", "").is_empty() {
        b.neon(NEON, p.str("sign", ""), w * 0.5, 1.60, 0.30, 0.50, 0.028);
    }
}

/// The bandstand: shell, piano, drums, and a microphone waiting for somebody.
pub(super) fn bandstand(b: &mut B, p: &Piece) {
    let w = b.w;
    let c = w * 0.5;
    let up = 0.36;
    b.wall(DARK, 0.0, 0.0, w, 3.95, -1.5, Bump::None);
    velvet(b, CLOTH, 0.0, w, up, 3.6, -1.42);
    // Boards, and a front with a brass lip.
    b.bx(WOOD, [0.0, up - 0.07, -1.5], [w, up, 0.06]).bump = Bump::Board(0.20);
    b.bx(TRIM, [0.0, 0.0, -0.4], [w, up - 0.06, 0.0]);
    b.bx(PAPER, [0.0, up - 0.075, 0.0], [w, up - 0.015, 0.09]);
    // The shell, opened like a hand of cards.
    let foot = v(c, up + 0.02, -1.12);
    let n = 13;
    for i in 0..n {
        let a = (i as f32 / (n - 1) as f32 - 0.5) * 2.75;
        let l = 2.36 - 0.42 * (a * 0.72).abs().powi(2);
        let tip = foot + v(a.sin() * l, a.cos() * l, 0.10);
        b.push(Part::new(if i % 2 == 0 { PAPER } else { AWN }).add(Prim::bone(foot, tip, 0.07, 0.285, 0.0)));
    }
    b.push(Part::new(PAPER).add(Prim::new(Shape::Ellipsoid(v(0.62, 0.20, 0.30)), M3::ID, foot, 0.0)));
    // Piano, lid up, at the left; its player has his back half to us.
    let x = c - 2.05;
    for (px, pz) in [(-0.62, -0.25), (0.52, -0.28), (-0.05, -0.95)] {
        b.push(Part::new(INK).add(Prim::bone(v(x + px, up, pz), v(x + px, up + 0.60, pz), 0.035, 0.06, 0.0)));
    }
    b.push(Part::new(INK).add(Prim::new(Shape::Box(v(0.72, 0.13, 0.22), 0.02), M3::ID, v(x, up + 0.70, -0.34), 0.0)).add(Prim::new(Shape::Cyl(0.13, 0.46, 0.02), M3::ID, v(x - 0.16, up + 0.70, -0.72), 0.05)));
    b.tilt(INK, v(x - 0.10, up + 1.23, -0.76), v(0.78, 0.018, 0.44), M3::rot_z(0.42).mul(&M3::rot_x(0.10)));
    b.rod(PAPER, v(x + 0.50, up + 0.84, -0.60), v(x + 0.44, up + 1.36, -0.62), 0.014);
    b.bx(PAPER, [x - 0.62, up + 0.83, -0.16], [x + 0.62, up + 0.86, -0.08]);
    for i in 0..9 {
        let k = x - 0.56 + i as f32 * 0.14;
        b.bx(INK, [k, up + 0.855, -0.16], [k + 0.05, up + 0.875, -0.11]);
    }
    player(b, x + 0.98, up + 0.56, -0.40, -0.10);
    b.cy(RED, v(x + 0.98, up + 0.42, -0.40), 0.05, 0.20);
    b.rod(PAPER, v(x + 0.98, up, -0.40), v(x + 0.98, up + 0.40, -0.40), 0.03);
    // Drums at the right.
    let x = c + 1.75;
    player(b, x + 0.05, up + 0.60, -0.95, 0.04);
    let flat = M3::rot_x(90.0 * DEG);
    b.push(Part::new(RED).add(Prim::new(Shape::Cyl(0.18, 0.40, 0.02), flat, v(x, up + 0.40, -0.52), 0.0)));
    let skin = Part::new(PAPER).add(Prim::new(Shape::Cyl(0.02, 0.36, 0.005), flat, v(x, up + 0.40, -0.34), 0.0));
    b.push(skin);
    b.neon(INK, p.str("band", "VANE"), x, up + 0.31, -0.325, 0.18, 0.017);
    for (dx, y, r, m) in [(-0.50, 0.62, 0.20, RED), (0.48, 0.60, 0.22, RED), (-0.02, 0.93, 0.15, RED)] {
        b.cy(m, v(x + dx, up + y, -0.56), 0.10, r);
        b.cy(PAPER, v(x + dx, up + y + 0.105, -0.56), 0.012, r * 0.96);
    }
    for (dx, y, a) in [(-0.78, 1.26, 0.22f32), (0.80, 1.20, -0.26)] {
        b.rod(STEEL, v(x + dx, up, -0.66), v(x + dx, up + y, -0.66), 0.014);
        b.push(Part::new(STEEL).add(Prim::new(Shape::Cyl(0.008, 0.27, 0.004), M3::rot_z(a), v(x + dx, up + y, -0.66), 0.0)));
    }
    // A bass that is taller than whoever plays it.
    let x = c + 3.0;
    if x < w - 0.3 {
        player(b, x + 0.30, up + 0.74, -0.86, -0.06);
        let r = M3::rot_z(0.14);
        let o = v(x, up + 0.42, -0.58);
        b.push(Part::new(WOOD).add(Prim::new(Shape::Ellipsoid(v(0.33, 0.36, 0.13)), r, o, 0.0)).add(Prim::new(Shape::Ellipsoid(v(0.25, 0.27, 0.12)), r, o + r.y * 0.52, 0.06)));
        b.rod(INK, o + r.y * 0.55 + v(0.0, 0.0, 0.13), o + r.y * 1.50 + v(0.0, 0.0, 0.06), 0.03);
        b.ball(INK, o + r.y * 1.54, v(0.055, 0.075, 0.05));
        b.bx(PAPER, [x - 0.12, up + 0.50, -0.46], [x + 0.06, up + 0.53, -0.43]);
    }
    // The microphone, dead centre.
    b.cy(INK, v(c, up + 0.02, -0.34), 0.02, 0.17);
    b.rod(STEEL, v(c, up, -0.34), v(c, up + 1.30, -0.34), 0.016);
    b.push(Part::new(STEEL).add(Prim::new(Shape::Ellipsoid(v(0.075, 0.115, 0.065)), M3::rot_x(-0.3), v(c, up + 1.40, -0.32), 0.0)));
    b.tilt(INK, v(c, up + 1.40, -0.26), v(0.05, 0.012, 0.03), M3::ID);
    // Footlights.
    let n = (w / 0.66) as i32;
    for i in 0..n {
        let x = (i as f32 + 0.5) * w / n as f32;
        b.push(Part::new(PAPER).add(Prim::new(Shape::Ellipsoid(v(0.15, 0.13, 0.09)), M3::ID, v(x, up, 0.12), 0.0)).slab(v(0.0, up, 0.0), v(0.0, 1.0, 0.0), 0.0, 0.2));
        b.ball(LAMP, v(x, up + 0.05, 0.03), v(0.07, 0.05, 0.04));
    }
    // Two stage curtains, tied back, and the name in lights.
    for s in [-1.0f32, 1.0] {
        let edge = if s < 0.0 { 0.10 } else { w - 0.10 };
        for i in 0..5 {
            let x = edge - s * i as f32 * 0.17;
            b.push(Part::new(CLOTH).add(Prim::bone(v(x, 3.5, -0.24), v(edge - s * i as f32 * 0.09, 1.42, -0.20), 0.14, 0.085, 0.0)).add(Prim::bone(v(edge - s * i as f32 * 0.09, 1.42, -0.20), v(edge - s * i as f32 * 0.13, up, -0.22), 0.085, 0.13, 0.02)));
        }
        b.tilt(PAPER, v(edge - s * 0.16, 1.42, -0.09), v(0.30, 0.045, 0.05), M3::rot_z(s * 0.16));
    }
    let n = (w / 1.3) as i32;
    for i in 0..n {
        swag(b, i as f32 * w / n as f32, (i + 1) as f32 * w / n as f32, 3.02, -0.10, 0.34);
    }
    if !p.str("sign", "").is_empty() {
        b.neon(NEON, p.str("sign", ""), c, 1.98, -0.04, 0.33, 0.026);
    }
}

/// The long bar, lit from behind its bottles.
pub(super) fn bar(b: &mut B, p: &Piece) {
    let w = b.w;
    parlour(b, 0.0, 0.42);
    parlour(b, w - 0.42, w);
    b.wall(WALL, 0.42, 2.66, w - 0.42, 3.95, 0.0, Bump::Tile(0.36, 0.62));
    let (x0, x1) = (0.42, w - 0.42);
    b.bx(PANE, [x0, 0.9, -0.62], [x1, 2.66, -0.58]).bump = Bump::Tile(0.46, 0.40);
    for x in [x0 - 0.02, x1 - 0.06] {
        b.bx(WOOD2, [x, 0.0, -0.6], [x + 0.08, 2.72, 0.06]);
    }
    b.bx(WOOD2, [x0 - 0.06, 2.62, -0.6], [x1 + 0.06, 2.76, 0.14]);
    // Two shelves, no two bottles the same height.
    for s in 0..2 {
        let y = 1.30 + s as f32 * 0.46;
        b.bx(WOOD2, [x0, y - 0.04, -0.58], [x1, y, -0.36]);
        let mut x = x0 + 0.16;
        while x < x1 - 0.12 {
            let h = b.r.range(0.24, 0.36);
            let m = [INK, LEAF, RED, INK, GLASS, FRUIT, INK][(b.r.range(0.0, 6.99)) as usize];
            if (x - w * 0.56).abs() > 0.36 || s > 0 {
                bottle(b, x, y, -0.46, h, m);
            }
            x += b.r.range(0.15, 0.27);
        }
    }
    b.keeper(w * 0.56, 0.72, -0.30, false);
    // The counter: padded front, brass rail, a row of seats.
    b.bx(CLOTH, [x0 + 0.02, 0.10, -0.10], [x1 - 0.02, 0.90, 0.16]);
    let n = ((x1 - x0) / 0.44) as i32;
    for i in 0..n {
        for j in 0..2 {
            let x = x0 + (i as f32 + 0.5 + 0.5 * (j % 2) as f32) * (x1 - x0) / n as f32;
            if x < x1 - 0.1 {
                b.ball(PAPER, v(x, 0.34 + 0.32 * j as f32, 0.165), v(0.024, 0.024, 0.015));
            }
        }
    }
    b.bx(WOOD2, [x0 - 0.08, 0.90, -0.24], [x1 + 0.08, 0.99, 0.28]);
    b.bx(PAPER, [x0 - 0.08, 0.93, 0.27], [x1 + 0.08, 0.965, 0.30]);
    b.rod(PAPER, v(x0, 0.18, 0.30), v(x1, 0.18, 0.30), 0.026);
    let n = ((x1 - x0) / 0.82) as i32;
    for i in 0..n {
        let x = x0 + (i as f32 + 0.5) * (x1 - x0) / n as f32;
        b.cy(RED, v(x, 0.66, 0.52), 0.05, 0.18);
        b.rod(PAPER, v(x, 0.05, 0.52), v(x, 0.62, 0.52), 0.028);
        b.cy(PAPER, v(x, 0.03, 0.52), 0.025, 0.15);
        if i % 2 == 0 {
            // Somebody left in a hurry.
            let g = x + 0.24;
            b.push(Part::new(GLASS).add(Prim::bone(v(g, 1.13, 0.12), v(g, 1.20, 0.12), 0.012, 0.075, 0.0)).slab(v(0.0, 1.2, 0.0), v(0.0, 1.0, 0.0), -0.1, 0.0));
            b.rod(GLASS, v(g, 1.0, 0.12), v(g, 1.13, 0.12), 0.010);
        }
    }
    for i in 0..2 {
        let x = x0 + (0.25 + 0.5 * i as f32) * (x1 - x0);
        b.rod(INK, v(x, 2.6, 0.02), v(x, 2.34, 0.02), 0.012);
        b.push(Part::new(LAMP).add(Prim::bone(v(x, 2.16, 0.02), v(x, 2.32, 0.02), 0.15, 0.05, 0.0)).slab(v(0.0, 2.2, 0.0), v(0.0, 1.0, 0.0), -0.05, 0.2));
    }
    if !p.str("sign", "").is_empty() {
        b.neon(NEON, p.str("sign", ""), w * 0.5, 2.18, -0.30, 0.30, 0.026);
    }
}

/// A round booth: buttoned leather, a table laid for two, and the sea outside.
pub(super) fn booth(b: &mut B, p: &Piece) {
    let w = b.w;
    let c = w * 0.5;
    parlour(b, 0.0, w);
    // Portholes on the night.
    let flat = M3::rot_x(90.0 * DEG);
    for s in [-1.0f32, 1.0] {
        let x = c + s * w * 0.27;
        b.push(Part::new(PAPER).add(Prim::new(Shape::Torus(0.36, 0.055), flat, v(x, 1.92, 0.03), 0.0)));
        b.push(Part::new(VOID).add(Prim::new(Shape::Cyl(0.03, 0.34, 0.0), flat, v(x, 1.92, 0.0), 0.0)));
        for i in 0..6 {
            let a = i as f32 * 60.0 * DEG;
            b.ball(TRIM, v(x + a.cos() * 0.36, 1.92 + a.sin() * 0.36, 0.085), v(0.022, 0.022, 0.015));
        }
        // Moon on the water, three strokes of it.
        for i in 0..3 {
            let l = 0.17 - 0.04 * i as f32;
            b.bx(PAPER, [x - l + 0.05 * i as f32, 1.70 + 0.08 * i as f32, 0.02], [x + l, 1.715 + 0.08 * i as f32, 0.045]);
        }
    }
    shade(b, c, 1.72, 0.20);
    b.rod(PAPER, v(c, 1.50, 0.0), v(c, 1.52, 0.20), 0.018);
    // The seat goes round the table.
    let r = (w * 0.40).min(1.30);
    let n = 11;
    for i in 0..n {
        let a = (i as f32 / (n - 1) as f32) * std::f32::consts::PI;
        let (x, z) = (c + a.cos() * r, 0.36 - a.sin() * 0.30);
        b.push(Part::new(CLOTH).add(Prim::bone(v(x, 0.42, z), v(x, 1.04, z - 0.03), 0.17, 0.15, 0.0)));
        b.ball(PAPER, v(x, 0.88, z + 0.155), v(0.022, 0.022, 0.014));
    }
    b.push(Part::new(CLOTH).add(Prim::new(Shape::Box(v(r, 0.12, 0.20), 0.05), M3::ID, v(c, 0.42, 0.30), 0.0)));
    b.bx(DARK, [c - r, 0.0, 0.10], [c + r, 0.30, 0.42]);
    b.push(Part::new(PAPER).add(Prim::bone(v(c, 0.30, 0.66), v(c, 0.72, 0.62), 0.50, 0.42, 0.0)).slab(v(0.0, 0.75, 0.0), v(0.0, 1.0, 0.0), -0.55, 0.0)).bump = Bump::Folds(0.02, 9.0);
    b.cy(PAPER, v(c, 0.765, 0.62), 0.018, 0.44);
    shade(b, c - 0.10, 1.00, 0.62);
    b.cy(STEEL, v(c + 0.24, 0.88, 0.66), 0.10, 0.085);
    let t = M3::rot_z(-0.35);
    b.push(Part::new(LEAF).add(Prim::bone(v(c + 0.22, 0.90, 0.66), v(c + 0.22, 0.90, 0.66) + t.y * 0.32, 0.05, 0.022, 0.0)));
    if !p.str("sign", "").is_empty() {
        b.sign(PAPER, INK, p.str("sign", ""), c, 2.46, 0.08, 0.17, 0.09);
    }
}

/// Way in: two doors with round windows, a coat check, a very large fish.
pub(super) fn foyer(b: &mut B, p: &Piece) {
    let w = b.w;
    parlour(b, 0.0, w);
    let d = 1.05;
    b.bx(PAPER, [d - 0.86, 0.0, 0.0], [d + 0.86, 2.42, 0.10]);
    b.bx(TRIM, [d - 0.76, 0.0, 0.0], [d + 0.76, 2.32, 0.13]);
    let flat = M3::rot_x(90.0 * DEG);
    for s in [-1.0f32, 1.0] {
        let x = d + s * 0.36;
        b.bx(CLOTH, [x - 0.335, 0.03, 0.0], [x + 0.335, 2.26, 0.17]);
        b.push(Part::new(PAPER).add(Prim::new(Shape::Torus(0.19, 0.032), flat, v(x, 1.62, 0.18), 0.0)));
        b.push(Part::new(PANE).add(Prim::new(Shape::Cyl(0.02, 0.18, 0.0), flat, v(x, 1.62, 0.165), 0.0)));
        b.bx(PAPER, [x - 0.30, 0.10, 0.16], [x + 0.30, 0.34, 0.185]);
        b.rod(PAPER, v(d + s * 0.07, 0.92, 0.23), v(d + s * 0.07, 1.26, 0.23), 0.02);
    }
    // The one that got away, didn't.
    if w > 3.4 {
        let x = (d + 0.86 + w) * 0.5;
        b.push(Part::new(WOOD2).add(Prim::new(Shape::Ellipsoid(v(0.80, 0.30, 0.05)), M3::ID, v(x, 1.94, 0.02), 0.0)));
        b.fish(v(x - 0.03, 1.95, 0.13), 1.15, M3::rot_z(0.10), FISH);
        b.bx(PAPER, [x - 0.20, 1.52, 0.02], [x + 0.20, 1.60, 0.06]);
        shade(b, x - 0.55, 1.46, 0.16);
        shade(b, x + 0.55, 1.46, 0.16);
    }
    if !p.str("sign", "").is_empty() {
        b.neon(NEON, p.str("sign", ""), d, 2.04, 0.24, 0.17, 0.020);
    }
}

/// Potted palms, standing before the fight as shapes in ink.
pub(super) fn palm(b: &mut B) {
    let x = 0.9;
    b.push(Part::new(TRIM).add(Prim::bone(v(x, 0.05, 0.0), v(x, 0.44, 0.0), 0.17, 0.25, 0.0)).slab(V3::ZERO, v(0.0, 1.0, 0.0), 0.0, 0.46));
    let top = v(x + 0.05, 1.06, 0.0);
    b.push(Part::new(WOOD2).add(Prim::bone(v(x, 0.4, 0.0), top, 0.06, 0.045, 0.0)));
    for i in 0..11 {
        let a = (i as f32 / 10.0 - 0.5) * 3.7;
        let l = b.r.range(0.62, 0.95);
        let n = 5;
        let at = |k: i32| {
            let t = k as f32 / n as f32;
            top + v(a.sin() * l * t, a.cos() * l * t * 0.8 + 0.22 * t - 0.52 * t * t, 0.12 * (a * 3.0).cos() * t)
        };
        let ps: Vec<Prim> = (0..n).map(|k| Prim::bone(at(k), at(k + 1), 0.052 * (1.0 - k as f32 * 0.17), 0.052 * (0.83 - k as f32 * 0.17), 0.0)).collect();
        b.push(Part::new(LEAF).all(&ps));
    }
}
/// Brass posts and a red rope: nobody gets past.
pub(super) fn ropes(b: &mut B) {
    for i in 0..3 {
        let x = 0.3 + i as f32 * 1.1;
        b.cy(PAPER, v(x, 0.03, 0.0), 0.03, 0.17);
        b.rod(PAPER, v(x, 0.05, 0.0), v(x, 0.86, 0.0), 0.028);
        b.ball(PAPER, v(x, 0.92, 0.0), v(0.055, 0.055, 0.055));
        if i > 0 {
            b.cable(RED, v(x - 1.1, 0.80, 0.0), v(x, 0.80, 0.0), 0.24, 0.036);
        }
    }
}
