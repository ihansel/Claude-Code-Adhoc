//! A night's work in a net: the bag of it, what is left of that when somebody
//! lets it go, one fish on its own, and the winch that has the other end.

use crate::look::mat;
use crate::math::*;
use crate::sdf::*;

fn p(m: u8, g: u8) -> Part {
    Part::new(m).group(g).cell(0.015)
}
fn ell(x: f32, y: f32, z: f32) -> Shape {
    Shape::Ellipsoid(v3(x, y, z))
}
fn rod(a: V3, b: V3, r1: f32, r2: f32) -> Prim {
    Prim::bone(a, b, r1, r2, 0.0)
}
/// One number out of two, always the same.
fn pick(i: usize, k: usize) -> f32 {
    let s = ((i * 127 + k * 311) as f32 * 0.7371).sin() * 43758.547;
    s - s.floor()
}

/// A fish lying along `along` with its flank to `up`: back, belly, tail, eye.
fn fish(v: &mut Vec<Part>, at: V3, along: V3, up: V3, l: f32, m: u8, g: u8) {
    let a = along.norm();
    let s = up.cross(a).norm();
    let n = a.cross(s);
    let r = M3 { x: a, y: s, z: n };
    let q = |x: f32, y: f32, z: f32| at + a * (x * l) + s * (y * l) + n * (z * l);
    // Plain shapes, not melted into one: there are two dozen of them in a net.
    v.push(
        p(m, g)
            .add(Prim::new(ell(0.50 * l, 0.180 * l, 0.115 * l), r, at, 0.0))
            .add(Prim::new(ell(0.15 * l, 0.050 * l, 0.022 * l), r.mul(&M3::rot_z(0.75)), q(-0.55, 0.09, 0.0), 0.0))
            .add(Prim::new(ell(0.15 * l, 0.050 * l, 0.022 * l), r.mul(&M3::rot_z(-0.75)), q(-0.55, -0.09, 0.0), 0.0))
            .add(Prim::new(ell(0.13 * l, 0.07 * l, 0.02 * l), r.mul(&M3::rot_z(-0.35)), q(0.02, 0.17, 0.0), 0.0)),
    );
    v.push(p(mat::TOP, g).add(Prim::new(ell(0.43 * l, 0.125 * l, 0.112 * l), r, q(0.02, -0.066, 0.010), 0.0)));
    v.push(p(mat::INK, g + 1).cell(0.007).add(Prim::new(ell(0.042 * l, 0.042 * l, 0.03 * l), r, q(0.33, 0.035, 0.092), 0.0)));
}

const KINDS: [u8; 5] = [mat::METAL, mat::ACCENT, mat::METAL, mat::LEGS, mat::ACCENT];

/// How far out the bag is, at a height.
fn wide(y: f32) -> f32 {
    let t = (y / 1.02).clamp(0.0, 1.0);
    let bag = (1.0 - ((t - 0.36) / if t < 0.36 { 0.37 } else { 0.78 }).powi(2)).max(0.0).sqrt();
    0.50 * bag * (1.0 - 0.55 * smoothstep(0.55, 1.0, t)) + 0.02
}

/// The net, full. The bottom of it is at y = 0, the hook at 1.3.
pub fn net() -> Vec<Part> {
    let mut v = vec![p(mat::LEGS2, 1).cell(0.02).add(Prim::new(ell(0.40, 0.38, 0.38), M3::ID, v3(0.0, 0.42, 0.0), 0.0)).add(Prim { k: 0.12, ..rod(v3(0.0, 0.6, 0.0), v3(0.0, 1.0, 0.0), 0.26, 0.06) })];
    // Few, large, and each one a fish from across the street: a dozen small ones
    // were a black knot with something in it.
    for (i, (turn, y, lean, l)) in [(1.20f32, 0.30f32, 0.45f32, 0.92f32), (2.15, 0.62, -0.55, 0.84), (0.30, 0.60, -0.70, 0.80), (3.30, 0.34, 0.60, 0.92), (4.30, 0.56, -0.40, 0.90), (5.30, 0.30, 0.50, 0.90), (5.95, 0.78, 0.30, 0.66), (1.62, 0.86, 0.85, 0.60)].into_iter().enumerate() {
        let r = wide(y) - 0.055;
        let out = v3(turn.cos(), (y - 0.44) * 0.5, turn.sin()).norm();
        let along = v3(-turn.sin(), 0.0, turn.cos()) * if i % 2 == 0 { 1.0 } else { -1.0 } + v3(0.0, lean, 0.0);
        let along = along - out * along.dot(out);
        fish(&mut v, v3(turn.cos() * r, y, turn.sin() * r), along, out, l, KINDS[i % 5], 2 + i as u8 * 2);
    }
    // One that nearly got away: head and shoulders out of the bottom of it.
    fish(&mut v, v3(0.16, -0.06, 0.30), v3(0.45, -1.0, 0.15), v3(0.1, 0.0, 1.0), 0.66, mat::ACCENT, 90);
    // The meshes: wide ones, in rope that catches the light.
    for way in [-1.0f32, 1.0] {
        for i in 0..6 {
            let at = |k: f32| {
                let y = 0.0 + 1.04 * k;
                let a = i as f32 / 6.0 * std::f32::consts::TAU + way * 1.3 * k;
                let r = wide(y) + 0.030;
                v3(a.cos() * r, y, a.sin() * r)
            };
            // In short pieces: a whole one would have half the bag to look through.
            for j in 0..9 {
                v.push(p(mat::WOOD, 100 + (way > 0.0) as u8).cell(0.013).add(rod(at(j as f32 / 9.0), at((j + 1) as f32 / 9.0), 0.0165, 0.0165)));
            }
        }
    }
    v.push(p(mat::WOOD, 110).add(Prim::new(Shape::Torus(0.065, 0.028), M3::ID, v3(0.0, 1.03, 0.0), 0.0)).add(Prim::new(Shape::Torus(0.060, 0.026), M3::ID, v3(0.0, 1.08, 0.0), 0.0)));
    // A hook that has held heavier.
    let mut h = p(mat::GLOW, 112).cell(0.010).add(rod(v3(0.0, 1.42, 0.0), v3(0.0, 1.30, 0.0), 0.030, 0.030));
    let ring = |k: f32| { let a = 1.57 - k * 4.4; v3(a.cos() * 0.085, 1.215 + a.sin() * 0.085, 0.0) };
    for j in 0..8 {
        h = h.add(rod(ring(j as f32 / 8.0), ring((j + 1) as f32 / 8.0), 0.028 - 0.0016 * j as f32, 0.027 - 0.0016 * j as f32));
    }
    v.push(h);
    v.push(p(mat::GLOW, 113).add(Prim::new(Shape::Box(v3(0.085, 0.070, 0.055), 0.02), M3::ID, v3(0.0, 1.46, 0.0), 0.0)));
    v
}

/// What is left of it: a heap, with whoever was underneath somewhere in it.
pub fn heap() -> Vec<Part> {
    let mut v = vec![];
    let top = |x: f32, z: f32| 0.30 * (1.0 - (x * x / 0.62 + z * z / 0.34)).max(0.0);
    for i in 0..21 {
        let a = i as f32 * 2.399;
        let r = ((i as f32 + 0.6) / 21.0).sqrt();
        let (x, z) = (a.cos() * r * 0.80, a.sin() * r * 0.50);
        let up = v3(x * 0.9, 1.0, z * 1.4 + 0.5).norm();
        let way = pick(i, 4) * std::f32::consts::TAU;
        let along = v3(way.cos(), 0.35 * (pick(i, 5) - 0.4), way.sin() * 0.7);
        fish(&mut v, v3(x, top(x, z) + 0.045, z), along - up * along.dot(up), up, 0.50 + 0.16 * pick(i, 6), KINDS[(i * 3) % 5], 2 + (i % 40) as u8 * 2);
    }
    // Two that have not heard the news.
    fish(&mut v, v3(-0.22, 0.46, 0.05), v3(0.25, 1.0, 0.0), v3(0.0, 0.0, 1.0), 0.60, mat::ACCENT, 90);
    fish(&mut v, v3(0.30, 0.38, -0.02), v3(-0.5, 0.9, 0.0), v3(0.0, 0.0, 1.0), 0.54, mat::METAL, 92);
    for i in 0..22 {
        let a = pick(i, 7) * std::f32::consts::TAU;
        let r = 0.45 + 0.55 * pick(i, 8);
        let (x, z) = (a.cos() * r * 1.05, a.sin() * r * 0.66);
        let s = 0.026 + 0.026 * pick(i, 9);
        let tilt = M3::rot_y(a * 3.0).mul(&M3::rot_z(0.4 * pick(i, 10)));
        v.push(p(mat::EYE, 100 + (i % 3) as u8).cell(0.011).add(Prim::new(Shape::Box(v3(s * 1.3, s, s), 0.007), tilt, v3(x, top(x, z) + s, z), 0.0)));
    }
    // And the net over some of it.
    for i in 0..4 {
        let at = |k: f32| {
            let (x, z) = (-0.55 + 0.27 * i as f32 + 0.35 * k, -0.42 + 0.92 * k);
            v3(x, top(x, z) + 0.115 * (1.0 - (2.0 * k - 1.0).powi(4)) + 0.008, z)
        };
        for j in 0..7 {
            v.push(p(mat::LEATHER, 110).cell(0.011).add(rod(at(j as f32 / 7.0), at((j + 1) as f32 / 7.0), 0.0130, 0.0130)));
        }
    }
    v
}

pub fn one() -> Vec<Part> {
    let mut v = vec![];
    fish(&mut v, v3(0.0, 0.05, 0.0), v3(1.0, 0.0, 0.0), v3(0.0, 0.35, 1.0), 0.50, mat::METAL, 2);
    v
}

/// The frame of the winch, against a wall. The drum goes at y = 0.52.
pub fn winch() -> Vec<Part> {
    let mut v = vec![p(mat::ACCENT, 1).add(Prim::new(Shape::Box(v3(0.36, 0.045, 0.20), 0.012), M3::ID, v3(0.0, 0.045, 0.0), 0.0))];
    for s in [-1.0f32, 1.0] {
        v.push(p(mat::ACCENT, 2).add(rod(v3(s * 0.27, 0.05, 0.16), v3(s * 0.27, 0.56, 0.0), 0.040, 0.036)).add(rod(v3(s * 0.27, 0.05, -0.16), v3(s * 0.27, 0.56, 0.0), 0.040, 0.036)));
        v.push(p(mat::GLOW, 3).cell(0.009).add(Prim::new(Shape::Cyl(0.055, 0.070, 0.012), M3::rot_z(1.5708), v3(s * 0.27, 0.56, 0.0), 0.0)));
    }
    v
}
/// The drum with the rope on it, and the wheel, which is what gets hit. It turns
/// about z, through its own middle.
pub fn drum() -> Vec<Part> {
    let flat = M3::rot_x(1.5708);
    let mut v = vec![
        p(mat::WOOD, 1).add(Prim::new(Shape::Cyl(0.13, 0.155, 0.02), flat, V3::ZERO, 0.0)).bump(Bump::Ribs(0.010, 110.0), flat, V3::ZERO),
        p(mat::GLOW, 2).add(Prim::new(Shape::Torus(0.285, 0.030), flat, v3(0.0, 0.0, 0.17), 0.0)),
        p(mat::GLOW, 3).add(Prim::new(Shape::Cyl(0.05, 0.075, 0.015), flat, v3(0.0, 0.0, 0.17), 0.0)),
    ];
    for i in 0..5 {
        let a = i as f32 / 5.0 * std::f32::consts::TAU;
        let d = v3(a.cos(), a.sin(), 0.0);
        v.push(p(mat::GLOW, 4).add(rod(d * 0.05 + v3(0.0, 0.0, 0.17), d * 0.28 + v3(0.0, 0.0, 0.17), 0.021, 0.017)));
        v.push(p(mat::TOP, 5).add(rod(d * 0.30 + v3(0.0, 0.0, 0.17), d * 0.385 + v3(0.0, 0.0, 0.17), 0.026, 0.032)));
    }
    v
}
