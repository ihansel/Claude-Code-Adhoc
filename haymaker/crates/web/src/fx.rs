//! Sparks, dust, trails, splinters, rain. Nothing here can change a fight.

use crate::house;
use haymaker_core::data::Shell;
use crate::render::*;
use haymaker_core::sim::*;
use haymaker_forge::color::{hex, Rgb};
use haymaker_forge::math::*;
use std::collections::{HashMap, VecDeque};
use std::rc::Rc;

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
    back: bool,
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
    pub size: f32,
}

pub struct Pop {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub text: String,
    pub kind: u8,
    pub t: f32,
    pub id: u32,
    max: f32,
}
impl Pop {
    /// Ticks until it is gone; the last ten of them it fades.
    pub fn life(&self) -> f32 {
        self.max
    }
}

/// A word drawn on the picture itself.
pub struct Shout {
    pub at: V3,
    pub text: String,
    pub c: Rgb,
    pub size: f32,
    pub lean: f32,
    pub t: f32,
    pub max: f32,
    pub id: u32,
}

struct Trail {
    /// Pivot, tip, age.
    pts: VecDeque<(V3, V3, f32)>,
    c: Rgb,
}

pub struct Fx {
    /// The last blow of a fight has the page.
    pub last: bool,
    pub dark: crate::dark::Dark,
    pub lift: crate::lift::Lift,
    /// How far a banner has come down over the top of the page, 0 to 1.
    pub dip: f32,
    /// The name of the stage, standing in the street.
    pub bill: Option<crate::bill::Bill>,
    /// What is painted on the road, and the keys it was painted with.
    pub road: Vec<crate::bill::Bill>,
    pub road_keys: Vec<Vec<String>>,
    pub bits: Vec<Bit>,
    pub scraps: Vec<Scrap>,
    pub pops: Vec<Pop>,
    /// Small words that wait for a big one to be read.
    late: Vec<(f32, f32, f32, String)>,
    /// Somebody has the page to themselves.
    pub taken: bool,
    pub lights: Vec<(Light, f32, f32)>,
    trails: HashMap<u32, Trail>,
    pub shake: f32,
    /// A tilt of the head, radians.
    pub roll: f32,
    pub kick: f32,
    /// A shove of the camera: metres along the street, up, and closer.
    pub shove: [haymaker_forge::anim::Spring; 3],
    way: f32,
    pub white: f32,
    /// An impact panel: ticks left, colour, the blow.
    pub plate: Option<(f32, Rgb, V3)>,
    plate_wait: f32,
    /// From when the page may turn gold again.
    gilt: f32,
    /// Until when a flurry has to do without another star.
    flurry: Option<f32>,
    /// Who went white, and when: see [`Fx::pale`].
    pales: Vec<(u32, f32)>,
    /// Big words for big blows.
    pub shouts: Vec<Shout>,
    /// How many words there have been.
    said: u32,
    /// Whether the player allows flashes.
    pub flashy: bool,
    /// What this game says its own blows and cues look like, and what they
    /// want of others: a sound, and a jump of the page.
    pub looks: Rc<Shell>,
    pub asks: Vec<(String, f32)>,
    pub bolt: f32,
    next_bolt: f32,
    pub thunder: bool,
    pub rng: Rng,
    pub t: f32,
}

/// Ticks a swoosh hangs in the air.
const TRAIL: f32 = 7.0;
const WHITE: Rgb = [1.0, 1.0, 1.0];
const INK: Rgb = [0.045, 0.040, 0.060];

impl Fx {
    pub fn new() -> Fx {
        Fx {
            dark: Default::default(),
            lift: Default::default(),
            bill: None,
            road: vec![],
            road_keys: vec![],
            last: false,
            bits: vec![],
            scraps: vec![],
            pops: vec![],
            late: vec![],
            taken: false,
            lights: vec![],
            trails: HashMap::new(),
            shake: 0.0,
            roll: 0.0,
            kick: 0.0,
            shove: Default::default(),
            way: 0.6,
            white: 0.0,
            plate: None,
            plate_wait: 0.0,
            dip: 0.0,
            gilt: 0.0,
            pales: vec![],
            flurry: None,
            shouts: vec![],
            said: 0,
            flashy: true,
            looks: house::now(),
            asks: vec![],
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
        self.bits.push(Bit { sh, x, y, z, v, w, h, grow: 0.0, rot: 0.0, spin: 0.0, t: 0.0, max, c: [c[0], c[1], c[2], 1.0], add: 0.0, glow: 0.0, grav: 0.0, drag: 1.0, seed, p: 0.2, floor: false, back: false });
        self.bits.last_mut().unwrap()
    }
    pub fn light(&mut self, x: f32, y: f32, z: f32, r: f32, c: Rgb, k: f32, t: f32) {
        self.lights.push((Light { at: world(x, y, z + 14.0), r: r * M * 1.5, c: mul(linear(c), k * 2.6), cone: 0.0 }, t, t));
    }
    fn streaks(&mut self, n: u32, x: f32, y: f32, z: f32, dir: f32, c: Rgb, speed: f32) {
        for _ in 0..n {
            let a = if dir == 0.0 { self.rng.range(0.0, 6.28) } else { self.rng.range(-0.9, 0.9) + if dir < 0.0 { 3.1416 } else { 0.0 } };
            let s = speed * self.rng.range(0.5, 1.3);
            let l = self.rng.range(7.0, 16.0);
            let m = self.rng.range(9.0, 18.0);
            let b = self.bit(Sh::Streak, x, y, z, [a.cos() * s, -a.sin() * s, 0.0], l, 2.1, c, m);
            b.rot = a;
            b.drag = 0.86;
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
        b.p = 0.20;
        b.floor = flat;
    }
    fn burst(&mut self, x: f32, y: f32, z: f32, r: f32, c: Rgb, t: f32) -> bool {
        // Ten blows a second in black and white would be ten white flashes.
        if let Some(next) = self.flurry {
            if self.t < next {
                return false;
            }
            self.flurry = Some(self.t + 22.0);
        }
        let rot = self.rng.range(0.0, 6.0);
        let b = self.bit(Sh::Burst, x, y, z, [0.0; 3], r * 1.45, r * 1.25, c, t);
        b.rot = rot;
        b.grow = r * 0.03;
        true
    }
    /// One that lands on whoever is playing: red, in front, and in their teeth.
    pub fn ouch(&mut self, x: f32, y: f32, z: f32, dir: f32, power: f32) {
        let red = hex("#ff3b2e");
        self.burst(x, y, z + 3.0, 20.0 + 22.0 * power, red, 6.0);
        self.streaks(7, x, y, z, dir, red, 7.0);
        self.kick = self.kick.max(0.35);
        self.shove[0].v += dir * 0.05;
    }
    /// A blow on a body: a big star behind it and a small one on the knuckles.
    fn crack(&mut self, x: f32, y: f32, z: f32, r: f32, c: Rgb, t: f32) {
        if !self.burst(x, y, z, r * 1.7, c, t) {
            return;
        }
        self.bits.last_mut().unwrap().back = true;
        self.flurry = self.flurry.map(|_| 0.0);
        // Small, and gone while the fist is still there: it marks the place.
        // However big the blow, no bigger than a fist and a bit: there is a head there.
        self.burst(x, y, z, (r * 0.46).min(13.0), c, (t * 0.4).clamp(4.0, 5.0));
    }
    /// Lines rushing in on a blow.
    fn rays(&mut self, x: f32, y: f32, z: f32, r: f32, c: Rgb, t: f32) {
        let b = self.bit(Sh::Rays, x, y, z, [0.0; 3], r * 1.5, r, c, t);
        b.p = 0.42;
    }
    /// Asks for an impact panel. They are rationed: a page of nothing but
    /// splash panels has none, and fast flashing is not safe for everyone.
    pub fn panel(&mut self, x: f32, y: f32, z: f32, c: Rgb, t: f32) {
        if self.flashy && self.plate_wait <= 0.0 {
            self.plate = Some((t, c, world(x, y, z)));
            self.plate_wait = 54.0;
        }
    }
    /// Whether somebody hit may turn white for it. A flurry of blows would have
    /// the page flicker, so it gets two of these a second, and a panel makes three.
    pub fn pale(&mut self, id: u32) -> bool {
        let t = self.t;
        self.pales.retain(|p| t - p.1 < 60.0);
        if self.pales.iter().any(|p| p.0 == id && t - p.1 < 6.0) {
            return true;
        }
        let go = self.pales.len() < 2 && self.pales.iter().all(|p| t - p.1 > 14.0);
        if go {
            self.pales.push((id, t));
        }
        go
    }
    pub fn shout(&mut self, x: f32, y: f32, z: f32, text: &'static str, c: Rgb, size: f32) {
        if self.shouts.iter().any(|s| s.t < 9.0) {
            return;
        }
        self.word(world(x, y, z), text.into(), c, size, 17.0);
    }
    /// Speed lines behind somebody going too fast to see.
    pub fn rush(&mut self, at: V3, dx: f32, tall: f32, c: Rgb) {
        for i in 0..5 {
            let y = self.rng.range(-1.0, 1.0) * tall;
            let l = self.rng.range(34.0, 78.0);
            let k = if i == 0 { INK } else { c };
            let (m, w) = (self.rng.range(7.0, 13.0), self.rng.range(1.2, 3.4));
            let b = self.bit(Sh::Streak, at.x / M - dx.signum() * l * 0.5, (at.y + y) / M, at.z / DEPTH, [dx.signum() * 1.5, 0.0, 0.0], l, w, k, m);
            b.drag = 0.8;
        }
    }
    /// A train that has stopped, and a street that has not.
    pub fn stops(&mut self, cam: f32, far: f32, way: f32) {
        self.shove[0].v += way * 0.30;
        self.shove[2].v += 0.07;
        self.roll += way * 0.05;
        self.word(world(cam + 300.0, -14.0, far), "KA-CHUNK!".into(), [0.96, 0.92, 0.82], 1.12, 20.0);
        for i in 0..7 {
            self.dust(cam + 40.0 + 92.0 * i as f32, far * (0.15 + 0.13 * (i % 6) as f32), i % 2 == 0, 0.0);
        }
        for _ in 0..26 {
            let (x, y, z) = (cam + self.rng.range(-40.0, 600.0), self.rng.range(6.0, 190.0), self.rng.range(0.0, far));
            let (l, w, m) = (self.rng.range(60.0, 190.0), self.rng.range(1.0, 4.0), self.rng.range(6.0, 13.0));
            let c = if self.rng.range(0.0, 1.0) < 0.5 { INK } else { [0.95, 0.90, 0.80] };
            let b = self.bit(Sh::Streak, x, y, z, [way * 15.0, 0.0, 0.0], l, w, c, m);
            b.drag = 0.86;
        }
    }
    /// Lettering that was written for this very moment. There is one word on
    /// the page at a time: the newer one, unless the older is a good deal
    /// louder or has something to tell you.
    pub fn word(&mut self, at: V3, text: String, c: Rgb, size: f32, max: f32) {
        let lean = self.rng.range(-0.16, 0.10);
        let told = self.pops.iter().any(|p| p.kind >= 1 && p.kind < 3 && p.t < 30.0);
        if told && size < 1.0 || self.shouts.iter().any(|s| s.t < 10.0 && s.size > size * 1.3) {
            return;
        }
        self.said += 1;
        self.shouts.clear();
        self.shouts.push(Shout { at, text: house::told(text), c, size, lean, t: 0.0, max, id: self.said });
    }
    /// A number, or a word that says what has happened and what to do about it.
    pub fn pop(&mut self, x: f32, y: f32, z: f32, text: String, kind: u8) {
        // The big word first: this one waits until it has been read.
        if kind == 2 && (self.taken || self.shouts.iter().any(|s| s.size >= 1.2 && s.t < 30.0)) {
            self.late.push((x, y, z, text));
            return;
        }
        if kind == 1 || kind == 2 {
            if self.pops.iter().any(|p| p.kind < 3 && p.kind > kind && p.t < 24.0) {
                return;
            }
            self.pops.retain(|p| p.kind != 1 && p.kind != 2);
            self.shouts.retain(|s| s.size >= 1.0);
        }
        self.said += 1;
        let max = match kind {
            0 => 40.0,
            1 => 30.0,
            _ if text == "OVERBOARD!" => 40.0,
            _ => 60.0,
        };
        self.pops.push(Pop { x, y, z, text: house::told(text), kind, t: 0.0, id: self.said, max });
    }

    /// Draws what `shell.jsonc` says about a blow or a cue of that name.
    pub fn show(&mut self, name: &str, x: f32, y: f32, z: f32, dir: f32, power: f32) {
        let looks = self.looks.clone();
        let Some(l) = looks.fx.get(name) else { return };
        for s in &l.draw {
            let (c, r) = (hex(&s.c), s.r + s.grow * power);
            match s.what.as_str() {
                "crack" => self.crack(x, y, z, r, c, s.t),
                "rays" => self.rays(x, y, z, r, c, s.t),
                "ring" => self.ring(x, y, z, r, c, s.t, false),
                "floor" => self.ring(x, 1.0, z, r, c, s.t, true),
                "streaks" => self.streaks(s.n, x, y, z, dir, c, s.speed),
                "light" => self.light(x, y, z, r, c, 1.5, s.t),
                "page" => self.panel(x, y, z, c, s.t),
                "embers" => self.embers(x, y, z, s.n),
                "dust" => self.dust(x, z, r > 20.0, 0.0),
                "splash" => self.splash(x, z),
                _ => {
                    self.burst(x, y, z, r, c, s.t);
                }
            }
        }
        if !l.words.is_empty() && !self.shouts.iter().any(|s| s.t < 9.0) {
            let s = l.words[self.rng.int(l.words.len() as u32) as usize].clone();
            let c = if l.c.is_empty() { hex("#ffd23e") } else { hex(&l.c) };
            self.word(world(x + dir * 24.0, y.max(70.0) + 76.0, z), s, c, if l.size > 0.0 { l.size } else { 0.66 }, 17.0);
        }
        self.kick = self.kick.max(l.kick);
        self.white = self.white.max(l.flash * if self.flashy { 1.0 } else { 0.3 });
        if !l.sound.is_empty() || l.shake > 0.0 {
            self.asks.push((l.sound.clone(), l.shake));
        }
    }
    pub fn hit(&mut self, w: &World, x: f32, y: f32, z: f32, dir: f32, fx: &str, power: f32) {
        self.flurry = if w.hush > 0 { Some(self.flurry.unwrap_or(0.0)) } else { None };
        // The camera takes the punch too.
        self.shove[0].v += dir * power * 0.034;
        self.shove[2].v += power * 0.016;
        if power > 0.5 {
            self.shove[1].v -= power * 0.012;
        }
        let looks = self.looks.clone();
        let fx = match looks.fx.get(fx) {
            Some(l) => {
                self.show(fx, x, y, z, dir, power);
                if l.like.is_empty() {
                    return;
                }
                l.like.as_str()
            }
            None => fx,
        };
        let gold = hex("#ffc24a");
        let hot = hex("#ff7a3a");
        let cyan = hex("#7fe9ff");
        let r = 15.0 + power * 9.0;
        match fx {
            "bang" => {
                self.crack(x, y, z, r * 1.6, gold, 9.0);
                self.rays(x, y, z, 150.0, INK, 5.0);
                self.streaks(9, x, y, z, dir, gold, 8.0);
                if power > 0.62 {
                    // Seldom, or it says nothing: an ordinary heavy blow has a
                    // star and a word, and only now and then the whole page.
                    if self.t > self.gilt {
                        self.panel(x, y, z, hex("#e2a024"), 3.0);
                        self.gilt = self.t + 330.0;
                    }
                    let s = ["KRAK!", "WHAM!", "THOK!", "KRUNCH!", "BOK!"][self.rng.range(0.0, 4.99) as usize];
                    self.shout(x + dir * 34.0, y.max(70.0) + 78.0, z, s, hex("#ffd23e"), 0.72);
                }
                self.light(x, y, z, 150.0, gold, 1.7, 10.0);
            }
            "super" => {
                self.crack(x, y, z, 78.0, gold, 15.0);
                self.rays(x, y, z, 260.0, INK, 9.0);
                self.panel(x, y, z, hex("#d9261c"), 5.0);
                self.shout(x + dir * 30.0, y.max(70.0) + 84.0, z, "KRA-KOOM!", hex("#ff4b32"), 1.15);
                self.ring(x, 1.0, z, 260.0, gold, 24.0, true);
                self.streaks(26, x, y, z, 0.0, gold, 11.0);
                self.light(x, y, z, 380.0, gold, 2.6, 24.0);
                self.kick = 1.0;
            }
            "slash" => {
                let b = self.bit(Sh::Streak, x, y, z, [0.0; 3], r * 2.4, 3.6, hex("#ff5a5a"), 8.0);
                b.rot = -0.6 * dir;
                self.burst(x, y, z, r * 0.8, hex("#e8322a"), 6.0);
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
                }
                self.light(x, y, z, 130.0, cyan, 1.2, 10.0);
            }
            "zap" => {
                for i in 0..5 {
                    let l = self.rng.range(18.0, 40.0);
                    let b = self.bit(Sh::Zap, x, y, z, [0.0; 3], l, 9.0, cyan, 12.0);
                    b.rot = i as f32 * 1.26;
                }
                self.burst(x, y, z, r, cyan, 7.0);
                self.shout(x, y.max(70.0) + 74.0, z, "KZZAK!", cyan, 0.62);
                self.light(x, y, z, 170.0, cyan, 2.0, 14.0);
            }
            "sing" => {
                let red = hex("#ff2b4e");
                for (i, r) in [70.0, 120.0, 180.0].into_iter().enumerate() {
                    self.ring(x, y, z, r, if i == 1 { WHITE } else { red }, 10.0 + 5.0 * i as f32, false);
                }
                let s = ["LAAAA!", "AAAAH!", "OOOOH!"][self.rng.range(0.0, 2.99) as usize];
                self.shout(x + dir * 20.0, y.max(70.0) + 80.0, z, s, red, 0.80);
                self.light(x, y, z, 170.0, red, 1.6, 14.0);
            }
            "steam" => {
                self.burst(x, 40.0, z, r * 1.2, hex("#f4efe2"), 7.0);
                self.shout(x, 150.0, z, "FSSSSH!", hex("#f4efe2"), 0.66);
            }
            "wet" => {
                self.splash(x, z);
                self.streaks(10, x, y, z, dir, hex("#e6f1f4"), 7.0);
                self.shout(x + dir * 24.0, 140.0, z, "SPLOOSH!", hex("#bfe3ea"), 0.66);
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
                self.burst(x, y, z, r * 1.5, hex("#ffe9c0"), 7.0);
                self.rays(x, y, z, 130.0, INK, 5.0);
                self.shout(x, y.max(50.0) + 76.0, z, "THUDD!", hex("#ffe9c0"), 0.70);
                self.dust(x, z, true, 0.0);
                self.streaks(8, x, y, z, dir, hex("#ffe9c0"), 5.0);
                self.light(x, y, z, 110.0, WHITE, 1.0, 8.0);
            }
            "slam" => {
                self.ring(x, 1.0, z, 120.0, hex("#ffe2b0"), 14.0, true);
                self.burst(x, y.max(6.0), z, r * 1.5, gold, 8.0);
                self.shout(x, 138.0, z, "WHUMP!", gold, 0.62);
                self.dust(x, z, true, w.run.def.mood.wet);
                self.streaks(10, x, y.max(6.0), z, 0.0, gold, 6.0);
                self.light(x, 20.0, z, 170.0, gold, 1.5, 10.0);
            }
            "parry" => {
                self.ring(x, y, z, 70.0, cyan, 13.0, false);
                self.ring(x, y, z, 42.0, WHITE, 9.0, false);
                self.rays(x, y, z, 170.0, INK, 6.0);
                // The whole page for it, but not for each of a run of them.
                if self.t > self.gilt - 120.0 {
                    self.panel(x, y, z, hex("#2fb9cf"), 3.0);
                    self.gilt = self.t + 330.0;
                }
                let b = self.bit(Sh::Star, x, y, z, [0.0; 3], 40.0, 40.0, cyan, 12.0);
                b.spin = 0.05;
                self.streaks(9, x, y, z, 0.0, cyan, 6.0);
                self.light(x, y, z, 200.0, cyan, 1.9, 16.0);
                self.kick = self.kick.max(0.7);
            }
            "block" => {
                // Iron: a flat, bright star and a word that rings.
                self.burst(x, y, z, 17.0 + 12.0 * power, hex("#f4efe0"), 6.0);
                self.rays(x, y, z, 90.0 + 80.0 * power, INK, 4.0);
                self.streaks(8, x, y, z, -dir, hex("#ffe2a0"), 6.5);
                self.light(x, y, z, 120.0, hex("#fff0c8"), 1.3, 7.0);
                if power > 0.42 {
                    let s = ["KLANG!", "TONK!", "DENG!"][self.rng.range(0.0, 2.99) as usize];
                    self.shout(x, y.max(70.0) + 66.0, z, s, hex("#dfe6ee"), 0.62);
                }
            }
            "dent" => {
                self.crack(x, y, z, 58.0, hex("#ffe2a0"), 8.0);
                self.scrap("shard", "hatch", x, y, z, 4);
                self.streaks(10, x, y, z, dir, hex("#ffe2a0"), 7.0);
                self.shout(x, y.max(70.0) + 66.0, z, "CRUMP!", gold, 0.86);
            }
            "armor" => {
                self.burst(x, y, z, r * 0.6, hex("#b9c4d8"), 5.0);
                self.streaks(5, x, y, z, -dir, hex("#cfd8ea"), 4.0);
            }
            "wood" => {
                self.burst(x, y, z, r * 0.8, hex("#ffd9a0"), 6.0);
                self.dust(x, z, false, 0.0);
                self.scrap("plank", "crate", x, y, z, 3);
            }
            _ => {
                self.crack(x, y, z, r * 1.45, gold, 7.0);
                self.streaks(3 + (power * 8.0) as u32, x, y, z, dir, gold, 5.0);
                self.light(x, y, z, 95.0, gold, 1.0, 7.0);
            }
        }
    }
    /// The wink that says: get out of the way.
    /// The spark that says a blow is coming: red for the ones no deflect
    /// should be bet on, pale gold and smaller for the rest.
    pub fn glint(&mut self, x: f32, y: f32, z: f32, red: bool) {
        let (hue, k) = if red { (hex("#ff4a3a"), 1.0) } else { (hex("#ffd45a"), 0.72) };
        for (r, c, m) in [(30.0 * k, hue, 16.0), (17.0 * k, WHITE, 12.0)] {
            let b = self.bit(Sh::Star, x, y, z, [0.0; 3], r, r, c, m);
            b.spin = 0.10;
        }
        self.light(x, y, z, 90.0 * k, hue, 1.2 * k, 14.0);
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
            let size = self.rng.range(0.6, 1.2);
            self.scraps.push(Scrap { set, pal: pal.into(), x: x + dx, y: y + dy, z, v, rot, spin, t: 0.0, size });
        }
    }
    pub fn smash(&mut self, x: f32, y: f32, z: f32, item: &str, blast: bool) {
        self.dust(x, z, true, 0.0);
        let (set, n) = if matches!(item, "crate" | "barrel" | "pot") { ("plank", 10) } else { ("shard", 7) };
        self.scrap(set, item, x, y, z, n);
        if blast {
            let hot = hex("#ff8a3a");
            self.burst(x, 40.0, z, 74.0, hot, 15.0);
            self.rays(x, 40.0, z, 260.0, INK, 8.0);
            self.panel(x, 40.0, z, hex("#ef7a1c"), 4.0);
            self.shout(x, 150.0, z, "BA-DOOM!", hot, 0.95);
            self.ring(x, 30.0, z, 210.0, hot, 18.0, false);
            self.ring(x, 1.0, z, 260.0, hex("#ffd08a"), 22.0, true);
            for _ in 0..20 {
                let (a, s, r, m) = (self.rng.range(-3.1, 0.0), self.rng.range(1.0, 5.0), self.rng.range(8.0, 19.0), self.rng.range(20.0, 46.0));
                let b = self.bit(Sh::Puff, x, 34.0, z, [a.cos() * s, -a.sin() * s * 0.9, 0.0], r, r, if m < 32.0 { hot } else { hex("#4a3a42") }, m);
                b.drag = 0.92;
                b.grow = 0.25;
                b.glow = if m < 32.0 { 0.4 } else { 0.0 };
            }
            self.embers(x, 40.0, z, 26);
            self.light(x, 50.0, z, 420.0, hot, 2.8, 30.0);
            self.kick = 0.8;
        }
    }
    /// Somebody has reached the water, a long way down.
    pub fn plip(&mut self, x: f32, y: f32, z: f32) {
        let c = hex("#f4efe2");
        self.ring(x, y, z, 15.0, c, 16.0, true);
        for (dx, dy) in [(-0.35, 1.5), (0.05, 2.1), (0.4, 1.4)] {
            self.bit(Sh::Disc, x, y + 2.0, z, [dx, dy, 0.0], 1.7, 2.4, c, 20.0);
        }
        self.shout(x, y + 26.0, z, "plip.", c, 0.34);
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

    /// Feeds the swoosh behind a limb: the joint it swings from, and its tip.
    pub fn trail(&mut self, id: u32, pivot: V3, tip: V3, c: Rgb) {
        let t = self.trails.entry(id).or_insert(Trail { pts: VecDeque::new(), c });
        t.c = c;
        // Walk the arc between ticks so fast swings still draw a curve.
        if let Some(&(p0, t0, age)) = t.pts.back() {
            let (a, b) = (t0 - p0, tip - pivot);
            let (la, lb) = (a.len(), b.len());
            if age < 1.5 && la > 0.05 && lb > 0.05 {
                const N: usize = 6;
                for i in 1..N {
                    let k = i as f32 / N as f32;
                    let d = (a * ((1.0 - k) / la) + b * (k / lb)).norm();
                    let p = p0.lerp(pivot, k);
                    t.pts.push_back((p, p + d * mix(la, lb, k), age * (1.0 - k)));
                }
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
        if !self.late.is_empty() && !self.taken && !self.shouts.iter().any(|s| s.size >= 1.2 && s.t < 30.0) {
            // Only the last of them: the others are old news.
            let (x, y, z, s) = self.late.pop().unwrap_or_default();
            self.late.clear();
            self.pop(x, y, z, s, 2);
        }
        for p in &mut self.pops {
            p.t += 1.0;
        }
        self.pops.retain(|p| p.t < p.life());
        for p in &mut self.shouts {
            p.t += 1.0;
        }
        self.shouts.retain(|p| p.t < p.max);
        self.plate_wait -= 1.0;
        if let Some(p) = &mut self.plate {
            p.0 -= 1.0;
            if p.0 <= 0.0 {
                self.plate = None;
            }
        }
        for l in &mut self.lights {
            l.1 -= 1.0;
        }
        self.lights.retain(|l| l.1 > 0.0);
        for t in self.trails.values_mut() {
            for p in &mut t.pts {
                p.2 += 1.0;
            }
            while t.pts.front().is_some_and(|p| p.2 > TRAIL) {
                t.pts.pop_front();
            }
        }
        self.trails.retain(|_, t| !t.pts.is_empty());
        self.shake *= 0.87;
        self.way += 0.13;
        for (s, w) in self.shove.iter_mut().zip([0.42, 0.46, 0.34]) {
            s.step(0.0, w, 0.55);
        }
        self.roll *= 0.84;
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
        // A struck bell, not static: one line, swinging, slowly turning.
        let (s, j) = ((self.t * 2.3).sin(), self.rng.range(-0.25, 0.25));
        [(self.way.cos() * s + j) * self.shake, (self.way.sin() * s - j) * self.shake * 0.8]
    }

    pub fn draw(&self, v: &mut View) {
        let eye = v.cam.eye();
        if let Some((t, c, at)) = &self.plate {
            // One flat colour, black figures, white lines.
            v.plate = Some(linear(*c));
            v.fx.clear();
            v.lights.clear();
            let far = *at + (*at - eye).norm() * 3.0;
            let paper = [0.965, 0.93, 0.845, 1.0];
            v.fx.push(Prim { p: 0.16, seed: 0.13 + (t * 0.29).fract() * 0.5, add: 0.0, life: 0.0, ..Prim::on(Sh::Rays, far, 5.6, 4.2, paper) });
            v.fx.push(Prim { p: 0.40, seed: 0.41 + (t * 0.17).fract() * 0.4, life: 0.0, ..Prim::on(Sh::Rays, far, 6.4, 4.8, [INK[0], INK[1], INK[2], 1.0]) });
            for b in self.bits.iter().filter(|b| b.sh == Sh::Burst) {
                let at = world(b.x, b.y, b.z);
                let at = at + (eye - at).norm() * if b.back { -0.62 } else { 0.55 };
                v.fx.push(Prim { rot: b.rot, seed: b.seed, life: 0.0, ..Prim::on(b.sh, at, b.w * M * 1.15, b.h * M * 1.15, b.c) });
            }
            return;
        }
        for b in &self.bits {
            let life = b.t / b.max;
            let mut at = world(b.x, b.y, b.z);
            if !b.floor {
                // Clear of the bodies it bursts from, along the line of sight.
                // The star goes behind them: it must frame a face, not cover it.
                at += (eye - at).norm() * match b.sh {
                    Sh::Puff => 0.15,
                    Sh::Burst if b.back => -0.62,
                    _ => 0.55,
                };
            }
            let mut p = Prim::on(b.sh, at, b.w.max(0.6) * M, b.h.max(0.6) * M, b.c);
            if b.floor {
                p.flat = true;
                p.half[1] = p.half[0];
            }
            p.rot = b.rot;
            p.add = b.add;
            p.glow = b.glow;
            p.seed = b.seed;
            p.life = life;
            p.p = if b.sh == Sh::Rays { b.p } else { b.p * (1.0 - life * 0.5) };
            p.c[3] *= match b.sh {
                Sh::Puff | Sh::Burst | Sh::Splash | Sh::Wave | Sh::Ring | Sh::Rays | Sh::Star | Sh::Zap | Sh::Diamond | Sh::Streak => 1.0,
                _ => (1.0 - life).powf(0.6),
            };
            if b.sh == Sh::Streak {
                p.half[0] *= 1.0 - life * 0.5;
                p.half[1] *= 1.0 - life * 0.8;
            }
            v.fx.push(p);
        }
        for (l, t, m) in &self.lights {
            let k = t / m;
            v.lights.push(Light { c: mul(l.c, k * k), ..*l });
        }
        for t in self.trails.values() {
            for i in 1..t.pts.len() {
                let (a, b) = (t.pts[i - 1], t.pts[i]);
                let (ka, kb) = (a.2 / (TRAIL + 0.5), b.2 / (TRAIL + 0.5));
                let at = |s: &(V3, V3, f32), k: f32| s.0 + (s.1 - s.0) * k;
                let (lo, hi) = (0.40, 1.07);
                let q = [(at(&a, lo), ka, 0.0), (at(&a, hi), ka, 1.0), (at(&b, lo), kb, 0.0), (at(&b, hi), kb, 1.0)];
                for i in [0, 1, 2, 1, 3, 2] {
                    let (p, k, y) = q[i];
                    v.ribbons.extend([p.x, p.y, p.z, t.c[0], t.c[1], t.c[2], 0.95, k, y]);
                }
            }
        }
    }

    /// Falling rain, and what it does to the ground.
    pub fn rain(&self, v: &mut View, t: f32, amount: f32, wind: f32) {
        if self.plate.is_some() {
            return;
        }
        let n = (amount * 210.0) as i32;
        let slant = 0.10 + wind * 0.16;
        let mid = v.cam.at.x;
        for i in (0..n).step_by(3) {
            let (h, k) = (hash2(i, 1, 9), hash2(i, 2, 9));
            let z = -0.3 + k * k * 9.0;
            let sp = 0.17 + k * 0.05;
            let y = 5.0 - (t * sp + h * 31.0) % 5.6;
            // Drops belong to the street, not to the lens.
            let x = (hash2(i, 3, 9) * 14.0 + y * slant - mid).rem_euclid(14.0) - 7.0 + mid;
            let at = v3(x, y, z);
            let near = z > 4.0;
            let a = if near { 0.16 } else { 0.24 };
            let mut p = Prim::on(Sh::Streak, at, if near { 0.34 } else { 0.21 }, if near { 0.0085 } else { 0.0060 }, [0.93, 0.92, 0.86, a * 3.4]);
            p.rot = std::f32::consts::FRAC_PI_2 - slant.atan() * 0.9;
            v.fx.push(p);
        }
        for i in 0..(amount * 26.0) as i32 {
            let per = 12.0 + hash2(i, 4, 9) * 8.0;
            let s = t / per + hash2(i, 5, 9) * 8.0;
            let (c, f) = (s.floor() as i32, s.fract());
            if f > 0.55 {
                continue;
            }
            let at = v3(mid - 5.0 + hash2(i, c, 21) * 10.0, 0.045, hash2(i, c, 22) * 4.4);
            let mut p = Prim::on(Sh::Splash, at, 0.055, 0.055, [0.75, 0.86, 1.0, 0.75]);
            p.life = f / 0.55;
            p.seed = hash2(i, c, 23);
            v.fx.push(p);
        }
    }

    /// Whatever comes down slower than rain, or goes up.
    pub fn fall(&self, v: &mut View, f: &Fall, t: f32, amount: f32, wind: f32) {
        if self.plate.is_some() {
            return;
        }
        let mid = v.cam.at.x;
        for i in 0..(amount * f.many) as i32 {
            let h = |k: i32| hash2(i, k, 31);
            let (size, z) = (mix(f.size[0], f.size[1], h(1) * h(1)), -0.3 + h(2) * h(2) * 9.0);
            // The big ones are in more of a hurry, and mind the wind less.
            let big = mix(0.8, 1.25, h(1));
            let y = (h(3) * 31.0 - t * f.speed * big).rem_euclid(5.6) - 0.5;
            let sway = f.sway * (t * mix(0.02, 0.05, h(4)) + h(5) * 6.28).sin();
            let x = (h(6) * 14.0 + t * wind * f.drift / big + sway - mid).rem_euclid(14.0) - 7.0 + mid;
            // Turning over as it goes, it is now a disc and now a line.
            let turn = t * mix(0.03, 0.09, h(7)) + h(8) * 6.28;
            let thin = mix(1.0, turn.sin().abs().max(0.25), f.flat);
            let (c, k) = (f.c[0], h(9));
            let c: Rgb = std::array::from_fn(|i| mix(c[i], f.c[1][i], k));
            // What burns goes out and comes back as the air gets at it. It gets
            // smaller, not fainter: on this page everything has an edge.
            let live = if f.burns { noise2(t * 0.06, i as f32 * 3.7, 5) * 1.5 } else { 1.0 };
            if live < 0.35 {
                continue;
            }
            let size = size * live;
            let mut p = Prim::on(if f.burns { Sh::Disc } else { Sh::Flake }, v3(x, y, z), size, size * thin, [c[0], c[1], c[2], 1.0]);
            p.rot = turn * 0.6;
            p.p = f.rim;
            v.fx.push(p);
        }
    }
}

/// Weather that is not rain. Lengths in metres, times in ticks.
pub struct Fall {
    /// How many there are in the picture with `mood.rain` at 1.
    many: f32,
    /// How fast they sink; under zero they rise.
    speed: f32,
    /// How far they swing to either side, and how far a wind of 1 carries them.
    sway: f32,
    drift: f32,
    size: [f32; 2],
    /// How much of a leaf they are: 0 for a ball.
    flat: f32,
    /// Their colours, as printed.
    c: [Rgb; 2],
    /// Where the ink begins along one side of them, 1.3 for none.
    rim: f32,
    burns: bool,
}
impl Fall {
    /// The names are `data::FALLS`. Nothing for rain.
    pub fn of(name: &str) -> Option<Fall> {
        Some(match name {
            "snow" => Fall { many: 420.0, speed: 0.014, sway: 0.16, drift: 0.012, size: [0.014, 0.036], flat: 0.15, c: [[0.97, 0.97, 0.95], [0.90, 0.94, 0.97]], rim: 0.98, burns: false },
            "ash" => Fall { many: 260.0, speed: 0.007, sway: 0.24, drift: 0.008, size: [0.012, 0.034], flat: 0.9, c: [[0.46, 0.43, 0.43], [0.20, 0.18, 0.20]], rim: 1.3, burns: false },
            "embers" => Fall { many: 300.0, speed: -0.011, sway: 0.13, drift: 0.016, size: [0.014, 0.034], flat: 0.6, c: [[1.0, 0.42, 0.10], [1.0, 0.78, 0.30]], rim: 1.3, burns: true },
            _ => return None,
        })
    }
}
