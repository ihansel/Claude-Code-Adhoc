//! What a place does to people by the clock. Which kinds there are, and all their
//! numbers, is `hazards.jsonc`; here is what the numbers mean.

use super::*;
use haymaker_forge::exact;

/// How far over the top of a hazard somebody still falls into it who was knocked
/// there, and how much less wide and more deep it is for them: it is their middle
/// that has to go in.
const SENT: (f32, f32, f32) = (60.0, 0.7, 14.0);
/// Ticks before the same hazard, or another, can have the same one again.
const SPARED: u32 = 40;
/// Where along the page what sweeps down it sets out, how far it goes, and how
/// far from the edge it is heard.
const SWEEP: (f32, f32, f32) = (700.0, 780.0, 80.0);
/// Somebody can jump over what is no higher than this.
const LOW: f32 = 40.0;

impl World {
    pub fn kind(&self, h: &Hazard) -> &HazardKind {
        &self.data.hazards[h.is]
    }
    /// What a hazard is doing this tick, and where.
    pub fn peril(&self, h: &Hazard) -> Peril {
        let k = self.kind(h);
        let every = h.every.max(1) as u64;
        let eats = k.does == Does::Eats;
        // What eats may have a mind of its own; all others go by the clock.
        let round = eats.then(|| self.run.works.round.get(h.n)).flatten();
        let at = round.map_or((self.tick + h.x as u64 * 7) % every, |r| *r as u64);
        let warn = k.warn as u64;
        // Some know better than to upstage somebody making an entrance, and some
        // have blown their fuse while they are under water.
        let calm = matches!(self.run.phase, Phase::Clear | Phase::Done) || k.dry && self.run.gate.t > 0 || k.polite && self.actors.iter().any(|a| a.boss && a.st == St::Enter);
        let mut p = Peril { x: h.x, z: h.z, w: h.w * 0.5, d: h.d * 0.5, top: k.top, warn: 0.0, on: -1.0, first: false };
        if eats {
            p.x = self.hang(h, 1.0).0;
            if h.rail != 0.0 && self.run.works.shifting() {
                return p;
            }
        }
        if calm || k.way == Way::Sweeps && !(h.x..h.x + h.w).contains(&(self.cam + VIEW_W * 0.5)) {
            return p;
        }
        if at < h.on as u64 {
            p.on = at as f32 / h.on.max(1) as f32;
            p.first = at == 0;
        } else if at + warn >= every {
            p.warn = 1.0 - (every - at) as f32 / warn as f32;
            p.first = at + warn == every;
        }
        // How far it has got.
        let gone = (p.on * k.quick).clamp(0.0, 1.0);
        match k.way {
            Way::Stays => {}
            Way::Crosses => {
                p.d = k.thick;
                p.z = -10.0 + gone * (self.depth() + 24.0);
            }
            Way::Sweeps => {
                p.w = k.thick;
                p.d = self.depth();
                p.x = self.cam + SWEEP.0 - gone * SWEEP.1;
            }
        }
        p
    }
    /// Something low is coming down the street at somebody and is nearly there:
    /// time to jump.
    pub fn creeps(&self, a: &Actor) -> bool {
        let low = |h: &&Hazard| self.kind(h).way == Way::Sweeps && self.kind(h).top < LOW;
        self.run.def.hazards.iter().filter(low).any(|h| {
            let p = self.peril(h);
            p.on >= 0.0 && (18.0..46.0).contains(&(p.x - a.x))
        })
    }

    pub(super) fn hazards(&mut self) {
        let (def, data) = (self.run.def.clone(), self.data.clone());
        for h in &def.hazards {
            if !h.when.is_empty() && !self.run.raised.contains(&h.when) {
                continue;
            }
            let k = &data.hazards[h.is];
            match k.does {
                Does::Carries => continue,
                Does::Blinds => {
                    self.glare(h, k);
                    continue;
                }
                Does::Hurts | Does::Eats => {}
            }
            let p = self.peril(h);
            if k.way != Way::Sweeps && (p.x - self.cam - VIEW_W * 0.5).abs() > VIEW_W * 0.5 + p.w {
                continue;
            }
            if p.first {
                self.begins(k, &p);
            }
            if p.on < 0.0 || p.on > k.until {
                continue;
            }
            if k.does == Does::Eats {
                self.stamp(h, k, &p);
            } else {
                self.bite(h, k, &p);
            }
        }
    }
    /// The first tick of a warning or of a bite.
    fn begins(&mut self, k: &HazardKind, p: &Peril) {
        let live = p.on >= 0.0;
        // What is not on the page yet is heard from the edge of it.
        let edge = |x: f32| if k.way == Way::Sweeps && !live { clamp(x, self.cam + SWEEP.2, self.cam + (VIEW_W - SWEEP.2)) } else { x };
        let x = edge(p.x);
        if !live && !k.call.is_empty() {
            self.run.told += 1;
        }
        self.sfx(&k.heard[live as usize], x);
        if live && k.shake > 0.0 {
            self.events.push(Ev::Shake(k.shake));
        }
        if !live && !k.call.is_empty() && self.run.told <= k.calls {
            // After that they know.
            if let Some((x, y, z)) = self.heads() {
                self.events.push(Ev::Text { x, y, z, text: k.call.clone(), kind: 2 });
            }
        }
    }
    /// Everybody it touches.
    fn bite(&mut self, h: &Hazard, k: &HazardKind, p: &Peril) {
        // What stays put bites now and then; what moves, as it passes.
        let beat = k.way != Way::Stays || self.tick % k.beat.max(1) as u64 == 0;
        for i in 0..self.actors.len() {
            let v = &self.actors[i];
            // Knocked into it is another matter from standing in it.
            let sent = v.st == St::Fly && v.team == 1 && v.fried == 0 && self.find(v.by).is_some_and(|k| self.actors[k].team == 0);
            if v.id == 0 || !sent && !v.hittable() || v.y > p.top + if sent { SENT.0 } else { 0.0 } {
                continue;
            }
            if !sent && (!beat || matches!(v.st, St::Fly | St::Down | St::Enter | St::Held)) {
                continue;
            }
            let (w, d) = if sent { (p.w * SENT.1, p.d + SENT.2) } else { (p.w, p.d) };
            if (v.x - p.x).abs() >= w || (v.z - p.z).abs() >= d {
                continue;
            }
            let mut v = std::mem::take(&mut self.actors[i]);
            let dir = if k.way == Way::Sweeps { -1.0 } else if sent && v.vx != 0.0 { v.vx.signum() } else if v.x >= p.x { 1.0 } else { -1.0 };
            let hit = k.hit();
            let by = if v.team == 1 { v.by } else { 0 };
            let at = (v.x, 30.0f32.max(v.y + 30.0), v.z + 1.0);
            // Bosses are to be beaten, not left to stand in the wet.
            let dmg = if v.boss { k.toll(h, &v) } else { h.dmg * if sent { k.sent } else { 1.0 } };
            self.wound(&mut v, &hit, dmg, dir, by, 9, at);
            v.fried = SPARED;
            if sent {
                v.stop = 16;
                v.flash = 6;
                v.vy = v.vy.max(k.lift * 1.15);
                if !k.word.is_empty() {
                    self.events.push(Ev::Text { x: v.x, y: v.y + 158.0, z: v.z, text: k.word.clone(), kind: 2 });
                }
                self.events.push(Ev::Shake(7.0));
                if let Some(q) = self.find(by) {
                    let a = &mut self.actors[q];
                    a.stop = a.stop.max(8);
                    a.score += k.score;
                    a.meter = (a.meter + 10.0).min(100.0);
                }
            }
            self.actors[i] = v;
        }
    }
}
impl HazardKind {
    /// What it does to whoever it touches.
    pub(crate) fn hit(&self) -> Hit {
        Hit { react: React::Launch, lift: self.lift, push: self.push, stop: self.stop, fx: self.fx, sfx: self.sfx, ..Hit::default() }
    }
    /// What it costs a boss.
    pub(crate) fn toll(&self, h: &Hazard, v: &Actor) -> f32 {
        (h.dmg * self.boss).max(v.max_hp * self.least)
    }
}

/// How far in front of the great lamp the fight is, and half the angle of its
/// beam.
const NEAR: f32 = 300.0;
const FAN: f32 = 0.36;
impl Hazard {
    /// Where the lamp points at a tick: 0 is out of the page, a quarter turn
    /// is along the wall. It has two eyes, back to back.
    pub fn turn(&self, tick: f32) -> f32 {
        let k = tick / self.every.max(1) as f32;
        (k - k.floor() - 0.5) * std::f32::consts::PI
    }
    /// The stretch of street the lamp lights, if any.
    pub fn lit(&self, tick: f32) -> Option<[f32; 2]> {
        let a = self.turn(tick);
        let at = |a: f32| self.x + NEAR * exact::tan(a.clamp(-1.5, 1.5));
        (a.abs() < 1.25).then(|| [at(a - FAN), at(a + FAN)])
    }
}
impl World {
    /// The lamp comes round. Heroes grew up under it; the gang did not.
    fn glare(&mut self, h: &Hazard, k: &HazardKind) {
        let Some([x0, x1]) = h.lit(self.tick as f32) else { return };
        if self.tick % h.every.max(1) as u64 == h.every as u64 * 3 / 10 {
            self.sfx(&k.heard[1], h.x);
        }
        for i in 0..self.actors.len() {
            let a = &self.actors[i];
            if a.team != 1 || a.x < x0 || a.x > x1 || a.fried > 0 || !a.hittable() || a.y > 0.0 || !matches!(a.st, St::Idle | St::Walk | St::Run | St::Attack | St::Hit) {
                continue;
            }
            let mut a = std::mem::take(&mut self.actors[i]);
            let tall = self.kits[a.kit].tall;
            a.st = St::Stun;
            a.t = 0;
            a.ct = 0.0;
            a.clip = self.kits[a.kit].clip("stun");
            a.touch = h.on;
            a.vx = 0.0;
            a.vz = 0.0;
            a.fried = h.every * 3 / 4;
            a.mind.slot = false;
            if a.boss || self.run.told <= k.calls {
                self.run.told += 1;
                self.events.push(Ev::Text { x: a.x, y: (tall + 16.0).min(112.0), z: a.z, text: k.word.clone(), kind: 2 });
            }
            self.actors[i] = a;
        }
    }
}

/// What a hazard is doing this tick.
#[derive(Clone, Copy, Debug)]
pub struct Peril {
    pub x: f32,
    pub z: f32,
    /// Half its size.
    pub w: f32,
    pub d: f32,
    /// How high it reaches. Jump over what is low.
    pub top: f32,
    /// 0 to 1 while it gives warning.
    pub warn: f32,
    /// 0 to 1 while it bites, below 0 when it doesn't.
    pub on: f32,
    /// The first tick of a warning or a bite.
    pub first: bool,
}
