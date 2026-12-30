//! False lights, as they are seen: the way a ship is going to come, the two
//! lamps at sea, and then the ship.

use crate::art::Art;
use crate::render::{linear, mul, Body, Light, Prim, Sh, View, DEPTH, M, WALL_Z};
use crate::view::glow;
use haymaker_core::sim::World;
use haymaker_core::wreck::{HAUL, RUN};
use haymaker_forge::color::{hex, Palette};
use haymaker_forge::math::*;

const INK: [f32; 4] = [0.012, 0.010, 0.018, 1.0];
/// How much of her there is to see when she first sees the light.
const SPECK: f32 = 0.13;
/// Where the sea stops, a little way over the wall.
const SEA_LINE: f32 = 1.30;

pub fn draw(v: &mut View, w: &World, art: &mut Art, now: f32) {
    let k = w.run.part(clamp(now + 1.0 - w.tick as f32, 0.0, 1.0));
    let (Some(l), Some(r), Some(s)) = (w.lane_at(k), w.run.def.reef.as_ref(), w.run.sea.ship.as_ref()) else { return };
    let (x, hw) = (l.x * M, l.w * M);
    let deep = w.depth() * DEPTH;
    let t = s.t as f32 + k;
    let ashore = t - r.tell as f32;
    // Which way the sea has her.
    let roll = 0.05 * (t * 0.071).sin();
    // Behind the wall the sea is a painted cloth: she grows on it as she would
    // if there were as much sea as that.
    let far = 1.0 - clamp(t / r.tell.max(1) as f32, 0.0, 1.0);
    let (z, y, lean, big) = if ashore < 0.0 {
        let k = 1.0 / (1.0 + (1.0 / SPECK - 1.0) * far.powf(1.55));
        (WALL_Z - 0.58, mix(SEA_LINE, -0.95, ((k - SPECK) / (1.0 - SPECK)).powf(0.8)) + 0.10 * k * (t * 0.13).sin(), roll, k)
    } else {
        let back = clamp((ashore - (RUN + r.stay) as f32) / HAUL as f32, 0.0, 1.0);
        // Up over the wall, down on the street, and there she sticks.
        let rear = if l.runs { 0.10 * (ashore / RUN as f32 * std::f32::consts::PI).sin() } else { 0.0 };
        (l.stem * DEPTH - 1.0, -0.12 + 2.0 * rear - 1.5 * back * back, roll * 0.5 + 0.03, 1.0)
    };
    let pal = art.pal("ship", || {
        Palette::build(|n| match n {
            "over" => Some("#191b24 .25".into()),
            "top" => Some("#a5141a .2".into()),
            "eye" => Some("#efe6d0 .1".into()),
            "metal" => Some("#5b6272 .7".into()),
            "accent" => Some("#a8481c".into()),
            "wood" => Some("#a77a4a".into()),
            "beard" => Some("#2f5a48".into()),
            "glow" => Some("#ff2a1a 0 1".into()),
            "lip" => Some("#25e07a 0 1".into()),
            "ink" => Some("#07060a".into()),
            _ => None,
        })
    });
    let model = format!("{} {}", r.hull, r.names.get(s.name).map_or("", |n| n.as_str()));
    let shiver = if (0.0..26.0).contains(&ashore) { 0.03 * (t * 3.1).sin() } else { 0.0 };
    let tip = M3::rot_z(lean).mul(&M3::rot_x(if l.runs { -0.05 } else { 0.0 }));
    let row = v.bones.rigid(&tip, V3::ZERO, big);
    let foot = v3(x + shiver, y, z);
    let mut b = Body::new(art.thing(model.trim()), pal, row, foot);
    b.ink = 1.5;
    b.shadow = false;
    // Out there she is only a shape.
    b.tint = [0.015, 0.018, 0.035, 0.90 * clamp(1.3 - big * 1.5, 0.0, 1.0)];
    v.bodies.push(b);
    // Only a ship has lamps, and brings the sea in with her. Anything that is
    // written out in the stage comes dry.
    let ship = !r.hull.starts_with(':');
    // Red to port, green to starboard: whoever can read that knows which way she is heading.
    for (s, c) in [(1.0f32, "#ff2a1a"), (-1.0, "#25e07a")].into_iter().filter(|_| ship) {
        let at = foot + tip.apply(haymaker_forge::hull::lamp(s) + v3(0.0, 0.0, 0.25)) * big;
        let k = 0.8 + 0.2 * (t * 0.9 + s).sin();
        let r = 0.09 + 0.10 * big;
        v.fx.push(glow(Sh::Halo, at, r * 4.0, r * 4.0, hex(c), 0.75 * k));
        v.fx.push(glow(Sh::Disc, at, r * 0.8, r * 0.8, hex(c), 1.0));
        if ashore >= 0.0 {
            v.lights.push(Light { at: at + v3(0.0, -0.4, 0.5), r: 3.4, c: mul(linear(hex(c)), 1.6), cone: 0.0 });
        }
    }
    if (0.0..64.0).contains(&ashore) {
        boom(v, art, crate::house::say("CRRRUNCH!"), (x, hw), w.cam * M, ashore);
    }
    if ashore < 0.0 {
        lane(v, x, hw, deep, l.warn, t);
        return;
    }
    if !ship {
        return;
    }
    // What she pushes in front of her.
    let foot = z + 1.0;
    let wet = if l.runs { 1.0 } else { (1.0 - (ashore - RUN as f32) / 26.0).max(0.0) };
    if wet > 0.0 {
        // A wave under either cheek, thrown outwards, and what flies off it.
        for i in 0..4 {
            let s = [-1.0f32, 1.0, -0.62, 0.62][i];
            let h = [0.80f32, 0.74, 0.52, 0.56][i] * (0.35 + 0.65 * wet) * (1.0 + 0.08 * (t * 0.7 + i as f32).sin());
            let at = v3(x + s * hw * (1.55 + 0.25 * (1.0 - wet)), h * 0.72 - 0.35 * (1.0 - wet), foot - 0.30 + 0.42 * (i / 2) as f32);
            v.fx.push(Prim { rot: -s.signum() * 0.22, seed: i as f32 * 0.23 + (t * 0.16).floor() * 0.31, life: (1.0 - wet) * 0.6, ..Prim::on(Sh::Crest, at, h * 1.35, h, [1.0; 4]) });
        }
    }
    // The street is under water where she lies.
    let pool = clamp(ashore / 14.0, 0.0, 1.0) * (1.0 - clamp((ashore - (RUN + r.stay) as f32) / HAUL as f32, 0.0, 1.0));
    v.fx.insert(0, Prim { flat: true, ..Prim::on(Sh::Disc, v3(x, 0.004, deep * 0.5), hw * 1.7 * pool, deep * 0.62, [INK[0], INK[1], INK[2], 0.55 * pool]) });
}

/// What it sounds like, in type as high as the wall is long, standing
/// against it; and she comes through the middle of the word.
fn boom(v: &mut View, art: &mut Art, say: &str, (x, hw): (f32, f32), left: f32, t: f32) {
    let pal = art.pal("boom", || {
        Palette::build(|n| match n {
            "top" => Some("#efe6cf .0 .06".into()),
            "accent" => Some("#12101a .0".into()),
            "ink" => Some("#0c0a12 .0".into()),
            _ => None,
        })
    });
    let (a, b) = (left + 0.18, left + 640.0 * M - 0.18);
    // As many letters on either side of her as there is room for.
    let (la, lb) = ((x - hw * 1.15 - a).max(0.0), (b - x - hw * 1.15).max(0.0));
    let n = say.len();
    let cut = ((n as f32 * la / (la + lb).max(0.1)).round() as usize).clamp((la > 0.7) as usize, n - (lb > 0.7) as usize);
    let grow = clamp(t / 3.0, 0.0, 1.0);
    for (i, ch) in say.chars().enumerate() {
        let (from, room, k, of) = if i < cut { (a, la, i, cut) } else { (x + hw * 1.15, lb, i - cut, n - cut) };
        let wide = room / of as f32;
        let near = if i < cut { (k + 1) as f32 / of as f32 } else { 1.0 - k as f32 / of as f32 };
        // The nearer to her the bigger, and the further they are knocked over.
        let tall = mix(1.70, 2.45, near);
        let own = haymaker_forge::letter::width(ch) / 6.0 + 0.27;
        let gone = clamp((t - 40.0 - 2.0 * (1.0 - near) * 8.0) / 14.0, 0.0, 1.0);
        let side = if i < cut { -1.0 } else { 1.0 };
        let pop = 1.0 + 0.35 * (1.0 - grow) - 0.05 * (t * 1.9 + i as f32).sin() * clamp(1.0 - t / 12.0, 0.0, 1.0);
        let r = M3::rot_z(-side * (0.05 + 0.15 * near) * grow).mul(&M3::rot_x(-1.1 * gone * gone));
        let r = r.mul(&M3 { x: v3(wide / own * 0.86 * pop, 0.0, 0.0), y: v3(0.0, tall * pop, 0.0), z: v3(0.0, 0.0, 0.9) });
        let row = v.bones.rigid(&r, V3::ZERO, 1.0);
        let at = v3(from + (k as f32 + 0.5) * wide, 0.18 + 0.12 * (i as f32 * 2.3).sin() - 2.9 * gone * gone, 0.06 + 0.02 * i as f32);
        let mut b = Body::new(art.word(&ch.to_string(), 0.105, 0.0, 2.2), pal, row, at);
        b.ink = 2.2;
        b.shadow = false;
        v.bodies.push(b);
    }
}

/// The way she is going to come, on the ground: lit from behind by her own
/// lamps, so that it is her shadow that says it.
fn lane(v: &mut View, x: f32, hw: f32, deep: f32, warn: f32, t: f32) {
    let hot = hex("#ffc42e");
    // It reaches for the near edge as she does.
    let far = clamp(warn * 1.9, 0.0, 1.0);
    let beat = if warn > 0.55 && (t * 0.45).sin() < -0.1 { 0.35 } else { 1.0 };
    let len = deep * far + 0.10;
    // And at the last it is all one colour.
    let shut = warn > 0.72 && beat == 1.0;
    let floor = if shut { [hot[0], hot[1], hot[2], 1.0] } else { [INK[0], INK[1], INK[2], 0.78] };
    v.fx.push(Prim { flat: true, glow: if shut { 0.5 } else { 0.0 }, ..Prim::on(Sh::Box, v3(x, 0.006, len * 0.5), hw, len * 0.5, floor) });
    for s in [-1.0f32, 1.0] {
        v.fx.push(Prim { flat: true, glow: 0.5, ..Prim::on(Sh::Box, v3(x + s * hw, 0.010, len * 0.5), 0.028, len * 0.5, [hot[0], hot[1], hot[2], beat]) });
    }
    // Arrows, one behind the other, on their way to us.
    for i in 0..4 {
        let u = ((i as f32 + t * 0.045) / 4.0).fract();
        let z = u * deep;
        if z > len - 0.08 {
            continue;
        }
        let k = (u * 5.0).min((1.0 - u) * 5.0).min(1.0) * beat;
        for s in [-1.0f32, 1.0] {
            let c = if shut { [INK[0], INK[1], INK[2], 1.0] } else { [hot[0], hot[1], hot[2], k] };
            v.fx.push(Prim { flat: true, glow: 0.4, rot: s * 0.62, ..Prim::on(Sh::Box, v3(x + s * hw * 0.27, 0.012, z), hw * 0.34, 0.036, c) });
        }
    }
}
