//! Sparks, dust, trails, splinters, rain. Nothing here can change a fight.

use crate::render::*;
use haymaker_core::sim::*;
use haymaker_forge::color::{hex, Rgb};
use haymaker_forge::math::*;
use std::collections::{HashMap, VecDeque};

#[derive(Clone, Debug)]
pub struct Bit {
    sh: Sh,
    x: f32,
    y: f32,
    z: f32,
    v: [f32; 3],
    w: f32,
    h: f32,
    grow: f32,
    rot: f32,
    spin: f32,
    t: f32,
    max: f32,
    c: [f32; 4],
    add: f32,
    glow: f32,
    grav: f32,
    drag: f32,
    seed: f32,
    p: f32,
    floor: bool,
}

/// A bit of baked wreckage with its own small life.
pub struct Scrap {
    pub set: &'static str,
    pub pal: String,
    pub x: f32,
    pub y: f32,
    pub z: f32,
    v: [f32; 3],
    pub rot: f32,
    spin: f32,
    pub t: f32,
}

pub struct Pop {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub text: String,
    pub kind: u8,
    pub t: f32,
}

struct Trail {
    pts: VecDeque<([f32; 2], [f32; 2], f32)>,
    c: Rgb,
    live: bool,
}

pub struct Fx {
    pub bits: Vec<Bit>,
    pub scraps: Vec<Scrap>,
    pub pops: Vec<Pop>,
    pub lights: Vec<(Light, f32, f32)>,
    trails: HashMap<u32, Trail>,
    pub shake: f32,
    pub kick: f32,
    pub white: f32,
    pub bolt: f32,
    next_bolt: f32,
    pub thunder: bool,
    pub rng: Rng,
    pub t: f32,
}

const WHITE: Rgb = [1.0, 1.0, 1.0];

impl Fx {
    pub fn new() -> Fx {
        Fx {
            bits: vec![],
            scraps: vec![],
            pops: vec![],
            lights: vec![],
            trails: HashMap::new(),
            shake: 0.0,
            kick: 0.0,
            white: 0.0,
            bolt: 0.0,
            next_bolt: 120.0,
            thunder: false,
            rng: Rng::new(5),
            t: 0.0,
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn bit(&mut self, sh: Sh, x: f32, y: f32, z: f32, v: [f32; 3], w: f32, h: f32, c: Rgb, max: f32) -> &mut Bit {
        let seed = self.rng.f();
        if self.bits.len() > 700 {
            self.bits.remove(0);
        }
        self.bits.push(Bit { sh, x, y, z, v, w, h, grow: 0.0, rot: 0.0, spin: 0.0, t: 0.0, max, c: [c[0], c[1], c[2], 1.0], add: 0.0, glow: 0.0, grav: 0.0, drag: 1.0, seed, p: 0.2, floor: false });
        self.bits.last_mut().unwrap()
    }
    pub fn light(&mut self, x: f32, y: f32, z: f32, r: f32, c: Rgb, k: f32, t: f32) {
        self.lights.push((Light { at: [x, y, z + 14.0], r, c: mul(c, k) }, t, t));
    }
    fn streaks(&mut self, n: u32, x: f32, y: f32, z: f32, dir: f32, c: Rgb, speed: f32) {
        for _ in 0..n {
            let a = if dir == 0.0 { self.rng.range(0.0, 6.28) } else { self.rng.range(-0.9, 0.9) + if dir < 0.0 { 3.1416 } else { 0.0 } };
            let s = speed * self.rng.range(0.5, 1.3);
            let l = self.rng.range(7.0, 16.0);
            let m = self.rng.range(9.0, 18.0);
            let b = self.bit(Sh::Streak, x, y, z, [a.cos() * s, -a.sin() * s, 0.0], l, 1.6, c, m);
            b.rot = a;
            b.drag = 0.86;
            b.add = 1.0;
            b.glow = 0.9;
            b.grav = 0.10;
        }
    }
    pub fn dust(&mut self, x: f32, z: f32, big: bool, wet: f32) {
        let n = if big { 12 } else { 4 };
        let c = if wet > 0.6 { hex("#a9c4dc") } else { hex("#b8a992") };
        for i in 0..n {
            let s = if i % 2 == 0 { 1.0 } else { -1.0 };
            let k = self.rng.range(0.4, 1.0) * if big { 3.4 } else { 1.5 };
            let r = self.rng.range(3.0, 6.0) * if big { 1.6 } else { 1.0 };
            let m = self.rng.range(14.0, 26.0);
            let dx = self.rng_small();
            let b = self.bit(Sh::Puff, x + s * dx, 2.0, z + 1.0, [s * k, k * 0.32, 0.0], r, r * 0.72, c, m);
            b.drag = 0.90;
            b.grow = 0.16;
            b.c[3] = 0.85;
            if wet > 0.6 && i % 3 == 0 {
                b.sh = Sh::Disc;
                b.w = 1.2;
                b.h = 1.2;
                b.grow = 0.0;
                b.v[1] = k * 1.1 + 0.8;
                b.grav = 0.22;
                b.drag = 0.99;
            }
        }
    }
    fn rng_small(&mut self) -> f32 {
        self.rng.range(0.0, 8.0)
    }
    pub fn ring(&mut self, x: f32, y: f32, z: f32, r: f32, c: Rgb, t: f32, flat: bool) {
        let b = self.bit(Sh::Ring, x, y, z, [0.0; 3], r * 0.25, r * if flat { 0.08 } else { 0.25 }, c, t);
        b.grow = r / t * 0.9;
        b.add = 1.0;
        b.glow = 0.8;
        b.p = 0.32;
        b.floor = flat;
    }
    fn burst(&mut self, x: f32, y: f32, z: f32, r: f32, c: Rgb, t: f32) {
        let rot = self.rng.range(0.0, 6.0);
        let b = self.bit(Sh::Burst, x, y, z, [0.0; 3], r, r, c, t);
        b.rot = rot;
        b.add = 1.0;
        b.glow = 1.0;
        b.grow = r * 0.05;
    }

    pub fn hit(&mut self, w: &World, x: f32, y: f32, z: f32, dir: f32, fx: &str, power: f32) {
        let gold = hex("#ffc24a");
        let hot = hex("#ff7a3a");
        let cyan = hex("#7fe9ff");
        let r = 15.0 + power * 9.0;
        match fx {
            "bang" => {
                self.burst(x, y, z, r * 1.35, gold, 9.0);
                self.burst(x, y, z, r * 0.8, WHITE, 5.0);
                self.ring(x, y, z, r * 2.2, gold, 11.0, false);
                self.streaks(10, x, y, z, dir, gold, 7.0);
                self.light(x, y, z, 150.0, gold, 1.7, 10.0);
            }
            "super" => {
                self.burst(x, y, z, 70.0, gold, 16.0);
                self.burst(x, y, z, 44.0, WHITE, 11.0);
                self.ring(x, y, z, 190.0, WHITE, 18.0, false);
                self.ring(x, 1.0, z, 260.0, gold, 24.0, true);
                self.streaks(26, x, y, z, 0.0, gold, 11.0);
                self.light(x, y, z, 380.0, gold, 2.6, 24.0);
                self.white = 0.5;
                self.kick = 1.6;
            }
            "slash" => {
                let b = self.bit(Sh::Streak, x, y, z, [0.0; 3], r * 2.4, 3.6, hex("#ff5a5a"), 8.0);
                b.rot = -0.6 * dir;
                b.add = 1.0;
                b.glow = 1.0;
                self.burst(x, y, z, r * 0.6, WHITE, 5.0);
                self.streaks(6, x, y, z, dir, hex("#ff6a5a"), 5.0);
                self.light(x, y, z, 90.0, hex("#ff8a7a"), 1.0, 7.0);
            }
            "ice" => {
                self.burst(x, y, z, r, hex("#bff2ff"), 8.0);
                for _ in 0..12 {
                    let (a, s, k, m) = (self.rng.range(-2.4, 0.4), self.rng.range(1.5, 5.0), self.rng.range(1.5, 4.0), self.rng.range(16.0, 34.0));
                    let b = self.bit(Sh::Diamond, x, y, z, [a.cos() * s * dir.signum(), -a.sin() * s, 0.0], k, k * 1.4, hex("#d8f7ff"), m);
                    b.grav = 0.24;
                    b.spin = 0.3;
                    b.glow = 0.3;
                }
                self.light(x, y, z, 130.0, cyan, 1.2, 10.0);
            }
            "zap" => {
                for i in 0..5 {
                    let l = self.rng.range(18.0, 40.0);
                    let b = self.bit(Sh::Zap, x, y, z, [0.0; 3], l, 9.0, cyan, 12.0);
                    b.rot = i as f32 * 1.26;
                    b.add = 1.0;
                    b.glow = 1.2;
                }
                self.burst(x, y, z, r * 0.8, cyan, 7.0);
                self.light(x, y, z, 170.0, cyan, 2.0, 14.0);
            }
            "fire" => {
                self.embers(x, y, z, 9);
                self.burst(x, y, z, r, hot, 7.0);
                self.light(x, y, z, 130.0, hot, 1.5, 12.0);
            }
            "grab" => {
                self.ring(x, y, z, 26.0, WHITE, 8.0, false);
            }
            "wall" => {
                self.burst(x, y, z, r * 1.3, WHITE, 6.0);
                self.dust(x, z, true, 0.0);
                self.streaks(8, x, y, z, dir, hex("#ffe9c0"), 5.0);
                self.light(x, y, z, 110.0, WHITE, 1.0, 8.0);
            }
            "slam" => {
                self.ring(x, 1.0, z, 120.0, hex("#ffe2b0"), 14.0, true);
                self.burst(x, y.max(6.0), z, r * 1.3, gold, 8.0);
                self.dust(x, z, true, w.run.def.mood.wet);
                self.streaks(10, x, y.max(6.0), z, 0.0, gold, 6.0);
                self.light(x, 20.0, z, 170.0, gold, 1.5, 10.0);
            }
            "parry" => {
                self.ring(x, y, z, 70.0, cyan, 13.0, false);
                self.ring(x, y, z, 42.0, WHITE, 9.0, false);
                let b = self.bit(Sh::Star, x, y, z, [0.0; 3], 34.0, 34.0, cyan, 12.0);
                b.add = 1.0;
                b.glow = 1.3;
                b.spin = 0.05;
                self.streaks(9, x, y, z, 0.0, cyan, 6.0);
                self.light(x, y, z, 200.0, cyan, 1.9, 16.0);
                self.kick = self.kick.max(0.7);
            }
            "armor" => {
                self.burst(x, y, z, r * 0.6, hex("#b9c4d8"), 5.0);
                self.streaks(5, x, y, z, -dir, hex("#cfd8ea"), 4.0);
            }
            "wood" => {
                self.burst(x, y, z, r * 0.8, hex("#ffd9a0"), 6.0);
                self.dust(x, z, false, 0.0);
                self.scrap("item/plank", "crate", x, y, z, 3);
            }
            _ => {
                self.burst(x, y, z, r, gold, 7.0);
                self.burst(x, y, z, r * 0.55, WHITE, 4.0);
                self.streaks(5, x, y, z, dir, gold, 5.0);
                self.light(x, y, z, 95.0, gold, 1.0, 7.0);
            }
        }
        if power > 1.6 {
            self.kick = self.kick.max(0.5);
        }
    }
    /// The wink that says: get out of the way.
    pub fn glint(&mut self, x: f32, y: f32, z: f32) {
        for (r, c, m) in [(30.0, hex("#ff4a3a"), 16.0), (17.0, WHITE, 12.0)] {
            let b = self.bit(Sh::Star, x, y, z, [0.0; 3], r, r, c, m);
            b.add = 1.0;
            b.glow = 1.3;
            b.spin = 0.10;
        }
        self.light(x, y, z, 90.0, hex("#ff5a4a"), 1.2, 14.0);
    }
    pub fn embers(&mut self, x: f32, y: f32, z: f32, n: u32) {
        for _ in 0..n {
            let (a, s, m) = (self.rng.range(-1.2, 1.2), self.rng.range(0.6, 2.4), self.rng.range(20.0, 46.0));
            let b = self.bit(Sh::Disc, x + a * 6.0, y, z, [a * s * 0.6, s * 1.2, 0.0], 1.1, 1.1, hex("#ffb04a"), m);
            b.add = 1.0;
            b.glow = 1.2;
            b.grav = -0.02;
            b.drag = 0.97;
        }
    }
    pub fn scrap(&mut self, set: &'static str, pal: &str, x: f32, y: f32, z: f32, n: u32) {
        for _ in 0..n {
            let v = [self.rng.range(-3.6, 3.6), self.rng.range(2.0, 6.0), self.rng.range(-0.5, 0.5)];
            let (rot, spin) = (self.rng.range(0.0, 12.0), self.rng.range(-0.5, 0.5));
            let (dx, dy) = (self.rng.range(-12.0, 12.0), self.rng.range(0.0, 20.0));
            self.scraps.push(Scrap { set, pal: pal.into(), x: x + dx, y: y + dy, z, v, rot, spin, t: 0.0 });
        }
    }
    pub fn smash(&mut self, x: f32, y: f32, z: f32, item: &str, blast: bool) {
        self.dust(x, z, true, 0.0);
        let (set, n) = if matches!(item, "crate" | "barrel" | "pot") { ("item/plank", 10) } else { ("item/shard", 7) };
        self.scrap(set, item, x, y, z, n);
        if blast {
            let hot = hex("#ff8a3a");
            self.burst(x, 40.0, z, 74.0, hot, 15.0);
            self.burst(x, 40.0, z, 46.0, hex("#ffe7a0"), 11.0);
            self.ring(x, 30.0, z, 210.0, hot, 18.0, false);
            self.ring(x, 1.0, z, 260.0, hex("#ffd08a"), 22.0, true);
            for _ in 0..20 {
                let (a, s, r, m) = (self.rng.range(-3.1, 0.0), self.rng.range(1.0, 5.0), self.rng.range(8.0, 19.0), self.rng.range(20.0, 46.0));
                let b = self.bit(Sh::Puff, x, 34.0, z, [a.cos() * s, -a.sin() * s * 0.9, 0.0], r, r, if m < 32.0 { hot } else { hex("#4a3a42") }, m);
                b.drag = 0.92;
                b.grow = 0.25;
                b.glow = if m < 32.0 { 0.9 } else { 0.0 };
            }
            self.embers(x, 40.0, z, 26);
            self.light(x, 50.0, z, 420.0, hot, 2.8, 30.0);
            self.white = self.white.max(0.4);
            self.kick = 1.2;
        }
    }
    pub fn splash(&mut self, x: f32, z: f32) {
        for _ in 0..16 {
            let (a, s, m) = (self.rng.range(-1.0, 1.0), self.rng.range(2.0, 5.6), self.rng.range(20.0, 40.0));
            let k = self.rng.range(1.0, 2.6);
            let b = self.bit(Sh::Disc, x, 2.0, z, [a * 2.6, s, 0.0], k, k * 1.3, hex("#cfeaf7"), m);
            b.grav = 0.22;
        }
        self.ring(x, 1.0, z, 60.0, hex("#bfe6f5"), 16.0, true);
    }

    /// Feeds the swoosh behind a limb. `a` is the joint it swings from.
    pub fn trail(&mut self, id: u32, pivot: [f32; 2], tip: [f32; 2], c: Rgb) {
        let t = self.trails.entry(id).or_insert(Trail { pts: VecDeque::new(), c, live: true });
        t.c = c;
        t.live = true;
        // Walk the arc between samples so fast frames still draw a curve.
        if let Some(&(p0, t0, _)) = t.pts.back() {
            let a = |p: [f32; 2], q: [f32; 2]| ((q[1] - p[1]).atan2(q[0] - p[0]), ((q[0] - p[0]).powi(2) + (q[1] - p[1]).powi(2)).sqrt());
            let (a0, r0) = a(p0, t0);
            let (mut a1, r1) = a(pivot, tip);
            while a1 - a0 > 3.1416 {
                a1 -= 6.2832;
            }
            while a1 - a0 < -3.1416 {
                a1 += 6.2832;
            }
            let n = 5;
            for i in 1..n {
                let k = i as f32 / n as f32;
                let (an, r) = (mix(a0, a1, k), mix(r0, r1, k));
                let p = [mix(p0[0], pivot[0], k), mix(p0[1], pivot[1], k)];
                t.pts.push_back((p, [p[0] + an.cos() * r, p[1] + an.sin() * r], k * -1.0 + 1.0));
            }
        }
        t.pts.push_back((pivot, tip, 0.0));
    }

    pub fn step(&mut self, storm: bool) -> bool {
        self.t += 1.0;
        for b in &mut self.bits {
            b.t += 1.0;
            b.x += b.v[0];
            b.y += b.v[1];
            b.z += b.v[2];
            b.v[1] -= b.grav;
            b.v[0] *= b.drag;
            if b.grav <= 0.0 || b.drag < 0.97 {
                b.v[1] *= b.drag;
            }
            b.w += b.grow;
            b.h += b.grow * if b.floor { 0.30 } else { 1.0 };
            b.rot += b.spin;
            if b.y < 0.0 && b.grav > 0.0 {
                b.y = 0.0;
                b.v[1] *= -0.3;
                b.v[0] *= 0.6;
            }
        }
        self.bits.retain(|b| b.t < b.max);
        for s in &mut self.scraps {
            s.t += 1.0;
            s.x += s.v[0];
            s.y += s.v[1];
            s.z += s.v[2];
            s.v[1] -= 0.32;
            s.rot += s.spin;
            if s.y < 0.0 {
                s.y = 0.0;
                s.v[1] = if s.v[1] < -1.2 { s.v[1] * -0.4 } else { 0.0 };
                s.v[0] *= 0.6;
                s.v[2] *= 0.5;
                s.spin *= 0.5;
            }
        }
        self.scraps.retain(|s| s.t < 90.0);
        for p in &mut self.pops {
            p.t += 1.0;
        }
        self.pops.retain(|p| p.t < if p.kind >= 2 { 76.0 } else { 44.0 });
        for l in &mut self.lights {
            l.1 -= 1.0;
        }
        self.lights.retain(|l| l.1 > 0.0);
        for t in self.trails.values_mut() {
            for p in &mut t.pts {
                p.2 += 1.0;
            }
            while t.pts.front().is_some_and(|p| p.2 > 7.0) {
                t.pts.pop_front();
            }
            t.live = false;
        }
        self.trails.retain(|_, t| !t.pts.is_empty());
        self.shake *= 0.86;
        self.kick *= 0.82;
        self.white *= 0.80;
        self.bolt *= 0.90;
        let mut crack = false;
        if storm {
            self.next_bolt -= 1.0;
            if self.next_bolt <= 0.0 {
                self.bolt = 1.0;
                crack = true;
                self.next_bolt = if self.rng.chance(0.35) { 9.0 } else { self.rng.range(220.0, 620.0) };
            }
        }
        crack
    }

    pub fn shake_xy(&mut self) -> [f32; 2] {
        if self.shake < 0.4 {
            return [0.0, 0.0];
        }
        let a = self.rng.range(0.0, 6.28);
        [a.cos() * self.shake, a.sin() * self.shake * 0.7]
    }

    pub fn draw(&self, v: &mut View) {
        for b in &self.bits {
            let life = b.t / b.max;
            let mut p = Prim::new(b.sh, b.x, FLOOR_Y + b.z - b.y, b.w.max(0.6), b.h.max(0.6), b.c);
            p.rot = b.rot;
            p.add = b.add;
            p.glow = b.glow;
            p.seed = b.seed;
            p.life = life;
            p.p = b.p * (1.0 - life);
            p.c[3] *= match b.sh {
                Sh::Puff | Sh::Diamond => 1.0,
                Sh::Burst => 1.0,
                _ => (1.0 - life).powf(0.6),
            };
            if b.sh == Sh::Streak {
                p.half[0] *= 1.0 - life * 0.6;
            }
            if b.floor {
                v.under.push(p);
            } else {
                v.over.push(p);
            }
        }
        for (l, t, m) in &self.lights {
            let k = t / m;
            v.lights.push(Light { c: mul(l.c, k * k), ..*l });
        }
        for t in self.trails.values() {
            let p: Vec<_> = t.pts.iter().collect();
            for w in p.windows(2) {
                let q = |s: &([f32; 2], [f32; 2], f32), k: f32| [mix(s.0[0], s.1[0], k), mix(s.0[1], s.1[1], k)];
                let k0 = (1.0 - w[0].2 / 7.5).max(0.0);
                let k1 = (1.0 - w[1].2 / 7.5).max(0.0);
                let bands = [(0.38, 0.0), (0.80, 0.55), (1.06, 1.0)];
                for b in bands.windows(2) {
                    let col = |k: f32, e: f32| {
                        let c = haymaker_forge::color::lerp3(t.c, WHITE, e * k * 0.8);
                        let m = e * k;
                        [c[0] * m, c[1] * m, c[2] * m]
                    };
                    let (a, b0) = (q(w[0], b[0].0), q(w[0], b[1].0));
                    let (c, d) = (q(w[1], b[0].0), q(w[1], b[1].0));
                    let (ca, cb, cc, cd) = (col(k0, b[0].1), col(k0, b[1].1), col(k1, b[0].1), col(k1, b[1].1));
                    for (pt, cl) in [(a, ca), (b0, cb), (c, cc), (b0, cb), (d, cd), (c, cc)] {
                        v.tris.extend([pt[0], pt[1], cl[0], cl[1], cl[2], 0.0, 0.9]);
                    }
                }
            }
        }
    }

    /// Falling rain and what it does to the ground.
    pub fn rain(&self, v: &mut View, amount: f32, wind: f32) {
        let n = (amount * 170.0) as i32;
        let slant = 0.16 + wind * 0.20;
        for i in 0..n {
            let h = hash2(i, 1, 9);
            let k = hash2(i, 2, 9);
            let sp = 13.0 + k * 8.0;
            let y = (self.t * sp + h * 900.0) % 420.0 - 30.0;
            let x = (hash2(i, 3, 9) * 760.0 - y * slant + (self.t * 0.0)).rem_euclid(720.0) - 40.0;
            let near = k > 0.7;
            let mut p = Prim::new(Sh::Box, v.cam + x, y, if near { 0.6 } else { 0.5 }, if near { 9.0 } else { 5.5 }, [0.72, 0.84, 1.0, if near { 0.30 } else { 0.17 }]);
            p.rot = slant.atan();
            p.add = 1.0;
            v.over.push(p);
        }
        for i in 0..(amount * 34.0) as i32 {
            let per = 14.0 + hash2(i, 4, 9) * 8.0;
            let c = (self.t / per + hash2(i, 5, 9) * 8.0).floor() as i32;
            let f = (self.t / per + hash2(i, 5, 9) * 8.0).fract();
            let (x, z) = (hash2(i, c, 21) * 680.0 - 20.0, hash2(i, c, 22) * 138.0 - 6.0);
            let mut p = Prim::new(Sh::Ring, v.cam + x, FLOOR_Y + z, 1.0 + f * 4.0, 0.6 + f * 1.3, [0.7, 0.85, 1.0, 0.42 * (1.0 - f)]);
            p.add = 1.0;
            p.p = 0.5;
            v.under.push(p);
            if f < 0.4 {
                let mut p = Prim::new(Sh::Box, v.cam + x, FLOOR_Y + z - 2.0 - f * 5.0, 0.5, 1.2, [0.8, 0.9, 1.0, 0.5]);
                p.add = 1.0;
                v.under.push(p);
            }
        }
    }
}
