//! A load on a crane, over people's heads. It swings, and its shadow goes over
//! the street underneath; the rope comes down to a winch at the wall. Whoever
//! hits the winch, or is thrown into it, lets it go. It comes straight down on
//! whoever is there, whichever side they are on, and what was in it lies about
//! for a while, and people slip on it.

use crate::data::*;
use crate::device::Device;
use crate::sim::*;
use haymaker_forge::exact;
use haymaker_forge::math::{clamp, smoothstep};

pub const DEVICE: Device = Device {
    name: "hoists",
    on: |s| !s.hoists.is_empty(),
    check: |s, g| s.hoists.iter().flat_map(|h| [&h.item, &h.load, &h.heap, &h.bits]).try_for_each(|i| g.item(i)),
    setup: World::rig_up,
    step: World::hoists,
    cue: |w, f, _| {
        for n in 0..if f == "hoist" { w.run.rigs.len() } else { 0 } {
            if (w.run.def.hoists[n].x - w.cam - VIEW_W * 0.5).abs() < VIEW_W * 0.5 {
                w.let_go(n, true);
            }
        }
    },
    ..Device::NONE
};

/// How fast it falls: units a tick, every tick.
const FALL: f32 = 0.85;
/// Ticks a new one takes to come down on the hook.
const LOWER: u32 = 70;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Load {
    /// On the hook, since so many ticks.
    #[default]
    Up,
    /// Let go: where it is, and how fast it is getting there.
    Falls,
    /// Down, since so many ticks.
    Lies,
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rig {
    pub load: Load,
    /// Ticks since that began.
    pub t: u32,
    pub x: f32,
    pub y: f32,
    pub vy: f32,
    /// Where it is going, on the way down.
    pub to: f32,
    /// Ticks since the winch was let go; it spins for a while.
    pub ran: u32,
}

impl Hoist {
    /// Where the load hangs on its swing, at a tick: how far to the right of the
    /// middle, from -1 to 1.
    pub fn way(&self, t: f32) -> f32 {
        if self.beat > 0 { exact::sin(t / self.beat as f32 * std::f32::consts::TAU + self.x * 0.01) } else { 0.0 }
    }
}

impl World {
    /// Where the load is: along the street, how high the bottom of it, and how
    /// far over it leans. Nothing while it lies.
    pub fn slung(&self, n: usize, k: f32) -> Option<(f32, f32, f32)> {
        let (h, r) = (self.run.def.hoists.get(n)?, self.run.rigs.get(n)?);
        let now = self.tick as f32 - 1.0 + k;
        match r.load {
            Load::Up => {
                let down = smoothstep(0.0, LOWER as f32, r.t as f32 - 1.0 + self.run.part(k));
                Some((h.x + h.swing * h.way(now), h.high + 260.0 * (1.0 - down), h.way(now)))
            }
            // On the hook it goes by the clock, and swings through anything.
            Load::Falls => Some((r.x, (r.y - r.vy * (1.0 - self.run.part(k))).max(0.0), h.way(now - r.t as f32) * (1.0 - r.t as f32 / 24.0).max(0.0))),
            Load::Lies => None,
        }
    }
    /// The winch of which load this prop is.
    pub(crate) fn winch(&self, id: u32) -> Option<usize> {
        self.run.winches.iter().position(|w| *w == id)
    }
    /// Where it would do the most good from where it is now, and on how many: it
    /// is on a long rope, and goes the way it is needed.
    fn thick(&self, n: usize) -> Option<(f32, usize)> {
        let h = &self.run.def.hoists[n];
        let x = self.slung(n, 1.0)?.0;
        let all: Vec<f32> = self.foes().filter(|f| f.alive() && !matches!(f.st, St::Enter | St::Fly | St::Down) && (f.z - h.z).abs() < h.r * 0.58).map(|f| f.x).collect();
        // Whoever runs the place counts for two.
        let big = self.foes().filter(|f| f.boss && f.alive() && (f.z - h.z).abs() < h.r * 0.58).map(|f| f.x).next();
        let on = |at: f32| all.iter().chain(&big).filter(|q| (*q - at).abs() < h.r * 0.8).count();
        let mut best: Option<(f32, usize)> = None;
        for q in &all {
            // Beside each of them too: between two there may be room for both.
            for at in [*q, q - h.r * 0.6, q + h.r * 0.6] {
                let k = on(at);
                if (at - x).abs() <= h.r * 1.4 && best.is_none_or(|b| k > b.1 || k == b.1 && (at - x).abs() < (b.0 - x).abs()) {
                    best = Some((at, k));
                }
            }
        }
        best
    }
    /// Somebody has hit the winch. If they were not `sure` about that, it takes
    /// somebody underneath.
    pub(crate) fn let_go(&mut self, n: usize, sure: bool) -> bool {
        let Some((x, y, _)) = self.slung(n, 1.0) else { return false };
        let def = self.run.def.clone();
        let h = &def.hoists[n];
        let aim = self.thick(n);
        if !sure && aim.is_none_or(|a| a.1 < 2) {
            return false;
        }
        let r = &mut self.run.rigs[n];
        if r.load != Load::Up || r.t < LOWER {
            return false;
        }
        *r = Rig { load: Load::Falls, t: 0, x, y, vy: 0.0, ran: 1, to: aim.map_or(x, |a| a.0) };
        self.sfx("ratchet", h.winch[0]);
        // Long enough to look up.
        if aim.is_some_and(|a| a.1 >= 3) {
            self.events.push(Ev::Slow(12));
        }
        true
    }
    /// A load that is worth letting go right now, for whoever stands at `x`: where
    /// its winch is.
    pub fn ripe(&self, x: f32, least: usize) -> Option<(f32, f32)> {
        (0..self.run.rigs.len()).find_map(|n| {
            let h = &self.run.def.hoists[n];
            if self.run.rigs[n].load != Load::Up || self.run.rigs[n].t < LOWER || (h.winch[0] - x).abs() > 170.0 || !(self.cam + 30.0..self.cam + VIEW_W - 30.0).contains(&h.winch[0]) {
                return None;
            }
            self.thick(n).is_some_and(|a| a.1 >= least).then_some((h.winch[0], h.winch[1]))
        })
    }

    pub(crate) fn hoists(&mut self) {
        // The first times it is worth it, it says so.
        if self.tick % 20 == 0 && self.run.hinted < 2 && self.tick > self.run.hint + 500 {
            let near = self.actors.iter().find(|a| a.id != 0 && a.team == 0 && a.alive()).and_then(|a| self.ripe(a.x, 2));
            if let Some((x, z)) = near {
                (self.run.hinted, self.run.hint) = (self.run.hinted + 1, self.tick);
                let text = self.run.def.hoists.iter().find(|h| h.winch[0] == x).map(|h| h.hint.clone()).unwrap_or_default();
                if !text.is_empty() {
                    self.events.push(Ev::Text { x, y: 104.0, z, text, kind: 2 });
                }
            }
        }
        let def = self.run.def.clone();
        for (n, h) in def.hoists.iter().enumerate() {
            let aim = if self.run.rigs[n].load == Load::Falls { self.thick(n) } else { None };
            let r = &mut self.run.rigs[n];
            r.t += 1;
            r.to = aim.map_or(r.to, |a| a.0);
            r.ran += (r.ran > 0) as u32;
            match r.load {
                Load::Up => {
                    // Thrown into the winch counts.
                    let [wx, wz] = h.winch;
                    let by = self.foes().any(|f| f.st == St::Fly && f.vx.abs() > 1.2 && f.y < 60.0 && (f.x - wx).abs() < 24.0 && (f.z - wz).abs() < 15.0);
                    if by && self.let_go(n, false) {
                        self.events.push(Ev::Hit { x: wx, y: 46.0, z: wz + 2.0, dir: 0.0, fx: "spark".into(), power: 0.6, dmg: 0.0, team: 9 });
                    }
                }
                Load::Falls => {
                    r.vy -= FALL;
                    r.y += r.vy;
                    r.x += clamp((r.to - r.x) * 0.16, -7.0, 7.0);
                    if r.y <= 0.0 {
                        (r.load, r.t, r.y, r.vy) = (Load::Lies, 0, 0.0, 0.0);
                        let x = r.x;
                        self.thump(n, h, x);
                    }
                }
                Load::Lies => {
                    let (x, t) = (r.x, r.t);
                    if h.again > 0 && t >= h.again {
                        self.run.rigs[n] = Rig::default();
                    }
                    if t < h.slick {
                        self.slip(h, x);
                    }
                }
            }
        }
    }
    fn thump(&mut self, n: usize, h: &Hoist, x: f32) {
        self.sfx("catch", x);
        self.events.push(Ev::Shake(11.0));
        let by = self.actors.iter().find(|a| a.id != 0 && a.team == 0 && a.alive()).map_or(0, |a| a.id);
        let mut got = 0;
        for i in 0..self.actors.len() {
            let v = &self.actors[i];
            let (dx, dz) = ((v.x - x) / h.r, (v.z - h.z) / (h.r * 0.62));
            let d = (dx * dx + dz * dz).sqrt();
            if v.id == 0 || d > 1.0 || v.y > 150.0 || v.lost || v.gone || !v.hittable() || v.team == 0 && v.st == St::Down {
                continue;
            }
            // In the middle they go into the ground, at the edge they go flying.
            let hit = if d < 0.62 { Hit { react: React::Slam, lift: 3.4, push: 0.8, stop: 9, ..Hit::default() } } else { Hit { react: React::Launch, lift: 5.6, push: 4.2, stop: 7, ..Hit::default() } };
            let hit = Hit { fx: "ice".into(), sfx: "hit_fish".into(), ..hit };
            let dmg = h.dmg * if v.team == 0 { 0.4 } else { 1.0 };
            let at = (v.x, 70.0, v.z + 1.0);
            let mut v = std::mem::take(&mut self.actors[i]);
            got += (v.team == 1) as usize;
            let who = if v.team == 1 { by } else { 0 };
            self.wound(&mut v, &hit, dmg, if dx >= 0.0 { 1.0 } else { -1.0 }, who, 9, at);
            self.actors[i] = v;
        }
        for k in 0..self.props.len() {
            let p = &self.props[k];
            if !p.gone && p.hp > 0.0 && self.winch(p.id).is_none() && (p.x - x).abs() < h.r && (p.z - h.z).abs() < h.r * 0.62 {
                self.props[k].hp = 0.5;
                self.hurt_prop(k, 20.0, 20.0);
            }
        }
        self.events.push(Ev::Dropped { n, x, z: h.z, got });
    }
    /// Walking on it is a mistake; for a hero, only running.
    fn slip(&mut self, h: &Hoist, x: f32) {
        for i in 0..self.actors.len() {
            let a = &self.actors[i];
            let (dx, dz) = ((a.x - x) / (h.r * 1.7), (a.z - h.z) / (h.r * 0.95));
            if a.id == 0 || a.boss || a.y > 0.5 || a.untouchable() || dx * dx + dz * dz > 1.0 || self.hush > 0 {
                continue;
            }
            let falls = match a.st {
                St::Run => true,
                St::Walk => a.team == 1 && a.vx.abs() > 0.5 && self.rng.chance(0.03),
                _ => false,
            };
            if !falls {
                continue;
            }
            let way = if a.vx.abs() > 0.1 { a.vx.signum() } else { a.face };
            let mut a = std::mem::take(&mut self.actors[i]);
            if a.team == 0 {
                self.sway(&mut a, way);
            } else {
                // Feet first.
                let hit = Hit { react: React::Launch, lift: 4.2, push: 2.6, stop: 0, fx: "ice".into(), sfx: "whoosh".into(), ..Hit::default() };
                let at = (a.x, 8.0, a.z + 1.0);
                self.wound(&mut a, &hit, 2.0, way, 0, 9, at);
                a.face = way;
            }
            self.actors[i] = a;
        }
    }
    /// Puts the winches on the street.
    fn rig_up(&mut self) {
        let def = self.run.def.clone();
        if self.run.rigs.len() == def.hoists.len() {
            return;
        }
        self.props.retain(|p| !self.run.winches.contains(&p.id));
        self.run.rigs = def.hoists.iter().map(|_| Rig { t: LOWER, ..Rig::default() }).collect();
        self.run.winches = def
            .hoists
            .iter()
            .map(|h| {
                let id = self.id();
                self.props.push(Thing { id, item: (&h.item).into(), x: h.winch[0], z: clamp(h.winch[1], 2.0, self.run.def.depth), hp: 1.0, team: 9, ..Thing::default() });
                id
            })
            .collect();
    }
}
