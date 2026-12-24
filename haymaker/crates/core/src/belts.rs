//! Moving floors, and what stands at the end of them.
//!
//! A `belt` carries whoever and whatever is on it. A `press` comes down in its
//! own time. Put one at the end of the other and the street has a mouth: the
//! gang know better than to stand in it, so they have to be put there.

use crate::data::*;
use crate::sim::*;
use crate::stage::*;

/// Ticks for which a falling press can still catch somebody.
const BITE: f32 = 4.0;
/// What is on the label.
const LABELS: [&str; 6] = ["{}, IN BRINE", "{}, IN OIL", "SMOKED {}", "{}, NO BONES", "{} CHUNKS", "{}, IN TOMATO"];

impl World {
    fn turns(&self, h: &Hazard) -> bool {
        !matches!(self.run.phase, Phase::Clear | Phase::Done) && (h.when.is_empty() || self.run.raised.contains(&h.when))
    }
    /// How fast the floor goes by under a place, in units a tick.
    pub fn belt(&self, x: f32, z: f32) -> f32 {
        let on = |h: &&Hazard| h.kind == "belt" && (x - h.x).abs() < h.w * 0.5 && (z - h.z).abs() < h.d * 0.5;
        self.run.def.hazards.iter().filter(on).filter(|h| self.turns(h)).map(|h| h.speed).sum()
    }
    /// Everything on a belt goes with it.
    pub(crate) fn belts(&mut self) {
        if !self.run.def.hazards.iter().any(|h| h.kind == "belt") {
            return;
        }
        for i in 0..self.actors.len() {
            let a = &self.actors[i];
            if a.id == 0 || a.stop > 0 || a.y > 0.5 || matches!(a.st, St::Held | St::Thrown | St::Enter | St::Pose) {
                continue;
            }
            let v = self.belt(a.x, a.z);
            if v == 0.0 {
                continue;
            }
            let mut a = std::mem::take(&mut self.actors[i]);
            a.x += v;
            // They work here. Anybody on their feet gets off in time.
            if a.team == 1 && a.free() {
                let mouth = |h: &&Hazard| h.kind == "press" && (h.z - a.z).abs() < h.d && (-40.0..170.0).contains(&((h.x - a.x) * v.signum()));
                if let Some(h) = self.run.def.hazards.iter().find(mouth) {
                    let side = if a.z < h.z && h.z - h.d * 0.5 > 8.0 || h.z + h.d * 0.5 > self.depth() - 8.0 { -1.0 } else { 1.0 };
                    a.z += side * 1.25;
                }
            }
            self.keep_in(&mut a);
            self.actors[i] = a;
        }
        for k in 0..self.props.len() + self.things.len() {
            let n = self.props.len();
            let t = if k < n { &self.props[k] } else { &self.things[k - n] };
            if t.gone || t.y > 0.0 && t.team != 9 || k >= n && t.y > 4.0 || self.data.items.get(&t.item).is_some_and(|d| d.half[0] > 0.0) {
                continue;
            }
            let v = self.belt(t.x, t.z);
            if k < n { self.props[k].x += v } else { self.things[k - n].x += v }
        }
    }
    /// A press that has just come down.
    pub(crate) fn stamp(&mut self, h: &Hazard, p: &Peril) {
        if p.on * h.on.max(1) as f32 >= BITE {
            return;
        }
        let out = if h.speed < 0.0 { -1.0 } else { 1.0 };
        if p.first {
            self.sfx("press", h.x);
            self.events.push(Ev::Shake(6.0));
            self.events.push(Ev::Dust { x: h.x - p.w * 0.8, z: h.z + p.d * 0.6, big: true });
            self.events.push(Ev::Dust { x: h.x + p.w * 0.8, z: h.z + p.d * 0.6, big: true });
            for k in 0..self.props.len() {
                let t = &self.props[k];
                if !t.gone && (t.x - p.x).abs() < p.w && (t.z - p.z).abs() < p.d {
                    self.props[k].hp = 0.5;
                    self.hurt_prop(k, 20.0, 20.0);
                }
            }
        }
        for i in 0..self.actors.len() {
            let v = &self.actors[i];
            let under = v.id != 0 && v.fried == 0 && v.y < p.top && (v.x - p.x).abs() < p.w && (v.z - p.z).abs() < p.d;
            if !under || v.lost || v.gone || matches!(v.st, St::Dead | St::Enter | St::Pose | St::Thrown) || v.team == 0 && !v.hittable() {
                continue;
            }
            let mut v = std::mem::take(&mut self.actors[i]);
            if v.team == 1 && !v.boss {
                self.tin(&mut v, h, p, out);
            } else {
                let dir = if v.x >= p.x { 1.0 } else { -1.0 };
                let hit = Hit { react: React::Launch, lift: 4.6, push: 4.4, stop: 9, fx: "spark".into(), sfx: "hit_heavy".into(), ..Hit::default() };
                let (by, at) = (if v.team == 1 { v.by } else { 0 }, (v.x, 52.0, v.z + 1.0));
                let dmg = h.dmg * if v.boss { 2.5 } else { 1.0 };
                self.wound(&mut v, &hit, dmg, dir, by, 9, at);
                v.fried = 40;
            }
            self.actors[i] = v;
        }
    }
    /// In at one end a thug, out at the other a tin.
    fn tin(&mut self, v: &mut Actor, h: &Hazard, p: &Peril, out: f32) {
        let name = self.kits[v.kit].def.name.to_uppercase();
        let text = LABELS[(v.id as usize + self.tick as usize / 7) % LABELS.len()].replace("{}", &name);
        self.fell(v);
        v.st = St::Dead;
        v.t = 0;
        v.gone = true;
        let x = p.x + out * (p.w + 16.0);
        let edge = 96.0;
        let read = (p.x + out * 24.0).clamp(self.cam + edge, self.cam + VIEW_W - edge);
        self.events.push(Ev::Tinned { x: p.x, z: p.z + p.d * 0.5, out });
        self.events.push(Ev::Text { x: read, y: 92.0, z: p.z + 4.0, text, kind: 2 });
        self.sfx("tinned", p.x);
        let id = self.id();
        let vz = self.rng.range(0.1, 0.7);
        self.things.push(Thing { id, item: h.makes.clone(), x, y: 34.0, z: p.z, vx: out * self.rng.range(1.5, 2.4), vy: 4.6, vz, uses: 1, team: 9, ..Thing::default() });
        if let Some(k) = self.find(v.by).filter(|k| self.actors[*k].team == 0) {
            let a = &mut self.actors[k];
            a.score += 1000;
            a.meter = (a.meter + 12.0).min(100.0);
        }
        if self.foes().next().is_none() {
            self.slow = self.slow.max(self.data.tuning.slowmo_ko);
        }
    }
}
