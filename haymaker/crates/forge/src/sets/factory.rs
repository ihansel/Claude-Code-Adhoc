//! A place where fish go into tins: white tile, black iron, sulphur light and far too many tins.

use super::*;

/// A tin with a band of label round it.
fn tin(b: &mut B, x: f32, y: f32, z: f32, r: f32, h: f32, label: u8, body_: u8) {
    let body = Prim::new(Shape::Cyl(h * 0.5, r, 0.01), M3::ID, v(x, y + h * 0.5, z), 0.0);
    let band = Prim::new(Shape::Box(v(r * 3.0, h * 0.30, r * 3.0), 0.0), M3::ID, v(x, y + h * 0.5, z), 0.0);
    let face = Prim::new(Shape::Ellipsoid(v(r * 0.52, h * 0.22, r)), M3::ID, v(x, y + h * 0.52, z + r), 0.0);
    let eye = |s: f32| Prim::new(Shape::Ellipsoid(v(r * 0.10, h * 0.045, r)), M3::ID, v(x + s * r * 0.20, y + h * 0.55, z + r), 0.0);
    b.push(Part::new(body_).add(body).decal(band, label).decal(face, PAPER).decal(eye(1.0), INK).decal(eye(-1.0), INK));
}
/// Tins in a heap that somebody was proud of. Black labels, and a red one for
/// the crown: whoever fights in front of them is the colour here.
fn heap(b: &mut B, c: f32, z: f32, rows: i32, r: f32) {
    let h = r * 2.1;
    for k in 0..rows {
        for i in 0..rows - k {
            tin(b, c + (i as f32 - (rows - k - 1) as f32 * 0.5) * r * 2.06, k as f32 * h, z, r, h, if k == rows - 1 { RED } else { INK }, if k == rows - 1 { STEEL } else { IRON });
        }
    }
}
/// A tall window of small panes, some of them out.
fn window(b: &mut B, x0: f32, x1: f32, y0: f32, y1: f32) {
    b.bx(IRON, [x0 - 0.05, y0 - 0.05, -0.02], [x1 + 0.05, y1 + 0.05, 0.05]);
    let (nx, ny) = ((((x1 - x0) / 0.34).round() as i32).max(1), (((y1 - y0) / 0.40).round() as i32).max(1));
    let (sx, sy) = ((x1 - x0) / nx as f32, (y1 - y0) / ny as f32);
    for i in 0..nx {
        for j in 0..ny {
            let m = if b.r.chance(0.10) { VOID } else if b.r.chance(0.2) { GLASS } else { PANE };
            let (a, c) = (x0 + i as f32 * sx, y0 + j as f32 * sy);
            b.bx(m, [a + 0.02, c + 0.02, 0.03], [a + sx - 0.02, c + sy - 0.02, 0.065]);
        }
    }
}
/// A cooking vat as tall as a man, on legs over its fire.
fn vat(b: &mut B, x: f32, z: f32, r: f32) {
    let y0 = 0.52;
    let y1 = 1.92;
    for s in [-1.0f32, 1.0] {
        b.rod(IRON, v(x + s * r * 0.72, 0.0, z + r * 0.5), v(x + s * r * 0.66, y0 + 0.1, z + r * 0.4), 0.05);
    }
    b.push(Part::new(STEEL).add(Prim::new(Shape::Cyl((y1 - y0) * 0.5, r, 0.05), M3::ID, v(x, (y0 + y1) * 0.5, z), 0.0)).add(Prim::new(Shape::Ellipsoid(v(r * 0.98, 0.20, r * 0.98)), M3::ID, v(x, y0 + 0.06, z), 0.04)));
    for y in [y0 + 0.22, (y0 + y1) * 0.5, y1 - 0.14] {
        b.cy(IRON, v(x, y, z), 0.035, r + 0.025);
    }
    // The lid, its wheel, and the chimney.
    b.push(Part::new(STEEL).add(Prim::new(Shape::Ellipsoid(v(r * 1.02, 0.34, r * 1.02)), M3::ID, v(x, y1, z), 0.0)).cut(Cut::Plane(v(0.0, -1.0, 0.0), -y1)));
    b.rod(IRON, v(x + r * 0.4, y1 + 0.2, z), v(x + r * 0.4, 3.95, z), 0.11);
    b.cy(IRON, v(x + r * 0.4, 2.75, z), 0.05, 0.16);
    // A gauge, well into the red.
    let g = v(x - r * 0.30, 1.42, z + r * 0.98);
    b.push(Part::new(IRON).add(Prim::new(Shape::Cyl(0.05, 0.19, 0.01), M3::rot_x(90.0 * DEG), g, 0.0)));
    let dial = Prim::new(Shape::Cyl(0.02, 0.155, 0.004), M3::rot_x(90.0 * DEG), g + v(0.0, 0.0, 0.045), 0.0);
    let q = b.push(Part::new(PAPER).add(dial));
    q.decals.push(Decal { vol: Prim::new(Shape::Box(v(0.09, 0.09, 0.2), 0.0), M3::ID, g + v(0.10, -0.03, 0.05), 0.0), mat: RED });
    q.decals.push(Decal { vol: Prim::bone(g + v(-0.02, 0.0, 0.05), g + v(0.11, 0.04, 0.05), 0.013, 0.010, 0.0), mat: INK });
    b.push(Part::new(RED).add(Prim::new(Shape::Torus(0.15, 0.028), M3::rot_x(90.0 * DEG), v(x + r * 0.42, 1.02, z + r + 0.05), 0.0)));
    b.rod(RED, v(x + r * 0.42 - 0.14, 1.02, z + r + 0.05), v(x + r * 0.42 + 0.14, 1.02, z + r + 0.05), 0.018);
    b.rod(IRON, v(x + r * 0.42, 1.02, z + r - 0.08), v(x + r * 0.42, 1.02, z + r + 0.05), 0.03);
    // The fire it stands on.
    b.bx(DARK, [x - r * 0.62, 0.0, z - r * 0.3], [x + r * 0.62, 0.30, z + r * 0.55]);
    b.bx(LAMP, [x - r * 0.48, 0.07, z + r * 0.55 - 0.02], [x + r * 0.48, 0.22, z + r * 0.55 + 0.015]);
    for i in 0..4 {
        let q = x - r * 0.36 + i as f32 * r * 0.24;
        b.bx(DARK, [q - 0.025, 0.05, z + r * 0.55], [q + 0.025, 0.24, z + r * 0.55 + 0.03]);
    }
}

/// One wall of it. `show`: `vats`, `hooks`, `tins`, `office` or `gate`.
pub(super) fn factory(b: &mut B, p: &Piece) {
    let w = b.w;
    b.wall(WALL, 0.0, 1.16, w, 3.95, 0.0, Bump::Brick(0.34, 0.15));
    b.wall(PAPER, 0.0, 0.0, w, 1.16, 0.03, Bump::Tile(0.24, 0.18));
    b.bx(RED, [0.0, 1.13, 0.0], [w, 1.21, 0.05]);
    for x in [0.0, w - 0.20] {
        b.bx(IRON, [x, 0.0, 0.0], [x + 0.20, 3.95, 0.14]);
        for k in 0..8 {
            b.ball(STEEL, v(x + 0.10, 0.3 + k as f32 * 0.48, 0.14), v(0.022, 0.022, 0.012));
        }
    }
    b.bx(IRON, [0.0, 3.52, 0.0], [w, 3.66, 0.20]);
    let c = w * 0.5;
    match p.str("show", "tins") {
        "vats" => {
            window(b, 0.45, w - 0.45, 2.25, 3.35);
            let n = ((w - 0.5) / 1.70).max(1.0) as i32;
            for i in 0..n {
                vat(b, c + (i as f32 - (n - 1) as f32 * 0.5) * 1.70, 0.22, 0.62);
            }
            b.rod(RUST, v(0.0, 2.10, 0.12), v(w, 2.10, 0.12), 0.07);
        }
        "hooks" => {
            // The day's catch going past on a chain, and one who asked too much.
            window(b, 0.45, w - 0.45, 2.55, 3.35);
            b.rod(IRON, v(0.0, 2.42, 0.42), v(w, 2.42, 0.42), 0.045);
            let n = (w / 0.62) as i32;
            for i in 0..n {
                let x = (i as f32 + 0.5) * w / n as f32;
                b.rod(IRON, v(x, 2.42, 0.42), v(x, 2.20, 0.42), 0.018);
                if i == n / 2 {
                    // A pair of boots.
                    for s in [-1.0f32, 1.0] {
                        b.push(Part::new(INK).add(Prim::bone(v(x + s * 0.10, 2.14, 0.42), v(x + s * 0.13, 1.72, 0.42), 0.085, 0.075, 0.0)).add(Prim::bone(v(x + s * 0.13, 1.70, 0.42), v(x + s * 0.13 + 0.17, 1.66, 0.50), 0.085, 0.070, 0.05)));
                    }
                    continue;
                }
                let l = b.r.range(0.95, 1.28);
                b.fish(v(x, 2.18 - l * 0.55, 0.42), l, M3::rot_z(-90.0 * DEG), if i % 4 == 1 { FISH2 } else { FISH });
            }
            b.bx(STEEL, [0.4, 0.0, 0.10], [w - 0.4, 0.62, 0.52]);
            b.bx(ICE, [0.45, 0.60, 0.14], [w - 0.45, 0.70, 0.48]).bump = Bump::Rough(1.6, 24.0);
        }
        "office" => {
            // The window upstairs, and whoever is always in it.
            let (x0, x1) = (c - 1.35, c + 1.35);
            b.bx(IRON, [x0 - 0.10, 2.02, 0.0], [x1 + 0.10, 3.44, 0.28]);
            b.bx(LAMP, [x0, 2.12, 0.26], [x1, 3.34, 0.30]);
            let k = v(c + 0.35, 2.10, 0.33);
            let shape = Part::new(INK)
                .add(Prim::new(Shape::Ellipsoid(v(0.44, 0.52, 0.02)), M3::ID, k + v(0.0, 0.12, 0.0), 0.0))
                .add(Prim::new(Shape::Ellipsoid(v(0.17, 0.20, 0.02)), M3::ID, k + v(0.0, 0.72, 0.0), 0.05))
                .add(Prim::new(Shape::Ellipsoid(v(0.13, 0.12, 0.02)), M3::ID, k + v(0.02, 0.96, 0.0), 0.02))
                .add(Prim::bone(k + v(-0.3, 0.42, 0.0), k + v(-0.62, 0.10, 0.0), 0.10, 0.07, 0.04))
                .cut(Cut::Plane(v(0.0, -1.0, 0.0), -2.12));
            b.push(shape);
            for i in 1..4 {
                let x = x0 + (x1 - x0) * i as f32 / 4.0;
                b.bx(IRON, [x - 0.03, 2.10, 0.28], [x + 0.03, 3.36, 0.36]);
            }
            b.bx(IRON, [x0, 2.70, 0.28], [x1, 2.75, 0.36]);
            heap(b, 0.95, 0.40, 4, 0.17);
            heap(b, w - 0.95, 0.40, 4, 0.17);
            b.sign(RED, INK, p.str("sign", "NO SITTING DOWN"), c, 0.98, 0.10, 0.25, 0.12);
        }
        "gate" => {
            // The way in: a mouth, painted by somebody with a sense of humour.
            let (x0, x1) = (c - 1.55, c + 1.55);
            let top = 2.04;
            b.bx(INK, [x0, 0.0, 0.0], [x1, top, 0.05]);
            for i in 0..9 {
                let x = x0 + (i as f32 + 0.5) * (x1 - x0) / 9.0;
                let l = 0.34 + 0.10 * (i % 2) as f32;
                b.push(Part::new(PAPER).add(Prim::bone(v(x, top - 0.02, 0.08), v(x, top - 0.02 - l, 0.08), 0.165, 0.006, 0.0)).slab(v(0.0, 0.0, 0.08), v(0.0, 0.0, 1.0), -0.03, 0.03));
                b.push(Part::new(PAPER).add(Prim::bone(v(x, 0.02, 0.08), v(x, 0.02 + l * 0.7, 0.08), 0.15, 0.006, 0.0)).slab(v(0.0, 0.0, 0.08), v(0.0, 0.0, 1.0), -0.03, 0.03).cut(Cut::Plane(v(0.0, -1.0, 0.0), 0.0)));
            }
            b.bx(RED, [x0 - 0.14, 0.0, 0.0], [x0, top + 0.14, 0.14]);
            b.bx(RED, [x1, 0.0, 0.0], [x1 + 0.14, top + 0.14, 0.14]);
            b.bx(RED, [x0 - 0.14, top, 0.0], [x1 + 0.14, top + 0.16, 0.14]);
            let s = p.str("sign", p.str("words", "CANNING CO."));
            let cap = ((w - 0.9) / letter::measure(s).max(1.0) * 6.0).min(0.34);
            b.sign(RED, PAPER, s, c, 2.32, 0.12, cap, 0.14);
            for s in [-1.0f32, 1.0] {
                b.gooseneck(c + s * (x1 - x0) * 0.32, 3.05, 0.18);
            }
        }
        _ => {
            window(b, 0.45, w - 0.45, 2.25, 3.35);
            b.bx(WOOD2, [0.4, 1.46, 0.02], [w - 0.4, 1.52, 0.42]);
            let n = ((w - 1.2) / 0.36) as i32;
            for i in 0..n {
                if b.r.chance(0.82) {
                    tin(b, 0.65 + i as f32 * 0.36, 1.52, 0.24, 0.15, 0.33, if i % 5 == 2 { RED } else { INK }, if i % 5 == 2 { STEEL } else { IRON });
                }
            }
            heap(b, c - 0.2, 0.42, 5, 0.19);
            if w > 4.2 {
                heap(b, w - 1.05, 0.46, 3, 0.19);
            }
        }
    }
}

/// Hooks and chain hanging before the fight, in ink.
pub(super) fn chains(b: &mut B) {
    for i in 0..3 {
        let x = 0.25 + i as f32 * 0.52;
        let low = 2.15 + 0.35 * ((i * 2 + 1) % 3) as f32;
        let mut y = 4.6;
        while y > low {
            let flat = ((y * 10.0) as i32) % 2 == 0;
            b.push(Part::new(IRON).add(Prim::new(Shape::Torus(0.055, 0.018), if flat { M3::rot_x(90.0 * DEG) } else { M3::rot_z(90.0 * DEG) }, v(x, y, 0.0), 0.0)));
            y -= 0.10;
        }
        let n = 7;
        let at = |k: i32| {
            let a = k as f32 / n as f32 * 4.0 - 0.6;
            v(x - 0.13 * a.sin(), low - 0.16 - 0.13 * a.cos().mul_add(-1.0, 0.0), 0.0)
        };
        let ps: Vec<Prim> = (0..n).map(|k| Prim::bone(at(k), at(k + 1), 0.034 * (1.0 - 0.09 * k as f32), 0.034 * (0.91 - 0.09 * k as f32), 0.0)).collect();
        b.push(Part::new(IRON).all(&ps));
    }
}
