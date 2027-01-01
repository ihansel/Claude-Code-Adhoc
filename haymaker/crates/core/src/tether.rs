//! Two people on one line.
//!
//! An encounter with a `tie` ties the first two it sends in together: one name,
//! one card, one line between them. Slack, it lies in the road. Tight, it trips
//! whoever runs into it. Now and then the two of them take a side of the road
//! each and bring it along the whole street at the height of a chest. And
//! whatever sends one of them flying takes the other along.

use crate::data::*;
use crate::device::Device;
use crate::sim::*;
use haymaker_forge::math::clamp;

pub const DEVICE: Device = Device {
    name: "tether",
    on: |s| s.encounters.iter().any(|e| e.tie.is_some()),
    step: World::tethers,
    busy: |w| w.run.tether.as_ref().is_some_and(|t| t.haul != Haul::Loose),
    ..Device::NONE
};

/// Ticks they stand there pulling it tight before they run.
pub const BRACE: u32 = 46;
/// How high a jump has to be.
pub const HIGH: f32 = 24.0;
/// Ticks to find their places in.
const PATIENCE: u32 = 260;
/// How far from the edge of the picture they start and stop.
const EDGE: f32 = 58.0;
/// Below this share of its length the line lies on the ground.
const SLACK: f32 = 0.66;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Haul {
    /// Everybody does as they like.
    #[default]
    Loose,
    /// Off to their places.
    Places,
    /// Leaning back on it.
    Brace,
    /// Here it comes.
    Run,
}

#[derive(Clone, Debug, Default)]
pub struct Tether {
    pub def: Tie,
    /// The two of them: the one who takes the far side first.
    pub ends: [u32; 2],
    pub haul: Haul,
    pub t: u32,
    /// Which way they run, and how far the line has come.
    pub dir: f32,
    pub x: f32,
    /// 0 lying in the road .. 1 tight as a string.
    pub taut: f32,
    /// Ticks since it last snapped tight.
    pub hum: u32,
    /// Ticks since there was nobody left at one end.
    pub cut: u32,
    /// Ticks until they think of it again.
    pub wait: u32,
    /// How many of their `floors` are behind them, and whether they stand on
    /// one and owe the street a run for it.
    pub phase: usize,
    pub owed: bool,
    yank: u32,
    caught: Vec<u32>,
    over: Vec<u32>,
}

impl World {
    /// Ties somebody who has just come in to whoever came in before them.
    pub fn tie(&mut self, id: u32) {
        let Some(def) = self.run.def.encounters.get(self.run.enc).and_then(|e| e.tie.clone()) else { return };
        let t = self.run.tether.get_or_insert_with(|| Tether { wait: def.first.unwrap_or(def.every / 2), owed: def.first.is_some(), def, hum: 999, ..Tether::default() });
        let Some(e) = t.ends.iter_mut().find(|e| **e == 0) else { return };
        *e = id;
        if let Some(i) = self.find(id) {
            self.actors[i].boss = true;
        }
    }

    /// Who is on the other end, if there is anybody left there.
    pub fn mate(&self, id: u32) -> Option<usize> {
        let t = self.run.tether.as_ref()?;
        let k = t.ends.iter().position(|e| *e == id)?;
        self.find(t.ends[1 - k]).filter(|&i| self.actors[i].alive())
    }

    /// Both ends of the line, far side first, while both are on their feet or
    /// at least on the same street.
    fn ends(&self) -> Option<(usize, usize)> {
        let t = self.run.tether.as_ref()?;
        Some((self.find(t.ends[0])?, self.find(t.ends[1])?)).filter(|&(a, b)| self.actors[a].alive() && self.actors[b].alive())
    }

    /// How much of a blow one of the two takes: nothing takes them together past
    /// the next of their `floors` before the line has come down the street. None
    /// if the line has no say in it.
    pub(crate) fn shared(&mut self, v: &mut Actor, dmg: f32) -> Option<f32> {
        let t = self.run.tether.as_ref().filter(|t| t.def.every > 0 && !self.calm)?;
        let k = t.ends.iter().position(|e| *e == v.id)?;
        let at = *t.def.floors.get(t.phase)?;
        let m = self.find(t.ends[1 - k]).filter(|&i| self.actors[i].alive())?;
        let (both, low) = (v.hp + self.actors[m].hp, (v.max_hp + self.actors[m].max_hp) * at);
        if both - dmg > low {
            return None;
        }
        let t = self.run.tether.as_mut()?;
        (t.owed, t.wait) = (true, 0);
        v.inv = v.inv.max(34);
        self.actors[m].inv = self.actors[m].inv.max(34);
        Some((both - low).clamp(0.0, dmg))
    }

    /// Whether somebody on the line is about to run it and will not be stopped.
    pub(crate) fn braced(&self, id: u32) -> bool {
        self.run.tether.as_ref().is_some_and(|t| t.owed && t.haul != Haul::Run && t.ends.contains(&id))
    }

    /// Where the line is, at this depth of the street, while it is being run.
    pub fn sweep(&self, z: f32) -> Option<f32> {
        let t = self.run.tether.as_ref().filter(|t| t.haul == Haul::Run)?;
        let (a, b) = self.ends()?;
        let (a, b) = (&self.actors[a], &self.actors[b]);
        let k = clamp((z - a.z) / (b.z - a.z).abs().max(1.0) * (b.z - a.z).signum(), 0.0, 1.0);
        Some(a.x + (b.x - a.x) * k + t.dir * 4.0)
    }

    /// Whether the two of them are due to run and only wait for each other: if
    /// each kept starting another blow meanwhile, they would never go.
    pub fn due(&self, id: u32) -> bool {
        let Some(t) = self.run.tether.as_ref().filter(|t| t.haul == Haul::Loose && t.wait == 0 && t.def.every > 0) else { return false };
        let mate = t.ends.iter().find(|e| **e != id).and_then(|e| self.find(*e));
        t.ends.contains(&id) && !self.busy(DEVICE.name) && mate.is_some_and(|k| self.actors[k].free() || self.actors[k].st == St::Attack)
    }

    /// What somebody on the line does while the two of them have a plan. False
    /// when they may please themselves.
    pub fn hauls(&mut self, a: &mut Actor) -> bool {
        let Some(t) = &self.run.tether else { return false };
        let Some(end) = t.ends.iter().position(|e| *e == a.id) else { return false };
        let (haul, age, dir, x) = (t.haul, t.t, t.dir, t.x);
        if haul == Haul::Loose {
            return false;
        }
        let z = if end == 0 { 5.0 } else { self.depth() - 5.0 };
        let pace = 0.5 + 0.5 * self.data.tuning.pace;
        (a.mind.slot, a.mind.act) = (false, 0);
        a.st = St::Walk;
        match haul {
            Haul::Places => {
                let (gx, gz) = (x - a.x, z - a.z);
                let there = gx.abs() < 8.0 && gz.abs() < 5.0;
                let sp = self.kits[a.kit].def.stats.run * pace;
                a.vx = clamp(gx * 0.2, -sp, sp);
                a.vz = clamp(gz * 0.14, -1.5, 1.5);
                if there {
                    a.st = St::Idle;
                    a.face = dir;
                } else if gx.abs() > 8.0 {
                    a.face = gx.signum();
                }
                self.set_clip(a, if there { "idle" } else { "run" });
            }
            Haul::Brace => {
                (a.vx, a.vz, a.face, a.st) = (0.0, (z - a.z) * 0.1, dir, St::Idle);
                a.tell = a.tell.max(2);
                self.set_clip(a, if age > BRACE - 12 { "idle" } else { "dare" });
            }
            _ => {
                a.face = dir;
                a.vx = clamp(x - a.x, -7.5, 7.5);
                a.vz = clamp((z - a.z) * 0.12, -1.0, 1.0);
                self.set_clip(a, "run");
                if a.t % 9 == 0 {
                    self.events.push(Ev::Dust { x: a.x, z: a.z, big: false });
                }
            }
        }
        true
    }

    /// Everything the line does by itself.
    pub fn tethers(&mut self) {
        let Some(mut t) = self.run.tether.take() else { return };
        self.line(&mut t);
        self.run.tether = Some(t);
    }

    fn line(&mut self, t: &mut Tether) {
        t.t += 1;
        t.hum = t.hum.saturating_add(1);
        t.yank = t.yank.saturating_sub(1);
        if t.ends[1] == 0 {
            return;
        }
        let up = |w: &World, id: u32| w.find(id).filter(|&i| w.actors[i].alive());
        let (a, b) = match (up(self, t.ends[0]), up(self, t.ends[1])) {
            (Some(a), Some(b)) => (a, b),
            (None, None) => return,
            (a, b) => {
                // One left, and nothing to breathe but what is in the hat.
                let i = a.or(b).unwrap_or_default();
                t.haul = Haul::Loose;
                t.taut = 0.0;
                t.cut += 1;
                let least = self.actors[i].max_hp * 0.05;
                let o = &mut self.actors[i];
                if o.hp > least && !self.calm {
                    o.hp = (o.hp - o.max_hp * t.def.bleed / 60.0).max(least);
                }
                o.mind.cool = o.mind.cool.saturating_sub(1);
                let (id, x, y, z) = (o.id, o.x, o.y, o.z);
                if t.cut == 26 {
                    self.events.push(Ev::Text { x, y: y + 170.0, z, text: t.def.alone.clone(), kind: 2 });
                    self.events.push(Ev::Bark(id, t.def.last.clone()));
                }
                if t.cut < 90 && t.cut % 30 == 1 {
                    self.sfx("steam", x);
                }
                return;
            }
        };
        let loose = |a: &Actor| matches!(a.st, St::Enter | St::Dead) || a.lost;
        if loose(&self.actors[a]) || loose(&self.actors[b]) || self.calm {
            return;
        }
        self.pull(t, a, b);
        self.trip(t, a, b);
        // They owe the street a run, and nobody keeps them from it: on their feet
        // blows ring off them (`braced`), and off them there is nothing to hit.
        if t.owed && t.haul != Haul::Run {
            for i in [a, b] {
                if !(self.actors[i].free() && self.actors[i].grounded()) {
                    self.actors[i].inv = self.actors[i].inv.max(2);
                }
            }
        }
        // The plan.
        let ready = |a: &Actor| a.free() && a.grounded();
        let (ra, rb) = (ready(&self.actors[a]), ready(&self.actors[b]));
        let step = |t: &mut Tether, h: Haul| (t.haul, t.t) = (h, 0);
        let (lo, hi) = (self.cam + EDGE, self.cam + VIEW_W - EDGE);
        match t.haul {
            Haul::Loose => {
                // Sooner when they are getting the worst of it.
                let sore = (self.actors[a].hp + self.actors[b].hp) < (self.actors[a].max_hp + self.actors[b].max_hp) * 0.5;
                t.wait = t.wait.saturating_sub(1 + sore as u32);
                let mark = self.heroes().find(|h| h.alive()).map(|h| (h.x, h.st));
                if let Some((x, st)) = mark.filter(|_| t.wait == 0 && !self.busy(DEVICE.name) && ra && rb && t.def.every > 0) {
                    if !matches!(st, St::Down | St::GetUp | St::Dead | St::Enter | St::Pose | St::Fly | St::Stun) {
                        // From the end of the street that is further from him.
                        t.dir = if x < (lo + hi) * 0.5 { -1.0 } else { 1.0 };
                        t.x = if t.dir < 0.0 { hi } else { lo };
                        step(t, Haul::Places);
                        self.events.push(Ev::Bark(self.actors[b].id, t.def.call.clone()));
                        self.sfx("bark", self.actors[b].x);
                    }
                }
            }
            Haul::Places if !ra || !rb || t.t > PATIENCE => {
                step(t, Haul::Loose);
                t.wait = 90;
            }
            Haul::Places => {
                let there = |i: usize| (self.actors[i].x - t.x).abs() < 10.0 && self.actors[i].vx.abs() < 1.6;
                if there(a) && there(b) && !self.busy(DEVICE.name) && (self.actors[a].z - self.actors[b].z).abs() > self.depth() - 24.0 {
                    step(t, Haul::Brace);
                    t.hum = 0;
                    (t.caught, t.over) = (vec![], vec![]);
                    self.sfx("tell", t.x);
                    self.sfx("wire", t.x);
                }
            }
            Haul::Brace if !ra || !rb => {
                step(t, Haul::Loose);
                t.wait = if t.owed { 60 } else { t.def.every / 2 };
            }
            Haul::Brace => {
                if t.t == 14 {
                    let (x, z) = (t.x + t.dir * 60.0, self.depth() * 0.5);
                    self.events.push(Ev::Text { x, y: 150.0, z, text: t.def.jump.clone(), kind: 2 });
                }
                if t.t >= BRACE {
                    step(t, Haul::Run);
                    // That was their say: the floors they stand on are done with.
                    t.owed = false;
                    let (both, all) = (self.actors[a].hp + self.actors[b].hp, self.actors[a].max_hp + self.actors[b].max_hp);
                    while t.def.floors.get(t.phase).is_some_and(|at| both <= all * at + 0.01) {
                        t.phase += 1;
                    }
                    self.sfx("whoosh", t.x);
                    self.events.push(Ev::Shake(3.0));
                }
            }
            Haul::Run => {
                let run = clamp(t.t as f32 / 8.0, 0.2, 1.0) * t.def.speed * self.data.tuning.pace;
                t.x += t.dir * run;
                if ra && rb {
                    self.reap(t, a, b);
                }
                let done = if t.dir > 0.0 { t.x > hi } else { t.x < lo };
                // One of them stopped and one did not: `pull` has the rest.
                if done || !ra && !rb || t.yank > 60 {
                    step(t, Haul::Loose);
                    t.wait = t.def.every;
                    for i in [a, b] {
                        // Blown, and holding their knees.
                        self.actors[i].mind.cool = self.actors[i].mind.cool.max(70);
                    }
                }
            }
        }
    }

    /// What the line does to the two who are on it.
    fn pull(&mut self, t: &mut Tether, a: usize, b: usize) {
        let (p, q) = (&self.actors[a], &self.actors[b]);
        let d = ((p.x - q.x).powi(2) + (p.z - q.z).powi(2) + (p.y - q.y).powi(2)).sqrt();
        let tight = if matches!(t.haul, Haul::Brace | Haul::Run) { 1.0 } else { clamp((d / t.def.len - SLACK) / (1.0 - SLACK), 0.0, 1.0) };
        t.taut += (tight - t.taut) * 0.3;
        // Gone up in the air, or brought up short in the middle of a run.
        let flung = |a: &Actor, o: &Actor| (a.st == St::Fly || t.haul == Haul::Run && !a.free()) && (o.free() || matches!(o.st, St::Attack | St::Hit | St::Stun)) && o.grounded();
        let who = if flung(p, q) { Some((a, b)) } else if flung(q, p) { Some((b, a)) } else { None };
        if let Some((f, o)) = who.filter(|_| t.yank == 0) {
            let run = t.haul == Haul::Run;
            let dir = if self.actors[f].x >= self.actors[o].x { 1.0 } else { -1.0 };
            let parting = run || self.actors[f].vx * dir > 0.5;
            if parting && (d > t.def.len * 0.78 || run && t.t > 6) {
                self.yank(t, f, o, dir, run);
                return;
            }
        }
        if who.is_some() && t.yank > 0 {
            self.clash(t, a, b);
        }
        // Otherwise it only holds them back.
        let over = d - t.def.len;
        if over > 0.0 && t.haul == Haul::Loose {
            let dir = if self.actors[a].x >= self.actors[b].x { 1.0 } else { -1.0 };
            for (i, s) in [(a, -dir), (b, dir)] {
                let m = &mut self.actors[i];
                m.x += s * (over * 0.25).min(3.0);
            }
        }
    }

    /// The line comes tight with a body on one end: the other end goes too.
    fn yank(&mut self, t: &mut Tether, f: usize, o: usize, dir: f32, run: bool) {
        (t.yank, t.hum) = (96, 0);
        let by = self.actors[f].by;
        {
            let m = &mut self.actors[f];
            m.vx *= 0.35;
            m.stop = m.stop.max(6);
        }
        let mut v = std::mem::take(&mut self.actors[o]);
        // Nobody keeps their guard up with their hat going the other way.
        (v.st, v.t) = (St::Stun, 0);
        let h = Hit { react: React::Launch, lift: 5.6, push: 5.4, stop: 9, fx: "bang".into(), sfx: "hit_heavy".into(), shake: 6.0, ..Hit::default() };
        let at = (v.x, v.y + 118.0, v.z + 1.0);
        self.wound(&mut v, &h, t.def.dmg * 1.4, dir, by, 0, at);
        v.vx = dir * 3.6;
        let (x, y, z) = (v.x, v.y, v.z);
        self.actors[o] = v;
        self.sfx("snap", x);
        let text = if run { &t.def.short } else { &t.def.yanked };
        self.events.push(Ev::Text { x, y: y + 160.0, z, text: text.clone(), kind: 2 });
        if let Some(k) = self.find(by).filter(|&k| self.actors[k].team == 0) {
            self.actors[k].score += 500;
        }
    }

    /// Two copper hats, one after the other.
    fn clash(&mut self, t: &mut Tether, a: usize, b: usize) {
        let (p, q) = (&self.actors[a], &self.actors[b]);
        if t.yank < 24 || p.st != St::Fly && q.st != St::Fly || (p.x - q.x).abs() > 46.0 {
            return;
        }
        t.yank = 23;
        let (x, y, z, by) = ((p.x + q.x) * 0.5, p.y.max(q.y) + 96.0, p.z.max(q.z) + 2.0, p.by);
        for i in [a, b] {
            let m = &mut self.actors[i];
            m.hp = (m.hp - t.def.dmg).max(1.0);
            (m.stop, m.flash, m.jolt) = (12, 5, 8.0);
        }
        self.credit(by, t.def.dmg * 2.0, false);
        self.events.push(Ev::Hit { x, y, z, dir: 1.0, fx: "bang".into(), power: 1.0, dmg: t.def.dmg * 2.0, team: 0 });
        self.events.push(Ev::Text { x, y: y + 50.0, z, text: t.def.clash.clone(), kind: 2 });
        self.events.push(Ev::Shake(9.0));
        self.sfx("bell", x);
        self.sfx("hit_metal", x);
    }

    /// Tight, and somebody runs into it.
    fn trip(&mut self, t: &mut Tether, a: usize, b: usize) {
        if t.taut < 0.55 || t.haul != Haul::Loose {
            return;
        }
        let (ax, az, bx, bz) = (self.actors[a].x, self.actors[a].z, self.actors[b].x, self.actors[b].z);
        let l = ((bx - ax).powi(2) + (bz - az).powi(2)).max(1.0);
        let by = self.actors[a].id;
        for i in 0..self.actors.len() {
            let v = &self.actors[i];
            if v.id == 0 || i == a || i == b || !v.hittable() || v.y > HIGH || v.st != St::Run {
                continue;
            }
            let k = ((v.x - ax) * (bx - ax) + (v.z - az) * (bz - az)) / l;
            let (dx, dz) = (v.x - ax - (bx - ax) * k, v.z - az - (bz - az) * k);
            if (0.12..0.88).contains(&k) && dx.abs() < 14.0 && dz.abs() < 6.0 {
                self.floor_it(i, v.vx.signum(), t.def.dmg * 0.4, by, &t.def.tripped);
                t.hum = 0;
            }
        }
    }

    /// Everybody it reaches who is not in the air.
    fn reap(&mut self, t: &mut Tether, a: usize, b: usize) {
        let (p, q) = (&self.actors[a], &self.actors[b]);
        let (ax, az, bx, bz) = (p.x, p.z, q.x, q.z);
        let by = p.id;
        let at = |z: f32| ax + (bx - ax) * clamp((z - az) / (bz - az).max(1.0), 0.0, 1.0) + t.dir * 6.0;
        for i in 0..self.actors.len() {
            let v = &self.actors[i];
            if v.id == 0 || i == a || i == b || !v.alive() || (v.x - at(v.z)).abs() > 13.0 || t.caught.contains(&v.id) || t.over.contains(&v.id) {
                continue;
            }
            let id = v.id;
            if v.y > HIGH {
                t.over.push(id);
                if v.team == 0 {
                    let (x, y, z) = (v.x, v.y + 130.0, v.z);
                    self.actors[i].meter = (self.actors[i].meter + 12.0).min(100.0);
                    self.events.push(Ev::Text { x, y, z, text: t.def.cleared.clone(), kind: 1 });
                    self.sfx("perfect", x);
                }
            } else if v.hittable() && !matches!(v.st, St::Down | St::Fly) {
                t.caught.push(id);
                t.hum = 0;
                self.floor_it(i, t.dir, t.def.dmg, by, &t.def.caught);
            }
        }
        for k in 0..self.props.len() {
            let p = &self.props[k];
            if !p.gone && (p.x - at(p.z)).abs() < 14.0 {
                self.hurt_prop(k, 99.0, 30.0);
            }
        }
    }

    fn floor_it(&mut self, i: usize, dir: f32, dmg: f32, by: u32, text: &str) {
        let mut v = std::mem::take(&mut self.actors[i]);
        let h = Hit { react: React::Launch, lift: 4.6, push: 3.4, stop: 8, fx: "bang".into(), sfx: "hit_heavy".into(), shake: 5.0, ..Hit::default() };
        let at = (v.x, v.y + 70.0, v.z + 1.0);
        self.wound(&mut v, &h, dmg, dir, by, 1, at);
        self.events.push(Ev::Text { x: v.x, y: v.y + 150.0, z: v.z, text: text.into(), kind: 2 });
        self.actors[i] = v;
    }
}
