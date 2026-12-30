//! What the street does to people: live floors, steam, the sea, a loose wire.
use crate::view::glow;
use crate::art::Art;
use crate::render::{linear, mul, world, Body, Light, Prim, Sh, View, DEPTH, M, WALL_Z};
use haymaker_core::data::{Does, Hazard, Sight};
use haymaker_forge::color::{hex, Palette, Rgb};
use haymaker_core::sim::{St, World};
use haymaker_forge::math::*;

const PAPER: [f32; 4] = [0.94, 0.90, 0.80, 1.0];
const INK: [f32; 4] = [0.012, 0.010, 0.018, 1.0];

pub fn draw(v: &mut View, w: &World, art: &mut Art, t: f32, now: f32) {
    let mid = v.cam.at.x;
    let mut n = 0;
    let works = &w.run.works;
    let k = clamp(now + 1.0 - w.tick as f32, 0.0, 1.0);
    // An order has been given: the arrows show it before the belts do it.
    let told = works.order.filter(|_| works.due > 0);
    let blink = told.is_some() && (works.due / 5) % 2 == 0;
    for h in &w.run.def.hazards {
        if h.does == Does::Carries {
            // Only so many fit on the page at once, and that is plenty.
            if n < 4 && (h.x * M - mid).abs() < 7.2 + h.w * 0.5 * M {
                let (x, z, hw, hd) = (h.x * M, h.z * DEPTH, h.w * 0.5 * M, h.d * 0.5 * DEPTH);
                v.floor.belts[n] = [x - hw, x + hw, z - hd, z + hd];
                v.floor.run[n] = (h.speed * mix(works.was, works.ran, k) * M) % (1.56 * 13.0);
                let to = told.map_or(if works.want != 0.0 { works.want } else { works.keep }, |o| if o.to != 0.0 { o.to } else { works.keep });
                v.floor.way[n] = if h.speed * to < 0.0 { -1.0 } else { 1.0 } * if blink { 2.0 } else { 1.0 };
                n += 1;
            }
            continue;
        }
        let kind = w.kind(h);
        if kind.sight == Sight::Unseen {
            continue;
        }
        let mut p = w.peril(h);
        let mut round = 0.0;
        if h.does == Does::Eats {
            (p.x, round) = w.hang(h, k);
        }
        if (p.x * M - mid).abs() > 7.2 {
            continue;
        }
        let at = world(p.x, 0.0, p.z);
        let half = (p.w * M, p.d * DEPTH);
        match kind.sight {
            Sight::Vent => steam(v, at, half, p.warn, p.on, t),
            Sight::Breaker => wave(v, at, half.0, p.warn, p.on, h.x, now),
            Sight::Line => wire(v, at, w.depth() * DEPTH, p.on, hex(&kind.color), t),
            Sight::Jaws => press(v, art, at, half, p.warn, p.on, h, kind.warn as f32, round, told.is_some(), now),
            Sight::Sparks => shock(v, at, half, p.warn, p.on, hex(&kind.color), t),
            Sight::Unseen => {}
        }
    }
}

/// How each device is drawn, over the street and whoever is in it, by name and in
/// this order: `alpha` of the way from the last tick to this one, `t` in ticks of
/// real time. The brakes and the ships are not here: one is drawn with what goes
/// by, the other among the people.
type Drawn = fn(&mut View, &World, &mut Art, f32, f32);
const DEVICES: &[(&str, Drawn)] = &[
    ("sluice", |v, w, _, alpha, t| flood(v, w, alpha, t)),
    ("hoists", hoists),
    ("sling", |v, w, _, alpha, t| sling(v, w, alpha, t)),
    ("house", bottles),
];
pub fn devices(v: &mut View, w: &World, art: &mut Art, alpha: f32, t: f32) {
    let alpha = w.run.part(alpha);
    for (_, draw) in DEVICES.iter().filter(|d| w.fitted(d.0)) {
        draw(v, w, art, alpha, t);
    }
}

/// The mouth at the end of the belt. It opens, thinks about it, and shuts.
#[allow(clippy::too_many_arguments)]
fn press(v: &mut View, art: &mut Art, at: V3, (hw, hd): (f32, f32), warn: f32, on: f32, h: &Hazard, tell: f32, round: f32, told: bool, now: f32) {
    // On a rail it swims across the room, and comes about on the way.
    let side = if (h.speed < 0.0) != (round > 0.5) { -1.0 } else { 1.0 };
    let swim = (round * std::f32::consts::PI).sin();
    let about = M3::rot_y(std::f32::consts::PI * if round > 0.5 { round - 1.0 } else { round } * side);
    // Its eyes are lamps, and they turn red when it is about to.
    let hot = warn > 0.0 || (0.0..0.3).contains(&on);
    let pal = art.pal(if hot { "press/hot" } else { "press" }, || {
        Palette::build(|n| match n {
            "glow" => Some(if hot { "#ff2a14 0 1" } else { "#ffd23a 0 1" }.into()),
            "metal" => Some("#8d97a6 .7".into()),
            "top" => Some("#f4ecd6 .1".into()),
            "top2" => Some("#c9ced8 .9".into()),
            "accent" => Some("#c4161c .3".into()),
            "ink" => Some("#0c0a12".into()),
            _ => None,
        })
    });
    // How far open: down in the last three ticks of the warning, so that it is
    // shut on the tick that hurts; shut for a moment, and up again with the
    // pressure coming off.
    let held = h.on.max(1) as f32;
    let open = if on >= 0.0 {
        let u = ((on - 0.42) / 0.58).max(0.0);
        u * u * (3.0 - 2.0 * u)
    } else {
        // It draws itself up before it comes down.
        let up = 1.0 + 0.10 * (warn * 3.0).min(1.0);
        let left = if warn > 0.0 { ((1.0 - warn) * tell / 3.0).min(1.0) } else { 1.0 };
        up * (1.0 - (1.0 - left) * (1.0 - left))
    };
    let shake = if warn > 0.0 { 0.012 * (now * 2.7).sin() * warn } else if on >= 0.0 && on * held < 9.0 { 0.03 * (now * 3.9).sin() } else { 0.0 };
    let foot = at + v3(-0.10 * side, 0.0, 0.0);
    let row = v.bones.rigid(&about, V3::ZERO, 1.0);
    let mut b = Body::new(art.thing("press_jaw"), pal, row, foot + v3(0.0, 0.10 * swim, 0.0));
    // It says danger: red all over, whatever the light does.
    (b.side, b.ink, b.head[3]) = (side, 1.1, -1.0);
    v.bodies.push(b);
    let tilt = about.mul(&M3::rot_z(-0.20 * open.min(1.0) + 0.16 * swim * (now * 0.09).sin()));
    let row = v.bones.rigid(&tilt, V3::ZERO, 1.0);
    let mut b = Body::new(art.thing("press"), pal, row, foot + v3(shake, 0.24 + 1.90 * open - 0.34 * swim, 0.0));
    (b.side, b.ink, b.head[3]) = (side, 1.1, -1.0);
    v.bodies.push(b);
    if told {
        // Something is about to change, and it is not the time to look at the scenery.
        let c = if (now * 0.42).sin() > 0.0 { 1.0 } else { 0.2 };
        v.fx.push(glow(Sh::Halo, foot + v3(0.0, 2.55, 0.5), 0.9, 0.6, hex("#ffd23a"), 0.55 * c));
        v.lights.push(Light { at: at + v3(-0.5 * side, 2.2, 0.8), r: 3.2, c: mul(linear(hex("#ffd23a")), 2.6 * c), cone: 0.0 });
    }
    // A red lamp says when, and the floor says where.
    if warn > 0.0 {
        let k = if (now * 0.42).sin() > -0.2 { 1.0 } else { 0.25 };
        v.fx.push(Prim { flat: true, ..glow(Sh::Halo, at + v3(0.0, 0.10, 0.0), hw * 1.5, hd * 1.5, hex("#ff3a22"), 0.5 * k * warn) });
        v.lights.push(Light { at: at + v3(-0.5 * side, 2.0, 0.6), r: 2.8, c: mul(linear(hex("#ff3a22")), 3.0 * k * warn), cone: 0.0 });
    }
    if on >= 0.0 && on < 0.5 {
        for i in 0..6 {
            let a = i as f32 / 5.0 * 2.0 - 1.0;
            let ph = (on * 2.0).min(1.0);
            let r = 0.10 + 0.26 * ph;
            let q = Prim::on(Sh::Puff, at + v3(a * hw * (1.2 + ph), 0.12 + 0.20 * ph * (1.0 - a * a), hd + 0.10), r, r * 0.8, PAPER);
            v.fx.push(Prim { life: ph, seed: i as f32 * 0.17, ..q });
        }
    }
}

/// Somebody shut up in a tin: the tin, its lid, and how they are getting on
/// with it. `t` is how long they have been in there, `due` when they will be
/// out; for whoever has given up, there is only the hand that shuts the lid.
#[allow(clippy::too_many_arguments)]
pub fn tinned(v: &mut View, w: &World, art: &mut Art, a: &haymaker_core::sim::Actor, at: V3, k: f32, side: f32) {
    use haymaker_forge::tins::{H, R};
    let model = w.tin_of(a);
    let name = w.kits[a.kit].def.name.to_uppercase();
    let pal = art.item_pal(&w.data, &model);
    let (t, due) = (a.t as f32 + if a.stop > 0 { 0.0 } else { k }, a.touch as f32);
    let (gone, boss) = (a.hp <= 0.0, a.boss);
    // Dented by whatever it met, humming when they get to work on it.
    let near = clamp((t - due + 34.0) / 34.0, 0.0, 1.0);
    let hum = if gone { 0.0 } else if boss { clamp((t - 28.0) / 20.0, 0.0, 1.0) * 0.4 + near * 0.6 } else { near };
    let jolt = if a.stop > 0 { a.jolt * 0.018 * if a.stop / 2 % 2 == 0 { 1.0 } else { -1.0 } } else { 0.0 };
    let rock = (t * 0.55).sin() * 0.13 * (1.0 - t / 34.0).max(0.0) + jolt + 0.035 * hum * (t * 1.9).sin();
    let lean = M3::rot_z(rock - a.vx * 0.02 * side);
    let squash = if a.stop > 0 { 0.96 } else { 1.0 };
    let put = |v: &mut View, geo: crate::gl::Geo, pal: f32, r: M3, o: V3, size: f32| {
        let row = v.bones.rigid(&r, V3::ZERO, size);
        let mut b = Body::new(geo, pal, row, at + lean.apply(o));
        b.ink = 1.0;
        if a.flash > 1 {
            b.tint = [0.92, 0.85, 0.70, 1.0];
        }
        v.bodies.push(b);
    };
    let can = lean.mul(&M3 { x: v3(1.0, 0.0, 0.0), y: v3(0.0, squash, 0.0), z: v3(0.0, 0.0, 1.0) });
    put(v, art.thing(&model), pal, can, V3::ZERO, 1.0);
    // Their name, where a brand would be.
    let long = name.chars().count().max(4) as f32;
    let word = art.word(&name, 0.16, 0.0, 2.2);
    let ink = art.pal("tin/word", || Palette::build(|_| Some("#15121a".into())));
    let size = (0.76 / (long * 0.74)).min(0.115);
    put(v, word, ink, can.mul(&M3 { x: v3(1.0, 0.0, 0.0), y: v3(0.0, 1.0, 0.0), z: v3(0.0, 0.0, 0.2) }), v3(0.0, haymaker_forge::tins::NAME - size * 0.50, R + 0.016), size);
    // Printed, not cast.
    if let Some(b) = v.bodies.last_mut() {
        b.ink = 0.0;
    }
    // The lid.
    let (up, tip) = if gone {
        // A crack, a look round, and shut.
        let o = smoothstep(84.0, 104.0, t) * (1.0 - smoothstep(158.0, 166.0, t));
        (0.13 * o, 0.42 * o)
    } else if boss {
        let o = clamp((t - 84.0) / (due - 84.0).max(1.0), 0.0, 1.0);
        (0.16 * o * o, 0.55 * o * o)
    } else {
        ((t * 1.3).sin().abs() * 0.07 * near, 0.10 * near * (t * 0.9).sin())
    };
    let cap = lean.mul(&M3::rot_z(-tip * side)).mul(&M3::rot_x(tip * 0.45));
    put(v, art.thing("tinlid"), pal, cap, v3(R * tip * 0.4 * -side, H + 0.004 + up, 0.0), 1.0);
    if gone && t > 88.0 && t < 168.0 {
        let reach = smoothstep(90.0, 112.0, t) * (1.0 - smoothstep(156.0, 165.0, t));
        let pat = if t > 118.0 && t < 146.0 { 0.10 * ((t - 118.0) * 0.45).sin().abs() } else { 0.0 };
        let red = art.item_pal(&w.data, "filleter");
        put(v, art.thing("redglove"), red, M3::rot_y(if side > 0.0 { -0.45 } else { std::f32::consts::PI + 0.45 }).mul(&M3::rot_z(-0.40 + pat * 3.0)), v3((R - 0.46 + 0.28 * reach) * side, H - 0.10 + 0.16 * reach + pat, 0.24), 1.3);
    }
    if boss && !gone && t > 28.0 && t < 92.0 {
        // First the point of it, then all the way round.
        let out = smoothstep(28.0, 31.0, t);
        let turn = clamp((t - 42.0) / 46.0, 0.0, 1.0) * std::f32::consts::TAU + 1.2;
        let edge = v3(turn.cos() * (R - 0.07), H - 0.40 + 0.34 * out + 0.03 * (t * 1.7).sin().abs(), turn.sin() * (R - 0.07));
        let steel = art.item_pal(&w.data, "filleter");
        put(v, art.thing("filleter"), steel, M3::rot_y(-turn).mul(&M3::rot_z(1.5708 + 0.12)), edge, 1.0);
        if t > 42.0 {
            let q = at + lean.apply(v3(edge.x, H + 0.05, edge.z + 0.03));
            for i in 0..3 {
                let s = (t as i32) / 2 + i * 7;
                let p = glow(Sh::Zap, q + v3((hash2(s, i, 5) - 0.5) * 0.24, 0.10 * hash2(s, i, 4), 0.05), 0.16 + 0.16 * hash2(s, i, 7), 0.07, hex("#fff1a8"), 1.0);
                v.fx.push(Prim { rot: (hash2(s, i, 8) - 0.5) * 2.8, glow: 1.0, seed: hash2(s, i, 9), ..p });
            }
        }
    }
    let wide = R * 1.25 / (1.0 + at.y.max(0.0) * 0.9);
    v.fx.push(Prim { flat: true, ..Prim::on(Sh::Halo, v3(at.x, 0.0, at.z), wide, wide * 0.6, [0.0, 0.0, 0.02, 0.62]) });
}

/// A cable lying in water.
fn shock(v: &mut View, at: V3, (hw, hd): (f32, f32), warn: f32, on: f32, cy: Rgb, t: f32) {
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
    // Both sheets of it at the back of the grate: whoever stands in it is
    // seen, in front of all that white, better than anywhere else.
    for (i, k) in [(0, 0.0), (1, 0.04)] {
        let h = (1.36 - 0.22 * i as f32) * rise.sqrt() * (1.0 + 0.12 * drop);
        let q = Prim::on(Sh::Jet, at + v3(0.05 * i as f32, h + drop * 0.5, k), gw * 1.5 + 0.34 * rise + 0.15 * drop, h, [1.0; 4]);
        v.fx.push(Prim { p: (at.z - crate::render::WALL_Z - 0.15).max(0.0), life: (drop * 0.9 + 0.12 * (1.0 - rise)).min(1.0), seed: 0.13 + 0.41 * i as f32, ..q });
    }
}

/// The sea leans on the wall, looks over it and comes across.
/// How high the sea wall stands, in metres.
const COPING: f32 = 0.94;

/// Foam over the coping, so that a wave does not end in a ruled line where the
/// wall begins: `k` how much of it, 0 to 1.
fn spill(v: &mut View, x: f32, hw: f32, k: f32, seed: f32) {
    for i in 0..11 {
        let (h, g) = (hash2(i, seed as i32, 8), hash2(i, seed as i32, 9));
        // Most of it in the middle, where the sea is highest.
        let off = (i as f32 + 0.8 * h) / 10.4 * 2.0 - 1.0;
        let r = (0.10 + 0.17 * g) * (1.0 - 0.45 * off * off) * (k * 2.4 - g * 0.8).clamp(0.0, 1.0);
        if r > 0.02 {
            let at = v3(x + off * hw * 1.45, COPING + r * (0.15 - 0.9 * h * (1.0 - k)), WALL_Z + 0.10 + 0.02 * h);
            v.fx.push(Prim { life: 0.10 + 0.35 * (1.0 - k), seed: h, ..Prim::on(Sh::Puff, at, r * 1.5, r, [0.88, 0.90, 0.90, 1.0]) });
        }
    }
}

fn wave(v: &mut View, at: V3, hw: f32, warn: f32, on: f32, seed: f32, now: f32) {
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
        spill(v, at.x, hw, k, seed);
        // Wet where it is going to land.
        v.fx.push(Prim { flat: true, life: 0.2, ..Prim::on(Sh::Puff, world(at.x / M, 0.0, 0.0) + v3(0.0, 0.006, 0.55), hw * (0.4 + 0.6 * warn), 0.5 * warn, [0.10, 0.11, 0.16, 0.7]) });
    }
    if on < 0.0 {
        return;
    }
    let run = (on * 1.9).min(1.0);
    let past = ((on - 0.5) / 0.5).clamp(0.0, 1.0);
    spill(v, at.x, hw, (1.0 - on / 0.7).max(0.0), seed);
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
        // It froths where it meets the road.
        for i in 0..13 {
            let (h, g) = (hash2(i, seed as i32, 11), hash2(i, (now * 0.16) as i32, 12));
            let r = (0.09 + 0.10 * h) * (1.0 - 0.4 * k);
            let x = ((i as f32 + 0.7 * h) / 12.7 * 2.0 - 1.0) * hw * 1.2;
            v.fx.push(Prim { flat: true, life: 0.12 + 0.3 * k, seed: g, ..Prim::on(Sh::Puff, v3(at.x + x, 0.012, at.z + 0.10 + 0.14 * g), r * 1.9, r * 1.7, [0.88, 0.90, 0.90, 1.0]) });
        }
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

/// Where somebody `y` metres below the edge is drawn, and how big: straight
/// down is also away.
pub fn sinking(y: f32) -> (f32, f32) {
    (1.45 * (1.0 - (-y / 2.6).exp()), (-y / 3.4).exp().max(0.02))
}

/// A power line, down and dragging: over the roofs, on to the deck, spitting.
fn wire(v: &mut View, at: V3, deep: f32, on: f32, cy: Rgb, t: f32) {
    if on < 0.0 {
        return;
    }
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

/// Shoes of iron on wheels of iron: sparks along the wheels, and the lean.
pub fn brakes(v: &mut View, w: &World, t: f32) {
    let pace = w.pace_of_train();
    let Some(left) = w.jolt_in() else {
        return;
    };
    let hard = 1.0 - pace;
    v.cam.roll += 0.030 * hard;
    v.cam.at.x += 0.16 * hard;
    let mid = v.cam.at.x;
    let s = t as i32 / 2;
    for i in 0..26 {
        if hash2(s, i, 3) > 0.35 + hard {
            continue;
        }
        // Two rails: one behind the deck, one under our noses.
        let near = i % 2 == 0;
        let x = mid - 5.6 + 11.4 * hash2(s / 3, i, 1);
        let (y, z) = if near { (-0.10, DEPTH * w.depth() + 0.35) } else { (0.30, WALL_Z - 0.15) };
        let long = 0.24 + 0.60 * hash2(s, i, 2);
        let at = v3(x + long * 0.5, y + 0.30 * hash2(s, i, 4), z);
        let c = if hash2(s, i, 5) > 0.4 { [1.0, 0.78, 0.22, 1.0] } else { [1.0, 0.95, 0.80, 1.0] };
        v.fx.push(Prim { rot: 0.10 + 0.55 * hash2(s, i, 6), glow: 1.0, ..Prim::on(Sh::Streak, at, long, 0.030, c) });
        if i % 6 == 0 {
            v.lights.push(Light { at, r: 1.9, c: mul([1.0, 0.62, 0.20], 1.2 * hard), cone: 0.0 });
        }
    }
    // And the last moment for it, drawn: speed lines that point the way they
    // are about to go.
    if left < 12 {
        let k = 1.0 - left as f32 / 12.0;
        for i in 0..9 {
            let at = v3(mid - 5.0 + 1.25 * i as f32 + 0.4 * hash2(s, i, 8), 0.5 + 2.6 * hash2(i, 9, 2), 0.2);
            v.fx.push(Prim::on(Sh::Streak, at, 0.5 + 0.7 * k, 0.014, [0.96, 0.92, 0.82, 0.5 * k]));
        }
    }
}

/// What the house throws, and where it is going to land.
fn bottles(v: &mut View, w: &World, art: &mut Art, alpha: f32, t: f32) {
    use haymaker_core::house::FLIGHT;
    if let Some((at, half, heat)) = w.follow_spot(alpha) {
        // The edge of the light gets impatient before they do.
        if heat > 0.45 {
            let k = smoothstep(0.45, 1.0, heat);
            let beat = 0.62 + 0.38 * (t * (0.18 + 0.30 * k)).sin();
            let c = [0.92, 0.10, 0.10, k * beat];
            v.fx.push(Prim { flat: true, p: 0.05 + 0.03 * k, ..Prim::on(Sh::Ring, world(at[0], 0.6, at[1]), half * M * 1.04, half * M * 0.40, c) });
        }
    }
    let Some(h) = &w.run.def.house else { return };
    let geo = art.thing(w.data.items.get(&h.item).map(|d| d.shape(1.0)).unwrap_or(""));
    let pal = art.item_pal(&w.data, &h.item);
    for l in &w.run.crowd.lobs {
        let u = (l.t as f32 + alpha - 1.0) / FLIGHT as f32;
        if u < 0.0 {
            continue;
        }
        let u = u.min(1.0);
        let g = world(l.to[0], 0.0, l.to[1]);
        let from = world(l.from[0], l.from[1], l.from[2]);
        // Up over our heads, and down.
        let at = from.lerp(g, u) + v3(0.0, 1.5 * 4.0 * u * (1.0 - u), 0.0);
        let spin = t * 0.34 + l.n as f32;
        let row = v.bones.rigid(&M3::rot_z(spin).mul(&M3::rot_x(0.5)), V3::ZERO, 1.0);
        let mut b = Body::new(geo, pal, row, at);
        b.ink = 0.9;
        b.shadow = false;
        v.bodies.push(b);
        // Its shadow finds the place first.
        let r = mix(0.10, 0.42, u);
        v.fx.push(Prim { flat: true, ..Prim::on(Sh::Disc, g + v3(0.0, 0.012, 0.0), r, r * 0.55, [0.01, 0.01, 0.02, 0.35 + 0.5 * u]) });
        v.fx.push(Prim { flat: true, p: 0.16, ..Prim::on(Sh::Ring, g + v3(0.0, 0.014, 0.0), mix(0.95, 0.44, u), mix(0.95, 0.44, u) * 0.55, [0.92, 0.10, 0.10, 0.25 + 0.7 * u]) });
    }
}

/// What hangs over the street, what holds it there, and what is left of it.
fn hoists(v: &mut View, w: &World, art: &mut Art, alpha: f32, t: f32) {
    use haymaker_core::hoist::Load;
    const HOOK: f32 = 1.50;
    // Worth it just now, with somebody underneath and a hero near the winch.
    let ripe = |n: usize| {
        let wx = w.run.def.hoists[n].winch[0];
        w.run.rigs[n].load == Load::Up && w.run.phase == haymaker_core::stage::Phase::Fight && w.actors.iter().any(|a| a.id != 0 && a.team == 0 && w.ripe(a.x, 2).is_some_and(|p| (p.0 - wx).abs() < 1.0))
    };
    for (n, (h, r)) in w.run.def.hoists.iter().zip(&w.run.rigs).enumerate() {
        if (h.x * M - v.cam.at.x).abs() > 7.5 {
            continue;
        }
        let (wheel, paint) = (art.thing("drumwheel"), art.item_pal(&w.data, &h.item));
        let mut thing = |v: &mut View, id: &str, at: V3, rot: M3, k: f32| {
            let geo = art.thing(w.data.items.get(id).map(|d| d.shape(1.0)).unwrap_or(""));
            let row = v.bones.rigid(&rot, V3::ZERO, k);
            let mut b = Body::new(geo, art.item_pal(&w.data, id), row, at);
            b.ink = 0.9;
            // Its shade is where it will come down, not where the lamp has it.
            b.shadow = id != h.load;
            // Part of the night until somebody has a hand on the winch.
            if id == h.load && r.load == Load::Up {
                b.dusk = if ripe(n) { 0.0 } else { 0.42 };
            }
            v.bodies.push(b);
        };
        // The drum of the winch, and how far it has run out.
        let [wx, wz] = h.winch;
        let hub = world(wx, 0.0, wz) + v3(0.0, 0.56, 0.0);
        let ran = if r.ran > 0 { r.ran as f32 - 1.0 + alpha } else { 0.0 };
        let turn = 46.0 * (1.0 - (-ran / 34.0).exp());
        let row = v.bones.rigid(&M3::rot_z(-turn + 0.3), V3::ZERO, 1.0);
        // One that is sculpted in the game's own file has its wheel on it.
        if w.data.items.get(&h.item).is_none_or(|i| !i.model.starts_with(':')) {
            let mut b = Body::new(wheel, paint, row, hub);
            b.ink = 0.9;
            v.bodies.push(b);
        }
        let top = |x: f32| v3(x, 7.2, world(0.0, 0.0, h.z).z);
        if let Some((x, y, lean)) = w.slung(n, alpha) {
            let foot = world(x, 0.0, h.z);
            let up = y * M;
            let hook = foot + v3(0.0, up + HOOK, 0.0);
            let shiver = if r.load == Load::Falls { 0.0 } else { 0.012 * (t * 0.9).sin() };
            let rot = M3::rot_z(0.13 * lean + shiver).mul(&M3::rot_y(0.5 + 0.12 * (t * 0.021).sin()));
            thing(v, &h.load, hook - rot.y * HOOK, rot, 1.0);
            let falls = r.load == Load::Falls;
            let gap = (1.0 - up / (h.high * M).max(0.1)).clamp(0.0, 1.0);
            // The rope it hangs on, and the one that goes back to the winch.
            let far = top(h.x * M + (x - h.x) * M * 0.35);
            taut(v, hook, far, if falls { 0.16 * gap } else { 0.0 }, t);
            taut(v, hub + v3(0.10, 0.10, 0.0), top(wx * M + (h.x - wx).signum() * 0.5) + v3(0.0, 0.0, hub.z - far.z), if falls { 0.10 } else { 0.0 }, t);
            // Where it would come down: people look at the street, not at the sky.
            let k = 0.55 + 0.45 * gap;
            let (rx, rz) = (h.r * M * (0.70 + 0.30 * gap), h.r * M * 0.40 * (0.70 + 0.30 * gap));
            for j in 0..2 {
                v.fx.push(Prim { flat: true, life: 0.06, seed: 0.21 + 0.4 * j as f32, ..Prim::on(Sh::Puff, foot + v3(0.0, 0.004 + 0.002 * j as f32, 0.0), rx * 1.22, rz * 1.22, [INK[0], INK[1], INK[2], k]) });
            }
            // Worth it just now: the winch says so, and the street underneath.
            if ripe(n) {
                let q = (t * 0.028).fract();
                let c = [0.98, 0.80, 0.30, 0.95 * (1.0 - q)];
                v.fx.push(Prim { flat: true, p: 0.12, ..Prim::on(Sh::Ring, foot + v3(0.0, 0.013, 0.0), rx * (0.8 + 0.6 * q), rz * (0.8 + 0.6 * q), c) });
                v.fx.push(Prim { p: 0.14, glow: 0.8, ..Prim::on(Sh::Ring, hub + v3(0.0, 0.0, 0.16), 0.34 + 0.34 * q, 0.34 + 0.34 * q, c) });
            }
            if falls {
                v.fx.push(Prim { flat: true, p: 0.10, ..Prim::on(Sh::Ring, foot + v3(0.0, 0.013, 0.0), rx * (2.0 - gap), rz * (2.0 - gap), [0.95, 0.88, 0.66, 0.9]) });
            }
            continue;
        }
        // Down. It lands flat, thinks about it, and settles.
        let age = r.t as f32 + alpha;
        let k = if age < 14.0 { 1.0 + 0.30 * (-age * 0.22).exp() * (age * 0.75).cos() } else { 1.0 };
        // And slides apart: feet are to be seen over it.
        let k = k * (1.0 - 0.52 * smoothstep(16.0, 70.0, age));
        let left = if h.again > 0 { 1.0 - smoothstep(h.again as f32 - 50.0, h.again as f32 - 6.0, age) } else { 1.0 };
        if left <= 0.02 {
            continue;
        }
        let foot = world(r.x, 0.0, h.z);
        thing(v, &h.heap, foot - v3(0.0, 0.42 * (1.0 - left), 0.0), M3 { x: v3(1.0 + (1.0 - k) * 0.35, 0.0, 0.0), y: v3(0.0, k, 0.0), z: v3(0.0, 0.0, 1.0) }, 1.0);
        // Some of it is not dead yet.
        for i in 0..9 {
            let a = hash2(i, n as i32, 1) * std::f32::consts::TAU;
            let far = (0.75 + 0.75 * hash2(i, n as i32, 2)) * (1.0 - (-age * 0.16).exp());
            let at = foot + v3(a.cos() * far * h.r * M * 1.15, 0.0, a.sin() * far * h.r * M * 0.62);
            let beat = 26.0 + 22.0 * hash2(i, n as i32, 3);
            let q = age / beat + hash2(i, n as i32, 4);
            let tired = 1.0 - smoothstep(0.35 * h.slick as f32, h.slick as f32, age);
            let u = (q.fract() * 2.2).min(1.0);
            let hop = 4.0 * u * (1.0 - u) * tired * (0.16 + 0.22 * hash2(i, q as i32, 5));
            // The first of it is thrown there.
            let throw = (1.0 - age / 18.0).max(0.0);
            let hop = hop + 2.2 * throw * (1.0 - throw) * hash2(i, n as i32, 7);
            let side = if (q as i32 + i) % 2 == 0 { 1.0 } else { -1.0 };
            let rot = M3::rot_y(hash2(i, n as i32, 6) * 6.3).mul(&M3::rot_x(side * std::f32::consts::PI * u * if tired > 0.0 { 1.0 } else { 0.0 })).mul(&M3::rot_z(0.5 * (u * 9.4).sin() * tired));
            thing(v, &h.bits, at + v3(0.0, hop + 0.03 - 0.3 * (1.0 - left), 0.0), rot, 1.0);
        }
    }
}
/// The ropes a deck hangs on. One of them comes apart strand by strand, and
/// when it goes, what is left of it comes down across the deck like a whip.
fn sling(v: &mut View, w: &World, alpha: f32, t: f32) {
    let (Some((side, k)), Some(b)) = (w.frayed(), Some(w.run.def.brink)) else { return };
    // The wheel at the head of the post, as `sets/tower.rs` has it.
    let x = if side > 0.0 { b[1] * M } else { b[0] * M };
    let hub = v3(x - side * 0.28, 3.62, 0.02);
    if k < 1.0 {
        let left = 5 - (k * 5.0) as i32;
        let shiver = 0.012 + 0.05 * k * k;
        for i in 0..5 {
            let off = (i as f32 - 2.0) * 0.05;
            let top = hub + v3(-side * 0.36 + off, 1.6, 0.05);
            let foot = hub + v3(-side * 0.36 + off * 0.4, 0.0, 0.05);
            if i < left {
                let d = (t * 1.9 + i as f32).sin() * shiver;
                taut(v, foot, top + v3(d, 0.0, 0.0), 0.0, t);
            } else {
                // Sprung loose, and curling.
                for (from, down) in [(foot, 1.0), (top, -1.0)] {
                    let tip = from + v3((i as f32 - 2.0) * 0.22 + 0.10 * (t * 0.3 + i as f32).sin(), 0.42 * down, 0.10);
                    taut(v, from, tip, 0.10, t);
                }
            }
        }
        // And it is hot.
        for i in 0..(3 + (10.0 * k) as i32) {
            let s = t as i32 / 2;
            if hash2(s, i, 4) < 0.4 + 0.5 * k {
                let a = std::f32::consts::TAU * hash2(s, i, 5);
                let r = 0.12 + 0.5 * hash2(s, i, 6);
                v.fx.push(Prim { rot: a, glow: 1.0, ..Prim::on(Sh::Streak, hub + v3(a.cos() * r - side * 0.36, 0.3 + a.sin() * r, 0.12), 0.16, 0.02, [1.0, 0.84, 0.36, 1.0]) });
            }
        }
        return;
    }
    let since = w.run.hung.t as f32 - 1.0 + alpha - w.run.def.sling.as_ref().map_or(0.0, |s| s.tell as f32);
    // From the wheel down over the edge, and still swinging.
    let calm = 1.0 / (1.0 + since * 0.03);
    let drop = smoothstep(0.0, 16.0, since);
    let swing = (since * 0.13).sin() * 1.1 * calm;
    let end = hub + v3(side * 0.30 + swing, 1.8 - 4.6 * drop, 0.16);
    taut(v, hub + v3(side * 0.34, 0.05, 0.06), end, 0.21 + 0.16 * calm, since * 0.10);
    if since < 14.0 {
        // The whip of it: one stroke across the page.
        let a = 1.0 - since / 14.0;
        for i in 0..7 {
            let r = 0.5 + 0.34 * i as f32;
            let g = 1.9 - since * 0.16 + i as f32 * 0.10;
            let at = hub + v3(-side * g.cos().abs() * r, g.sin() * r, 0.3);
            v.fx.push(Prim { rot: g * -side + 1.2, glow: 0.6, ..Prim::on(Sh::Streak, at, 0.55, 0.05 * a, [1.0, 0.96, 0.84, a]) });
        }
    }
}

/// A rope under load, or one that has just lost it.
fn taut(v: &mut View, a: V3, b: V3, slack: f32, t: f32) {
    let n = if slack > 0.0 { 18 } else { 1 };
    let at = |i: i32| {
        let k = i as f32 / n as f32;
        a.lerp(b, k) + v3((k * if slack > 0.2 { 8.0 } else { 21.0 } - t * 1.9).sin() * slack * (0.3 + k), 0.0, 0.0)
    };
    for (w, c) in [(0.036, INK), (0.017, [0.80, 0.70, 0.46, 1.0])] {
        for i in 0..n {
            let (p, q) = (at(i), at(i + 1));
            let d = q - p;
            v.fx.push(Prim { rot: d.y.atan2(d.x), ..Prim::on(Sh::Box, p.lerp(q, 0.5), d.len() * 0.52, w, c) });
        }
    }
}

/// The sea, come in by the back door: a skin of water at first, then a front
/// with teeth, then a street that is a river with people standing in it.
fn flood(v: &mut View, w: &World, alpha: f32, t: f32) {
    let Some(s) = &w.run.def.sluice else { return };
    let way = s.way();
    let front = w.front(alpha);
    let (lo, hi) = (v.cam.at.x - 9.0, v.cam.at.x + 9.0);
    let deep = DEPTH * w.depth();
    let white = [0.88, 0.93, 0.90, 1.0];
    let near = w.coming(alpha);
    if near > 0.0 {
        // First only what it pushes in front of it: runs of water over the
        // stones, faster and closer together, and spray at the edge of the page.
        let n = (6.0 + 26.0 * near) as i32;
        for i in 0..n {
            let q = t * (0.012 + 0.012 * hash2(i, 1, 1)) + hash2(i, 2, 1);
            let k = q.fract();
            let turn = q.floor() as i32;
            let reach = (hi - lo) * (0.25 + 0.75 * near);
            let from = if way > 0.0 { lo + 2.0 } else { hi - 2.0 };
            let z = 0.1 + (deep - 0.1) * hash2(i, turn, 3);
            let long = (0.30 + 0.75 * hash2(i, turn, 4)) * (0.5 + near);
            let c = if i % 3 == 0 { INK } else { white };
            v.fx.push(Prim { flat: true, life: 0.10 + 0.70 * k * k, seed: hash2(i, turn, 5), ..Prim::on(Sh::Puff, v3(from + way * reach * k, 0.008 + 0.0004 * i as f32, z), long, 0.045 + 0.05 * near, c) });
        }
        for i in 0..(14.0 * near) as i32 {
            let q = t as i32 / 3;
            let edge = v.cam.at.x - way * (5.35 - 1.6 * near * hash2(q, i, 1));
            v.fx.push(Prim { rot: way * (0.35 + 0.5 * hash2(q, i, 2)), ..Prim::on(Sh::Streak, v3(edge, 0.15 + 1.9 * near * hash2(q, i, 3), deep * hash2(q, i, 4)), 0.06 + 0.13 * hash2(q, i, 5), 0.016, white) });
        }
    }
    // Far enough upstream it is as high as it is going to be.
    let up = w.water(if way > 0.0 { lo } else { hi } / M, alpha) * s.deep;
    if up < 0.004 {
        return;
    }
    let mut g = v.floor.clone();
    (g.kind, g.cast, g.kerb) = (3, 0, 0.0);
    g.belts = [[0.0; 4]; 4];
    g.drift = -t * s.pull * M * 2.6;
    let edge = front.map_or(if way > 0.0 { 1e6 } else { -1e6 }, |f| f * M - way * 0.25);
    g.brink = if way > 0.0 { [-1e6, edge] } else { [edge, 1e6] };
    v.flood = Some((g, up));
    if let Some(f) = front.map(|f| f * M).filter(|f| (lo - 2.0..hi + 2.0).contains(f)) {
        // The front of it: a wall of claws from the bricks to our noses, the
        // nearest the biggest, each a moment behind the last.
        for i in 0..9 {
            let k = i as f32 / 8.0;
            let beat = (t * 0.31 + i as f32 * 2.1).sin();
            let big = 0.46 + 0.20 * k + 0.07 * beat;
            let z = WALL_Z + 0.25 + (deep + 0.55 - WALL_Z) * k;
            let at = v3(f - way * (0.30 * hash2(i, 3, 5) + 0.06 * beat), big * 0.86, z);
            v.fx.push(Prim { life: 0.20 + 0.10 * hash2(t as i32 / 5, i, 2), seed: (i as f32 * 0.19 + 0.07).fract(), ..Prim::on(Sh::Crest, at, big * 1.35, big, [1.0; 4]) });
            // And what it throws ahead of itself.
            let q = t as i32 / 3;
            let spit = v3(f + way * (0.3 + 0.7 * hash2(q, i, 7)), 0.25 + 0.95 * hash2(q, i, 8), z + 0.05);
            v.fx.push(Prim { rot: 0.5 * way * hash2(q, i, 9), ..Prim::on(Sh::Streak, spit, 0.05 + 0.10 * hash2(q, i, 4), 0.018, white) });
        }
    }
    // White round every leg, and a tail of it downstream.
    let rush = (up / s.deep).clamp(0.0, 1.0);
    let foam = |x: f32, z: f32, r: f32, n: i32, v: &mut View| {
        let h = w.water(x, alpha);
        if h < 0.35 {
            return;
        }
        let at = world(x, 0.0, z) + v3(0.0, up + 0.006, 0.02);
        for j in 0..3 {
            let k = ((t * 0.045 + hash2(n, j, 3) + j as f32 / 3.0).fract()) * rush;
            let c = [white[0], white[1], white[2], 0.95 * (1.0 - k)];
            v.fx.push(Prim { flat: true, life: 0.16 + 0.62 * k, seed: hash2(n, j, 1), ..Prim::on(Sh::Puff, at + v3(way * (0.02 + 0.62 * k), 0.001 * j as f32, 0.05 * (hash2(n, j, 2) - 0.5)), r * (0.80 + 0.95 * k), r * 0.42 * (1.0 - 0.4 * k), c) });
        }
    };
    for a in w.actors.iter().filter(|a| a.id != 0 && !a.gone && a.y <= 8.0 && a.st != St::Enter) {
        foam(a.x, a.z, if matches!(a.st, St::Down | St::Dead) { 0.62 } else { 0.36 }, a.id as i32, v);
    }
    for p in w.props.iter().chain(&w.things).filter(|p| !p.gone && p.y <= 4.0) {
        foam(p.x, p.z, 0.36, p.id as i32 + 90, v);
    }
}
