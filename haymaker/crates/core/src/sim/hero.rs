//! What the buttons do: walking, cancels, strings, the air, and the frames of a move.

use super::*;

/// The stretch of a clip that one tick covers.
#[derive(Clone, Copy)]
struct Stretch {
    from: f32,
    to: f32,
    /// It is the first of a move: whatever happens at tick 0 happens now.
    first: bool,
}
impl Stretch {
    fn meets(self, at: u32) -> bool {
        self.from < at as f32 && self.to >= at as f32 || at == 0 && self.first
    }
}

impl World {
    pub(crate) fn keep_in(&self, a: &mut Actor) {
        if a.st == St::Enter || a.mind.age == GONE {
            return;
        }
        if a.team == 0 || a.boss || a.st != St::Fly {
            let (lo, hi) = self.run.rim();
            a.x = clamp(a.x, lo, hi);
            if matches!(a.st, St::Down | St::Dead) || a.st == St::Reel && a.t > 10 {
                // Nobody lies on nothing: they pull their head in, unless it is
                // downhill that way.
                let head = a.x - a.face * if a.st == St::Reel && a.end == 0 { -46.0 } else { 46.0 };
                let over = if head < lo { lo - head } else { hi.min(head) - head };
                if over * self.run.hung.lean[1] > -0.12 * over.abs() {
                    a.x += clamp(over, -2.2, 2.2);
                }
            }
        }
        a.z = clamp(a.z, 0.0, self.depth());
        let (lo, hi) = (self.cam + 14.0, self.cam + VIEW_W - 14.0);
        if a.st == St::Fly {
            a.x = clamp(a.x, lo - self.run.past[0], hi + self.run.past[1]);
        } else if a.team == 0 {
            a.x = clamp(a.x, lo, hi);
        } else {
            let give = self.data.tuning.give;
            a.x = clamp(a.x, self.run.left - give - 60.0, self.run.right + give + 60.0);
            if a.boss && a.st != St::Enter && self.run.phase == crate::stage::Phase::Fight {
                // Wherever the page goes, whoever it is about is on it: the
                // presses, for one, do not reach beyond it.
                a.x += clamp(clamp(a.x, lo + 16.0, hi - 16.0) - a.x, -6.0, 6.0);
            }
        }
    }

    // ---- players -------------------------------------------------------------

    pub(crate) fn hero_ground(&mut self, a: &mut Actor, inp: Input, kit: &Kit) {
        let b = &kit.def.binds;
        let (dx, dz) = inp.axis();
        if self.common_cancels(a, inp, kit) {
            return;
        }
        if a.buf[B_JUMP] > 0 {
            a.buf[B_JUMP] = 0;
            a.vx = dx * self.data.tuning.pace * if a.st == St::Run { kit.def.stats.run } else { kit.def.stats.walk * 1.15 };
            a.vz = 0.0;
            self.go(a, St::Squat, "crouch");
            self.set_clip(a, "land");
            return;
        }
        if a.buf[B_HIT] > 0 {
            a.buf[B_HIT] = 0;
            if self.try_pickup(a) {
                return;
            }
            if a.st == St::Run {
                if self.start(a, &b.dash) {
                    return;
                }
            }
            if dx != 0.0 {
                a.face = dx;
            }
            self.next_strike(a, inp, kit);
            return;
        }
        if a.charge >= LOOSED && !b.charge.is_empty() && a.item.is_none() {
            a.charge = 0;
            self.start(a, &b.charge);
            return;
        }
        // Walk, and run on a double tap.
        if inp.pressed & (btn::LEFT | btn::RIGHT) != 0 && dx != 0.0 {
            if a.tap.0 == dx && a.tap.1 > 0 {
                a.st = St::Run;
                a.t = 0;
                self.events.push(Ev::Dust { x: a.x, z: a.z, big: false });
            }
            a.tap = (dx, 15);
        }
        a.tap.1 = a.tap.1.saturating_sub(1);
        // Nobody strolls down an empty street with the next fight in sight.
        let jog = self.data.tuning.jog;
        a.stroll = if self.run.phase == crate::stage::Phase::Roam && a.st == St::Walk && dx == a.face && dz == 0.0 { a.stroll + 1 } else { 0 };
        if jog > 0 && a.stroll > jog {
            a.st = St::Run;
            a.t = 0;
            a.stroll = 0;
            self.events.push(Ev::Dust { x: a.x, z: a.z, big: false });
        }
        let sp = a.mods.get("speed") * self.data.tuning.pace;
        if a.st == St::Run && dx != a.face {
            // Nobody stops dead. The heels dig in, and whatever is pressed
            // next still happens at once.
            a.st = if dx == 0.0 { St::Idle } else { St::Walk };
            a.brake = a.vx;
            if dx == 0.0 {
                self.set_clip(a, "skid");
            }
            self.sfx("skid", a.x);
            self.events.push(Ev::Dust { x: a.x + a.face * 16.0, z: a.z, big: false });
        }
        a.brake *= self.data.tuning.skid;
        if a.brake.abs() < 0.3 {
            a.brake = 0.0;
        }
        if a.st == St::Run {
            a.vx = dx * kit.def.stats.run * sp;
            a.vz = dz * kit.def.stats.depth * 1.25 * sp;
            self.set_clip(a, "run");
            if a.t % 14 == 0 {
                self.sfx("step", a.x);
                self.events.push(Ev::Dust { x: a.x - a.face * 14.0, z: a.z, big: false });
            }
        } else if dx != 0.0 || dz != 0.0 {
            a.st = St::Walk;
            if dx != 0.0 {
                a.face = dx;
            }
            a.vx = dx * kit.def.stats.walk * sp;
            if a.brake * dx < 0.0 {
                // Turned on the run: the ground comes along for a step.
                a.vx += a.brake;
            }
            a.vz = dz * kit.def.stats.depth * sp;
            self.set_clip(a, "walk");
            self.try_clinch(a, dx, kit);
        } else if kit.clip_ix.get("skid") == Some(&a.clip) && (a.ct as u32) < kit.clips[a.clip].total {
            a.st = St::Idle;
            a.vx = a.brake;
            a.vz = 0.0;
            a.touch = 0;
            if a.ct as u32 == 5 {
                self.events.push(Ev::Dust { x: a.x + a.face * 18.0, z: a.z, big: false });
            }
        } else {
            a.st = St::Idle;
            a.vx = 0.0;
            a.vz = 0.0;
            a.touch = 0;
            self.set_clip(a, "idle");
        }
        self.scoop(a);
    }

    /// Dodge, parry, special and super: the buttons that work almost anywhere.
    pub(crate) fn common_cancels(&mut self, a: &mut Actor, inp: Input, kit: &Kit) -> bool {
        let b = &kit.def.binds;
        let (dx, dz) = inp.axis();
        if a.buf[B_SUPER] > 0 && a.meter >= 100.0 && !b.superm.is_empty() {
            a.buf = [0; 5];
            if dx != 0.0 {
                a.face = dx;
            }
            return self.start(a, &b.superm);
        }
        if a.buf[B_SPECIAL] > 0 {
            a.buf[B_SPECIAL] = 0;
            let n = if dx != 0.0 && !b.special_dir.is_empty() {
                a.face = dx;
                &b.special_dir
            } else {
                &b.special
            };
            return self.start(a, n);
        }
        if a.buf[B_DODGE] > 0 {
            a.buf[B_DODGE] = 0;
            a.perfect = false;
            if dx == 0.0 && dz == 0.0 {
                self.go(a, St::Parry, "parry");
                self.sfx("whoosh_s", a.x);
                a.vx = 0.0;
                a.vz = 0.0;
            } else {
                if dx != 0.0 {
                    a.face = dx;
                }
                let long = dx != 0.0;
                self.go(a, St::Dodge, if long { "dodge" } else { "sidestep" });
                a.vx = dx * 4.3;
                a.vz = dz * if long { 1.6 } else { 3.0 };
                a.inv = self.data.tuning.dodge_invuln;
                self.sfx("dodge", a.x);
                self.events.push(Ev::Dust { x: a.x, z: a.z, big: false });
            }
            return true;
        }
        false
    }

    pub(crate) fn hero_air(&mut self, a: &mut Actor, inp: Input, kit: &Kit) {
        let b = &kit.def.binds;
        if a.buf[B_HIT] > 0 && a.air_hits < 2 {
            a.buf[B_HIT] = 0;
            a.air_hits += 1;
            let (dx, dz) = inp.axis();
            if dx != 0.0 {
                a.face = dx;
            }
            let n = if dz > 0.0 && !b.air_down.is_empty() {
                &b.air_down
            } else if a.vx.abs() < 0.9 && !b.air_neutral.is_empty() {
                &b.air_neutral
            } else {
                &b.air
            };
            self.start(a, n);
        } else if a.buf[B_SPECIAL] > 0 && !b.special_air.is_empty() {
            a.buf[B_SPECIAL] = 0;
            self.start(a, &b.special_air);
        }
    }

    /// Picks the next link of the ground chain.
    pub(crate) fn next_strike(&mut self, a: &mut Actor, inp: Input, kit: &Kit) {
        let b = &kit.def.binds;
        let (dx, dz) = inp.axis();
        if let Some(h) = &a.item {
            let stabs = self.data.items.get(h.item).is_some_and(|i| i.style == "stab");
            let n = if dz < 0.0 && !b.toss.is_empty() {
                &b.toss
            } else if stabs && !b.stab.is_empty() {
                &b.stab
            } else {
                &b.swing
            };
            self.start(a, n);
            return;
        }
        // Someone right behind gets the back attack.
        if dx == 0.0 && a.chain == 0 && !b.back.is_empty() {
            let near = |s: f32| self.foes().any(|f| f.hittable() && (f.x - a.x) * s * a.face > 0.0 && (f.x - a.x).abs() < 46.0 && (f.z - a.z).abs() < 13.0 && f.grounded());
            if near(-1.0) && !near(1.0) {
                self.start(a, &b.back);
                return;
            }
        }
        let i = if a.chain_t > 0 { a.chain.min(b.chain.len().saturating_sub(1)) } else { 0 };
        let last = i + 1 >= b.chain.len();
        let n = if last && dz != 0.0 && !b.finish_lift.is_empty() {
            &b.finish_lift
        } else if last && dx != 0.0 && !b.finish_push.is_empty() {
            &b.finish_push
        } else {
            match b.chain.get(i) {
                Some(n) => n,
                None => return,
            }
        };
        if self.start(a, n) {
            a.chain = i;
        }
    }

    /// Lets go of a line, and has it home at once.
    pub(crate) fn recall(&mut self, a: &Actor) {
        for t in &mut self.things {
            t.gone |= t.team == a.team && t.owner == a.id && self.data.items.get(t.item).is_some_and(|d| d.reels);
        }
    }

    /// The cast is over and the line is still out: they stand and haul. A
    /// dodge, a special or a jump lets go of it.
    pub(crate) fn tend(&mut self, a: &mut Actor, inp: Input, kit: &Kit) {
        a.vx *= 0.7;
        a.vz *= 0.7;
        a.ct += 1.0;
        let line = self.things.iter().find(|t| t.owner == a.id && t.team == a.team && !t.gone && self.data.items.get(&t.item).is_some_and(|d| d.reels));
        let Some(home) = line.map(|t| t.hook == BACK && t.load == 0) else {
            self.idle(a);
            return self.hero_ground(a, inp, kit);
        };
        if a.t > 220 || a.buf[B_JUMP] > 0 {
            self.recall(a);
        } else if home && a.buf[B_HIT] > 0 {
            // It is only the rope now, and somebody is in a hurry.
            self.idle(a);
            self.hero_ground(a, inp, kit);
        } else if a.ct > 3.0 {
            self.common_cancels(a, inp, kit);
        }
    }

    /// Down the line, feet first. The clip waits, one tick short of the blow,
    /// until there is somebody to land it on.
    pub(crate) fn ride(&mut self, a: &mut Actor, n: usize, kit: &Kit) {
        let mv = &kit.moves[a.mv];
        let at = mv.hits.first().map_or(0, |h| h.at) as f32;
        a.ct = (a.ct + mv.speed.max(0.2)).min(at - 1.0);
        let Some(k) = self.find(self.things[n].hook).filter(|k| self.actors[*k].alive() && a.t < 60) else {
            self.things[n].gone = true;
            return;
        };
        let foot = mv.hits.first().and_then(|h| self.knuckle_at(a, h, at)).map_or(40.0, |p| (p[0] - a.x) * a.face);
        let v = &self.actors[k];
        a.face = if v.x >= a.x { 1.0 } else { -1.0 };
        let left = (v.x - a.x) * a.face - v.bulwark(a.face) - foot - 4.0;
        // Off the ground with a jerk, then as fast as he can be reached.
        let fast = (a.t as f32 * 2.6).min(self.data.items[&self.things[n].item].home);
        (a.vx, a.vy) = (0.0, 0.0);
        a.x += a.face * clamp(left, 0.0, fast);
        a.vz = clamp((v.z + 1.0 - a.z) * 0.3, -4.0, 4.0);
        a.y += (20.0 - a.y) * 0.22;
        a.inv = 2;
        if a.t % 5 == 0 {
            self.events.push(Ev::Dust { x: a.x - a.face * 20.0, z: a.z, big: false });
        }
        if left <= fast {
            a.ct = at - 0.01;
            a.vz = 0.0;
            a.vy = 0.6;
        }
    }

    pub(crate) fn attacking(&mut self, a: &mut Actor, inp: Input, kit: &Kit) {
        let mv = &kit.moves[a.mv];
        if a.team == 0 && mv.shot.is_some() && kit.clip_ix.get("haul") == Some(&a.clip) {
            return self.tend(a, inp, kit);
        }
        if let Some(n) = self.things.iter().position(|t| t.pull && t.owner == a.id && !t.gone) {
            if a.ct < mv.hits.first().map_or(0, |h| h.at) as f32 - 0.5 {
                return self.ride(a, n, kit);
            }
        }
        let sp = if mv.speed > 0.0 { mv.speed } else { 1.0 } * if a.team == 0 { self.data.tuning.tempo } else { self.data.tuning.enemy_tempo };
        // The wind-up holds the first pose: that is the player's warning.
        // It goes to the deepest one in the clip, and there it waits.
        let cocked = kit.cocked[a.mv];
        let windup = mv.windup + if mv.windup > 0 { (cocked / sp) as u32 } else { 0 };
        let (t0, t1) = if a.t <= windup {
            let u = (a.t as f32 / (windup as f32 * 0.6).clamp(3.0, 12.0)).min(1.0);
            (0.0, 0.5 + cocked * (1.0 - (1.0 - u) * (1.0 - u)))
        } else {
            (if a.t == windup + 1 { 0.0 } else { a.ct }, a.ct + sp)
        };
        a.ct = t1;
        let clip = &kit.clips[a.clip];
        let now = Stretch { from: t0, to: t1, first: a.t == 1 };
        if a.t <= windup {
            return self.wind_up(a, mv, kit, windup);
        }
        a.brace = 0.0;
        for (n, c) in mv.cues.iter().enumerate().filter(|(_, c)| now.meets(c.at)) {
            self.on_cue(a, n, c);
        }
        let ct = a.ct as u32;
        let gliding = self.glide(a, mv, now);
        let airborne = a.y > 0.0;
        let gliding = self.close_in(a, mv, sp, gliding);
        if !gliding && !airborne {
            a.vx *= 0.72;
            a.vz *= 0.7;
        }
        if airborne && self.soar(a, mv) {
            return;
        }
        if let Some(s) = mv.shot.as_ref().filter(|s| now.meets(s.at)) {
            self.shoot(a, s, kit);
        }
        if let Some(th) = &mv.throw {
            self.carry_throw(a, th, t0, t1);
        } else if let Some(i) = self.find(a.victim).filter(|i| self.actors[*i].st == St::Held && self.actors[*i].by == a.id && self.actors[*i].stop == 0) {
            self.lend(i, |w, v| w.pin(a, v));
        }
        let end = ct >= clip.total;
        if a.team == 0 && mv.throw.is_none() && self.cancels(a, inp, kit, ct, airborne) {
            return;
        }
        if end && a.team == 0 && a.y <= 0.0 && mv.shot.is_some() && self.things.iter().any(|t| t.owner == a.id && t.team == 0 && !t.gone && self.data.items.get(&t.item).is_some_and(|d| d.reels)) {
            a.t = 1;
            return self.set_clip(a, "haul");
        }
        if end {
            self.recover(a, mv, kit);
        }
    }

    /// Before the blow: the first pose, held, and that is all the warning there is.
    fn wind_up(&mut self, a: &mut Actor, mv: &Move, kit: &Kit, windup: u32) {
        a.vx *= 0.7;
        a.vz *= 0.7;
        a.brace = a.t as f32 / windup as f32;
        if a.mind.rush > 0.0 {
            // At a run under the warning, but not after anybody: the last
            // of it is in a straight line, and whoever steps aside is safe.
            let left = (windup + 1 - a.t).max(1) as f32;
            let v = (a.mind.rush / left).min(9.5);
            a.mind.rush -= v;
            a.vx = a.face * v;
            if let Some(o) = self.find(a.mind.target).map(|i| &self.actors[i]).filter(|_| left > 6.0) {
                a.vz = clamp((o.z - a.z) / (left - 5.0), -3.6, 3.6);
            }
        }
        if a.t == 4 && a.team == 1 && !mv.tell {
            // A spark on the fist that is coming.
            let [x, y] = mv.hits.first().and_then(|h| self.knuckle_at(a, h, kit.cocked[a.mv])).unwrap_or([a.x, a.y + kit.tall * 0.8]);
            // Above the head: the fist is behind somebody as often as not.
            self.events.push(Ev::Warn { x: x * 0.4 + a.x * 0.6, y: y.max(a.y + kit.tall + 6.0), z: a.z });
        }
    }

    /// Everything a move does besides hitting, at its tick.
    fn on_cue(&mut self, a: &mut Actor, n: usize, c: &Cue) {
        self.sfx(c.sfx, a.x);
        if !c.say.is_empty() {
            self.events.push(Ev::Say { by: a.id, n, text: c.say.clone(), loud: if c.loud > 0.0 { c.loud } else { 1.0 } });
        }
        if let Some(s) = c.shot {
            self.events.push(Ev::Shot(a.id, s));
        }
        if c.turn {
            a.face = -a.face;
        }
        if !c.raise.is_empty() {
            self.raise_by(&c.raise, a.id);
        }
        if !c.wield.is_empty() {
            // Whatever hung from the old one does not come along.
            let old = if a.wield.is_empty() { &self.kits[a.kit].def.wields } else { &a.wield };
            if let Some(h) = self.data.items.get(old).and_then(|d| d.hangs.as_ref()) {
                self.events.push(Ev::Break { x: a.x + c.burn[0] * a.face, y: 14.0, z: a.z + 2.0, item: (&h.item).into() });
            }
            a.wield = c.wield;
        }
        if c.burn[2] > 0.0 {
            let x = a.x + c.burn[0] * a.face;
            self.fires.push(Fire { x, z: a.z, r: c.burn[1], ttl: c.burn[2] as u32, team: a.team });
            self.events.push(Ev::Burst { x, y: 8.0, z: a.z, r: c.burn[1] });
        }
        if c.hold > 0 {
            self.hush = self.hush.max(c.hold);
            self.super_by = a.id;
        }
        match c.fx.as_str() {
            "" => {}
            "dust" => self.events.push(Ev::Dust { x: a.x, z: a.z, big: true }),
            "quake" => {
                self.events.push(Ev::Ring { x: a.x + a.face * 34.0, y: 0.0, z: a.z, r: 90.0 });
                self.events.push(Ev::Shake(7.0));
            }
            "burst" => self.events.push(Ev::Burst { x: a.x, y: 60.0, z: a.z, r: 60.0 }),
            _ => {}
        }
    }

    /// The steps that are part of the move. Whether it is taking one just now.
    fn glide(&mut self, a: &mut Actor, mv: &Move, now: Stretch) -> bool {
        let ct = a.ct as u32;
        let mut gliding = false;
        for g in &mv.glide {
            if ct >= g.at && ct < g.to {
                gliding = true;
                a.vx = g.vx * a.face;
                if g.vy != 0.0 && now.meets(g.at.max(1)) {
                    a.vy = g.vy;
                    a.y = a.y.max(0.1);
                }
                if g.home > 0.0 {
                    let tz = if a.team == 0 { self.near_foe(a, 180.0).map(|i| self.actors[i].z) } else { self.find(a.mind.target).map(|i| self.actors[i].z) };
                    if let Some(z) = tz {
                        a.vz = clamp((z - a.z) * 0.12, -g.home, g.home);
                    }
                }
            }
        }
        gliding
    }

    /// The steps that are not: a blow goes to meet whoever it is meant for, as
    /// far as one would forgive it. Whether it is on its way just now.
    fn close_in(&mut self, a: &mut Actor, mv: &Move, sp: f32, mut gliding: bool) -> bool {
        let (ct, airborne) = (a.ct as u32, a.y > 0.0);
        if !airborne && mv.throw.is_none() && mv.cost_meter == 0.0 {
            // Whoever has been sent back by the last blow is followed by the next:
            // a chain that has begun does not fall short of them.
            let l = &self.data.tuning.lunge;
            let [far, fast] = if a.team == 0 && a.chain > 0 { l.chain } else if a.team == 0 { l.hero } else { l.foe };
            if a.linked && mv.hits.len() == 1 && matches!(mv.hits[0].joint, Joint::Item | Joint::Butt) {
                a.vx *= 0.35;
            } else if let Some(h) = mv.hits.first().filter(|h| !matches!(h.joint, Joint::Around | Joint::Item | Joint::Butt)) {
                if a.linked && mv.hits.len() == 1 {
                    // The blow has landed: the weight stops here and goes on in him.
                    a.vx *= 0.35;
                } else if let Some(d) = self.ahead(a, 140.0) {
                    let want = self.knuckle_at(a, h, h.at as f32 + 1.0).map(|t| (t[0] - a.x) * a.face).unwrap_or(d) + 6.0;
                    let ticks = ((h.at as f32 - a.ct) / sp).max(1.0);
                    if ct <= h.at && d > want && d - want < far {
                        a.vx = a.face * (a.vx * a.face).max(((d - want) / ticks).min(fast));
                        gliding = true;
                    } else if d < want * 0.8 {
                        a.vx *= 0.25;
                    }
                }
            }
        }
        // A long weapon keeps its distance, but not a distance it cannot cover.
        if !airborne && a.team == 0 && mv.throw.is_none() && mv.cost_meter == 0.0 && !gliding && !a.linked {
            if let Some(h) = mv.hits.first().filter(|h| matches!(h.joint, Joint::Item | Joint::Butt) && ct <= h.at) {
                if let Some(d) = self.ahead(a, 200.0) {
                    let want = self.knuckle_at(a, h, h.at as f32 + 1.0).map_or(d, |t| (t[0] - a.x) * a.face) + h.r * 0.5;
                    if d > want && d - want < 56.0 {
                        a.vx = a.face * ((d - want) / ((h.at as f32 - a.ct) / sp).max(1.0)).min(7.0);
                        gliding = true;
                    }
                }
            }
        }
        // A blow for all round needs them in the round: a step towards the
        // nearest, if there is one within a step.
        if !airborne && a.team == 0 && mv.throw.is_none() && mv.cost_meter == 0.0 && !gliding && !a.linked {
            if let Some(h) = mv.hits.first().filter(|h| matches!(h.joint, Joint::Around) && ct <= h.to) {
                if let Some(d) = self.ahead(a, h.r + 64.0).filter(|d| *d > h.r * 0.75) {
                    a.vx = a.face * ((d - h.r * 0.75) / ((h.to as f32 - a.ct) * 0.7 / sp).max(1.0)).min(6.0);
                    gliding = true;
                }
            }
        }
        // Off the ground they drift that way as well, but only so far.
        if airborne && a.team == 0 && !gliding && !a.linked && mv.cost_meter == 0.0 {
            if let Some(h) = mv.hits.first().filter(|h| ct <= h.to) {
                if let Some(d) = self.ahead(a, 130.0) {
                    let want = if matches!(h.joint, Joint::Around) { h.r * 0.7 } else { self.knuckle(a, h).map_or(d, |t| ((t[0] - a.x) * a.face).max(12.0)) };
                    let need = clamp((d - want) * 0.16, 0.0, 3.4);
                    let now = a.vx * a.face;
                    if now < need {
                        a.vx = a.face * (now + (need - now).min(0.7));
                    }
                }
            }
        }
        gliding
    }

    /// The part of a move that is spent off the ground. Whether landing ended it.
    fn soar(&mut self, a: &mut Actor, mv: &Move) -> bool {
        // A hit in the air holds you up for a moment.
        let g = self.data.tuning.gravity * if a.linked && a.vy < 1.0 { 0.55 } else { 1.0 };
        let k = self.data.tuning.air_speed;
        a.vy -= g * k;
        a.y += a.vy * k;
        if a.y <= 0.0 && a.vy < 0.0 {
            a.y = 0.0;
            a.vy = 0.0;
            self.sfx("land", a.x);
            self.events.push(Ev::Dust { x: a.x, z: a.z, big: false });
            if mv.air {
                self.go(a, St::Land, "land");
                return true;
            }
            if mv.land > 0 {
                // Feet down: whoever was holding their breath lets it go.
                a.ct = a.ct.max(mv.land as f32);
                self.hush = 0;
            }
        } else if mv.land > 0 {
            a.ct = a.ct.min(mv.land as f32 - 0.5);
        }
        false
    }

    /// What a hero may do before the move is over: the next of the chain once
    /// it has landed, a jump, or one of the buttons that nearly always work.
    fn cancels(&mut self, a: &mut Actor, inp: Input, kit: &Kit, ct: u32, airborne: bool) -> bool {
        let mv = &kit.moves[a.mv];
        let last_hit = mv.hits.iter().map(|h| h.to).max().unwrap_or(0);
        let can = if mv.cancel > 0 { mv.cancel } else { last_hit + 2 };
        if a.linked && ct >= can {
            let chain = &kit.def.binds.chain;
            let is_chain = a.item.is_none() && chain.get(a.chain).is_some_and(|n| kit.move_ix.get(n) == Some(&a.mv));
            if a.buf[B_HIT] > 0 && is_chain && a.chain + 1 < chain.len() && !airborne {
                a.buf[B_HIT] = 0;
                a.chain += 1;
                a.chain_t = 2;
                let (dx, _) = inp.axis();
                if dx != 0.0 {
                    a.face = dx;
                }
                self.next_strike(a, inp, kit);
                return true;
            }
            if a.buf[B_HIT] > 0 && a.item.is_some() && !airborne {
                a.buf[B_HIT] = 0;
                self.next_strike(a, inp, kit);
                return true;
            }
            if a.buf[B_HIT] > 0 && airborne && a.air_hits < 3 {
                a.air_hits = a.air_hits.min(1);
                self.hero_air(a, inp, kit);
                if a.t == 0 {
                    return true;
                }
            }
            if a.buf[B_JUMP] > 0 && !airborne {
                // Jump-cancel out of anything that landed: launchers want following.
                a.buf[B_JUMP] = 0;
                let (dx, _) = inp.axis();
                a.vx = dx * kit.def.stats.walk * 1.3 * self.data.tuning.pace;
                self.go(a, St::Squat, "land");
                return true;
            }
        }
        let special = mv.cost_hp > 0.0 || mv.cost_meter > 0.0;
        if !airborne && !special && ((a.linked && ct > mv.hits.first().map(|h| h.at).unwrap_or(0) + 1) || (last_hit > 0 && ct > last_hit + 3)) && self.common_cancels(a, inp, kit) {
            return true;
        }
        false
    }

    /// The move is over, and what comes of it.
    fn recover(&mut self, a: &mut Actor, mv: &Move, kit: &Kit) {
        if a.linked && a.team == 0 && kit.def.binds.chain.get(a.chain).is_some_and(|n| kit.move_ix.get(n) == Some(&a.mv)) && a.chain + 1 < kit.def.binds.chain.len() {
            a.chain += 1;
            a.chain_t = self.data.tuning.chain_window;
        } else {
            a.chain = 0;
        }
        if a.y > 0.0 {
            self.go(a, St::Air, "jump_down");
        } else if self.find(a.victim).is_some_and(|i| self.actors[i].st == St::Held && self.actors[i].by == a.id && self.actors[i].alive()) {
            self.go(a, St::Hold, "clinch");
        } else if mv.spent > 0 && !a.linked {
            // All of that for nothing: now it is somebody else's turn.
            self.go(a, St::Stun, "stun");
            a.touch = mv.spent;
            a.vx = 0.0;
            self.events.push(Ev::Dust { x: a.x, z: a.z, big: false });
        } else {
            self.idle(a);
        }
    }
}
