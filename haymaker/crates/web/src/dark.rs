//! The lights go out. What is left is ink, paper and one follow-spot, worked
//! by somebody who is a little late.
use crate::render::{world, View, H, M, W};
use haymaker_core::sim::World;
use haymaker_forge::math::*;

#[derive(Default)]
pub struct Dark {
    pub on: bool,
    /// Ticks since the switch was last thrown.
    t: f32,
    /// Where the spot falls, how wide, and how fast it is being swung.
    at: V3,
    wide: f32,
    v: V3,
    was: bool,
}

/// When the spot finds its man.
const FOUND: f32 = 52.0;

impl Dark {
    pub fn set(&mut self, on: bool) {
        if self.on != on {
            *self = Dark { on, was: self.on, at: self.at, wide: 0.0, ..Dark::default() };
        }
    }
    /// The bulbs stutter before they give up, or before they come back.
    pub fn out(&self, flashy: bool) -> bool {
        let t = self.t;
        if t < 18.0 && self.was != self.on {
            return if flashy { matches!(t as i32, 0..=2 | 7..=9 | 14..=17) } else { t > 10.0 } == self.on;
        }
        self.on
    }
    /// True on the tick the spot comes on.
    pub fn step(&mut self, w: &World) -> bool {
        self.t += 1.0;
        if !self.on {
            return false;
        }
        let heroes: Vec<_> = w.actors.iter().filter(|a| a.team == 0 && a.alive() && !a.gone).collect();
        if heroes.is_empty() {
            return false;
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
        self.wide += ((1.75 + apart.min(1.6)) - self.wide) * 0.20;
        self.t == FOUND
    }
    pub fn light(&self, v: &mut View, flashy: bool) {
        if !self.out(flashy) {
            return;
        }
        v.stark = [1.0, 0.0, 1.0];
        v.gloom = [0.5, 1.0];
        v.lamp = [[0.0; 4]; 4];
        v.lights.clear();
        if self.t < FOUND || !self.on {
            return;
        }
        let c = v.cam.project(self.at);
        let r = self.wide * c[2];
        v.spot = [c[0] / W, 1.0 - c[1] / H, r / W, r * 0.36 / H];
        v.gloom[0] = 0.5 + (c[0] / W - 0.5) * 0.35;
    }
}
