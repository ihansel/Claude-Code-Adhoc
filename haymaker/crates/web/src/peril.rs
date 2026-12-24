//! What the street does to people: live floors, steam, the sea, a loose wire.
use crate::view::glow;
use crate::render::{linear, mul, world, Light, Prim, Sh, View, DEPTH, M, WALL_Z};
use haymaker_forge::color::hex;
use haymaker_core::sim::World;
use haymaker_forge::math::*;

const PAPER: [f32; 4] = [0.94, 0.90, 0.80, 1.0];
const INK: [f32; 4] = [0.012, 0.010, 0.018, 1.0];

pub fn draw(v: &mut View, w: &World, t: f32) {
    let mid = v.cam.at.x;
    for h in &w.run.def.hazards {
        let p = w.peril(h);
        if (p.x * M - mid).abs() > 7.2 {
            continue;
        }
        let at = world(p.x, 0.0, p.z);
        let half = (p.w * M, p.d * DEPTH);
        match h.kind.as_str() {
            "steam" => steam(v, at, half, p.warn, p.on, t),
            "wave" => wave(v, at, half.0, p.warn, p.on, h.x),
            "wire" => wire(v, at, w.depth() * DEPTH, p.on, t),
            _ => shock(v, at, half, p.warn, p.on, t),
        }
    }
}

/// A cable lying in water.
fn shock(v: &mut View, at: V3, (hw, hd): (f32, f32), warn: f32, on: f32, t: f32) {
    let cy = hex("#7fe9ff");
    let (on, soon) = (on >= 0.0, warn > 0.0);
    let a = if on { 0.55 } else if soon { 0.22 + 0.2 * (t * 0.5).sin() } else { 0.05 };
    v.fx.push(Prim { flat: true, ..glow(Sh::Halo, at, hw * 1.3, hd * 1.5, cy, a) });
    let n = if on { 10 } else if soon { 3 } else { 1 };
    if on || soon || (t as i32 / 6) % 9 == 0 {
        for i in 0..n {
            let k = t as i32 / 3 + i * 5;
            let q = at + v3((hash2(k, i, 5) - 0.5) * hw * 2.0, if on { 0.08 + 0.25 * hash2(k, i, 4) } else { 0.02 }, (hash2(k, i, 6) - 0.5) * hd * 1.6);
            let p = glow(Sh::Zap, q, 0.18 + 0.30 * hash2(k, i, 7), 0.09, cy, 1.0);
            v.fx.push(Prim { rot: (hash2(k, i, 8) - 0.5) * 1.6, glow: 1.0, seed: hash2(k, i, 9), flat: !on, ..p });
        }
    }
    if on {
        v.lights.push(Light { at: at + v3(0.0, 0.3, 0.0), r: 2.6, c: mul(linear(cy), 2.4 + 1.4 * noise2(t * 0.6, 1.0, 1)), cone: 0.0 });
    }
    v.fx.push(Prim { rot: 0.05, flat: true, ..Prim::on(Sh::Box, at - v3(0.0, 0.0, hd * 0.8), hw, 0.018, INK) });
}

/// A grate in the road. It rattles, it whistles, then it goes.
fn steam(v: &mut View, at: V3, (hw, hd): (f32, f32), warn: f32, on: f32, t: f32) {
    let shake = if warn > 0.0 { ((t * 2.3).sin() * 0.016 * warn, 0.012 * warn * (t * 3.1).sin().abs()) } else { (0.0, 0.0) };
    let (gw, gd) = (hw * 0.72, hd * 0.72);
    v.fx.push(Prim { flat: true, ..Prim::on(Sh::Box, at + v3(0.0, 0.004, 0.0), gw, gd, INK) });
    for i in 0..7 {
        let x = (i as f32 / 6.0 - 0.5) * 1.8 * gw;
        v.fx.push(Prim { flat: true, ..Prim::on(Sh::Box, at + v3(x + shake.0, 0.012 + shake.1, 0.0), gw * 0.055, gd * 0.86, [0.42, 0.40, 0.44, 1.0]) });
    }
    if warn > 0.0 {
        for i in 0..5 {
            let ph = (t * 0.05 + i as f32 / 5.0).fract();
            let q = Prim::on(Sh::Puff, at + v3((hash2(i, 3, 7) - 0.5) * gw * 1.4, 0.06 + ph * 0.5 * warn, 0.02), 0.05 + ph * 0.09, 0.05 + ph * 0.09, PAPER);
            v.fx.push(Prim { life: ph, seed: i as f32 * 0.21, ..q });
        }
    }
    if on < 0.0 {
        return;
    }
    // Up like a fist, and torn to rags when the pressure drops.
    let (rise, drop) = ((on * 10.0).min(1.0), ((on - 0.74) / 0.26).max(0.0));
    for (i, z) in [(0, -0.14), (1, 0.14)] {
        let h = (1.36 - 0.22 * i as f32) * rise.sqrt() * (1.0 + 0.12 * drop);
        let q = Prim::on(Sh::Jet, at + v3(0.05 * i as f32, h + drop * 0.5, z), gw * 1.5 + 0.34 * rise + 0.15 * drop, h, [1.0; 4]);
        v.fx.push(Prim { life: (drop * 0.9 + 0.12 * (1.0 - rise)).min(1.0), seed: 0.13 + 0.41 * i as f32, ..q });
    }
}

/// The sea leans on the wall, looks over it and comes across.
fn wave(v: &mut View, at: V3, hw: f32, warn: f32, on: f32, seed: f32) {
    let wall = v3(at.x, 0.0, WALL_Z - 0.55);
    if warn > 0.0 {
        // It climbs, and spits.
        let k = warn * warn;
        for i in 0..3 {
            let big = [1.0, 0.72, 0.62][i as usize] * (0.75 + 0.75 * k);
            let x = [0.0, -0.95, 0.90][i as usize] * hw;
            let q = Prim::on(Sh::Crest, wall + v3(x, 0.62 + big * 0.92, -0.05 * i as f32), big * 1.3, big, [1.0; 4]);
            v.fx.push(Prim { life: 0.04 + 0.34 * k, seed: 0.07 + (seed * 0.013 + i as f32 * 0.31).fract() * 0.08, ..q });
        }
        // Wet where it is going to land.
        v.fx.push(Prim { flat: true, life: 0.2, ..Prim::on(Sh::Puff, world(at.x / M, 0.0, 0.0) + v3(0.0, 0.006, 0.55), hw * (0.4 + 0.6 * warn), 0.5 * warn, [0.10, 0.11, 0.16, 0.7]) });
    }
    if on < 0.0 {
        return;
    }
    let run = (on * 1.9).min(1.0);
    let past = ((on - 0.5) / 0.5).clamp(0.0, 1.0);
    // The last of it still falling from the wall.
    if on < 0.45 {
        let k = on / 0.45;
        for i in 0..3 {
            let big = [1.5, 1.08, 0.93][i as usize];
            let q = Prim::on(Sh::Crest, wall + v3([0.0, -0.95, 0.90][i as usize] * hw, 0.62 + big * 0.92 - 0.5 * k, 0.0), big * 1.3, big, [1.0; 4]);
            v.fx.push(Prim { life: 0.40 + 0.42 * k, seed: 0.07 + (seed * 0.013 + i as f32 * 0.31).fract() * 0.08, ..q });
        }
    }
    // The sheet it leaves on the road.
    let back = world(at.x / M, 0.0, 0.0).z;
    let (a, b) = (back + past * (at.z - back) * 0.9, at.z);
    if b - a > 0.05 {
        for i in 0..5 {
            let x = (i as f32 / 4.0 - 0.5) * 1.7 * hw + 0.08 * hash2(i, 5, 2);
            let c = if i % 2 == 0 { [0.80, 0.86, 0.86, 1.0] } else { [0.55, 0.68, 0.74, 1.0] };
            v.fx.push(Prim { flat: true, life: 0.12 + past * 0.75, seed: i as f32 * 0.23, ..Prim::on(Sh::Puff, v3(at.x + x, 0.008 + i as f32 * 0.001, (a + b) * 0.5), hw * 0.34, (b - a) * 0.60, c) });
        }
    }
    // Its front: a low white wall, running.
    if on < 0.62 {
        let k = (on / 0.62).min(1.0);
        for row in 0..2 {
            for i in 0..5 {
                let x = (i as f32 / 4.0 - 0.5) * 1.72 * hw + (row as f32 - 0.5) * 0.12;
                let big = (0.62 - 0.30 * k) * (0.8 + 0.4 * hash2(i, row, 4)) * if row == 0 { 1.25 } else { 0.8 };
                let q = Prim::on(Sh::Crest, v3(at.x + x, big * 0.92, at.z + row as f32 * 0.16 - 0.1), big * 1.3, big, [1.0; 4]);
                v.fx.push(Prim { life: 0.22 + 0.5 * k * run, seed: (i as f32 * 0.19 + row as f32 * 0.4 + seed * 0.01).fract(), ..q });
            }
        }
    }
}

/// A power line, down and dragging: over the roofs, on to the deck, spitting.
fn wire(v: &mut View, at: V3, deep: f32, on: f32, t: f32) {
    if on < 0.0 {
        return;
    }
    let cy = hex("#7fe9ff");
    let whip = |k: f32| v3((k * 7.0 - t * 0.55).sin() * 0.10 * k + k * k * 0.30, 0.045 + 0.05 * (k * 11.0 + t * 0.8).sin().abs(), at.z);
    let back = world(at.x / M, 0.0, 0.0).z;
    let n = 12;
    for i in 0..n {
        let (k0, k1) = (i as f32 / n as f32, (i + 1) as f32 / n as f32);
        let (p, q) = (whip(k0), whip(k1));
        let (a, b) = (v3(at.x + p.x, p.y, back + k0 * deep), v3(at.x + q.x, q.y, back + k1 * deep));
        let d = b - a;
        for (wd, y, c) in [(0.058, 0.0, INK), (0.024, 0.01, [0.80, 0.97, 1.0, 1.0])] {
            v.fx.push(Prim { flat: true, rot: d.x.atan2(d.z), ..Prim::on(Sh::Box, a.lerp(b, 0.5) + v3(0.0, y, 0.0), wd, d.z.abs() * 0.60, c) });
        }
        let s = t as i32 / 2 + i * 7;
        if hash2(s, i, 1) > 0.35 {
            let p = glow(Sh::Zap, a + v3((hash2(s, i, 2) - 0.5) * 0.2, 0.10, 0.02), 0.16 + 0.22 * hash2(s, i, 3), 0.10, cy, 1.0);
            v.fx.push(Prim { rot: (hash2(s, i, 4) - 0.5) * 2.6, glow: 1.0, seed: hash2(s, i, 5), ..p });
        }
    }
    // Up to where it still hangs.
    let (a, b) = (v3(at.x, 0.05, back), v3(at.x + 2.6, 4.6, back - 0.1));
    for (wd, c) in [(0.044, INK), (0.018, [0.62, 0.70, 0.78, 1.0])] {
        for i in 0..14 {
            let g = |i: i32| {
                let k = i as f32 / 14.0;
                a.lerp(b, k) + v3(-(k * (1.0 - k)) * 1.3 + (k * 8.0 - t * 0.7).sin() * 0.06 * (1.0 - k), 0.0, 0.0)
            };
            let (p, q) = (g(i), g(i + 1));
            let d = q - p;
            v.fx.push(Prim { rot: d.y.atan2(d.x), ..Prim::on(Sh::Box, p.lerp(q, 0.5), d.len() * 0.56, wd, c) });
        }
    }
    for k in 0..3 {
        let z = back + deep * (0.15 + 0.35 * k as f32);
        v.lights.push(Light { at: v3(at.x, 0.35, z), r: 2.2, c: mul(linear(cy), 1.6 + 1.5 * noise2(t * 0.9, k as f32 * 3.0, 1)), cone: 0.0 });
    }
}
