//! What a cue can do to the page. The lights go out: what is left is ink, paper
//! and one follow-spot, worked by somebody who is a little late. Or a tunnel
//! goes by, one lamp at a time. Or the whole street is printed again in other
//! inks.
use crate::render::{world, View, H, M, W};
use haymaker_core::data::Mood;
use haymaker_forge::color::hex;
use haymaker_core::sim::World;
use haymaker_forge::math::*;

/// How the lights are.
#[derive(Clone, Copy, Default, PartialEq)]
pub enum Lamps {
    #[default]
    On,
    Out,
    Tunnel,
}

#[derive(Default)]
pub struct Dark {
    pub now: Lamps,
    /// Ticks since the switch was last thrown.
    t: f32,
    /// Where the spot falls, how wide, and how fast it is being swung.
    at: V3,
    wide: f32,
    v: V3,
    was: Lamps,
    pub inks: Inks,
}

/// When the spot finds its man.
const FOUND: f32 = 52.0;
/// Ticks from one tunnel lamp to the next.
const PASS: i32 = 40;

/// The five colours the scenery is printed in, while they change.
#[derive(Default)]
pub struct Inks {
    /// The name of the set in use; empty for the stage's own.
    now: String,
    was: String,
    t: f32,
}
/// How long the brush takes across the page.
const TURN: f32 = 34.0;

impl Inks {
    fn turn(&mut self, to: &str) {
        if self.now != to {
            *self = Inks { was: std::mem::replace(&mut self.now, to.into()), now: to.into(), t: 0.0 };
        }
    }
    fn set(m: &Mood, name: &str) -> Option<[[f32; 3]; 5]> {
        let p = m.pages.get(name).filter(|p| p.len() == 5)?;
        Some(std::array::from_fn(|i| hex(&p[i])))
    }
    fn print(&self, m: &Mood, v: &mut View) {
        let own = v.tone.page;
        v.tone.page = Inks::set(m, &self.now).unwrap_or(own);
        if self.t < TURN && self.now != self.was {
            v.were = Inks::set(m, &self.was).unwrap_or(own);
            v.turn = self.t / TURN;
        }
    }
}

impl Dark {
    /// Takes a cue if it is one of these, and says what is heard.
    pub fn cue(&mut self, f: &str) -> Option<&'static str> {
        if let Some(p) = f.strip_prefix("page:") {
            self.inks.turn(p);
            return Some("wipe");
        }
        let (to, sound) = match f {
            "dark" => (Lamps::Out, "blackout"),
            "tunnel" => (Lamps::Tunnel, "tunnel"),
            "light" => (Lamps::On, "lamp"),
            _ => return None,
        };
        if self.now == to {
            return None;
        }
        *self = Dark { now: to, was: self.now, at: self.at, inks: std::mem::take(&mut self.inks), ..Dark::default() };
        Some(sound)
    }
    /// Whether somebody has put the lights out.
    pub fn out(&self) -> bool {
        self.now == Lamps::Out
    }
    /// The bulbs stutter before they give up, or before they come back.
    fn lamps(&self, flashy: bool) -> Lamps {
        let t = self.t;
        let new = t >= 18.0 || if flashy { matches!(t as i32, 0..=2 | 7..=9 | 14..=17) } else { t > 10.0 };
        if new { self.now } else { self.was }
    }
    /// What is heard this tick, if anything.
    pub fn step(&mut self, w: &World) -> Option<&'static str> {
        self.t += 1.0;
        self.inks.t += 1.0;
        match self.now {
            Lamps::On => return None,
            Lamps::Tunnel => return (self.t as i32 % PASS == 0).then_some("pass"),
            Lamps::Out => {}
        }
        let heroes: Vec<_> = w.actors.iter().filter(|a| a.team == 0 && a.alive() && !a.gone).collect();
        if heroes.is_empty() {
            return None;
        }
        let n = heroes.len() as f32;
        let to = heroes.iter().fold(V3::ZERO, |s, a| s + world(a.x, 0.0, a.z)) * (1.0 / n);
        let apart = heroes.iter().map(|a| (a.x * M - to.x).abs()).fold(0.0, f32::max);
        if self.t <= FOUND {
            // It comes on in the wrong place.
            self.at = to + v3(-1.9, 0.0, 0.3);
            self.v = V3::ZERO;
        }
        self.v = (self.v + (to - self.at) * 0.020) * 0.80;
        self.at = self.at + self.v;
        let mut wide = 1.75 + apart.min(1.6);
        if let Some((p, half, _)) = w.follow_spot(1.0) {
            // Here the light means something: it is where the house says it is.
            self.at = world(p[0], 0.0, p[1]);
            wide = half * M;
        }
        self.wide += (wide - self.wide) * 0.20;
        (self.t == FOUND).then_some("spot")
    }
    pub fn light(&self, m: &Mood, v: &mut View, flashy: bool) {
        self.inks.print(m, v);
        let lamps = self.lamps(flashy);
        if lamps == Lamps::On {
            return;
        }
        v.stark = [1.0, 0.0, 1.0];
        v.gloom = [0.5, 1.0];
        v.lamp = [[0.0; 4]; 4];
        v.lights.clear();
        if lamps == Lamps::Tunnel {
            // Half as fast for whoever asked for no flashing.
            v.gloom = [self.t / PASS as f32 * if flashy { 1.0 } else { 0.5 }, 2.0];
            v.spot = [0.0, 0.0, if flashy { 0.255 } else { 0.32 }, 0.0];
            return;
        }
        if self.t < FOUND || self.now != Lamps::Out {
            return;
        }
        let c = v.cam.project(self.at);
        let r = self.wide * c[2];
        v.spot = [c[0] / W, 1.0 - c[1] / H, r / W, r * 0.36 / H];
        v.gloom[0] = 0.5 + (c[0] / W - 0.5) * 0.35;
    }
}
