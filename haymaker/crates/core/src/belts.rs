//! Moving floors, what stands at the end of them, and who gives the orders.
//!
//! A `belt` carries whoever and whatever is on it. A `press` comes down in its
//! own time. Put one at the end of the other and the street has a mouth: the
//! gang know better than to stand in it, so they have to be put there.
//!
//! The belts take orders, as cues: `belts:turn`, `belts:stop`. An order is
//! heard first and carried out a moment later, whoever gives it, and a press
//! on a `rail` goes to whichever end is being fed.

use crate::data::*;
use crate::device::Device;
use crate::sim::*;
use crate::stage::*;
use haymaker_forge::math::clamp;

/// Ticks for which a falling press can still catch somebody.
const BITE: f32 = 4.0;
/// Ticks between an order to the belts and the belts doing it.
pub const ORDER: u32 = 40;
/// How much of the speed it was built for a belt gains or loses in a tick.
const EASE: f32 = 0.05;
/// Ticks a press takes from one end of its rail to the other.
const HAUL: f32 = 66.0;
/// Ticks of warning from a press that has seen what is under it.
const EAGER: u32 = 30;
/// Ticks before a press will have the same boss again.
const FED: u32 = 420;
/// Ticks a boss is in the tin.
pub const SHUT: u32 = 104;

/// Both of them are hazards by what the stage says about them, and one device by
/// what they do: they are driven together.
pub const DEVICE: Device = Device {
    name: "belts",
    on: |s| s.hazards.iter().any(|h| matches!(h.does, Does::Carries | Does::Eats)),
    latch: |w| {
        let w = &mut w.run.works;
        (w.was, w.slid) = (w.ran, w.slide);
        if let Some(e) = &mut w.errand {
            e.was = e.x;
        }
    },
    step: World::belts,
    cue: |w, f, _| {
        if let Some(o) = f.strip_prefix("belts:") {
            w.order(o);
        }
    },
    ..Device::NONE
};

/// Something the belts have been told.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Order {
    /// How many times as fast as they were built to; below 0, the other way.
    pub to: f32,
    /// At once, and everybody with it.
    pub dead: bool,
    /// Ticks after which they go on as before; 0 for never.
    pub rest: u32,
}

/// A press that has been sent for: which, by whom, and where it is.
#[derive(Clone, Copy, Debug, Default)]
pub struct Errand {
    pub n: usize,
    pub who: u32,
    pub x: f32,
    pub was: f32,
    pub there: bool,
}

/// What the machinery of a stage is doing.
#[derive(Clone, Debug)]
pub struct Works {
    /// How many times as fast as they were built to the belts run just now.
    pub pace: f32,
    /// What they are on their way to, and what they go back to after a stop.
    pub want: f32,
    pub keep: f32,
    /// What they have been told, and the ticks until they do it.
    pub order: Option<Order>,
    pub due: u32,
    pub rest: u32,
    /// How long they have run, in ticks at the speed they were built for: now,
    /// and a tick ago. Times `speed`, it is how far.
    pub ran: f32,
    pub was: f32,
    /// How far along their rails the presses are, from 0 to 1, and a tick ago.
    pub slide: f32,
    pub slid: f32,
    /// Ticks since each press last came down.
    pub round: Vec<u32>,
    pub errand: Option<Errand>,
}
impl Default for Works {
    fn default() -> Self {
        Works { pace: 1.0, want: 1.0, keep: 1.0, order: None, due: 0, rest: 0, ran: 0.0, was: 0.0, slide: 0.0, slid: 0.0, round: vec![], errand: None }
    }
}
impl Works {
    /// What a cue says after `belts:`, given what the belts are doing.
    pub fn read(&self, s: &str) -> Option<Order> {
        // Orders follow on from the last one given, not the last one done.
        let now = self.order.map_or(if self.want != 0.0 { self.want } else { self.keep }, |o| if o.dead { self.keep } else { o.to });
        let to = match s {
            "stop" => return Some(Order { to: 0.0, dead: true, rest: 0 }),
            "jolt" => return Some(Order { to: 0.0, dead: true, rest: 58 }),
            "go" => self.keep,
            "turn" => -now,
            _ => match s.strip_prefix('x') {
                Some(k) => now.signum() * k.parse::<f32>().ok()?,
                None => s.parse().ok()?,
            },
        };
        Some(Order { to: clamp(to, -4.0, 4.0), ..Order::default() })
    }
    /// The presses are between one end and the other.
    pub fn shifting(&self) -> bool {
        self.slide != self.slid || self.slide > 0.0 && self.slide < 1.0
    }
}

impl World {
    fn turns(&self, h: &Hazard) -> bool {
        !matches!(self.run.phase, Phase::Clear | Phase::Done) && (h.when.is_empty() || self.run.raised.contains(&h.when))
    }
    fn on_belt(h: &Hazard, x: f32, z: f32) -> bool {
        h.does == Does::Carries && (x - h.x).abs() < h.w * 0.5 && (z - h.z).abs() < h.d * 0.5
    }
    /// How fast the floor goes by under a place, in units a tick.
    pub fn belt(&self, x: f32, z: f32) -> f32 {
        self.run.def.hazards.iter().filter(|h| Self::on_belt(h, x, z) && self.turns(h)).map(|h| h.speed).sum::<f32>() * self.run.works.pace
    }
    /// Where a press hangs, `k` of the way from the last tick to this one, and
    /// how far round it has turned.
    pub fn hang(&self, h: &Hazard, k: f32) -> (f32, f32) {
        let w = &self.run.works;
        let s = w.slid + (w.slide - w.slid) * k;
        let s = if h.rail == 0.0 { 0.0 } else { s * s * (3.0 - 2.0 * s) };
        match w.errand.filter(|e| e.n == h.n) {
            Some(e) => (e.was + (e.x - e.was) * k, s),
            None => (h.x + h.rail * s, s),
        }
    }
    /// How far it is to the nearest press down the belt under a place, if there
    /// is one there: below 0 for somebody already under it.
    pub fn mouth(&self, x: f32, z: f32) -> Option<f32> {
        let v = self.belt(x, z);
        if v == 0.0 {
            return None;
        }
        let far = |h: &Hazard| (self.hang(h, 1.0).0 - x) * v.signum() - h.w * 0.5;
        self.run.def.hazards.iter().filter(|h| h.does == Does::Eats && (h.z - z).abs() < h.d).map(far).filter(|d| *d > -100.0).min_by(f32::total_cmp)
    }

    /// Tells the belts something. They do it when they have been heard.
    pub fn order(&mut self, s: &str) {
        let Some(o) = self.run.works.read(s) else { return };
        if !self.run.def.hazards.iter().any(|h| h.does == Does::Carries) {
            return;
        }
        (self.run.works.order, self.run.works.due) = (Some(o), ORDER);
        self.sfx("klaxon", self.cam + VIEW_W * 0.5);
    }
    /// The machinery, a tick further on.
    fn drive(&mut self) {
        let def = self.run.def.clone();
        let hz = &def.hazards;
        let mid = self.cam + VIEW_W * 0.5;
        let calm = matches!(self.run.phase, Phase::Clear | Phase::Done);
        let tick = self.tick;
        let w = &mut self.run.works;
        // By the clock, except for a press that has a mind of its own.
        let set = w.round.len() == hz.len();
        w.round.resize(hz.len(), 0);
        for (r, h) in w.round.iter_mut().zip(hz) {
            let own = set && (h.keen || h.rail != 0.0);
            *r = if own { (*r + 1) % h.every.max(1) } else { ((tick + h.x as u64 * 7) % h.every.max(1) as u64) as u32 };
        }
        w.due = w.due.saturating_sub(1);
        if let Some(o) = w.order.filter(|_| w.due == 0) {
            let was = w.pace;
            w.order = None;
            (w.want, w.rest) = (o.to, o.rest);
            if o.dead {
                w.pace = 0.0;
                self.sfx("belt_stop", mid);
                self.lurch(hz, was);
            } else {
                w.keep = o.to;
                self.sfx("belt_turn", mid);
            }
        }
        let w = &mut self.run.works;
        if w.rest > 0 {
            w.rest -= 1;
            if w.rest == 0 {
                w.want = w.keep;
                self.sfx("belt_turn", mid);
            }
        }
        let w = &mut self.run.works;
        w.pace += clamp(if calm { 0.0 } else { w.want } - w.pace, -EASE, EASE);
        w.ran += w.pace;
        // The presses go where the food goes.
        let railed = hz.iter().any(|h| h.does == Does::Eats && h.rail != 0.0);
        let end = if w.want < 0.0 { 1.0 } else if w.want > 0.0 { 0.0 } else if w.keep < 0.0 { 1.0 } else { 0.0 };
        if railed && w.slide != end {
            let (from, was) = (w.slide, w.shifting());
            w.slide = clamp(w.slide + clamp(end - w.slide, -1.0 / HAUL, 1.0 / HAUL), 0.0, 1.0);
            // Not a moment after it has got there: it has to draw itself up.
            for (n, (r, h)) in w.round.iter_mut().zip(hz).enumerate().filter(|(_, (_, h))| h.does == Does::Eats && h.rail != 0.0) {
                *r = h.on + (n as u32 * 37) % 60;
            }
            if from.fract() == 0.0 && !was {
                self.sfx("trolley", mid);
            }
        }
        if self.run.works.errand.is_some() {
            self.fetch(hz);
        }
        // One of them has seen something.
        for (n, h) in hz.iter().enumerate().filter(|(_, h)| h.keen && h.does == Does::Eats) {
            let r = self.run.works.round[n];
            if r < h.on || r + EAGER >= h.every || self.run.works.shifting() && h.rail != 0.0 {
                continue;
            }
            let p = self.peril(h);
            let laid = |v: &Actor| v.id != 0 && v.team == 1 && !v.gone && v.hp > 0.0 && v.fried == 0 && v.y < 60.0 && matches!(v.st, St::Down | St::Stun | St::Hit | St::Fly) && (v.x - p.x).abs() < p.w && (v.z - p.z).abs() < p.d;
            if self.actors.iter().any(laid) {
                self.run.works.round[n] = h.every - EAGER;
                self.sfx("press_up", p.x);
            }
        }
    }
    /// The floor stops and nobody else does.
    fn lurch(&mut self, hz: &[Hazard], pace: f32) {
        for i in 0..self.actors.len() {
            let a = &self.actors[i];
            let v = hz.iter().filter(|h| Self::on_belt(h, a.x, a.z) && self.turns(h)).map(|h| h.speed).sum::<f32>() * pace;
            // Whoever works here has seen it coming.
            if a.id == 0 || v.abs() < 0.2 || a.y > 0.5 || a.untouchable() || !matches!(a.st, St::Idle | St::Walk | St::Run | St::Land | St::Squat | St::Attack) || self.kits[a.kit].def.brain.rides || self.hush > 0 && self.super_by == a.id {
                continue;
            }
            let mut a = std::mem::take(&mut self.actors[i]);
            self.sway(&mut a, v);
            self.actors[i] = a;
        }
        self.events.push(Ev::Shake(6.0));
    }
    /// Has the feet taken from under somebody who was not ready for it, `v` the
    /// way they are going. Nobody in the air notices.
    pub(crate) fn sway(&mut self, a: &mut Actor, v: f32) {
        if a.y > 0.5 || a.untouchable() || !matches!(a.st, St::Idle | St::Walk | St::Run | St::Land | St::Squat | St::Attack) || self.hush > 0 && self.super_by == a.id {
            return;
        }
        a.st = St::Hit;
        a.t = 0;
        a.touch = if a.team == 0 { 24 } else { 46 };
        a.clip = self.kits[a.kit].clip("lurch");
        a.ct = 0.0;
        a.face = v.signum();
        a.vx = v.signum() * (3.0 + v.abs());
        a.vz = 0.0;
        a.mind.act = 0;
        self.events.push(Ev::Dust { x: a.x, z: a.z, big: false });
    }
    /// Lays somebody out under the nearest press, the boss if there is one: to
    /// see what comes of it.
    pub fn serve(&mut self) -> bool {
        let Some(k) = self.actors.iter().position(|a| a.boss && a.alive()).or(self.actors.iter().position(|a| a.id != 0 && a.team == 1 && a.alive())) else { return false };
        let x = self.actors[k].x;
        let near = |n: &usize| (self.hang(&self.run.def.hazards[*n], 1.0).0 - x).abs() as i32;
        let Some(n) = (0..self.run.def.hazards.len()).filter(|n| self.run.def.hazards[*n].does == Does::Eats).min_by_key(near) else { return false };
        let def = self.run.def.clone();
        let h = &def.hazards[n];
        let x = self.hang(h, 1.0).0;
        if let Some(r) = self.run.works.round.get_mut(n) {
            *r = h.every.max(EAGER) - EAGER;
        }
        let clip = self.kits[self.actors[k].kit].clip("down");
        let a = &mut self.actors[k];
        (a.x, a.z, a.y, a.st, a.t, a.touch, a.fried, a.clip, a.ct) = (x, h.z, 0.0, St::Down, 0, 60, 0, clip, 0.0);
        (a.vx, a.vy, a.vz) = (0.0, 0.0, 0.0);
        true
    }
    /// A press on its way to somebody who is finished.
    fn fetch(&mut self, hz: &[Hazard]) {
        let Some(mut e) = self.run.works.errand else { return };
        let to = self.find(e.who).map(|k| self.actors[k].x);
        e.was = e.x;
        if let Some(x) = to {
            // The belt may still be carrying them: it keeps up.
            e.x += clamp(x - e.x, -5.5, 5.5);
            if !e.there {
                e.there = (x - e.x).abs() < 2.0;
                self.run.works.round[e.n] = if e.there { hz[e.n].every - 44 } else { hz[e.n].on };
                if e.there {
                    self.sfx("press_up", e.x);
                }
            }
        }
        self.run.works.errand = Some(e);
    }
    /// Sends the nearest press to somebody who is not getting up.
    pub(crate) fn send_for(&mut self, a: &Actor) -> bool {
        let near = |h: &Hazard| ((h.z - a.z).abs() * 3.0 + (self.hang(h, 1.0).0 - a.x).abs()) as i32;
        let seen = |h: &Hazard| h.does == Does::Eats && h.rail != 0.0 && (h.x - self.cam - VIEW_W * 0.5).abs() < VIEW_W;
        let Some(n) = (0..self.run.def.hazards.len()).filter(|n| seen(&self.run.def.hazards[*n])).min_by_key(|n| near(&self.run.def.hazards[*n])) else { return false };
        let x = self.hang(&self.run.def.hazards[n], 1.0).0;
        self.run.works.errand = Some(Errand { n, who: a.id, x, was: x, there: false });
        self.sfx("trolley", x);
        true
    }

    /// Everything on a belt goes with it.
    pub(crate) fn belts(&mut self) {
        self.drive();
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
            let sure = self.kits[a.kit].def.brain.rides;
            if a.team == 1 && a.free() {
                let far = if sure { 26.0 + 30.0 * v.abs() } else { 122.0 };
                let mouth = |h: &&Hazard| h.does == Does::Eats && (h.z - a.z).abs() < h.d && (-40.0..48.0 + far).contains(&((self.hang(h, 1.0).0 - a.x) * v.signum()));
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
            let d = self.data.items.get(&t.item);
            let rolls = k >= n && d.is_some_and(|d| d.fuse > 0);
            if t.gone || t.y > 0.0 && t.team != 9 || k >= n && t.y > 4.0 || t.team != 9 && !rolls || d.is_some_and(|d| d.half[0] > 0.0) {
                continue;
            }
            let v = self.belt(t.x, t.z);
            if k < n { self.props[k].x += v } else { self.things[k - n].x += v }
        }
    }
    /// A press that has just come down.
    pub(crate) fn stamp(&mut self, h: &Hazard, k: &HazardKind, p: &Peril) {
        if p.on * h.on.max(1) as f32 >= BITE {
            return;
        }
        let way = if h.speed < 0.0 { -1.0 } else { 1.0 };
        let out = if h.rail != 0.0 && self.run.works.slide > 0.5 { -way } else { way };
        let errand = self.run.works.errand.filter(|e| e.n == h.n);
        if p.first {
            self.events.push(Ev::Dust { x: p.x - p.w * 0.8, z: h.z + p.d * 0.6, big: true });
            self.events.push(Ev::Dust { x: p.x + p.w * 0.8, z: h.z + p.d * 0.6, big: true });
            for k in 0..self.props.len() {
                let t = &self.props[k];
                if !t.gone && (t.x - p.x).abs() < p.w && (t.z - p.z).abs() < p.d {
                    self.props[k].hp = 0.5;
                    self.hurt_prop(k, 20.0, 20.0);
                }
            }
            for k in 0..self.things.len() {
                // Whatever was going to go off goes off.
                let fuse = self.data.items.get(&self.things[k].item).map_or(0, |d| d.fuse);
                let t = &mut self.things[k];
                if fuse > 0 && t.team != 9 && (t.x - p.x).abs() < p.w && (t.z - p.z).abs() < p.d {
                    t.age = t.age.max(fuse);
                }
            }
        }
        for i in 0..self.actors.len() {
            let v = &self.actors[i];
            let done = errand.is_some_and(|e| e.who == v.id);
            let under = v.id != 0 && (v.fried == 0 || done) && v.y < p.top && (v.x - p.x).abs() < p.w && (v.z - p.z).abs() < p.d;
            if !under || v.lost || v.gone || matches!(v.st, St::Dead | St::Enter | St::Pose | St::Thrown) || v.st == St::Tinned && v.boss {
                continue;
            }
            // It does not hit a hero who is down.
            if v.team == 0 && (!v.hittable() || v.st == St::Down) {
                continue;
            }
            let mut v = std::mem::take(&mut self.actors[i]);
            if v.team == 1 && v.boss {
                self.boss_tin(&mut v, h, k, p, out);
            } else if v.team == 1 {
                self.tin(&mut v, h, k, p, out);
            } else {
                let dir = if v.x >= p.x { 1.0 } else { -1.0 };
                let at = (v.x, 52.0, v.z + 1.0);
                self.wound(&mut v, &k.hit(), h.dmg, dir, 0, 9, at);
                v.fried = 40;
            }
            self.actors[i] = v;
        }
    }
    /// In at one end a thug, out at the other a tin.
    fn tin(&mut self, v: &mut Actor, h: &Hazard, k: &HazardKind, p: &Peril, out: f32) {
        self.label(k, v, p.x + out * 24.0, 156.0, p.z);
        self.fell(v);
        v.st = St::Dead;
        v.t = 0;
        v.gone = true;
        let x = p.x + out * (p.w + 16.0);
        self.events.push(Ev::Tinned { x: p.x, z: p.z + p.d * 0.5, out, boss: false });
        self.sfx("tinned", p.x);
        let id = self.id();
        let vz = self.rng.range(0.1, 0.7);
        self.things.push(Thing { id, item: h.makes.clone(), x, y: 34.0, z: p.z, vx: out * self.rng.range(1.5, 2.4), vy: 4.6, vz, uses: 1, team: 9, ..Thing::default() });
        self.feed(v.by, 1000, 12.0);
        if self.foes().next().is_none() {
            self.slow = self.slow.max(self.data.tuning.slowmo_ko);
        }
    }
    /// A boss does not go in quietly, and does not stay in. It costs them more
    /// than any blow, whoever they are.
    fn boss_tin(&mut self, v: &mut Actor, h: &Hazard, k: &HazardKind, p: &Peril, out: f32) {
        let last = v.hp <= 0.0;
        if !last {
            let dmg = k.toll(h, v);
            // Where they go from here is not up to the blow.
            let hit = Hit { react: React::Launch, stop: 14, fx: k.fx.clone(), sfx: k.sfx.clone(), ..Hit::default() };
            v.poise = 0.0;
            let (by, at) = (v.by, (v.x, 52.0, v.z + 1.0));
            let n = self.events.len();
            self.wound(v, &hit, dmg, out, by, 9, at);
            // There is one word for this, and it is a bigger one.
            let mut k = 0;
            self.events.retain(|e| { k += 1; k <= n || !matches!(e, Ev::Text { .. }) });
            self.feed(v.by, 3000, 30.0);
        }
        if v.hp <= 0.0 {
            self.fell(v);
        }
        self.shut(v, SHUT);
        v.fried = FED;
        (v.stop, v.flash) = (0, 0);
        // Out at the front of it, where the label can be read.
        v.x = p.x + out * (p.w + 6.0);
        v.z = (p.z + 12.0).min(self.depth() - 2.0);
        v.y = 20.0;
        (v.vx, v.vy, v.face) = (out * 3.4, 4.4, -out);
        self.keep_in(v);
        self.events.push(Ev::Tinned { x: p.x, z: p.z + p.d * 0.5, out, boss: true });
        self.events.push(Ev::Shake(14.0));
        self.events.push(Ev::Flash(0.8));
        // Everybody looks.
        self.events.push(Ev::Shot(v.id, [1.5, 4.0, 0.06]));
        (self.hush, self.super_by) = (self.hush.max(40), v.id);
        self.sfx("tinned", p.x);
        self.sfx("tinned_boss", p.x);
        self.slow = self.slow.max(50);
    }
    fn label(&mut self, k: &HazardKind, v: &Actor, x: f32, y: f32, z: f32) {
        if k.labels.is_empty() {
            return;
        }
        let name = self.kits[v.kit].def.name.to_uppercase();
        let text = k.labels[(v.id as usize + self.tick as usize / 7) % k.labels.len()].replace("{}", &name);
        let edge = (text.len() as f32 * 10.0).max(96.0);
        let read = clamp(x, self.cam + edge, self.cam + VIEW_W - edge);
        self.events.push(Ev::Text { x: read, y, z: z + 4.0, text, kind: 2 });
    }
    /// Whoever put somebody in there is thanked for it.
    fn feed(&mut self, by: u32, score: u32, meter: f32) {
        if let Some(k) = self.find(by).filter(|k| self.actors[*k].team == 0) {
            let a = &mut self.actors[k];
            a.score += score;
            a.meter = (a.meter + meter).min(100.0);
        }
    }

    /// Shuts somebody up in a tin for so many ticks.
    pub(crate) fn shut(&mut self, v: &mut Actor, ticks: u32) {
        (v.st, v.t, v.touch, v.ct) = (St::Tinned, 0, ticks, 0.0);
        (v.vx, v.vy, v.vz, v.spin, v.spin_v) = (0.0, 0.0, 0.0, 0.0, 0.0);
        (v.jug, v.bowl, v.bounced, v.land_dmg, v.quake) = (0, false, false, 0.0, 0.0);
        v.clip = self.kits[v.kit].clip("idle");
        v.mind.slot = false;
        v.mind.act = 0;
    }
    /// A tick in a tin. It drops, it slides, and then it opens from inside,
    /// unless whoever is in there has given up.
    pub(crate) fn tinned(&mut self, a: &mut Actor) {
        a.ct += 1.0;
        a.vx *= if a.y > 0.0 { 0.99 } else { 0.86 };
        // It is a show, and nobody is to miss it.
        let (lo, hi) = (self.cam + 56.0, self.cam + VIEW_W - 56.0);
        if a.boss && (a.x < lo && a.vx < 0.0 || a.x > hi && a.vx > 0.0) {
            a.vx *= -0.4;
        }
        if a.y > 0.0 || a.vy > 0.0 {
            a.vy -= 0.36;
            a.y += a.vy;
            if a.y <= 0.0 {
                let hard = -a.vy;
                a.y = 0.0;
                a.vy = if hard > 3.0 { hard * 0.3 } else { 0.0 };
                a.jolt = hard.min(6.0);
                self.sfx(if hard > 5.0 { "tin_land" } else { "clink" }, a.x);
                self.events.push(Ev::Dust { x: a.x, z: a.z, big: hard > 3.0 });
                if hard > 5.0 {
                    self.events.push(Ev::Shake(5.0));
                }
            }
        }
        if a.hp <= 0.0 {
            if a.t == 12 && a.boss {
                self.relieve(a);
            }
            if a.t == 96 {
                // The last word.
                if let Some(s) = self.kits[a.kit].def.brain.last.first().cloned() {
                    self.events.push(Ev::Bark(a.id, s));
                }
                self.sfx("lid", a.x);
            }
            if a.t >= 172 {
                self.release(a, a.t - 172);
            }
            return;
        }
        if a.boss && a.t == 24 {
            // By whatever it was that shut them in.
            let data = self.data.clone();
            if let Some(k) = data.hazards.iter().find(|k| k.does == Does::Eats) {
                self.label(k, a, a.x, 108.0, a.z);
            }
        }
        if a.boss && a.t == 30 {
            self.sfx("shing", a.x);
        }
        if a.boss && a.t == 44 {
            self.sfx("tin_cut", a.x);
        }
        if a.t < a.touch {
            return;
        }
        let item = self.tin_of(a);
        self.events.push(Ev::Break { x: a.x, y: 60.0, z: a.z + 1.0, item });
        self.events.push(Ev::Shake(6.0));
        self.sfx("lid", a.x);
        (a.vx, a.y, a.t, a.ct) = (0.0, 0.0, 0, 0.0);
        if a.boss {
            // Nobody stands and waits for it with their fists up.
            self.quake(a.x, a.z, 92.0, 8.0, a.id, a.team, a.id);
            a.inv = 20;
            a.poise = self.kits[a.kit].def.stats.poise;
            a.mind.cool = 30;
            a.st = St::GetUp;
            a.clip = self.kits[a.kit].clip(if self.kits[a.kit].clip_ix.contains_key("untin") { "untin" } else { "getup" });
        } else {
            // Out on to the street, a little green about the gills.
            a.st = St::Stun;
            a.touch = 40;
            a.clip = self.kits[a.kit].clip("stun");
        }
    }
    /// Where the boss is that somebody was working for, if there is nobody to
    /// work for any more.
    pub(crate) fn orphaned(&self, a: &Actor) -> Option<f32> {
        self.actors.iter().find(|b| b.boss && b.hp <= 0.0 && !b.gone && b.id != a.id && !self.kits[b.kit].def.brain.release.is_empty()).map(|b| b.x)
    }
    /// Whoever was to come when this one had none of their health left comes
    /// now, too late: as many as it takes to make up the number.
    fn relieve(&mut self, a: &Actor) {
        let br = self.kits[a.kit].def.brain.clone();
        let mut here = self.actors.iter().filter(|o| o.team == 1 && !o.boss && o.id != 0 && o.alive()).count() as u32;
        for (_, who, n) in br.calls.iter().filter(|c| c.0 <= 0.0) {
            while here < *n {
                self.spawn(&Spawn { who: who.clone(), from: br.send.clone(), hp: 0.5, ..Spawn::default() });
                here += 1;
            }
        }
    }
    /// Lets the rest of the gang go, one every few ticks.
    pub(crate) fn release(&mut self, a: &Actor, t: u32) {
        let clip = self.kits[a.kit].def.brain.release.clone();
        if clip.is_empty() || t % 7 != 0 {
            return;
        }
        let free = |o: &Actor| o.team == 1 && !o.boss && o.alive() && o.id != 0 && (o.free() || matches!(o.st, St::Stun | St::Attack | St::Tinned)) && self.kits[o.kit].clip_ix.contains_key(&clip);
        let Some(k) = self.actors.iter().position(free) else { return };
        let mut o = std::mem::take(&mut self.actors[k]);
        self.fell(&mut o);
        (o.st, o.t, o.ct, o.clip, o.inv) = (St::Pose, 0, 0.0, self.kits[o.kit].clip(&clip), 9999);
        (o.vx, o.vy, o.vz, o.y) = (0.0, 0.0, 0.0, 0.0);
        self.sfx("thud_s", o.x);
        self.actors[k] = o;
    }
    /// The sculpt of the tin this one comes in.
    pub fn tin_of(&self, a: &Actor) -> String {
        let t = &self.kits[a.kit].def.tin;
        if t.is_empty() { "bigtin".into() } else { t.clone() }
    }
    /// Where a tin with somebody in it is dropped: the far end of a belt, the
    /// one that has the longer way to go.
    pub(crate) fn hatch(&mut self) -> Option<(f32, f32)> {
        let (lo, hi) = (self.cam + 40.0, self.cam + VIEW_W - 40.0);
        let pace = self.run.works.want;
        let ends: Vec<(f32, f32)> = self.run.def.hazards.iter().filter(|h| h.does == Does::Carries && self.turns(h) && h.x + h.w * 0.5 > lo && h.x - h.w * 0.5 < hi)
            .map(|h| (clamp(h.x - (h.speed * pace).signum() * (h.w * 0.5 - 34.0), lo, hi), h.z)).collect();
        if ends.is_empty() { None } else { Some(ends[self.rng.int(ends.len() as u32) as usize]) }
    }

    /// A thing on its side, running along the floor.
    pub(crate) fn roll(&self, t: &mut Thing) {
        let (lo, hi) = (self.cam + 16.0, self.cam + VIEW_W - 16.0);
        if t.y <= 0.5 {
            t.vx *= 0.996;
        }
        if t.team != crate::sluice::ADRIFT && (t.x <= lo && t.vx < 0.0 || t.x >= hi && t.vx > 0.0) {
            // Back off the wall, and by now it does not mind whose it is.
            t.vx *= -0.7;
            t.jolt = 8;
        }
        t.jolt = t.jolt.saturating_sub(1);
        // Once round for every length of its rim.
        t.spin -= t.vx * 5.0;
        t.spin -= (t.vx + self.belt(t.x, t.z)) * 2.6;
    }
    /// The nearest belt that is running, as far as it goes in this place.
    pub(crate) fn near_belt(&self, x: f32, z: f32) -> Option<f32> {
        let on = |h: &&Hazard| h.does == Does::Carries && self.turns(h) && (x - h.x).abs() < h.w * 0.5;
        self.run.def.hazards.iter().filter(on).map(|h| h.z).min_by(|a, b| (a - z).abs().total_cmp(&(b - z).abs()))
    }
    /// The belt under this place, or the nearest one that would carry somebody
    /// `way` along the street: where it runs, and how fast.
    pub(crate) fn lift_for(&self, x: f32, z: f32, way: f32) -> Option<f32> {
        let pace = self.run.works.pace;
        let on = |h: &&Hazard| h.does == Does::Carries && self.turns(h) && h.speed * pace * way > 0.2 && (x - h.x).abs() < h.w * 0.5 - 12.0;
        self.run.def.hazards.iter().filter(on).map(|h| h.z).min_by(|a, b| (a - z).abs().total_cmp(&(b - z).abs()))
    }

    /// Somebody who works here never walks under a press: they go round it, or
    /// wait beside it. `gx` and `gz` are how far they mean to go.
    pub(crate) fn wary(&self, a: &Actor, (mut gx, mut gz): (f32, f32)) -> (f32, f32) {
        for h in self.run.def.hazards.iter().filter(|h| h.does == Does::Eats && (h.x - a.x).abs() < VIEW_W * 1.5) {
            let p = self.peril(h);
            let (dx, dz, w, d) = (p.x - a.x, p.z - a.z, p.w + 20.0, p.d + 7.0);
            let (in_x, in_z) = (dx.abs() < w, dz.abs() < d);
            // The nearer way out of its row, if there is any floor there.
            let (up, down) = (dz - d, dz + d);
            let out = if a.z + up < 2.0 || down.abs() < up.abs() && a.z + down < self.depth() - 2.0 { down } else { up };
            if in_x && in_z {
                let over = gz * out < 0.0 && gz.abs() > d;
                gz = out + out.signum() * 6.0;
                if over || w - dx.abs() < out.abs() {
                    gx = -dx.signum() * 60.0;
                }
            } else if in_x && dz * gz > 0.0 && gz.abs() > dz.abs() - d {
                // Straight across it is where they want to go: round the end of it,
                // then, the one on this side if the page has room there.
                gz = 0.0;
                let mut s = if dx > 0.0 { -1.0 } else { 1.0 };
                if !(self.cam + 26.0..self.cam + VIEW_W - 26.0).contains(&(p.x + s * (w + 8.0))) {
                    s = -s;
                }
                gx = p.x + s * (w + 8.0) - a.x;
            } else if in_z && dx * gx > 0.0 && gx.abs() > dx.abs() - w {
                if gx.abs() > dx.abs() {
                    gz = out + out.signum() * 6.0;
                }
                gx = dx.signum() * (dx.abs() - w).max(0.0);
            }
        }
        (gx, gz)
    }

    /// A hero's blow at something that is rolling this way.
    pub(crate) fn bat(&mut self, i: usize, h: &Hit, rx: [f32; 2], ry: [f32; 2], zr: f32) -> bool {
        let (ax, az, face, id) = (self.actors[i].x, self.actors[i].z, self.actors[i].face, self.actors[i].id);
        let mut any = false;
        for k in 0..self.things.len() {
            let t = &self.things[k];
            let d = (t.x - ax) * face;
            if !matches!(t.team, 1 | crate::sluice::ADRIFT) || t.gone || self.data.items.get(&t.item).is_none_or(|d| d.fuse == 0) || (t.z - az).abs() > zr + 6.0 || d + 22.0 < rx[0] || d - 26.0 > rx[1] || ry[0] > 74.0 {
                continue;
            }
            let t = &mut self.things[k];
            (t.team, t.owner, t.age) = (0, id, t.age.saturating_sub(60));
            t.vx = face * (t.vx.abs() * 1.25 + 1.4).max(4.6);
            t.vy = if h.lift > 0.0 { 2.6 } else { 1.2 };
            t.jolt = 8;
            let (x, z) = (t.x, t.z);
            self.actors[i].stop = 7;
            self.events.push(Ev::Hit { x, y: 26.0, z: z + 2.0, dir: face, fx: "spark".into(), power: 0.8, dmg: 0.0, team: 0 });
            self.events.push(Ev::Text { x, y: 88.0, z, text: "RETURN TO SENDER".into(), kind: 1 });
            self.sfx("tin_land", x);
            any = true;
        }
        any
    }
    /// What a blow does to somebody in a tin: it is the tin that goes.
    pub(crate) fn clang(&mut self, v: &mut Actor, h: &Hit, dmg: f32, dir: f32, by: u32, team: u8, at: (f32, f32, f32)) {
        let d = (dmg * 0.4).min((v.hp - 1.0).max(0.0));
        v.hp -= d;
        v.by = by;
        v.jolt = 5.0;
        v.stop = 5;
        // Beating on the lid does not keep it shut.
        v.touch = v.touch.saturating_sub(5);
        v.flash = 3;
        v.vx = dir * (2.0 + h.push * 0.7);
        self.credit(by, d.max(1.0), false);
        self.events.push(Ev::Hit { x: at.0, y: at.1, z: at.2, dir, fx: "armor".into(), power: 0.6, dmg: d, team });
        self.sfx("hit_metal", at.0);
    }
}
