//! The director: which fight is on, who comes next, and when it is over.
//!
//! Roam, until the page has got to where the next encounter begins; Fight, wave
//! after wave, until nobody is left; and so on to Clear, when there are no more
//! encounters, and Done.

use super::*;

impl World {
    /// Runaways do not hold up a fight.
    pub(crate) fn live_foes(&self) -> usize {
        self.actors.iter().filter(|a| a.team == 1 && !a.gone && !a.lost && a.hp > 0.0 && self.kits[a.kit].def.brain.flees == 0).count()
    }

    /// The last part of a tick: the director, and then the place itself.
    pub fn step_stage(&mut self) {
        if self.still {
            let w = (self.run.def.length - VIEW_W).max(0.0);
            let x = self.heroes().find(|h| h.alive()).map(|h| h.x);
            if let Some(x) = x {
                self.cam += clamp((clamp(x - VIEW_W * 0.46, 0.0, w) - self.cam) * 0.09, -7.0, 7.0);
            }
            (self.run.left, self.run.right) = (self.cam, self.cam + VIEW_W);
            self.run.phase = Phase::Roam;
            return;
        }
        self.run.t += 1;
        if self.run.phase != Phase::Done {
            self.run.time += 1;
        }
        self.follow();
        if self.run.phase == Phase::Roam {
            self.run.left = self.cam;
            self.run.right = self.cam + VIEW_W;
        }
        let def = self.run.def.clone();
        match self.run.phase {
            Phase::Roam => {
                if let Some(e) = def.encounters.get(self.run.enc) {
                    // Whoever is next does not wait at the far end of an empty
                    // street: they come and meet them, as far as a fight may
                    // spill anyway.
                    let meet = if e.boss || e.whole || !e.before.is_empty() || self.run.t < 50 { 0.0 } else { self.data.tuning.meet.min(self.data.tuning.give) };
                    if self.cam >= e.x - 1.0 - meet && self.run.t >= e.wait {
                        self.run.phase = Phase::Fight;
                        self.run.wave = 0;
                        self.run.t = 0;
                        self.floor(self.run.enc);
                        self.run.left = e.x;
                        self.run.right = e.x + e.width.max(VIEW_W);
                        for f in &e.start {
                            self.raise(f);
                        }
                        self.run.speak = e.before.clone();
                    }
                }
            }
            Phase::Fight => {
                let e = &def.encounters[self.run.enc];
                if !self.run.speak.is_empty() && self.come(e) {
                    self.paused = true;
                    let s = std::mem::take(&mut self.run.speak);
                    self.events.push(Ev::Scene(s));
                }
                let mut due = vec![];
                self.run.queue.retain_mut(|q| {
                    if q.0 == 0 {
                        due.push(q.1.clone());
                        false
                    } else {
                        q.0 -= 1;
                        true
                    }
                });
                for s in due {
                    let id = self.spawn(&s);
                    self.tie(id);
                }
                if self.run.queue.is_empty() {
                    let left = self.live_foes();
                    if self.run.wave < e.waves.len() {
                        // Whoever lies on the floor is nobody to fight: the next
                        // ones do not wait for them to get up.
                        let up = self.actors.iter().filter(|a| a.team == 1 && a.alive() && !matches!(a.st, St::Down | St::Fly | St::GetUp | St::Thrown)).count();
                        if left.min(up + (left > 2) as usize * left) <= if self.run.wave == 0 { 99 } else if e.overlap == 0 { 0 } else { (e.overlap + self.data.tuning.crowding) as usize } {
                            for (i, s) in e.waves[self.run.wave].iter().enumerate() {
                                self.run.queue.push(((s.delay + i as u32 * 14) * 2 / 3, s.clone()));
                            }
                            self.run.wave += 1;
                            self.run.waves_run += 1;
                        }
                    } else if left == 0 && self.actors.iter().all(|a| a.team == 0 || a.gone || (a.fade > 0.5 || !a.boss && a.hp <= 0.0 && a.y <= 0.0 && matches!(a.st, St::Down | St::Dead)) && !self.bowing(a) || a.st == St::Tinned && a.t > 190 || a.st == St::Pose && a.hp <= 0.0 && a.t > 70 || self.kits[a.kit].def.brain.flees > 0) {
                        self.run.enc += 1;
                        self.run.tether = None;
                        self.run.t = 0;
                        for f in &e.end {
                            self.raise(f);
                        }
                        let last = self.run.enc >= self.run.def.encounters.len();
                        self.run.phase = if last { Phase::Clear } else { Phase::Roam };
                        for a in &mut self.actors {
                            a.mind.slot = false;
                        }
                        if !e.after.is_empty() {
                            self.paused = true;
                            self.events.push(Ev::Scene(e.after.clone()));
                        }
                        if self.run.def.encounters.get(self.run.enc).is_some_and(|n| n.x > self.cam + 8.0) {
                            self.events.push(Ev::Go);
                        }
                    }
                }
            }
            Phase::Clear if self.run.def.brief => {
                if self.run.t > 84 {
                    self.run.phase = Phase::Done;
                }
            }
            Phase::Clear => {
                if self.run.t == 40 {
                    let kits = self.kits.clone();
                    for a in &mut self.actors {
                        if a.team == 0 && a.alive() && a.grounded() {
                            a.st = St::Pose;
                            a.t = 0;
                            a.ct = 0.0;
                            a.vx = 0.0;
                            a.vz = 0.0;
                            a.face = 1.0;
                            a.clip = kits[a.kit].clip("victory");
                            a.item = None;
                        }
                    }
                    self.events.push(Ev::Clear);
                }
                if self.run.t > 200 {
                    self.run.phase = Phase::Done;
                }
            }
            Phase::Done => {}
        }
        self.devices();
        self.shine();
        self.hazards();
        self.bulk();
        self.bonus();
        if !self.run.over && self.tick > 10 && self.actors.iter().any(|a| a.team == 0) && self.actors.iter().filter(|a| a.team == 0).all(|a| a.st == St::Dead && a.lives <= 0 && a.t > 50) {
            self.run.over = true;
            self.events.push(Ev::Over);
        }
    }

    /// Whether whoever has something to say before a fight stands where they can
    /// be seen by now: they come further in than the others do. Somebody who is
    /// not in the fight speaks from wherever they are.
    fn come(&mut self, e: &Encounter) -> bool {
        let Some(say) = self.data.story.scenes.get(&self.run.speak) else { return true };
        let says = |who: &str| who != "lead" && say.iter().any(|l| l.who == who);
        if !e.waves.first().is_some_and(|w| w.iter().any(|s| says(&s.who))) || self.run.t > 420 {
            return true;
        }
        let (lo, hi) = (self.cam + 220.0, self.cam + VIEW_W - 220.0);
        let (mut here, mut at) = (false, 0.0);
        for a in self.actors.iter_mut().filter(|a| a.team == 1 && !a.gone && says(&self.kits[a.kit].id)) {
            at = a.x;
            if a.st == St::Enter && a.mind.gx > 0.0 && a.mind.side == 0.0 {
                a.mind.gx = clamp(a.mind.gx, lo, hi);
            }
            here |= a.st != St::Enter && a.y <= 0.0 && a.fade < 0.2;
        }
        if here {
            self.stand_back(at);
        }
        here
    }

    /// Before a word is said, the heroes stand where they can be told apart from
    /// whoever says it, and look at them.
    fn stand_back(&mut self, b: f32) {
        let (lo, hi) = (self.cam + 60.0, self.cam + VIEW_W - 60.0);
        for (i, a) in self.actors.iter_mut().filter(|a| a.team == 0 && a.alive() && a.free()).enumerate() {
            let need = 118.0 + 52.0 * i as f32;
            if (a.x - b).abs() < need {
                let side = if a.x < b && b - need > lo || b + need > hi { -1.0 } else { 1.0 };
                a.x = b + side * need;
            }
            a.face = if b > a.x { 1.0 } else { -1.0 };
        }
    }

    /// Begins part of the way along a stage: everybody walks in there.
    pub fn open(&mut self, x: f32) {
        let x = x.clamp(0.0, (self.run.def.length - VIEW_W).max(0.0));
        self.cam += x;
        (self.run.left, self.run.right) = (self.cam, self.cam + VIEW_W);
        for a in self.actors.iter_mut().filter(|a| a.team == 0) {
            a.x += x;
            a.mind.gx += x;
        }
    }

    /// Drops everyone further along, as if the fights before had been won.
    pub fn jump(&mut self, x: f32) {
        let x = x.clamp(0.0, (self.run.def.length - VIEW_W).max(0.0));
        self.run.enc = self.run.def.encounters.iter().filter(|e| e.x < x - 1.0).count();
        self.run.works = Default::default();
        self.run.sea = Default::default();
        self.run.phase = if self.run.enc >= self.run.def.encounters.len() && !self.run.def.encounters.is_empty() { Phase::Clear } else { Phase::Roam };
        self.run.queue.clear();
        self.run.wave = 0;
        self.run.t = 60;
        self.run.over = false;
        self.cam = x;
        self.run.left = x;
        self.run.right = x + VIEW_W;
        self.actors.retain(|a| a.team == 0);
        for (i, a) in self.actors.iter_mut().enumerate() {
            a.x = x + 150.0 + 50.0 * i as f32;
            a.y = 0.0;
            a.st = St::Idle;
            a.t = 0;
        }
    }

    /// Drops everyone at the start of a fight, with every flag before it raised.
    pub fn skip(&mut self, n: usize) {
        let def = self.run.def.clone();
        let list = &def.encounters;
        let Some(e) = list.get(n) else { return };
        self.jump(e.x);
        self.run.enc = n;
        self.run.phase = Phase::Roam;
        self.run.raised.clear();
        for e in &list[..n] {
            for f in e.start.iter().chain(&e.end) {
                self.raise(f);
            }
        }
        self.floor(n);
        self.run.t = e.wait.max(60) - 60;
    }
}
