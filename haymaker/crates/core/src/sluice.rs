//! A gate at one end of a tunnel, and the sea behind it. It is heard first and
//! spits down the street ahead of itself; then the front of it comes down the street
//! and takes the feet from under whoever is standing. For as long as it runs,
//! whatever is lying down goes where it goes, and it brings kegs.
//!
//! It takes no sides: a keg bowls over whoever is in its way, and whoever hits
//! one decides where it goes next. The cue `sluice` opens the gate.

use crate::data::*;
use crate::device::Device;
use crate::sim::*;
use crate::stage::Phase;
use haymaker_forge::math::{clamp, smoothstep};

/// Units the front goes in a tick.
const SPEED: f32 = 12.0;
/// Units behind the front in which it reaches its height.
const RISE: f32 = 130.0;
/// Ticks it takes to run off.
const DRAIN: f32 = 80.0;
/// The side of a keg nobody has hit yet: everybody's enemy.
pub const ADRIFT: u8 = 3;

pub const DEVICE: Device = Device {
    name: "sluice",
    on: |s| s.sluice.is_some(),
    check: |s, g| g.item(s.sluice.as_ref().map_or("", |s| &s.keg)),
    step: World::sluice,
    cue: |w, f, _| {
        if f == "sluice" {
            w.turn_wheel();
        }
    },
    leap: |w, a| w.front_in(a.x).is_some_and(|n| (4..10).contains(&n)) || w.keg_in(a.x, a.z).is_some_and(|n| (5..12).contains(&n)),
    busy: World::surge,
    ..Device::NONE
};

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Gate {
    /// Ticks since it was opened, from 1; 0 while it is shut.
    pub t: u32,
    /// Where the front set out from.
    from: f32,
    /// Ticks of fighting since the last time.
    idle: u32,
    told: u32,
    /// How many kegs have come, ever; and gone down to one of them.
    sent: u32,
}

impl World {
    /// Where the front of the water is, if it is on its way.
    pub fn front(&self, k: f32) -> Option<f32> {
        let (s, g) = (self.run.def.sluice.as_ref()?, &self.run.gate);
        let past = g.t as f32 - 1.0 + self.run.part(k) - s.tell as f32;
        (g.t > s.tell).then_some(g.from + s.way() * SPEED * past)
    }
    /// How near the front is to setting out, from 0 to 1.
    pub fn coming(&self, k: f32) -> f32 {
        let t = self.run.gate.t as f32 - 1.0 + self.run.part(k);
        self.run.def.sluice.as_ref().filter(|s| (1..=s.tell).contains(&self.run.gate.t)).map_or(0.0, |s| clamp(t / s.tell as f32, 0.0, 1.0))
    }
    /// How high the water stands at a place, from 0 to 1.
    pub fn water(&self, x: f32, k: f32) -> f32 {
        let (Some(s), g) = (&self.run.def.sluice, &self.run.gate) else { return 0.0 };
        if g.t == 0 {
            return 0.0;
        }
        let t = g.t as f32 - 1.0 + self.run.part(k);
        let Some(f) = self.front(k) else { return 0.0 };
        let left = 1.0 - smoothstep(0.0, DRAIN, t - (s.tell + s.run) as f32);
        smoothstep(0.0, RISE, (f - x) * s.way()) * left
    }
    /// Ticks until the front is at a place.
    pub fn front_in(&self, x: f32) -> Option<u32> {
        let s = self.run.def.sluice.as_ref()?;
        let d = (x - self.front(1.0)?) * s.way();
        (d > 0.0).then_some((d / SPEED) as u32)
    }
    /// The nearest keg that is about to be here: how many ticks from now.
    pub fn keg_in(&self, x: f32, z: f32) -> Option<u32> {
        let near = |t: &&Thing| t.team == ADRIFT && !t.gone && (t.z - z).abs() < 17.0 && (x - t.x) * t.vx > 0.0;
        self.things.iter().filter(near).map(|t| ((x - t.x) / t.vx) as u32).min()
    }

    /// Whether the wave is on its way: from the first rumble until it has gone by.
    pub fn surge(&self) -> bool {
        self.run.def.sluice.as_ref().is_some_and(|s| self.run.gate.t > 0 && self.run.gate.t < s.tell + 80)
    }

    /// Somebody has turned the wheel.
    pub(crate) fn turn_wheel(&mut self) {
        if self.run.def.sluice.is_some() && self.run.gate.t == 0 {
            (self.run.gate.t, self.run.gate.idle) = (1, 0);
        }
    }

    pub(crate) fn sluice(&mut self) {
        let def = self.run.def.clone();
        let Some(s) = &def.sluice else { return };
        let fight = self.run.phase == Phase::Fight;
        let boss = self.run.def.encounters.get(self.run.enc).is_some_and(|e| e.boss);
        let foes = self.foes().filter(|f| f.alive() && f.st != St::Enter).count();
        let g = &mut self.run.gate;
        if g.t == 0 {
            if s.every > 0 && fight && foes >= 2 && (!boss || s.bosses) {
                g.idle += 1;
                // Not across a hose at neck height: a wave that has you off your
                // feet as the line arrives leaves nothing to be done about it.
                if g.idle >= s.every && !self.busy(DEVICE.name) {
                    self.raise("sluice");
                }
            }
            return;
        }
        g.t += 1;
        // When the last of them is down it runs off.
        if matches!(self.run.phase, Phase::Clear | Phase::Done) && g.t < s.tell + s.run {
            g.t = if g.t <= s.tell { 0 } else { s.tell + s.run };
            if g.t == 0 {
                return;
            }
        }
        let t = g.t;
        let mid = self.cam + VIEW_W * 0.5;
        if t == 2 {
            self.run.gate.told += 1;
            self.sfx("rumble", mid);
            if self.run.gate.told < 4 {
                if let Some((x, y, z)) = self.heads() {
                    self.events.push(Ev::Text { x, y, z, text: s.call.clone(), kind: 2 });
                }
            }
        }
        if t < s.tell && t % 8 == 0 {
            self.events.push(Ev::Shake(0.6 + 1.8 * t as f32 / s.tell as f32));
        }
        if t == s.tell {
            self.run.gate.from = mid - s.way() * (VIEW_W * 0.5 + 70.0);
            self.sfx("torrent", mid);
            self.events.push(Ev::Flag("bore".into()));
            self.events.push(Ev::Shake(8.0));
        }
        if t > s.tell {
            let (was, now) = (self.front(0.0).unwrap_or(0.0), self.front(1.0).unwrap_or(0.0));
            for i in 0..self.actors.len() {
                let a = &self.actors[i];
                // It has gone by them in this tick.
                if a.id != 0 && !a.boss && (a.x - was) * s.way() > 0.0 && (a.x - now) * s.way() <= 0.0 {
                    let mut a = std::mem::take(&mut self.actors[i]);
                    self.sway(&mut a, s.pull * 1.4);
                    self.actors[i] = a;
                }
            }
            // One at a time, the first of them where the hero is.
            let since = t - s.tell;
            if s.kegs > 0 && since >= 26 && t < s.tell + s.run {
                let gap = (s.run.saturating_sub(60) / s.kegs).max(12);
                if (since - 26) % gap == 0 && (since - 26) / gap < s.kegs {
                    self.keg(s, (since - 26) / gap);
                }
            }
        }
        self.wash(s);
        if t > s.tell + s.run + DRAIN as u32 {
            self.run.gate.t = 0;
        }
    }
    fn keg(&mut self, s: &Sluice, n: u32) {
        let deep = self.depth();
        let at = self.actors.iter().find(|a| a.id != 0 && a.team == 0 && a.alive()).map(|a| a.z);
        let z = match at.filter(|_| n % 2 == 0) {
            Some(z) => z,
            None => self.rng.range(12.0, deep - 12.0),
        };
        let x = self.cam + if s.pull > 0.0 { -60.0 } else { VIEW_W + 60.0 };
        let id = self.id();
        self.run.gate.sent += 1;
        self.things.push(Thing { id, item: (&s.keg).into(), x, z: clamp(z, 10.0, deep - 10.0), vx: s.pull * 3.0, uses: 3, team: ADRIFT, ..Thing::default() });
    }
    /// Whatever stands in it leans; whatever lies in it goes.
    fn wash(&mut self, s: &Sluice) {
        for i in 0..self.actors.len() {
            let a = &self.actors[i];
            if a.id == 0 || a.stop > 0 || a.y > 0.5 || matches!(a.st, St::Held | St::Hold | St::Thrown | St::Enter | St::Pose | St::Dodge) {
                continue;
            }
            let deep = self.water(a.x, 1.0);
            if deep < 0.2 {
                continue;
            }
            let limp = matches!(a.st, St::Down | St::Dead | St::Stun);
            let mut a = std::mem::take(&mut self.actors[i]);
            a.x += s.pull * deep * if limp { 2.4 } else if a.boss { 0.3 } else { 0.8 };
            if a.st != St::Dead {
                self.keep_in(&mut a);
            }
            self.actors[i] = a;
        }
        let (lo, hi) = self.run.rim();
        for i in 0..self.things.len() {
            let t = &self.things[i];
            if t.team == 9 && !t.gone && t.y <= 0.0 {
                let x = t.x + s.pull * 1.8 * self.water(t.x, 1.0);
                self.things[i].x = clamp(x, lo.max(self.cam + 30.0).min(t.x), hi.min(self.cam + VIEW_W - 30.0).max(t.x));
            }
        }
    }
}
