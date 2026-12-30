//! A deck that hangs. It goes down on the side where people stand, and
//! whatever lies on it slides that way, over the edge if there is one. A blow
//! that puts somebody through the boards rocks it. And a rope is only a rope:
//! the cue `snap` has one of them go, a little after it has begun to say so.

use crate::data::*;
use crate::device::Device;
use crate::sim::*;
use crate::stage::Phase;
use haymaker_forge::math::clamp;

pub const DEVICE: Device = Device {
    name: "sling",
    on: |s| s.sling.is_some(),
    step: World::sling,
    cue: |w, f, _| {
        if f == "snap" {
            w.part();
        }
    },
    // Something heavy came down on it.
    thud: |w, x, hard| {
        let arm = clamp((x - w.deck_mid()) / ARM, -1.0, 1.0);
        w.run.hung.v += arm * hard * 0.0030;
    },
    ..Device::NONE
};
/// From the middle of the deck to where somebody's weight counts in full.
const ARM: f32 = 234.0;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Hung {
    /// How far over it is, -1 to the left, 1 to the right; now and a tick ago.
    pub lean: [f32; 2],
    v: f32,
    /// Ticks since a rope began to part, from 1; 0 is a deck with all its ropes.
    pub t: u32,
    /// The side that rope is on.
    pub side: f32,
    /// How many have gone over the edge by themselves since it went.
    slid: u32,
}

impl World {
    /// How far over the deck is, in degrees, down on the right above 0.
    pub fn lean(&self, k: f32) -> f32 {
        let Some(s) = &self.run.def.sling else { return 0.0 };
        let (l, k) = (self.run.hung.lean, self.run.part(k));
        (l[0] + (l[1] - l[0]) * k) * s.most
    }
    /// The rope that is parting or has parted: which side, and how far gone,
    /// from 0 to 1 when it goes.
    pub fn frayed(&self) -> Option<(f32, f32)> {
        let (s, h) = (self.run.def.sling.as_ref()?, self.run.hung);
        (h.t > 0).then(|| (h.side, (h.t as f32 / s.tell.max(1) as f32).min(1.0)))
    }
    /// Ticks until it does.
    pub fn snap_in(&self) -> Option<u32> {
        let (s, h) = (self.run.def.sling.as_ref()?, self.run.hung);
        (h.t > 0 && h.t < s.tell).then(|| s.tell - h.t)
    }
    fn deck_mid(&self) -> f32 {
        let b = self.run.brink;
        if b[1] > b[0] { (b[0] + b[1]) * 0.5 } else { self.cam + VIEW_W * 0.5 }
    }
    /// One of the ropes has had enough: the one on the side with fewer heroes.
    pub(crate) fn part(&mut self) {
        if self.run.def.sling.is_none() || self.run.hung.t > 0 {
            return;
        }
        let mid = self.deck_mid();
        let heroes: f32 = self.heroes().map(|h| h.x - mid).sum();
        self.run.hung.t = 1;
        self.run.hung.side = if heroes > 0.0 { -1.0 } else { 1.0 };
    }

    pub(crate) fn sling(&mut self) {
        let def = self.run.def.clone();
        let Some(s) = &def.sling else { return };
        // Level with a floor it is a floor.
        let home = self.run.brink != self.run.def.brink || self.run.raised.iter().any(|r| r == "top") && self.run.phase != Phase::Fight;
        let mid = self.deck_mid();
        if home {
            self.run.hung.t = 0;
        } else if let Some([fight, wave]) = s.snap {
            if self.run.hung.t == 0 && self.run.phase == Phase::Fight && self.run.enc == fight && self.run.wave > wave && self.foes().filter(|f| f.alive() && f.st != St::Enter).count() >= 3 {
                self.raise("snap");
            }
        }
        if self.run.hung.t > 0 {
            self.parting(s, mid);
        }
        // Everybody counts for what they weigh, and for how far out they stand.
        let mut on = 0.0;
        for a in self.actors.iter().filter(|a| a.id != 0 && !a.gone && a.y < 2.0 && !a.lost && a.st != St::Dead && a.st != St::Enter) {
            on += self.kits[a.kit].def.stats.weight * clamp((a.x - mid) / ARM, -1.0, 1.0);
        }
        let h = &mut self.run.hung;
        let gone = h.t >= s.tell && h.t > 0;
        let want = if home { 0.0 } else { (if gone { clamp(on * s.weigh, -0.60, 0.60) * 0.4 } else { clamp(on * s.weigh, -0.50, 0.50) }) + if gone { h.side * 0.74 } else { 0.0 } };
        h.lean[0] = h.lean[1];
        h.v += (want - h.lean[1]) * 0.0042;
        h.v *= if gone { 0.955 } else { 0.93 };
        h.lean[1] = clamp(h.lean[1] + h.v, -1.25, 1.25);
        let l = h.lean[1];
        if !home && l.abs() > 0.12 {
            self.slide(s, l);
        }
    }

    fn parting(&mut self, s: &Sling, mid: f32) {
        self.run.hung.t += 1;
        let (t, side) = (self.run.hung.t, self.run.hung.side);
        let at = mid + side * 214.0;
        if t == 2 {
            self.sfx("creak", at);
            self.events.push(Ev::Text { x: mid + side * 120.0, y: 150.0, z: 4.0, text: s.call.clone(), kind: 2 });
        }
        if t < s.tell && t % 17 == 0 {
            // Strand by strand.
            self.sfx("strand", at);
            self.run.hung.v += side * 0.006;
            self.events.push(Ev::Shake(1.5));
        }
        if t != s.tell {
            return;
        }
        self.run.hung.slid = 0;
        self.run.hung.v += side * 0.075;
        self.sfx("parted", at);
        self.events.push(Ev::Flag("parted".into()));
        self.events.push(Ev::Shake(10.0));
        for i in 0..self.actors.len() {
            let a = &self.actors[i];
            if a.id == 0 || a.y > 0.5 || a.boss || a.hp <= 0.0 || a.untouchable() || matches!(a.st, St::Held | St::Thrown | St::Hold | St::Enter | St::Down | St::Reel) {
                continue;
            }
            let mut a = std::mem::take(&mut self.actors[i]);
            if a.team == 0 {
                self.sway(&mut a, side * 1.5);
            } else {
                let hit = Hit { react: React::Launch, lift: 3.6, push: 2.2, stop: 0, fx: "ice".into(), sfx: "whoosh".into(), ..Hit::default() };
                let by = self.actors.iter().find(|o| o.id != 0 && o.team == 0).map_or(0, |o| o.id);
                let at = (a.x, 8.0, a.z + 1.0);
                self.wound(&mut a, &hit, s.dmg, side, by, 0, at);
            }
            self.actors[i] = a;
        }
    }

    /// Down the slope: those who lie there all the way, the rest a little.
    fn slide(&mut self, s: &Sling, l: f32) {
        let (lo, hi) = self.run.rim();
        for i in 0..self.actors.len() {
            let a = &self.actors[i];
            if a.id == 0 || a.stop > 0 || a.y > 0.5 || a.lost || matches!(a.st, St::Held | St::Hold | St::Thrown | St::Enter | St::Pose | St::Dodge | St::Fly) {
                continue;
            }
            let limp = matches!(a.st, St::Down | St::Dead) || a.st == St::Reel;
            let pull = l * s.slide * if limp { 1.0 } else if matches!(a.st, St::Hit | St::Stun) { 0.45 } else if a.boss { 0.0 } else { 0.10 };
            let mut a = std::mem::take(&mut self.actors[i]);
            a.x += pull;
            let out = a.x < lo || a.x > hi;
            if out && a.st == St::Down && a.team == 1 && !a.boss && a.hp > 0.0 {
                // Fingernails, and then none.
                a.st = St::Fly;
                a.vx = l.signum() * 2.2;
                self.over_the_edge(&mut a);
                self.run.hung.slid += 1;
            } else {
                if limp && a.st != St::Dead && a.t % 9 == 4 && pull.abs() > 0.5 {
                    self.events.push(Ev::Dust { x: a.x, z: a.z, big: false });
                    if a.t % 18 == 4 {
                        self.sfx("scrape", a.x);
                    }
                }
                self.keep_in(&mut a);
            }
            self.actors[i] = a;
        }
        for t in self.things.iter_mut().filter(|t| t.team == 9 && !t.gone && t.y <= 0.0) {
            t.x = clamp(t.x + l * s.slide * 0.8, lo.min(t.x), hi.max(t.x));
        }
        for p in self.props.iter_mut().filter(|p| !p.gone && p.y <= 0.0 && l.abs() > 0.45) {
            p.x = clamp(p.x + l * s.slide * 0.35, lo.min(p.x), hi.max(p.x));
        }
    }
}
