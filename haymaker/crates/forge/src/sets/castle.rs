//! Before gunpowder: curtain walls and gates, a hall, a village at the foot of
//! them, and the wood it was all cut from.
//!
//! The colours are the usual ones: `wall` (the piece's `color`) is the
//! masonry, `stone` its dressings, `awn` and `awn2` (the piece's `awning`) the
//! livery on whatever hangs, `leaf` what grows, `lamp` whatever burns.

use super::*;

/// Dressed blocks, two feet by one.
const ASHLAR: Bump = Bump::Brick(0.60, 0.29);
const UP: V3 = v3(0.0, 1.0, 0.0);
/// Lays a disc against the wall.
fn flat() -> M3 {
    M3::rot_x(90.0 * DEG)
}

/// Teeth along the top of a wall between `x0` and `x1`, standing on `y`, each
/// under a coping of its own.
fn teeth(b: &mut B, x0: f32, x1: f32, y: f32, z: [f32; 2]) {
    // Always a tooth at either end, and gaps a little narrower than the teeth.
    let n = (((x1 - x0) - 0.58) / 1.02).round().max(1.0) as i32;
    let step = (x1 - x0 - 0.58) / n as f32;
    for i in 0..=n {
        let x = x0 + i as f32 * step;
        b.bx(WALL, [x, y - 0.02, z[0]], [x + 0.58, y + 0.52, z[1]]).bump = ASHLAR;
        b.bx(STONE, [x - 0.04, y + 0.50, z[0] - 0.05], [x + 0.62, y + 0.61, z[1] + 0.05]);
    }
}
/// A slit for an archer: narrow outside, with a cross to it.
fn slit(b: &mut B, x: f32, y: f32, z: f32) {
    b.bx(STONE, [x - 0.17, y - 0.44, z - 0.05], [x + 0.17, y + 0.46, z + 0.035]);
    b.bx(INK, [x - 0.040, y - 0.36, z], [x + 0.040, y + 0.38, z + 0.045]);
    b.bx(INK, [x - 0.110, y + 0.02, z], [x + 0.110, y + 0.095, z + 0.045]);
}
/// Flames: a few tongues of `lamp`, `s` metres tall, with their feet at `c`.
fn fire(b: &mut B, c: V3, s: f32) {
    let mut p = Part::new(LAMP).add(Prim::new(Shape::Ellipsoid(v(s * 0.26, s * 0.22, s * 0.22)), M3::ID, c + v(0.0, s * 0.16, 0.0), 0.0));
    for (x, h, lean) in [(0.0f32, 1.0f32, 0.10f32), (-0.15, 0.62, -0.12), (0.16, 0.70, 0.14)] {
        p = p.add(Prim::bone(c + v(x * s, s * 0.16, 0.0), c + v((x + lean) * s, h * s, 0.0), s * 0.15, s * 0.010, s * 0.09));
    }
    b.push(p);
}
/// A torch in an iron ring, leaning off the wall.
pub(super) fn torch(b: &mut B, x: f32, y: f32, z: f32) {
    b.bx(IRON, [x - 0.05, y - 0.14, z - 0.01], [x + 0.05, y + 0.12, z + 0.03]);
    b.rod(IRON, v(x, y - 0.04, z), v(x, y, z + 0.17), 0.018);
    b.push(Part::new(IRON).add(Prim::new(Shape::Torus(0.052, 0.013), M3::rot_x(20.0 * DEG), v(x, y, z + 0.19), 0.0)));
    let (a, t) = (v(x, y - 0.24, z + 0.10), v(x, y + 0.26, z + 0.28));
    b.push(Part::new(WOOD2).add(Prim::bone(a, t, 0.022, 0.032, 0.0)));
    b.push(Part::new(ROPE).add(Prim::bone(a.lerp(t, 0.80), t, 0.046, 0.052, 0.0)));
    fire(b, t, 0.40);
}
/// Livery hanging from a pole at `y`, `h` long and `w` either side of `x`,
/// cut to two points; `charge` is what is on it: none, pale, cross, moon, chevron.
fn hanging(b: &mut B, x: f32, y: f32, z: f32, w: f32, h: f32, charge: &str) {
    b.rod(WOOD2, v(x - w - 0.10, y, z + 0.05), v(x + w + 0.10, y, z + 0.05), 0.026);
    for s in [-1.0f32, 1.0] {
        b.ball(IRON, v(x + s * (w + 0.12), y, z + 0.05), v(0.042, 0.042, 0.042));
    }
    // Four long folds, so that the light runs down it.
    let mut p = Part::new(AWN).fine(0.026);
    for i in 0..4 {
        let t = (i as f32 + 0.5) / 4.0 * 2.0 - 1.0;
        let sway = b.r.range(-0.02, 0.02);
        p = p.add(Prim { k: 0.06, ..Prim::new(Shape::Ellipsoid(v(w * 0.36, h * 0.9, 0.040)), M3::rot_z(sway), v(x + t * w * 0.76, y - h * 0.5, z + 0.045 + 0.012 * (i & 1) as f32), 0.0) });
    }
    p = p.cut(Cut::Inside(Prim::new(Shape::Box(v(w, h * 0.5, 0.4), 0.0), M3::ID, v(x, y - h * 0.5, z), 0.0)));
    p = p.cut(Cut::Outside(Prim::new(Shape::Box(v(w * 0.56, w * 0.56, 0.5), 0.0), M3::rot_z(45.0 * DEG), v(x, y - h, z), 0.0)));
    let mut paint = vec![];
    let mut on = |c: V3, r: V3, a: f32| paint.push(Decal { vol: Prim::new(Shape::Box(r, 0.0), M3::rot_z(a), c, 0.0), mat: AWN2 });
    let m = y - h * 0.40;
    match charge {
        "pale" => on(v(x, y, z), v(w * 0.36, h * 2.0, 1.0), 0.0),
        "cross" => {
            on(v(x, m, z), v(w * 0.17, w * 0.72, 1.0), 0.0);
            on(v(x, m, z), v(w * 0.72, w * 0.17, 1.0), 0.0);
        }
        "chevron" => {
            for s in [-1.0f32, 1.0] {
                on(v(x + s * w * 0.46, m, z), v(w * 0.68, w * 0.16, 1.0), -s * 0.70);
            }
        }
        "moon" => {
            let disc = |x: f32, r: f32, m: u8| Decal { vol: Prim::new(Shape::Cyl(1.0, r, 0.0), flat(), v(x, y - h * 0.40, z), 0.0), mat: m };
            p.decals.extend([disc(x, w * 0.58, AWN2), disc(x + w * 0.24, w * 0.46, AWN)]);
        }
        _ => {}
    }
    // Hemmed in the second colour along the top.
    on(v(x, y, z), v(w * 2.0, h * 0.035, 1.0), 0.0);
    p.decals.extend(paint);
    b.push(p);
}
/// What the pieces of a castle have in common: whatever `hang`s on them, every
/// `every` metres or so, by turns: torch, banner, slit, nothing.
fn dress(b: &mut B, p: &Piece, x0: f32, x1: f32, y: f32) {
    let what: Vec<&str> = p.str("hang", "torch slit banner slit").split_whitespace().collect();
    let n = ((x1 - x0) / 1.7).floor().max(1.0) as usize;
    for i in 0..n {
        let x = x0 + (x1 - x0) * (i as f32 + 0.5) / n as f32;
        match what.get(i % what.len().max(1)).copied().unwrap_or("") {
            "torch" => torch(b, x, y - 0.12, 0.0),
            "slit" => slit(b, x, y - 0.42, 0.0),
            "banner" => hanging(b, x, y + 0.12, 0.05, 0.36, 1.35, p.str("charge", "chevron")),
            _ => {}
        }
    }
}

/// A length of curtain wall. `tall` to the wall walk in metres (1.82, which
/// keeps the teeth on the page), what
/// `hang`s on it, the `charge` on its banners, `ruin` for one that has been
/// stormed.
pub(super) fn rampart(b: &mut B, p: &Piece) {
    let (w, tall) = (b.w, p.num("tall", 1.82));
    b.wall(WALL, 0.0, 0.42, w, tall, 0.0, ASHLAR);
    // Thicker at the foot, for whoever would dig.
    b.push(Part::new(WALL).add(Prim::new(Shape::Box(v(w * 0.5, 0.34, 0.30), 0.01), M3::rot_x(-0.22), v(w * 0.5, 0.20, -0.12), 0.0))).bump = ASHLAR;
    b.bx(STONE, [0.0, 0.46, -0.1], [w, 0.56, 0.05]);
    b.bx(STONE, [0.0, tall - 0.10, -0.3], [w, tall + 0.02, 0.10]);
    // Corbels carry the walk out over the ditch.
    let n = (w / 0.55).max(1.0) as i32;
    for i in 0..n {
        let x = (i as f32 + 0.5) * w / n as f32;
        b.bx(STONE, [x - 0.075, tall - 0.30, -0.1], [x + 0.075, tall - 0.08, 0.075]);
    }
    if p.flag("ruin") {
        let mut x = 0.0;
        while x < w - 0.1 {
            let (len, h) = (b.r.range(0.35, 0.8).min(w - x), b.r.range(0.0, 0.58));
            b.bx(WALL, [x, tall, -0.34], [x + len, tall + h * h * 2.0, 0.02]).bump = ASHLAR;
            x += len;
        }
        for _ in 0..(w * 2.0) as i32 {
            let (x, h) = (b.r.range(0.1, w - 0.1), b.r.range(0.07, 0.17));
            let (z, turn) = (b.r.range(0.10, 0.46), M3::rot_y(b.r.range(0.0, 3.0)).mul(&M3::rot_z(b.r.range(-0.5, 0.5))));
            b.tilt(STONE, v(x, h * 0.7, z), v(h * 1.4, h, h), turn);
        }
    } else {
        teeth(b, 0.0, w, tall, [-0.34, 0.04]);
    }
    dress(b, p, 0.0, w, 1.55);
    b.moss(0.0, w, 0.30);
}

/// Two drum towers and the way in between them. `shut`: the portcullis is
/// down; otherwise its teeth show under the arch.
pub(super) fn gatehouse(b: &mut B, p: &Piece) {
    let (w, c) = (b.w, b.w * 0.5);
    let r = (w * 0.20).min(1.05);
    let (gap, top) = (w - 4.0 * r, 1.62);
    let half = gap * 0.5;
    let arch = |g: f32| [Prim::new(Shape::Box(v(half * 0.80 + g, top * 0.5, 0.6), 0.0), M3::ID, v(c, top * 0.5 - 0.02, 0.0), 0.0), Prim::new(Shape::Cyl(0.6, half * 0.80 + g, 0.0), flat(), v(c, top, 0.0), 0.0)];
    let hole = |p: Part, g: f32| arch(g).into_iter().fold(p, |p, q| p.cut(Cut::Outside(q)));
    let wall = Part::new(WALL).add(Prim::new(Shape::Box(v(half + 0.3, 1.80, 0.2), 0.0), M3::ID, v(c, 1.75, -0.20), 0.0));
    b.push(hole(wall, 0.0)).bump = ASHLAR;
    // Dressed stone round the arch, and the dark behind it.
    let ring = arch(0.16).into_iter().fold(Part::new(STONE), |p, q| p.add(q)).slab(v(0.0, 0.0, 0.03), v(0.0, 0.0, 1.0), -0.10, 0.05);
    b.push(hole(ring, 0.0)).bump = Bump::Tile(0.34, 0.27);
    b.bx(VOID, [c - half, 0.0, -0.62], [c + half, top + half, -0.40]);
    // Oak bars shod with iron.
    let drop = if p.flag("shut") { 0.0 } else { top + half * 0.8 - 0.62 };
    let mut grid = Part::new(IRON);
    let bars = (half * 1.6 / 0.24) as i32;
    for i in 0..=bars {
        let x = c - half * 0.80 + half * 1.6 * i as f32 / bars as f32;
        grid = grid.add(Prim::bone(v(x, drop + 0.16, -0.16), v(x, top + half, -0.16), 0.034, 0.034, 0.0)).add(Prim::bone(v(x, drop + 0.17, -0.16), v(x, drop + 0.01, -0.16), 0.038, 0.004, 0.0));
    }
    let mut y = drop + 0.34;
    while y < top + half {
        grid = grid.add(Prim::new(Shape::Box(v(half * 0.86, 0.030, 0.022), 0.004), M3::ID, v(c, y, -0.135), 0.0));
        y += 0.30;
    }
    b.push(grid.cut(Cut::Plane(UP, top + half * 0.80)));
    b.bx(STONE, [c - half - 0.1, 3.42, -0.3], [c + half + 0.1, 3.54, 0.10]);
    teeth(b, c - half - 0.05, c + half + 0.05, 3.54, [-0.34, 0.04]);
    hanging(b, c, 3.26, 0.04, (half * 0.42).min(0.42), 0.95, p.str("charge", "chevron"));
    for s in [-1.0f32, 1.0] {
        turret(b, c + s * (half + r), r, 3.72);
        slit(b, c + s * (half + r), 2.55, r * 0.98 - 0.30);
        torch(b, c + s * (half + r * 0.62), 1.42, (r * r * (1.0 - 0.38 * 0.38)).sqrt() - 0.31);
    }
    b.moss(0.0, w, 0.30);
}
/// A drum of masonry with teeth round the top, half sunk in the wall.
fn turret(b: &mut B, x: f32, r: f32, tall: f32) {
    let z = -0.30;
    let drum = Prim::new(Shape::Cyl(tall * 0.5, r, 0.0), M3::ID, v(x, tall * 0.5, z), 0.0);
    b.push(Part::new(WALL).add(drum)).bump = ASHLAR;
    b.push(Part::new(WALL).add(Prim::bone(v(x, 0.0, z), v(x, 0.62, z), r + 0.16, r + 0.01, 0.0)).cut(Cut::Plane(UP, 0.50)).cut(Cut::Plane(-UP, 0.02))).bump = ASHLAR;
    for (y, g) in [(0.52f32, 0.05f32), (tall - 0.52, 0.045), (tall - 0.05, 0.13)] {
        b.cy(STONE, v(x, y, z), 0.055, r + g);
    }
    b.push(Part::new(WALL).add(Prim::new(Shape::Cyl(0.22, r + 0.085, 0.0), M3::ID, v(x, tall - 0.28, z), 0.0))).bump = ASHLAR;
    let n = 7;
    for i in 0..n {
        let a = (i as f32 / (n - 1) as f32 - 0.5) * 2.7;
        let (sn, cs) = a.sin_cos();
        let (at, f) = (v(x + sn * r, tall + 0.24, z + cs * r), M3::rot_y(a));
        b.tilt(WALL, at, v(r * 0.155, 0.27, 0.13), f).bump = ASHLAR;
        b.tilt(STONE, at + v(0.0, 0.29, 0.0), v(r * 0.18, 0.045, 0.17), f);
    }
}
/// A round tower on its own; with a `roof`, a cone of slates.
pub(super) fn tower(b: &mut B, p: &Piece) {
    let (c, r) = (b.w * 0.5, (b.w * 0.42).min(1.9));
    let tall = p.num("tall", 3.4);
    turret(b, c, r, tall);
    if p.flag("roof") {
        b.push(Part::new(CLOTH).add(Prim::bone(v(c, tall + 0.10, -0.30), v(c, tall + r * 2.1, -0.30), r + 0.22, 0.02, 0.0)).cut(Cut::Plane(-UP, -(tall + 0.16)))).bump = Bump::Tile(0.24, 0.17);
    }
    for (y, s) in [(1.75, -0.30f32), (2.55, 0.34)] {
        b.bx(STONE, [c + s * r - 0.20, y - 0.10, 0.0], [c + s * r + 0.20, y + 0.56, r * 0.94 - 0.26]);
        b.push(Part::new(PANE).add(Prim::new(Shape::Box(v(0.10, 0.18, 0.2), 0.0), M3::ID, v(c + s * r, y + 0.16, r * 0.94 - 0.44), 0.0)).add(Prim::new(Shape::Cyl(0.2, 0.10, 0.0), flat(), v(c + s * r, y + 0.34, r * 0.94 - 0.44), 0.0)));
    }
    b.moss(0.0, b.w, 0.30);
}

/// Inside: pointed windows with the light coming through them, piers between
/// them, and whatever `hang`s there. `dark` for no light at all.
pub(super) fn hall(b: &mut B, p: &Piece) {
    let w = b.w;
    b.wall(WALL, 0.0, 0.0, w, 3.95, 0.0, ASHLAR);
    b.bx(STONE, [0.0, 0.0, 0.0], [w, 0.20, 0.10]);
    let n = (w / 2.4).round().max(1.0) as i32;
    let s = w / n as f32;
    let charge = p.str("charge", "chevron");
    for i in 0..n {
        let c = (i as f32 + 0.5) * s;
        // Two arcs that meet in a point.
        let lancet = |g: f32, m: u8, z: f32| {
            let (hw, y0, y1) = (0.36 + g, 1.45 - g, 2.50);
            let mut q = Part::new(m).add(Prim::new(Shape::Box(v(hw, 1.3, 0.06), 0.0), M3::ID, v(c, y0 + 1.3, z), 0.0));
            // Each is struck from the foot of the other, on circles so wide that
            // they still clear the sill.
            for d in [-1.0f32, 1.0] {
                q = q.cut(Cut::Inside(Prim::new(Shape::Ellipsoid(v(hw * 2.0, (y1 - y0) * 1.75, 9.0)), M3::ID, v(c + d * hw, y1 - 0.45, 0.0), 0.0)));
            }
            q
        };
        b.push(lancet(0.13, STONE, 0.0));
        b.push(lancet(0.0, if p.flag("dark") { VOID } else { PANE }, 0.03));
        b.bx(IRON, [c - 0.018, 1.45, 0.05], [c + 0.018, 3.02, 0.115]);
        for y in [1.80f32, 2.15, 2.50] {
            b.bx(IRON, [c - 0.35, y - 0.014, 0.05], [c + 0.35, y + 0.014, 0.115]);
        }
        b.bx(STONE, [c - 0.56, 1.24, 0.0], [c + 0.56, 1.36, 0.16]);
    }
    for i in 0..=n {
        let x = i as f32 * s;
        b.cy(STONE, v(x, 1.75, 0.04), 1.55, 0.15);
        b.cy(STONE, v(x, 0.16, 0.04), 0.16, 0.24);
        b.push(Part::new(STONE).add(Prim::bone(v(x, 3.06, 0.04), v(x, 3.36, 0.04), 0.14, 0.27, 0.0)));
        for d in [-1.0f32, 1.0] {
            // The ribs of a vault nobody sees the rest of.
            b.push(Part::new(STONE).add(Prim::bone(v(x, 3.40, 0.05), v(x + d * 0.62, 4.10, 0.10), 0.075, 0.075, 0.0)));
        }
        if i > 0 && i < n && p.str("hang", "torch") != "none" {
            if p.str("hang", "torch").contains("banner") && i % 2 == 0 { hanging(b, x, 2.95, 0.17, 0.32, 1.7, charge) } else { torch(b, x, 1.72, 0.18) }
        }
    }
}

/// Logs side by side with their ends sharpened, and rope round them.
pub(super) fn palisade(b: &mut B, p: &Piece) {
    let (w, tall) = (b.w, p.num("tall", 2.5));
    let mut x = 0.0;
    while x < w {
        let r = b.r.range(0.105, 0.145);
        let (h, z) = (tall + b.r.range(-0.18, 0.14), b.r.range(-0.03, 0.03));
        let q = b.push(Part::new(WOOD).add(Prim::bone(v(x + r, -0.1, z), v(x + r, h, z), r, r * 0.92, 0.0)).add(Prim::bone(v(x + r, h, z), v(x + r, h + 0.30, z), r * 0.92, 0.006, 0.0)));
        q.bump = Bump::Hair(0.35, 34.0);
        x += r * 1.95;
    }
    for y in [0.72f32, tall - 0.55] {
        b.rod(WOOD2, v(-0.05, y, 0.15), v(w + 0.05, y, 0.15), 0.066).bump = Bump::Hair(0.3, 30.0);
        for i in 0..(w / 1.3) as i32 + 1 {
            let x = 0.35 + i as f32 * 1.3;
            b.push(Part::new(ROPE).add(Prim::new(Shape::Torus(0.105, 0.024), M3::rot_z(90.0 * DEG), v(x, y, 0.13), 0.0)).add(Prim::new(Shape::Torus(0.105, 0.024), M3::rot_z(78.0 * DEG), v(x + 0.05, y, 0.13), 0.0)));
        }
    }
    dress(b, p, 0.4, w - 0.4, 1.35);
}

/// Daub between black beams under a thatch, with the lamp lit.
pub(super) fn cottage(b: &mut B, p: &Piece) {
    let (w, eave) = (b.w, 2.05);
    b.wall(WALL, 0.0, 0.34, w, 3.0, 0.0, Bump::Rough(0.22, 5.0));
    b.wall(STONE, -0.02, 0.0, w + 0.02, 0.36, 0.05, Bump::Tile(0.42, 0.18));
    let beam = |b: &mut B, a: V3, c: V3, t: f32| {
        let d = c - a;
        b.tilt(WOOD2, a.lerp(c, 0.5), v(d.len() * 0.5, t, 0.055), M3::rot_z(d.y.atan2(d.x))).bump = Bump::Hair(0.3, 26.0);
    };
    let door = if p.flag("left") { 0.95 } else { w - 0.95 };
    let n = (w / 1.15).round().max(2.0) as i32;
    beam(b, v(0.0, 0.42, 0.02), v(w, 0.42, 0.02), 0.075);
    beam(b, v(0.0, 1.32, 0.02), v(w, 1.32, 0.02), 0.06);
    for i in 0..=n {
        let x = (i as f32 * w / n as f32).clamp(0.08, w - 0.08);
        beam(b, v(x, 0.36, 0.03), v(x, eave + 0.2, 0.03), 0.075);
        if i < n && (x + 0.5 * w / n as f32 - door).abs() > 0.8 {
            let (y0, y1) = if i % 2 == 0 { (0.46, 1.28) } else { (1.28, 0.46) };
            beam(b, v(x + 0.06, y0, 0.0), v(x + w / n as f32 - 0.06, y1, 0.0), 0.05);
        }
    }
    b.bx(WOOD, [door - 0.46, 0.0, 0.0], [door + 0.46, 1.86, 0.09]).bump = Bump::Board(0.17);
    b.bx(WOOD2, [door - 0.56, 1.84, 0.0], [door + 0.56, 1.99, 0.13]);
    for y in [0.42, 1.40] {
        b.bx(IRON, [door - 0.44, y, 0.05], [door + 0.22, y + 0.07, 0.115]);
    }
    b.bx(STONE, [door - 0.62, 0.0, 0.0], [door + 0.62, 0.10, 0.42]);
    // One window for every other bay that is not the door.
    for i in 0..n {
        let x = (i as f32 + 0.5) * w / n as f32;
        if i % 2 == 0 && (x - door).abs() > 1.0 {
            b.bx(WOOD2, [x - 0.33, 1.38, 0.0], [x + 0.33, 1.98, 0.075]);
            b.bx(PANE, [x - 0.26, 1.45, 0.0], [x + 0.26, 1.91, 0.09]);
            b.bx(WOOD2, [x - 0.02, 1.42, 0.0], [x + 0.02, 1.94, 0.11]);
            b.bx(WOOD2, [x - 0.30, 1.66, 0.0], [x + 0.30, 1.70, 0.11]);
        }
    }
    // Thatch: laid in three coats, each a hand shorter than the one below.
    for i in 0..3 {
        let (y, z) = (eave + 0.04 + 0.52 * i as f32, 0.40 - 0.30 * i as f32);
        let mut q = Part::new(ROPE);
        let m = (w / 0.34) as i32 + 2;
        for k in 0..m {
            let x = -0.25 + (w + 0.5) * k as f32 / (m - 1) as f32;
            let dy = b.r.range(-0.045, 0.045);
            q = q.add(Prim { k: 0.10, ..Prim::bone(v(x, y + dy, z), v(x + 0.02, y + 0.80, z - 0.52), 0.165, 0.16, 0.0) });
        }
        b.push(q).bump = Bump::Hair(0.8, 40.0);
    }
    b.lantern(door + if p.flag("left") { 0.78 } else { -0.78 }, 1.52, 0.24, LAMP);
}

/// A tree as tall as `tall` (3.5). `bare` in winter, or when it is meant to be
/// feared; `pine` for the other kind.
pub(super) fn tree(b: &mut B, p: &Piece) {
    let (c, tall) = (b.w * 0.5, p.num("tall", 3.5));
    let bark = Bump::Hair(0.7, 22.0);
    if p.flag("pine") {
        b.push(Part::new(WOOD2).add(Prim::bone(v(c, -0.1, 0.0), v(c, tall, 0.0), 0.17, 0.03, 0.0))).bump = bark;
        let n = 6;
        for i in 0..n {
            let t = i as f32 / (n - 1) as f32;
            let (y, r) = (mix(tall * 0.24, tall * 0.92, t), mix(1.02, 0.24, t));
            let mut q = Part::new(LEAF);
            for k in 0..9 {
                let a = k as f32 * 0.698 + i as f32 * 0.4;
                let (sn, cs) = a.sin_cos();
                let l = r * b.r.range(0.82, 1.12);
                q = q.add(Prim { k: 0.10, ..Prim::bone(v(c, y + r * 0.42, 0.0), v(c + cs * l, y - r * 0.16, sn * l * 0.55), r * 0.24, 0.035, 0.0) });
            }
            b.push(q).bump = Bump::Rough(0.6, 9.0);
        }
        return;
    }
    // Roots, a trunk with a lean to it, and boughs that part and part again.
    let lean = b.r.range(-0.20, 0.20);
    let fork = v(c + lean, tall * 0.40, 0.0);
    let mut q = Part::new(WOOD2).add(Prim::bone(v(c, 0.0, 0.0), fork, 0.23, 0.165, 0.0));
    for i in 0..5 {
        let a = i as f32 * 1.05 - 0.55;
        q = q.add(Prim { k: 0.12, ..Prim::bone(v(c, 0.24, 0.0), v(c + a.cos() * 0.52, -0.05, a.sin().abs() * 0.34), 0.10, 0.035, 0.0) });
    }
    let mut tips = vec![];
    for i in 0..5 {
        let a = (i as f32 - 2.0) * 0.52 + b.r.range(-0.12, 0.12);
        let far = tall * b.r.range(0.26, 0.36);
        let m = fork + v(a.sin() * far * 0.9, a.cos() * far * 0.85, b.r.range(-0.15, 0.18));
        q = q.add(Prim { k: 0.08, ..Prim::bone(fork, m, 0.115, 0.065, 0.0) });
        for d in [-1.0f32, 1.0] {
            let a = a + d * b.r.range(0.30, 0.62);
            let t = m + v(a.sin(), a.cos().max(0.15), b.r.range(-0.2, 0.2)) * (tall * b.r.range(0.15, 0.24));
            q = q.add(Prim { k: 0.05, ..Prim::bone(m, t, 0.062, 0.016, 0.0) });
            if p.flag("bare") {
                for e in [-1.0f32, 1.0] {
                    let a = a + e * b.r.range(0.4, 0.9);
                    q = q.add(Prim { k: 0.02, ..Prim::bone(m.lerp(t, 0.6), t + v(a.sin(), a.cos().max(0.0), 0.0) * (tall * 0.10), 0.028, 0.007, 0.0) });
                }
            }
            tips.push(t);
        }
    }
    b.push(q).bump = bark;
    if p.flag("bare") {
        return;
    }
    // Leaves in clumps, so that the light finds an edge on every one.
    tips.push(fork + v(0.0, tall * 0.30, 0.16));
    for t in tips {
        let r = tall * b.r.range(0.105, 0.150);
        let mut q = Part::new(LEAF);
        for i in 0..6 {
            let a = i as f32 * 1.05 + b.r.range(-0.3, 0.3);
            let k = r * b.r.range(0.50, 0.72);
            q = q.add(Prim::new(Shape::Ellipsoid(v(k, k * 0.82, k * 0.8)), M3::ID, t + v(a.cos() * r * 0.75, a.sin() * r * 0.55, 0.05), 0.05));
        }
        b.push(q).bump = Bump::Rough(0.9, 8.0);
    }
}

/// An iron basket of fire on three legs. Stands anywhere on a wall or by itself.
pub(super) fn brazier(b: &mut B) {
    let c = v(b.w * 0.5, 0.0, 0.30);
    for i in 0..3 {
        let a = i as f32 * 2.094 + 0.52;
        b.rod(IRON, c + v(a.cos() * 0.26, 0.0, a.sin() * 0.20), c + v(a.cos() * -0.05, 0.62, a.sin() * -0.05), 0.020);
    }
    for (y, r) in [(0.60f32, 0.155f32), (0.74, 0.205), (0.88, 0.250)] {
        b.push(Part::new(IRON).add(Prim::new(Shape::Torus(r, 0.017), M3::ID, c + v(0.0, y, 0.0), 0.0)));
    }
    for i in 0..9 {
        let (sn, cs) = (i as f32 * 0.698).sin_cos();
        b.rod(IRON, c + v(cs * 0.13, 0.58, sn * 0.13), c + v(cs * 0.27, 0.95, sn * 0.27), 0.013);
    }
    b.ball(INK, c + v(0.0, 0.72, 0.0), v(0.17, 0.13, 0.17)).bump = Bump::Rough(1.0, 14.0);
    fire(b, c + v(0.0, 0.76, 0.0), 0.62);
}
/// A standard on a pole of its own, for beside a gate or a throne.
pub(super) fn banner(b: &mut B, p: &Piece) {
    let (c, tall) = (b.w * 0.5, p.num("tall", 3.3));
    b.rod(WOOD2, v(c, 0.0, 0.10), v(c, tall + 0.15, 0.10), 0.036);
    b.cy(STONE, v(c, 0.08, 0.10), 0.08, 0.24);
    b.push(Part::new(METAL).add(Prim::bone(v(c, tall + 0.12, 0.10), v(c, tall + 0.46, 0.10), 0.062, 0.004, 0.0)));
    hanging(b, c, tall, 0.12, (b.w * 0.40).min(0.52), tall * 0.62, p.str("charge", "chevron"));
}
/// Sharpened stakes leaning out of the ground at whoever is coming. A piece
/// for the front.
pub(super) fn stakes(b: &mut B) {
    let n = ((b.w - 0.2) / 0.36).max(3.0) as i32;
    for i in 0..n {
        let x = 0.15 + i as f32 * 0.36;
        let (l, a) = (b.r.range(1.1, 1.5), b.r.range(0.25, 0.60) * if i % 2 == 0 { 1.0 } else { -1.0 });
        let t = v(x + a.sin() * l, a.cos() * l, 0.0);
        b.push(Part::new(WOOD).add(Prim::bone(v(x, -0.2, 0.0), t, 0.075, 0.068, 0.0)).add(Prim::bone(t, t + v(a.sin(), a.cos(), 0.0) * 0.30, 0.068, 0.005, 0.0))).bump = Bump::Hair(0.4, 30.0);
    }
    b.rod(WOOD2, v(-0.05, 0.42, 0.10), v(b.w + 0.05, 0.50, 0.10), 0.055);
}
