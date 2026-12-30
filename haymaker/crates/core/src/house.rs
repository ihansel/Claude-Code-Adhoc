//! Two rooms that take part. A train whose brakes throw everybody who has both
//! feet on the floor; and a house that hates whoever is in the light, and has
//! bottles.
//!
//! Neither takes sides. The cue `brake` stops a train, whoever pulls the cord;
//! the house wakes up whenever the lights are out (`dark`).

use crate::data::*;
use crate::device::Device;
use crate::sim::*;
use crate::stage::Phase;
use haymaker_forge::math::{clamp, mix};

pub const TRAIN: Device = Device {
    name: "brake",
    on: |s| s.brake.is_some(),
    step: World::train,
    cue: |w, f, by| {
        if f == "brake" {
            w.cord(by);
        }
    },
    leap: |w, _| w.jolt_in().is_some_and(|n| (6..12).contains(&n)),
    ..Device::NONE
};
pub const HOUSE: Device = Device {
    name: "house",
    on: |s| s.house.is_some(),
    check: |s, g| g.item(s.house.as_ref().map_or("", |h| &h.item)),
    step: World::crowd,
    ..Device::NONE
};

/// Ticks a bottle is in the air.
pub const FLIGHT: u32 = 36;
/// Ticks until the spot has been found and swung round.
pub const FOUND: u32 = 52;
/// Ticks a train takes to get going again.
const AGAIN: u32 = 90;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Train {
    /// Ticks since somebody pulled the cord, from 1; 0 is a train on time.
    pub t: u32,
    /// Who did.
    pub hand: u32,
    /// Ticks of fighting since the last time.
    idle: u32,
    /// How many times it has been called out.
    told: u32,
    /// How far behind it is, in ticks of full speed, now and a tick ago.
    late: [f32; 2],
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Lob {
    pub from: [f32; 3],
    pub to: [f32; 2],
    /// Below 0 it has not been thrown yet.
    pub t: i32,
    pub n: u32,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Crowd {
    /// The middle of the spot, in stage units, now and a tick ago.
    pub at: [f32; 2],
    pub was: [f32; 2],
    v: [f32; 2],
    /// 0 to 1: how long they have been looking at somebody.
    pub heat: f32,
    pub lobs: Vec<Lob>,
    thrown: u32,
}

impl World {
    /// How fast the train goes, 0 to 1.
    pub fn pace_of_train(&self) -> f32 {
        let (Some(b), t) = (&self.run.def.brake, self.run.train.t) else { return 1.0 };
        if t == 0 {
            return 1.0;
        }
        let tell = b.tell.max(1);
        if t < tell {
            // It fights the wheels first, and then they hold.
            let k = t as f32 / tell as f32;
            mix(1.0, 0.34, k * k)
        } else if t < tell + b.halt {
            0.0
        } else {
            let k = clamp((t - tell - b.halt) as f32 / AGAIN as f32, 0.0, 1.0);
            k * k
        }
    }
    /// How far a train is behind time, part of the way to the next tick.
    pub fn late(&self, k: f32) -> f32 {
        let l = self.run.train.late;
        mix(l[0], l[1], self.run.part(k))
    }
    /// Ticks until the wheels lock, if the cord has been pulled.
    pub fn jolt_in(&self) -> Option<u32> {
        let (b, t) = (self.run.def.brake.as_ref()?, self.run.train.t);
        (t > 0 && t <= b.tell).then(|| b.tell - t)
    }
    /// The follow-spot, if the house has one and the lights are out: middle and
    /// half its width, in stage units, and how hot it is.
    pub fn follow_spot(&self, k: f32) -> Option<([f32; 2], f32, f32)> {
        let h = self.run.def.house.as_ref().filter(|_| self.run.sea.dark && self.run.sea.night >= FOUND)?;
        let c = &self.run.crowd;
        Some(([mix(c.was[0], c.at[0], k), mix(c.was[1], c.at[1], k)], h.wide * 0.5 * mix(1.0, 0.74, c.heat * c.heat), c.heat))
    }

    /// Somebody has hold of the cord.
    pub(crate) fn cord(&mut self, by: u32) {
        if self.run.def.brake.is_some() && self.run.train.t == 0 {
            (self.run.train.t, self.run.train.hand, self.run.train.idle) = (1, by, 0);
        }
    }

    fn train(&mut self) {
        let def = self.run.def.clone();
        let Some(b) = &def.brake else { return };
        let pace = self.pace_of_train();
        let fight = self.run.phase == Phase::Fight;
        let boss = self.run.def.encounters.get(self.run.enc).is_some_and(|e| e.boss);
        let foes = self.foes().filter(|f| f.alive() && f.st != St::Enter).count();
        let r = &mut self.run.train;
        r.late = [r.late[1], r.late[1] + 1.0 - pace];
        if r.t == 0 {
            // By the timetable: only once there is somebody to throw about, and
            // never while the man himself is here to do it.
            if b.every > 0 && fight && !boss && foes >= 2 {
                r.idle += 1;
                if r.idle >= b.every {
                    self.raise("brake");
                }
            }
            return;
        }
        r.t += 1;
        let t = r.t;
        if t == 2 {
            r.told += 1;
            let told = r.told;
            self.sfx("squeal", self.cam + VIEW_W * 0.5);
            if told < 4 {
                if let Some((x, y, z)) = self.heads() {
                    self.events.push(Ev::Text { x, y, z, text: b.call.clone(), kind: 2 });
                }
            }
        }
        if t < b.tell && t % 9 == 0 {
            self.events.push(Ev::Shake(0.8 + 1.6 * t as f32 / b.tell as f32));
        }
        if t == b.tell {
            self.jolt(b);
        }
        if t > b.tell + b.halt + AGAIN {
            self.run.train.t = 0;
        }
    }

    /// Over the heads of the heroes.
    pub(crate) fn heads(&self) -> Option<(f32, f32, f32)> {
        let all: Vec<_> = self.actors.iter().filter(|a| a.id != 0 && a.team == 0 && a.alive()).collect();
        let a = all.first()?;
        Some((all.iter().map(|a| a.x).sum::<f32>() / all.len() as f32, self.kits[a.kit].tall + 14.0, a.z))
    }

    /// The wheels lock. Whoever has nothing under them does not notice.
    fn jolt(&mut self, b: &Brake) {
        let hand = self.run.train.hand;
        let way = if b.push < 0.0 { -1.0 } else { 1.0 };
        self.events.push(Ev::Flag("jolt".into()));
        self.events.push(Ev::Shake(11.0));
        self.sfx("jolt", self.cam + VIEW_W * 0.5);
        for p in self.props.iter_mut().filter(|p| p.hp > 0.0) {
            p.jolt = 14;
        }
        // Whoever jumped in time gets the credit for everybody who did not.
        let up = self.actors.iter().filter(|a| a.id != 0 && a.team == 0 && a.alive() && a.y > 0.0).map(|a| a.id).next();
        let mut n = 0;
        let hit = Hit { react: React::Launch, lift: 4.6, push: b.push.abs(), stop: 6, fx: "hit".into(), sfx: "hit_mid".into(), ..Hit::default() };
        for i in 0..self.actors.len() {
            let v = &self.actors[i];
            if v.id == 0 || v.id == hand || !v.hittable() || v.y > 0.0 || matches!(v.st, St::Fly | St::Down | St::Enter | St::Held | St::Hold | St::Tinned) {
                continue;
            }
            let mut v = std::mem::take(&mut self.actors[i]);
            let at = (v.x, 34.0, v.z + 1.0);
            let by = if v.team == 1 { up.unwrap_or(0) } else { 0 };
            let dmg = b.dmg * if v.boss { 0.5 } else { 1.0 };
            self.wound(&mut v, &hit, dmg, way, by, 9, at);
            n += (v.team == 1) as u32;
            self.actors[i] = v;
        }
        if let Some(k) = up.filter(|_| n > 0).and_then(|id| self.find(id)) {
            let a = &mut self.actors[k];
            a.score += 300 * n;
            a.meter = (a.meter + 5.0 * n as f32).min(100.0);
            let (x, z) = (a.x, a.z);
            if n >= 2 {
                self.events.push(Ev::Text { x, y: 190.0, z, text: b.thrown.clone(), kind: 2 });
            }
        }
    }

    fn crowd(&mut self) {
        let def = self.run.def.clone();
        let Some(h) = &def.house else { return };
        let (dark, night) = (self.run.sea.dark, self.run.sea.night);
        let far = self.depth();
        let live: Vec<[f32; 2]> = self.actors.iter().filter(|a| a.id != 0 && a.team == 0 && a.alive() && !a.gone).map(|a| [a.x, a.z]).collect();
        let c = &mut self.run.crowd;
        c.was = c.at;
        if dark && !live.is_empty() {
            let n = live.len() as f32;
            let to = live.iter().fold([0.0; 2], |s, p| [s[0] + p[0] / n, s[1] + p[1] / n]);
            if night <= FOUND {
                // It comes on in the wrong place.
                *c = Crowd { at: [to[0] - 150.0, to[1] + 14.0], was: [to[0] - 150.0, to[1] + 14.0], lobs: std::mem::take(&mut c.lobs), thrown: c.thrown, ..Crowd::default() };
            } else {
                for i in 0..2 {
                    c.v[i] = (c.v[i] + (to[i] - c.at[i]) * 0.0042 * h.quick) * 0.86;
                    c.at[i] += c.v[i];
                }
                c.at[1] = clamp(c.at[1], 12.0, far - 12.0);
                let half = h.wide * 0.5;
                let mid = c.at;
                let lit: Vec<(u32, [f32; 2])> = self.actors.iter().filter(|a| a.id != 0 && a.alive() && !a.gone && a.st != St::Enter && (a.x - mid[0]).abs() < half).map(|a| (a.id, [a.x, a.z])).collect();
                let c = &mut self.run.crowd;
                let old = c.heat;
                c.heat = if lit.is_empty() { (c.heat - 0.6 / h.patience.max(1) as f32).max(0.0) } else { c.heat + 1.0 / h.patience.max(1) as f32 };
                let mut heard = None;
                if old < 0.55 && c.heat >= 0.55 {
                    heard = Some(("boo", None));
                } else if c.heat >= 1.0 && self.actors.iter().any(|a| a.id != 0 && a.team == 0 && (a.inv > 0 || matches!(a.st, St::Down | St::GetUp | St::Fly))) {
                    // Even they do not throw at somebody who is down.
                    self.run.crowd.heat = 0.99;
                } else if c.heat >= 1.0 {
                    c.heat = 0.0;
                    c.thrown += 1;
                    let round = c.thrown;
                    for n in 0..h.throws {
                        let r = |k: u32| ((round * 31 + n * 17 + k * 7).wrapping_mul(2654435761) >> 16) as f32 / 65535.0 - 0.5;
                        // At each of those in the light in turn, and never quite.
                        let to = lit.get(n as usize % lit.len().max(1)).map_or(mid, |l| l.1);
                        let wide = if n == 0 { 10.0 } else { 58.0 };
                        let c = &mut self.run.crowd;
                        c.lobs.push(Lob { from: [mid[0] + r(1) * 420.0, 190.0 + r(2) * 60.0, far + 190.0], to: [to[0] + r(3) * wide, clamp(to[1] + r(4) * 22.0, 4.0, far - 4.0)], t: -(n as i32 * 6), n: round * 8 + n });
                    }
                    heard = Some(("jeers", Some(h.call.clone())));
                }
                if let Some((s, text)) = heard {
                    self.sfx(s, mid[0]);
                    if let Some(text) = text {
                        self.events.push(Ev::Text { x: mid[0], y: 176.0, z: far, text, kind: 2 });
                    }
                }
            }
        }
        // What has been thrown comes down, light or no light.
        let mut down = vec![];
        self.run.crowd.lobs.retain_mut(|l| {
            l.t += 1;
            let hits = l.t >= FLIGHT as i32;
            if hits {
                down.push(l.to);
            }
            !hits
        });
        for [x, z] in down {
            self.events.push(Ev::Break { x, y: 14.0, z, item: (&h.item).into() });
            self.sfx("glass", x);
            for i in 0..self.actors.len() {
                let v = &self.actors[i];
                if v.id == 0 || !v.hittable() || v.y > 60.0 || matches!(v.st, St::Fly | St::Down | St::Enter | St::Tinned) || (v.x - x).abs() > 30.0 || (v.z - z).abs() > 17.0 {
                    continue;
                }
                let mut v = std::mem::take(&mut self.actors[i]);
                // The gang did not expect it of them.
                let foe = v.team == 1;
                let hit = Hit { react: if foe { React::Stun } else { React::High }, stun: if foe { h.daze } else { 22 }, push: 1.2, stop: 8, fx: "hit".into(), sfx: "hit_mid".into(), ..Hit::default() };
                if foe {
                    // Straight through whatever guard they have.
                    (v.guard, v.poise) = (0.0, 0.0);
                }
                let at = (v.x, self.kits[v.kit].tall * 0.86, v.z + 1.0);
                let dir = if v.x >= x { 1.0 } else { -1.0 };
                self.wound(&mut v, &hit, h.dmg, dir, 0, 9, at);
                if foe && v.boss {
                    self.events.push(Ev::Text { x: v.x, y: 190.0, z: v.z, text: h.thrown.clone(), kind: 2 });
                }
                self.actors[i] = v;
            }
        }
    }
}
