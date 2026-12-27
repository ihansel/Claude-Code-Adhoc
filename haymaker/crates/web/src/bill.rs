//! The name of the stage, set in type as tall as a man and dropped in the
//! street a letter at a time. It throws a shadow, whoever is hit through it
//! brings it down, and what still stands when the gang arrives goes over.
//! What a newcomer has to know is painted on the road in the same type, and
//! comes off it as soon as they have done it.

use crate::fx::Fx;
use crate::render::{Body, View, M};
use haymaker_core::sim::St;
use haymaker_core::stage::Phase;
use haymaker_core::World;
use haymaker_forge::letter;
use haymaker_forge::math::*;

/// Half a stroke, as a share of a capital.
pub const WEIGHT: f32 = 0.135;
/// Where the type stands, metres out from the wall.
const Z: f32 = 0.46;
/// How much longer than wide paint on a road has to be to be read from here.
const LONG: f32 = 2.5;
/// The most the lines may measure together, metres.
const TALL: f32 = 2.16;
const PULL: f32 = 0.0072;

#[derive(Clone, Copy, PartialEq)]
enum Way {
    /// Paint on the road, so many ticks old.
    Paint(f32),
    /// Still up in the air, until this tick.
    Wait(f32),
    Fall,
    Stand,
    /// About to tip over: ticks to go, and then how far it has tipped.
    Tip(f32, f32),
    Loose(f32),
}
struct Block {
    ch: char,
    row: usize,
    /// The middle of its foot, metres.
    at: V3,
    /// How high that is once it stands.
    home: f32,
    cap: f32,
    half: f32,
    v: V3,
    rot: V3,
    spin: V3,
    way: Way,
    /// Hot face or paper, half a stroke, how much longer than wide, and how
    /// thick, as a share of what it would be if it stood.
    hot: bool,
    pen: f32,
    long: f32,
    thick: f32,
}
#[derive(Default)]
pub struct Bill {
    blocks: Vec<Block>,
    /// What has to be done before this comes off the road, and whether it has.
    deed: String,
    done: bool,
    t: f32,
    /// How far it has given way to a fight, 0 to 1.
    dim: f32,
}

/// Breaks a name into lines that fill the same width, whatever size that makes
/// each of them. As many lines as give the biggest type.
fn lines(name: &str, wide: f32) -> Vec<(String, f32)> {
    let words: Vec<&str> = name.split_whitespace().collect();
    let cap = |s: &str| (wide / (letter::measure(s) / 6.0 + WEIGHT * 2.0)).min(1.30);
    let mut best: (f32, Vec<(String, f32)>) = (-1.0, vec![]);
    for cuts in 0..1u32 << words.len().saturating_sub(1).min(8) {
        let mut l = vec![String::new()];
        for (i, w) in words.iter().enumerate() {
            if i > 0 && cuts >> (i - 1) & 1 == 1 {
                l.push(String::new());
            }
            let s = l.last_mut().unwrap();
            if !s.is_empty() {
                s.push(' ');
            }
            s.push_str(w);
        }
        let mut l: Vec<(String, f32)> = l.into_iter().map(|s| (s.clone(), cap(&s))).collect();
        let all: f32 = l.iter().map(|q| q.1 * (1.0 + WEIGHT * 2.0)).sum();
        let k = (TALL / all).min(1.0);
        l.iter_mut().for_each(|q| q.1 *= k);
        // The smallest line counts, and then how much page it all covers.
        let area: f32 = l.iter().map(|q| q.1 * q.1 * letter::measure(&q.0) / 6.0).sum();
        let small = l.iter().map(|q| q.1).fold(f32::MAX, f32::min);
        let score = small.min(0.62) * 3.0 + area * 0.25;
        if score > best.0 {
            best = (score, l);
        }
    }
    best.1
}

impl Bill {
    /// `mid` is the middle of the page and `wide` the room, metres.
    pub fn new(name: &str, mid: f32, wide: f32) -> Bill {
        let mut blocks = vec![];
        let set = lines(name, wide);
        let mut foot = 0.0;
        let mut wait = 10.0;
        // The bottom line lands first and carries the rest.
        for (row, (s, cap)) in set.iter().rev().enumerate() {
            let mut x = mid - letter::measure(s) / 12.0 * cap;
            for ch in s.chars() {
                let w = letter::width(ch) / 6.0 * cap;
                if ch != ' ' {
                    blocks.push(Block { ch, row, at: v3(x + w * 0.5, foot + WEIGHT * cap, Z), home: foot + WEIGHT * cap, cap: *cap, half: w * 0.5 + WEIGHT * cap, v: V3::ZERO, rot: V3::ZERO, spin: V3::ZERO, way: Way::Wait(wait), hot: false, pen: WEIGHT, long: 1.0, thick: 1.0 });
                    wait += 2.0;
                }
                x += w + 1.7 / 6.0 * cap;
            }
            wait += 5.0;
            foot += cap * (1.0 + WEIGHT * 2.0);
        }
        Bill { blocks, ..Bill::default() }
    }
    /// What to press for something, `keys` of it, painted on the road with its
    /// middle at `x` and its foot at `z`, metres.
    pub fn paint(deed: &str, keys: &[String], say: &str, x: f32, z: f32) -> Bill {
        let mut blocks = vec![];
        let mut at = 0.0;
        let mut put = |s: &str, cap: f32, hot: bool, pen: f32, low: f32, at: &mut f32| {
            for ch in s.chars() {
                let w = letter::width(ch) / 6.0 * cap;
                if ch != ' ' {
                    blocks.push(Block { ch, row: 0, at: v3(*at + w * 0.5, 0.02, z + low * LONG), home: 0.0, cap, half: w * 0.5 + WEIGHT * cap, v: V3::ZERO, rot: v3(-std::f32::consts::FRAC_PI_2, 0.0, 0.0), spin: V3::ZERO, way: Way::Paint(0.0), hot, pen, long: LONG, thick: 0.05 });
                }
                *at += w + 1.7 / 6.0 * cap;
            }
        };
        const CAP: f32 = 0.22;
        for k in keys.iter().filter(|k| !k.is_empty()) {
            // One letter sits in a cap, a name stands by itself, smaller.
            let wide = letter::measure(k) / 6.0;
            if k.chars().count() == 1 {
                let side = CAP * 1.62;
                let mut to = at + (side - wide * CAP) * 0.5;
                put(k, CAP, true, WEIGHT, 0.0, &mut to);
                put("\u{25a1}", side * 0.75, true, 0.085, (side - CAP) * 0.5, &mut at);
                at += 0.02;
            } else {
                let cap = CAP * (1.5 / wide).min(1.0);
                put(k, cap, true, WEIGHT, 0.0, &mut at);
                at += 0.20;
            }
        }
        put(say, CAP, false, WEIGHT, 0.0, &mut at);
        let half = (at - 1.7 / 6.0 * CAP) * 0.5;
        blocks.iter_mut().for_each(|b| b.at.x += x - half);
        Bill { blocks, deed: deed.into(), ..Bill::default() }
    }
    /// Has somebody just done what this is about, near enough to be looking at it?
    fn learnt(&self, w: &World) -> bool {
        let (lo, hi) = self.blocks.iter().fold((f32::MAX, f32::MIN), |(l, h), b| (l.min(b.at.x / M), h.max(b.at.x / M)));
        w.heroes().any(|a| {
            let mv = (a.st == St::Attack).then(|| &w.kits[a.kit].moves[a.mv]);
            let did = match self.deed.as_str() {
                "hit" => mv.is_some_and(|m| m.cost_hp == 0.0 && m.cost_meter == 0.0),
                "jump" => a.st == St::Air || a.st == St::Attack && a.y > 0.0,
                "special" => mv.is_some_and(|m| m.cost_hp > 0.0),
                "super" => mv.is_some_and(|m| m.cost_meter >= 100.0),
                "dodge" => matches!(a.st, St::Dodge | St::Parry),
                "grab" => a.st == St::Hold,
                "run" => a.st == St::Run,
                _ => false,
            };
            did && a.x > lo - 330.0 && a.x < hi + 330.0
        })
    }
    /// Where its first letter is, metres.
    pub fn x(&self) -> Option<f32> {
        self.blocks.first().map(|b| b.at.x)
    }
    pub fn over(&self) -> bool {
        self.blocks.is_empty()
    }
    fn loose(&mut self, i: usize, v: V3, fx: &mut Fx) {
        let r = |fx: &mut Fx, k: f32| fx.rng.range(-k, k);
        let b = &mut self.blocks[i];
        if matches!(b.way, Way::Loose(_) | Way::Wait(_) | Way::Paint(_)) {
            return;
        }
        b.way = Way::Loose(0.0);
        b.v = v;
        b.spin = v3(-0.07 + r(fx, 0.03), r(fx, 0.05), -v.x * 0.9 + r(fx, 0.04));
        let (x, w, top, row) = (b.at.x, b.half, b.at.y, b.row);
        // What it carried comes down after it.
        let above: Vec<usize> = (0..self.blocks.len()).filter(|k| {
            let q = &self.blocks[*k];
            q.row == row + 1 && q.at.y > top && (q.at.x - x).abs() < (q.half + w) * 0.62 && q.way == Way::Stand
        }).collect();
        for k in above {
            let v = v3(v.x * 0.3 + r(fx, 0.010), 0.012, 0.012 + r(fx, 0.008).abs());
            self.loose(k, v, fx);
        }
    }
    /// Letters lean on their neighbours, but somebody has to stand on
    /// something. A run of them with nothing under it comes down.
    fn carried(&mut self) {
        let n = self.blocks.len();
        let up = |b: &Block| b.way == Way::Stand;
        // Only once every letter is down for the first time.
        if self.blocks.iter().any(|b| matches!(b.way, Way::Wait(_) | Way::Fall)) {
            return;
        }
        let mut i = 0;
        while i < n {
            let row = self.blocks[i].row;
            let mut j = i;
            while j < n && self.blocks[j].row == row && up(&self.blocks[j]) && (j == i || self.blocks[j].at.x - self.blocks[j - 1].at.x < (self.blocks[j].half + self.blocks[j - 1].half) * 1.9) {
                j += 1;
            }
            if j > i && row > 0 {
                let held = self.blocks[i..j].iter().any(|b| self.blocks.iter().any(|q| q.row + 1 == row && up(q) && (q.at.x - b.at.x).abs() < (q.half + b.half) * 0.9));
                if !held {
                    for (k, b) in self.blocks[i..j].iter_mut().enumerate() {
                        b.way = Way::Tip(3.0 + k as f32 * 3.0, 0.0);
                    }
                }
            }
            i = j.max(i + 1);
        }
    }
    /// A tick. Says what to play, how loud and where, and how hard to shake.
    pub fn step(&mut self, w: &World, fx: &mut Fx) -> Vec<(&'static str, f32, f32)> {
        self.t += 1.0;
        let brawl = w.foes().filter(|f| f.alive() && matches!(f.st, St::Attack | St::Hit | St::Fly | St::Down)).count() > 0;
        // Once there is a fight it stays under until the fight is over.
        let quiet = w.foes().all(|f| !f.alive());
        self.dim = (self.dim + if brawl { 0.06 } else if quiet { -0.008 } else { 0.0 }).clamp(0.0, 1.0);
        let t = self.t;
        let mut say = vec![];
        if !self.deed.is_empty() && !self.done && t > 30.0 && self.learnt(w) {
            // Off the road with it, from the middle outwards.
            self.done = true;
            let n = self.blocks.len().max(1) as f32;
            let mid = self.blocks.iter().map(|b| b.at.x).sum::<f32>() / n;
            for b in self.blocks.iter_mut() {
                let r = |fx: &mut Fx, k: f32| fx.rng.range(-k, k);
                b.at = b.at - v3(0.0, 0.5 * b.cap, 0.5 * b.cap * b.long);
                b.v = v3((b.at.x - mid) * 0.022 + r(fx, 0.012), 0.155 + r(fx, 0.02), 0.012 + r(fx, 0.01));
                b.spin = v3(0.10 + r(fx, 0.05), r(fx, 0.06), r(fx, 0.09));
                b.way = Way::Loose(0.0);
            }
            fx.ring(mid / M, 4.0, self.blocks.first().map_or(80.0, |b| b.at.z / 0.030), 130.0, [1.0, 0.95, 0.8], 12.0, true);
            fx.shake = fx.shake.max(2.5);
            say.push(("crate", 0.7, mid / M));
        }
        let wet = w.run.def.mood.wet;
        // Blows, and people on their way somewhere else.
        let mut blows: Vec<([f32; 2], [f32; 2], V3)> = vec![];
        for z in w.zones().iter().filter(|z| z.kind == 1 && z.z - z.dz < 66.0) {
            let face = w.actors.iter().filter(|a| a.st == St::Attack && (a.z - z.z).abs() < 0.5).min_by(|a, b| (a.x - z.x[0]).abs().total_cmp(&(b.x - z.x[0]).abs())).map_or(1.0, |a| a.face);
            blows.push(([z.x[0] * M, z.x[1] * M], [z.y[0] * M, z.y[1] * M], v3(face * 0.085, 0.085, 0.020)));
        }
        for a in w.actors.iter().filter(|a| a.st == St::Fly && a.vx.abs() > 2.0 && a.z < 70.0) {
            blows.push(([a.x * M - 0.25, a.x * M + 0.25], [a.y * M, a.y * M + 0.9], v3(a.vx * M * 1.1, 0.06, 0.018)));
        }
        for (x, y, v) in blows {
            for i in 0..self.blocks.len() {
                let b = &self.blocks[i];
                if matches!(b.way, Way::Stand | Way::Tip(..)) && b.at.x + b.half > x[0] && b.at.x - b.half < x[1] && b.at.y < y[1] && b.at.y + b.cap > y[0] {
                    let (bx, by) = (b.at.x / M, (b.at.y + b.cap * 0.5) / M);
                    self.loose(i, v, fx);
                    fx.ring(bx, by, Z / 0.030 + 4.0, 54.0, [1.0, 0.95, 0.8], 9.0, false);
                    fx.shake = fx.shake.max(3.0);
                    say.push(("crate", 0.55, bx));
                }
            }
        }
        // Nobody reads while they are being hit.
        if w.run.phase == Phase::Fight && t > 150.0 {
            let from = w.actors.iter().filter(|a| a.team == 1).map(|a| a.x * M).fold(None, |m: Option<f32>, x| Some(m.map_or(x, |m| m.max(x)))).unwrap_or(0.0);
            for b in self.blocks.iter_mut().filter(|b| b.way == Way::Stand) {
                b.way = Way::Tip(4.0 + (b.at.x - from).abs() * 5.0 + b.row as f32 * 7.0, 0.0);
            }
        }
        self.carried();
        let mut fell = vec![];
        for (i, b) in self.blocks.iter_mut().enumerate() {
            match &mut b.way {
                Way::Wait(n) if t >= *n => {
                    b.way = Way::Fall;
                    b.v.y = -0.30;
                    b.at.y += 3.6;
                }
                Way::Paint(n) => *n += 1.0,
                Way::Wait(_) | Way::Stand => {}
                Way::Fall => {
                    b.v.y -= 0.022;
                    b.at.y += b.v.y;
                    if b.at.y <= b.home {
                        b.at.y = b.home;
                        b.v = V3::ZERO;
                        b.way = Way::Stand;
                        if b.row == 0 {
                            fx.dust(b.at.x / M, Z / 0.030 + 5.0, false, wet);
                        }
                        fx.shake = fx.shake.max(1.2 + b.cap * 1.6);
                        say.push(("type", 0.55 + b.cap * 0.3, b.at.x / M));
                    }
                }
                Way::Tip(n, _) if *n > 0.0 => *n -= 1.0,
                Way::Tip(_, k) => {
                    // Its feet go from under it, and it lands on its back.
                    *k = (*k + 0.0045) * 1.13;
                    b.rot.x -= *k;
                    b.at.z = Z + b.cap * 0.95 * (1.0 - b.rot.x.cos().max(0.0));
                    if b.row > 0 || b.rot.x <= -std::f32::consts::FRAC_PI_2 {
                        fell.push(i);
                    }
                }
                Way::Loose(age) => {
                    *age += 1.0;
                    // Paint has no thickness until it is in the air.
                    b.thick += (1.0 - b.thick) * 0.25;
                    b.long += (1.0 - b.long) * 0.12;
                    b.v.y -= PULL;
                    b.at = b.at + b.v;
                    b.rot = b.rot + b.spin;
                    // Its middle comes no lower than half its thickness.
                    let low = 0.16 * b.cap - 0.5 * b.cap;
                    if b.at.y < low {
                        b.at.y = low;
                        if b.v.y < -0.05 {
                            fx.dust(b.at.x / M, b.at.z / 0.030, b.v.y < -0.09, wet);
                            say.push(("type", 0.5, b.at.x / M));
                        }
                        b.v = v3(b.v.x * 0.55, if b.v.y < -0.03 { -b.v.y * 0.32 } else { 0.0 }, b.v.z * 0.5);
                        b.spin = b.spin * 0.45;
                        // Whichever way it lands, it ends on its back.
                        use std::f32::consts::{FRAC_PI_2, TAU};
                        let flat = ((b.rot.x + FRAC_PI_2) / TAU).round() * TAU - FRAC_PI_2;
                        b.rot.x += (flat - b.rot.x) * 0.4;
                        b.rot.z += ((b.rot.z / std::f32::consts::PI).round() * std::f32::consts::PI - b.rot.z) * 0.4;
                    }
                }
            }
        }
        for i in fell {
            let b = &mut self.blocks[i];
            if b.row == 0 {
                b.rot.x = -std::f32::consts::FRAC_PI_2;
                // Lying down now: its middle is where its face came to rest.
                b.at = b.at + v3(0.0, 0.16 * b.cap - 0.5 * b.cap, -0.5 * b.cap);
                b.way = Way::Loose(30.0);
                fx.dust(b.at.x / M, b.at.z / 0.030, true, wet);
                fx.shake = fx.shake.max(3.0);
                say.push(("type", 0.9, b.at.x / M));
            } else {
                b.way = Way::Stand;
                self.loose(i, v3(0.0, 0.0, 0.026), fx);
            }
        }
        let cam = w.cam * M;
        self.blocks.retain(|b| !matches!(b.way, Way::Loose(n) if n > 104.0) && (b.at.x > cam - 1.6 || matches!(b.way, Way::Wait(_) | Way::Fall)));
        say
    }
    /// Draws it `alpha` of the way to the next tick.
    pub fn draw(&self, v: &mut View, pal: [f32; 2], alpha: f32, mut geo: impl FnMut(char, f32) -> crate::gl::Geo) {
        for b in &self.blocks {
            if matches!(b.way, Way::Wait(_)) || v.bones.n > 96 {
                continue;
            }
            let on = b.rot + b.spin * alpha;
            let mut r = M3::rot_z(on.z).mul(&M3::rot_y(on.y)).mul(&M3::rot_x(on.x));
            (r.y, r.z) = (r.y * b.long, r.z * b.thick);
            // Tipping, it turns on its foot; in the air, about its middle.
            let c = if matches!(b.way, Way::Loose(_)) { v3(0.0, 0.5 * b.cap, 0.0) } else { V3::ZERO };
            let row = v.bones.rigid(&r, c - r.apply(c), b.cap);
            let mut q = Body::new(geo(b.ch, b.pen), pal[b.hot as usize], row, b.at + b.v * alpha);
            q.ink = 0.9;
            if let Way::Loose(n) = b.way {
                q.fade = clamp((104.0 - n) / 20.0, 0.0, 1.0);
            } else if !self.deed.is_empty() {
                // What is written on the road has been read by the time there
                // are feet on it.
                // Into the road with it, whole: worn away by halves it would only
                // be dirt.
                if self.dim >= 1.0 {
                    continue;
                }
                q.at.y -= 0.34 * self.dim * self.dim;
            }
            v.bodies.push(q);
        }
    }
}
