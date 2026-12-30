//! False lights. Whoever has a lamp can shut it, and fight in the dark; open
//! it in people's faces; and wave it out to sea, where somebody is looking for
//! a harbour.
//!
//! Three things, each of use without the others: the dark (`dark` and `light`
//! as cues, and tactics that wait for either), a `beam` in a move, and a
//! stage's `reef`, on which the cue `ship:call` puts a ship.

use crate::data::*;
use crate::device::Device;
use crate::sim::*;
use haymaker_forge::math::{clamp, mix};

/// The dark needs nothing but somebody to shut a lamp: every stage has that.
pub const DEVICE: Device = Device {
    name: "reef",
    step: World::tide,
    cue: |w, f, by| {
        if matches!(f, "dark" | "light") || f.starts_with("ship:") {
            w.hail(f, by);
        }
    },
    ..Device::NONE
};

/// Ticks a hull takes from the sea wall to the near edge of the street.
pub const RUN: u32 = 18;
/// Ticks the sea takes to have it back.
pub const HAUL: u32 = 70;
/// The longest anybody's lamp stays shut, in ticks.
const NIGHT: u32 = 620;
/// And how long whoever shut it leaves it shut, at least.
const DUSK: u32 = 150;

/// A ship that has seen a light.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Ship {
    /// Which berth of the reef, and which of the names.
    pub n: usize,
    pub name: usize,
    pub t: u32,
    /// Everybody it has met.
    pub met: Vec<u32>,
}

/// What the lights and the sea are doing.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sea {
    pub dark: bool,
    /// Ticks since it went dark, and whose doing that is.
    pub night: u32,
    pub hand: u32,
    pub ship: Option<Ship>,
    /// How many have come, and where the last one did, counted from 1.
    pub came: usize,
    pub last: usize,
}

/// The way a ship is about to take, or is taking.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lane {
    pub x: f32,
    /// Half as wide as the ship.
    pub w: f32,
    /// 0 to 1 while it is on its way.
    pub warn: f32,
    /// How far across the street the stem has got, in stage units from the wall.
    /// Below 0 it is still at sea.
    pub stem: f32,
    /// It is going somewhere, and not to be stopped.
    pub runs: bool,
}

impl World {
    /// Everything a cue can say about lights and ships. `by` is whoever says it.
    pub fn hail(&mut self, f: &str, by: u32) {
        match f {
            "dark" | "light" => {
                let dark = f == "dark";
                let s = &mut self.run.sea;
                if s.dark != dark {
                    (s.dark, s.night, s.hand) = (dark, 0, if dark { by } else { 0 });
                }
            }
            _ => {
                if let Some(q) = f.strip_prefix("ship:") {
                    self.call_ship(q, by);
                }
            }
        }
    }
    /// The berth a ship makes for: the one nearest whoever is to be run down,
    /// but never the same one twice running.
    fn call_ship(&mut self, q: &str, by: u32) {
        let def = self.run.def.clone();
        let Some(r) = def.reef.as_ref().filter(|r| !r.berths.is_empty()) else { return };
        if self.run.sea.ship.is_some() {
            return;
        }
        let me = self.find(by).map(|i| self.actors[i].x).unwrap_or(self.cam + VIEW_W * 0.5);
        let hero = self.actors.iter().filter(|a| a.team == 0 && a.alive()).min_by_key(|a| (a.x - me).abs() as i32).map(|a| a.x).unwrap_or(me);
        let last = self.run.sea.last;
        let open = |i: &usize| r.berths.len() < 2 || i + 1 != last;
        let n = match q.parse::<usize>() {
            Ok(n) if n < r.berths.len() => n,
            _ => {
                let to = if q == "self" { me } else { hero };
                let Some(n) = (0..r.berths.len()).filter(open).min_by_key(|i| (r.berths[*i] - to).abs() as i32) else { return };
                n
            }
        };
        let s = &mut self.run.sea;
        s.ship = Some(Ship { n, name: s.came % r.names.len().max(1), t: 0, met: vec![] });
        s.came += 1;
        s.last = n + 1;
        self.sfx("horn", r.berths[n]);
    }
    /// Where a ship is coming in, if there is one.
    pub fn lane(&self) -> Option<Lane> {
        self.lane_at(0.0)
    }
    /// The same, part of the way to the next tick.
    pub fn lane_at(&self, k: f32) -> Option<Lane> {
        let (r, s) = (self.run.def.reef.as_ref()?, self.run.sea.ship.as_ref()?);
        let t = s.t as f32 + k;
        let (tell, run, stay) = (r.tell as f32, RUN as f32, r.stay as f32);
        let far = self.depth() + 16.0;
        let stem = if t < tell {
            -1.0
        } else if t < tell + run {
            // It does not slow down for the wall.
            let u = (t - tell) / run;
            (far + 20.0) * (1.0 - (1.0 - u) * (1.0 - u)) - 20.0
        } else if t < tell + run + stay {
            far
        } else {
            let u = (t - tell - run - stay) / HAUL as f32;
            mix(far, -60.0, u * u)
        };
        Some(Lane { x: *r.berths.get(s.n)?, w: r.w * 0.5, warn: clamp(t / tell.max(1.0), 0.0, 1.0), stem, runs: t >= tell && t < tell + run })
    }

    /// One tick of the sea.
    pub(crate) fn tide(&mut self) {
        let s = &mut self.run.sea;
        if s.dark {
            s.night += 1;
            // It takes a hand to keep a shutter shut.
            let (late, hand) = (s.night > NIGHT, s.hand);
            let let_go = hand != 0 && self.run.def.house.is_none() && self.find(hand).is_none_or(|i| {
                let a = &self.actors[i];
                a.hp > 0.0 && matches!(a.st, St::Stun | St::Fly | St::Down | St::Held | St::Thrown | St::Reel)
            });
            if late || let_go {
                self.raise("light");
            }
        }
        let def = self.run.def.clone();
        let Some(r) = &def.reef else { return };
        let Some(s) = &mut self.run.sea.ship else { return };
        s.t += 1;
        let t = s.t;
        let n = s.n;
        let x = r.berths[n];
        if t == r.tell / 2 {
            self.sfx("horn_near", x);
        }
        if t + 14 == r.tell {
            self.sfx("hull", x);
        }
        if t == r.tell {
            self.raise(&format!("breach:{n}"));
            self.events.push(Ev::Ashore { n, x });
            self.events.push(Ev::Shake(16.0));
            self.sfx("ashore", x);
            self.sfx("splinter", x);
        }
        if t == r.tell + RUN + r.stay {
            self.sfx("haul_off", x);
        }
        if t >= r.tell + RUN + r.stay + HAUL {
            self.run.sea.ship = None;
            return;
        }
        let Some(l) = self.lane() else { return };
        if l.stem < 0.0 {
            return;
        }
        if l.runs {
            self.ram(r, &l);
        }
        // Nobody walks through a ship.
        for i in 0..self.actors.len() {
            let a = &self.actors[i];
            let half = l.w + 10.0;
            let d = a.x - l.x;
            if a.id == 0 || d.abs() >= half || a.z > l.stem || matches!(a.st, St::Dead | St::Held | St::Thrown | St::Enter) {
                continue;
            }
            let mut a = std::mem::take(&mut self.actors[i]);
            let side = if d >= 0.0 { 1.0 } else { -1.0 };
            // Towards whichever side has some street left.
            let side = if l.x + side * (half + 24.0) < self.cam || l.x + side * (half + 24.0) > self.cam + VIEW_W { -side } else { side };
            a.x += clamp(l.x + side * half - a.x, -9.0, 9.0);
            if a.vx * side < 0.0 {
                a.vx = 0.0;
            }
            self.actors[i] = a;
        }
        for t in self.things.iter_mut().filter(|t| (t.x - l.x).abs() < l.w && t.z < l.stem && t.team == 9) {
            t.x += if t.x >= l.x { 9.0 } else { -9.0 };
        }
        self.fires.retain(|f| (f.x - l.x).abs() > l.w || f.z > l.stem);
    }
    /// The hull meets people, and does not mind whose side they are on.
    fn ram(&mut self, r: &Reef, l: &Lane) {
        for k in 0..self.props.len() {
            let t = &self.props[k];
            if !t.gone && t.hp > 0.0 && (t.x - l.x).abs() < l.w + 8.0 && t.z < l.stem + 10.0 {
                self.props[k].hp = 0.5;
                self.hurt_prop(k, 20.0, 20.0);
            }
        }
        for i in 0..self.actors.len() {
            let v = &self.actors[i];
            let met = self.run.sea.ship.as_ref().is_some_and(|s| s.met.contains(&v.id));
            if v.id == 0 || met || v.lost || v.gone || v.hp <= 0.0 || (v.x - l.x).abs() > l.w + 6.0 || v.z > l.stem + 12.0 || v.y > 150.0 {
                continue;
            }
            if !v.hittable() && !(v.team == 1 && v.st == St::GetUp) || matches!(v.st, St::Enter | St::Held) || v.team == 0 && v.st == St::Down {
                continue;
            }
            let mut v = std::mem::take(&mut self.actors[i]);
            if let Some(s) = &mut self.run.sea.ship {
                s.met.push(v.id);
            }
            let dir = if v.x >= l.x { 1.0 } else { -1.0 };
            let (by, at) = (if v.team == 1 { v.by } else { 0 }, (v.x, 70.0, v.z + 1.0));
            let dmg = if v.boss { (r.dmg * 2.0).max(v.max_hp * r.boss) } else if v.team == 1 { r.dmg * 2.5 } else { r.dmg };
            let hit = Hit { react: React::Launch, lift: if v.boss { 6.4 } else { 5.4 }, push: 5.0, stop: if v.boss { 18 } else { 10 }, fx: "wood".into(), sfx: "hit_heavy".into(), ..Hit::default() };
            // There is no standing up to this, whatever they were doing.
            (v.poise, v.guard) = (0.0, 0.0);
            v.st = St::Stun;
            v.safe = false;
            self.wound(&mut v, &hit, dmg, dir, by, 9, at);
            v.poise = self.kits[v.kit].def.stats.poise;
            v.fried = 40;
            let tall = self.kits[v.kit].tall;
            if v.boss {
                self.events.push(Ev::Text { x: v.x, y: (tall + 12.0).min(150.0), z: v.z + 4.0, text: "SHIPWRECKED!".into(), kind: 2 });
                self.events.push(Ev::Flash(0.9));
                self.slow = self.slow.max(34);
                if v.hp > 0.0 {
                    self.events.push(Ev::Shot(v.id, [1.35, -5.0, 0.10]));
                }
                self.thank(by, 3000, 30.0);
            } else if v.team == 1 {
                self.thank(by, 1000, 12.0);
            }
            self.actors[i] = v;
        }
    }
    fn thank(&mut self, by: u32, score: u32, meter: f32) {
        if let Some(k) = self.find(by).filter(|k| self.actors[*k].team == 0) {
            let a = &mut self.actors[k];
            a.score += score;
            a.meter = (a.meter + meter).min(100.0);
        }
    }

    /// The stretch of street somebody's lamp lights, left to right, if they are
    /// swinging it; `k` of a tick further on.
    pub fn beam(&self, a: &Actor, k: f32) -> Option<[f32; 2]> {
        let m = self.kits[a.kit].moves.get(a.mv).filter(|_| a.st == St::Attack && a.id != 0)?;
        let b = m.beam.as_ref()?;
        let ct = a.ct + k * m.speed;
        if a.t <= m.windup || ct < b.at as f32 || ct > b.to as f32 {
            return None;
        }
        let q = b.path.windows(2).find(|w| ct <= w[1][0]).map(|w| mix(w[0][1], w[1][1], clamp((ct - w[0][0]) / (w[1][0] - w[0][0]).max(0.01), 0.0, 1.0)));
        let mid = q.or(b.path.last().map(|p| p[1]))?;
        // It spreads, the further off it falls.
        let w = b.wide * (0.45 + 0.55 * clamp(mid.abs() / 200.0, 0.0, 1.6));
        let at = |d: f32| a.x + d * a.face;
        let (p, q) = (at(mid - w), at(mid + w));
        Some([p.min(q), p.max(q)])
    }
    /// Is there something between a lamp at `lx` and somebody to hide behind?
    fn shaded(&self, v: &Actor, lx: f32, but: u32) -> bool {
        let between = |x: f32, z: f32, near: f32| (z - v.z).abs() < 15.0 && (x - lx) * (v.x - lx) > 0.0 && (x - lx).abs() < (v.x - lx).abs() - near && (x - v.x).abs() < 130.0;
        self.actors.iter().any(|o| o.id != 0 && o.id != v.id && o.id != but && o.alive() && o.y < 20.0 && !matches!(o.st, St::Down | St::Enter) && between(o.x, o.z, 10.0))
            || self.props.iter().any(|p| !p.gone && p.hp > 0.0 && self.data.items.get(&p.item).is_some_and(|d| d.solid) && between(p.x, p.z, 8.0))
    }
    /// Everybody's lamps, a tick of them.
    pub(crate) fn shine(&mut self) {
        for i in 0..self.actors.len() {
            let a = &self.actors[i];
            let Some([x0, x1]) = self.beam(a, 0.0).filter(|_| a.stop == 0) else { continue };
            let (lx, id, kit, mv) = (a.x, a.id, a.kit, a.mv);
            let Some(b) = self.kits[kit].moves[mv].beam.clone() else { continue };
            for j in 0..self.actors.len() {
                let v = &self.actors[j];
                if j == i || v.id == 0 || v.x < x0 || v.x > x1 || v.boss || v.fried > 0 || !v.hittable() || !matches!(v.st, St::Idle | St::Walk | St::Run | St::Attack | St::Land | St::Squat) || v.y > 40.0 {
                    continue;
                }
                // With their back to it, or behind somebody.
                if (lx - v.x) * v.face <= 0.0 || self.shaded(v, lx, id) {
                    continue;
                }
                let mut v = std::mem::take(&mut self.actors[j]);
                let kit = &self.kits[v.kit];
                let clip = if kit.clip_ix.contains_key("dazzled") { "dazzled" } else { "stun" };
                (v.clip, v.st, v.t, v.ct) = (kit.clip(clip), St::Stun, 0, 0.0);
                (v.vx, v.vz, v.by) = (0.0, 0.0, id);
                v.touch = if v.team == 0 { b.stun } else { b.stun * 2 };
                v.fried = 90;
                v.flash = 0;
                v.mind.slot = false;
                v.mind.act = 0;
                let tall = kit.tall;
                self.events.push(Ev::Text { x: v.x, y: tall + 14.0, z: v.z, text: "BLINDED!".into(), kind: 2 });
                self.sfx("dazzle", v.x);
                self.actors[j] = v;
            }
        }
    }

    /// Whether a tactic can be used at all, the lights and the sea being what
    /// they are.
    pub(crate) fn apt(&self, a: &Actor, t: &Tactic) -> bool {
        let s = &self.run.sea;
        // And nobody shuts a lamp to open it again: first they use the dark.
        if t.dark.is_some_and(|d| d != s.dark) || t.trick && (a.mind.trick == t.mv || s.dark && s.night < DUSK) {
            return false;
        }
        let k = &self.kits[a.kit];
        let calls = k.move_ix.get(&t.mv).is_some_and(|m| k.moves[*m].cues.iter().any(|c| c.raise.starts_with("ship:")));
        !calls || s.ship.is_none() && self.run.def.reef.is_some()
    }

    /// Not finished yet, whatever it looks like: it ends when the lights are on.
    pub(crate) fn bowing(&self, a: &Actor) -> bool {
        a.boss && a.st == St::Down && self.kits[a.kit].def.brain.exit.is_some()
    }

    /// The last thing somebody does, if they have thought of something. True
    /// for as long as it takes.
    pub(crate) fn bow_out(&mut self, a: &mut Actor) -> bool {
        let kits = self.kits.clone();
        let Some(x) = kits[a.kit].def.brain.exit.as_ref().filter(|_| a.boss) else { return false };
        // First they lie there like anybody else.
        let Some(t) = a.t.checked_sub(x.after) else { return true };
        if t == 0 {
            (a.vx, a.vz, a.ct) = (0.0, 0.0, 0.0);
            a.clip = kits[a.kit].clip(&x.clip);
        }
        a.ct = t as f32;
        for (at, cue) in &x.cues {
            if *at == t {
                self.raise(cue);
            }
        }
        for (at, s) in &x.sounds {
            if *at == t {
                self.sfx(s, a.x);
            }
        }
        if t == x.say {
            if let Some(s) = kits[a.kit].def.brain.last.first() {
                self.events.push(Ev::Bark(a.id, s.clone()));
            }
        }
        if t == x.gone {
            // What is left of them.
            a.fade = 1.0;
            if !x.leaves.is_empty() {
                let id = self.id();
                self.props.push(Thing { id, item: x.leaves.clone(), x: a.x, z: a.z, uses: 1, team: 9, ..Thing::default() });
            }
        }
        if t >= x.ticks {
            (a.st, a.t, a.gone) = (St::Dead, 0, true);
        }
        true
    }
}
