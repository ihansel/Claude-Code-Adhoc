//! What a body does by itself: the state each fighter is in, tick by tick, and flight, walls and landings.

use super::*;

impl World {
    pub fn set_clip(&self, a: &mut Actor, name: &str) {
        let c = self.kits[a.kit].clip(name);
        if a.clip != c {
            a.clip = c;
            a.ct = 0.0;
        }
    }
    pub(crate) fn go(&self, a: &mut Actor, st: St, clip: &str) {
        a.st = st;
        a.t = 0;
        a.clip = self.kits[a.kit].clip(clip);
        a.ct = 0.0;
        a.brake = 0.0;
    }
    pub(crate) fn idle(&self, a: &mut Actor) {
        self.go(a, St::Idle, if a.team == 0 || a.mind.age < 1_000_000 { "idle" } else { "relax" });
        a.jug = 0;
        a.bowl = false;
    }

    pub fn start(&mut self, a: &mut Actor, name: &str) -> bool {
        a.mind.rush = 0.0;
        let Some(&m) = self.kits[a.kit].move_ix.get(name) else { return false };
        let mv = self.kits[a.kit].moves[m].clone();
        if mv.cost_meter > 0.0 && a.meter < mv.cost_meter {
            return false;
        }
        a.meter -= mv.cost_meter;
        if a.team == 0 {
            // Whatever they do next, they do it with the thing back in hand.
            self.recall(a);
        }
        if mv.cost_hp > 0.0 {
            // Specials are paid for in green health, never the last point.
            let c = mv.cost_hp.min(a.hp - 1.0).max(0.0);
            a.hp -= c;
            a.green += c;
        }
        a.st = St::Attack;
        a.t = 0;
        a.ct = 0.0;
        a.mv = m;
        a.clip = self.kits[a.kit].clip(&mv.clip);
        a.done.clear();
        a.safe = mv.invuln.is_some_and(|w| w[0] == 0);
        a.brake = 0.0;
        a.brace = 0.0;
        a.linked = false;
        self.sfx(&mv.sfx, a.x);
        // Whoever puts their back into it lets everybody know.
        if mv.cost_meter >= 100.0 {
            self.events.push(Ev::Cry(a.id, "cry_roar"));
        } else if mv.tell || mv.hits.iter().any(|h| h.heavy || h.react == React::Launch && h.dmg >= 8.0) {
            self.events.push(Ev::Cry(a.id, "cry_hup"));
        }
        a.charge = if a.charge >= 1000 { 0 } else { a.charge };
        if !mv.air && a.grounded() {
            a.vx *= 0.3;
            a.vz = 0.0;
        }
        if mv.tell {
            a.tell = mv.windup.max(16);
            self.events.push(Ev::Tell(a.id));
        }
        if mv.cost_meter >= 100.0 {
            self.hush = 27;
            self.super_by = a.id;
            self.events.push(Ev::Super(a.id));
        }
        true
    }

    pub(crate) fn step_actor(&mut self, a: &mut Actor, inp: Input) {
        if a.gone || a.id == 0 {
            return;
        }
        a.flash = a.flash.saturating_sub(1);
        a.fried = a.fried.saturating_sub(1);
        a.tell = a.tell.saturating_sub(1);
        if a.stop > 0 {
            a.stop -= 1;
            return;
        }
        a.jolt *= 0.7;
        a.inv = a.inv.saturating_sub(1);
        if a.team == 0 && a.st != St::Stun {
            // A hero's shield is as good as new after eight seconds of peace; a foe's is not.
            let full = self.kits[a.kit].def.stats.guard;
            a.guard = (a.guard + full / 480.0).min(full);
        }
        a.chain_t = a.chain_t.saturating_sub(1);
        if a.combo_t > 0 {
            // With nobody left to hit, the count has been read soon enough.
            if self.run.phase != crate::stage::Phase::Fight && !self.run.def.encounters.is_empty() && !self.calm {
                a.combo_t = a.combo_t.min(45);
            }
            a.combo_t -= 1;
            if a.combo_t == 0 {
                self.bank_combo(a);
            }
        }
        a.t += 1;
        let kits = self.kits.clone();
        let kit = &kits[a.kit];
        let clip = &kit.clips[a.clip];
        let g = self.data.tuning.gravity;
        if a.team == 1 && a.hp <= 0.0 && a.y <= 0.0 && matches!(a.st, St::Idle | St::Walk | St::Run | St::Land | St::Attack | St::GetUp | St::Stun) {
            // Something that was not a blow finished them. They go down all the same.
            a.hp = 0.1;
            let (by, dir) = (a.by, -a.face);
            self.wound(a, &Hit { react: React::Launch, push: 3.2, stop: 6, fx: "hit".into(), sfx: "hit_heavy".into(), ..Hit::default() }, 1.0, dir, by, 0, (a.x, 60.0, a.z));
            return;
        }
        match a.st {
            St::Idle | St::Walk | St::Run => {
                a.ct += 1.0;
                if a.team == 0 {
                    self.hero_ground(a, inp, kit);
                } else {
                    self.think(a, kit);
                }
            }
            St::Squat => {
                if a.t >= 3 {
                    a.vy = kit.def.stats.jump;
                    self.go(a, St::Air, "jump_up");
                    a.air_hits = 0;
                    self.sfx("jump", a.x);
                    self.events.push(Ev::Dust { x: a.x, z: a.z, big: false });
                }
            }
            St::Air => {
                a.ct += 1.0;
                if a.vy < 0.5 {
                    self.set_clip(a, "jump_down");
                }
                if a.team == 0 {
                    let (dx, dz) = inp.axis();
                    let top = kit.def.stats.run * 1.05 * self.data.tuning.pace;
                    a.vx = clamp(a.vx + dx * 0.17, -top, top);
                    a.vz = dz * kit.def.stats.depth * 0.7 * self.data.tuning.pace;
                    self.hero_air(a, inp, kit);
                }
                self.fall(a, g);
            }
            St::Land => {
                a.vx *= 0.6;
                if a.t >= 6 {
                    self.idle(a);
                }
            }
            St::Attack => {
                self.attacking(a, inp, kit);
                a.safe = a.st == St::Attack && kit.moves[a.mv].invuln.is_some_and(|w| (a.ct as u32) >= w[0] && (a.ct as u32) <= w[1]);
            }
            St::Hold => self.holding(a, inp, kit),
            St::Held => {
                a.ct += 1.0;
                if self.find(a.by).map(|i| self.actors[i].st).is_none_or(|s| !matches!(s, St::Hold | St::Attack)) {
                    self.idle(a);
                }
            }
            St::Thrown => {
                // Nobody has hold of anybody from inside a tin.
                if a.t > 150 || self.find(a.by).is_some_and(|i| self.actors[i].st == St::Tinned) {
                    a.st = St::Fly;
                }
            }
            St::Hit => {
                a.ct += 1.0;
                a.vx *= 0.84;
                a.vz *= 0.8;
                if a.t >= a.touch {
                    self.idle(a);
                    a.mind.cool = a.mind.cool.max(12);
                }
            }
            St::Stun => {
                a.ct += 1.0;
                a.vx *= 0.84;
                if a.t >= a.touch {
                    self.idle(a);
                }
            }
            St::Fly => {
                if a.lost && a.t < NOTICE {
                    // For a moment nothing happens. Then they look down.
                    a.vx *= 0.80;
                    a.vz = 0.0;
                    a.y = 3.0 * (a.t as f32 * 0.5).sin();
                    a.ct += 1.6;
                    return self.drift(a);
                }
                if a.lost && a.t == NOTICE {
                    self.go(a, St::Fly, "fly");
                    a.t = NOTICE + 1;
                    a.vy = 0.0;
                    a.spin_v = -0.13 * a.face;
                    self.sfx("fall", a.x);
                }
                a.spin += a.spin_v;
                let heavy = 1.0 + a.jug as f32 * self.data.tuning.juggle_weight;
                let k = self.data.tuning.air_speed;
                a.vy -= g * heavy * (0.85 + 0.15 * kit.def.stats.weight) * k;
                a.y += a.vy * k;
                if a.vx * a.cruise > a.cruise * a.cruise {
                    a.vx += (a.cruise - a.vx) * 0.15;
                }
                if a.lost {
                    a.vx *= 0.97;
                    if a.y < -SEA {
                        self.sfx("plip", a.x);
                        self.events.push(Ev::Sunk { x: a.x, z: a.z });
                        a.st = St::Dead;
                        a.gone = true;
                    }
                    return self.drift(a);
                }
                self.walls(a);
                if a.y <= 0.0 && a.vy < 0.0 && a.team == 1 && !a.boss && self.run.beyond(a.x) {
                    self.over_the_edge(a);
                    return;
                }
                // A tumbling body turns about its middle, so it lands lower.
                let floor = if a.bounced { 0.0 } else { -kit.tall * 0.36 };
                if a.y <= floor && a.vy < 0.0 {
                    self.crash(a, inp);
                }
            }
            St::Down => {
                a.vx *= 0.8;
                a.ct += 1.0;
                let dead = a.hp <= 0.0;
                if dead && self.bow_out(a) {
                    return;
                }
                if dead && a.boss && a.t == 16 {
                    self.send_for(a);
                }
                if dead && a.boss && a.t > 40 && self.run.works.errand.is_none() {
                    self.release(a, a.t - 41);
                }
                if let Some(e) = self.run.works.errand.filter(|e| dead && e.who == a.id) {
                    // Somebody is coming for them.
                    let z = self.run.def.hazards[e.n].z;
                    a.z += clamp(z - a.z, -1.4, 1.4);
                    a.t = a.t.min(40);
                } else if dead {
                    // The street is for whoever is still in it.
                    let (lies, goes) = if a.team == 0 || a.boss { (46, 30) } else { (26, 18) };
                    if a.t > lies {
                        a.fade = (a.t - lies) as f32 / goes as f32;
                        if a.t > lies + goes {
                            a.st = St::Dead;
                            a.t = 0;
                            a.gone = a.team == 1;
                        }
                    }
                } else if a.t > if a.team == 0 { self.data.tuning.floored } else if self.actors.iter().any(|o| o.id != 0 && o.id != a.id && o.team == 1 && o.alive() && !matches!(o.st, St::Down | St::Fly | St::Thrown)) { 30 } else {
                    // Nobody else is on their feet: no time to lie about.
                    12 + a.id % 3 * 8
                } {
                    self.go(a, St::GetUp, "getup");
                }
            }
            St::Reel => {
                a.vx *= 0.86;
                a.ct += 1.0;
                let (_, knees, flat) = ENDS[a.end as usize];
                let glass = a.end == GLASS;
                if a.t == knees && knees > 0 {
                    self.sfx("thud_s", a.x);
                    self.events.push(Ev::Dust { x: a.x, z: a.z, big: false });
                }
                if a.t == flat {
                    if glass {
                        self.sfx("slam", a.x);
                        self.sfx("hit_heavy", a.x);
                        self.events.push(Ev::Shake(11.0));
                        self.events.push(Ev::Splat(self.cam + 320.0 + a.face * 165.0));
                    } else {
                        self.sfx("thud", a.x);
                        self.events.push(Ev::Dust { x: a.x - a.face * if a.end == 0 { -40.0 } else { 40.0 }, z: a.z, big: true });
                        self.events.push(Ev::Shake(2.5));
                    }
                    self.fell(a);
                }
                let left = flat + if glass { 20 } else { 34 };
                if a.t > left {
                    a.fade = if glass { 0.0 } else { (a.t - left) as f32 / 26.0 };
                    if a.t > left + 26 || glass {
                        a.st = St::Dead;
                        a.t = 0;
                        a.gone = true;
                    }
                }
            }
            St::GetUp => {
                a.ct += if a.team == 0 { self.data.tuning.rise.max(0.2) } else { 1.0 };
                if a.ct as u32 >= clip.total {
                    a.inv = if a.team == 0 { 62 } else if a.boss { 24 } else { 8 };
                    self.idle(a);
                    if a.team == 0 {
                        // Room to begin again in: whoever stood over them is sent
                        // back a step, and has to think about it.
                        self.swung = self.swung.max(self.tick);
                        self.events.push(Ev::Ring { x: a.x, y: 0.0, z: a.z, r: 70.0 });
                        for o in self.actors.iter_mut().filter(|o| o.id != 0 && o.team == 1 && !o.boss && o.grounded() && o.free() && (o.x - a.x).abs() < 96.0 && (o.z - a.z).abs() < 60.0) {
                            let out = if o.x >= a.x { 1.0 } else { -1.0 };
                            o.vx = out * (110.0 - (o.x - a.x).abs()) * 0.11;
                        }
                    }
                    if a.boss {
                        // Up again, and it is personal.
                        (a.mind.cool, a.mind.think) = (0, 0);
                    }
                }
            }
            St::Dodge => {
                a.ct += 1.0;
                let k = if a.t < 14 { 1.0 } else { 0.86 };
                a.vx *= k;
                a.vz *= k;
                if a.t == 18 {
                    self.events.push(Ev::Dust { x: a.x, z: a.z, big: false });
                }
                if a.t > if a.perfect { 8 } else { 15 } && a.buf[B_HIT] > 0 && !kit.def.binds.dash.is_empty() {
                    a.buf[B_HIT] = 0;
                    if a.perfect {
                        // Behind whoever missed, and they do not know it yet.
                        if let Some(f) = self.actors.iter().filter(|f| f.id != 0 && f.team != a.team && f.alive() && (f.x - a.x).abs() < 170.0 && (f.z - a.z).abs() < 60.0).min_by_key(|f| (f.st != St::Attack, (f.x - a.x).abs() as i32)) {
                            a.face = if f.x >= a.x { 1.0 } else { -1.0 };
                            a.z += clamp(f.z - a.z, -14.0, 14.0);
                        }
                    }
                    self.start(a, &kit.def.binds.dash);
                } else if a.ct as u32 >= clip.total {
                    self.idle(a);
                }
            }
            St::Parry => {
                a.ct += 1.0;
                a.vx *= 0.7;
                if a.perfect && (a.buf[B_HIT] > 0 || a.buf[B_SPECIAL] > 0) {
                    a.perfect = false;
                    self.idle(a);
                } else if a.ct as u32 >= clip.total {
                    self.idle(a);
                }
            }
            St::Pickup => {
                a.ct += 1.0;
                a.vx = 0.0;
                if a.ct as u32 >= clip.total {
                    self.idle(a);
                }
            }
            St::Enter => self.entering(a, kit),
            St::Tinned => self.tinned(a),
            St::Dead => {
                if a.team == 0 && !a.gone && a.t > 50 && a.lives > 0 {
                    self.respawn(a);
                }
            }
            St::Pose => a.ct += 1.0,
        }
        if !matches!(a.st, St::Fly | St::Air | St::Thrown | St::Attack | St::Enter | St::Tinned) && a.y > 0.0 && a.st != St::Held {
            a.y = (a.y - 5.0).max(0.0);
        }
        if a.st != St::Thrown && a.st != St::Held {
            a.x += a.vx;
            a.z += a.vz;
            self.keep_in(a);
        }
        if a.st == St::Idle {
            a.vx *= 0.5;
            a.vz *= 0.5;
        }
    }

    /// Nothing under them. It counts as beaten, and it counts for more.
    pub(crate) fn over_the_edge(&mut self, a: &mut Actor) {
        a.lost = true;
        a.inv = 9999;
        a.item = None;
        a.y = 0.0;
        a.vy = 0.0;
        a.spin = 0.0;
        a.spin_v = 0.0;
        a.face = if a.vx >= 0.0 { -1.0 } else { 1.0 };
        a.t = 0;
        a.ct = 0.0;
        a.clip = self.kits[a.kit].clip("stun");
        self.sfx("oops", a.x);
        self.events.push(Ev::Text { x: clamp(a.x, self.cam + 70.0, self.cam + VIEW_W - 70.0), y: 128.0, z: a.z, text: "OVERBOARD!".into(), kind: 2 });
        self.events.push(Ev::Overboard(a.id));
        self.fell(a);
        if let Some(k) = self.find(a.by).filter(|k| self.actors[*k].team == 0) {
            let h = &mut self.actors[k];
            h.score += 500;
            h.meter = (h.meter + 8.0).min(100.0);
        }
    }
    pub(crate) fn drift(&self, a: &mut Actor) {
        a.x += a.vx;
        a.z += a.vz;
    }

    pub(crate) fn fall(&mut self, a: &mut Actor, g: f32) {
        let k = self.data.tuning.air_speed;
        a.vy -= g * k;
        a.y += a.vy * k;
        if a.y <= 0.0 && a.vy < 0.0 {
            a.y = 0.0;
            a.vy = 0.0;
            self.go(a, St::Land, "land");
            self.sfx("land", a.x);
            self.events.push(Ev::Dust { x: a.x, z: a.z, big: false });
        }
    }

    /// Something heavy goes by, and whoever of the other side stands there is
    /// bowled over.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn mow(&mut self, x: f32, y: f32, z: f32, dir: f32, but: u32, by: u32, team: u8) {
        for k in 0..self.actors.len() {
            let v = &self.actors[k];
            if v.id == 0 || v.id == but || v.team == team || team == u8::MAX && (v.id == by || v.boss) || !v.hittable() || matches!(v.st, St::Down | St::Fly | St::Held | St::Enter) {
                continue;
            }
            if (v.x - x).abs() < 26.0 && (v.z - z).abs() < 20.0 && (v.y - y).abs() < 70.0 {
                let h = Hit { dmg: 18.0, react: React::Launch, lift: 4.4, push: 3.0, stop: 5, fx: "spark".into(), sfx: "hit_heavy".into(), ..Hit::default() };
                let mut v = std::mem::take(&mut self.actors[k]);
                let at = ((v.x + x) * 0.5, y + 40.0, v.z);
                self.wound(&mut v, &h, 9.0, dir, by, team, at);
                self.actors[k] = v;
            }
        }
    }

    // ---- flight and landing ---------------------------------------------------------

    pub(crate) fn walls(&mut self, a: &mut Actor) {
        let (lo, hi) = (self.cam - self.run.past[0] + 15.0, self.cam + VIEW_W + self.run.past[1] - 15.0);
        if (a.x + a.vx <= lo && a.vx < -2.4) || (a.x + a.vx >= hi && a.vx > 2.4) {
            a.vx = -a.vx * self.data.tuning.wall_bounce;
            a.vy = a.vy.max(3.3);
            a.jug += 1;
            // Back it comes, through whoever was standing there to watch.
            a.bowl = a.team == 1 && !a.boss;
            self.lay(a, if a.spin_v < 0.0 { 1.0 } else { -1.0 }, 90.0);
            a.stop = 7;
            a.hp = if a.hp > 0.0 { (a.hp - 3.0).max(if a.team == 0 { 1.0 } else { 0.0 }) } else { a.hp };
            self.sfx("wall", a.x);
            self.events.push(Ev::Shake(5.0));
            self.events.push(Ev::Hit { x: a.x, y: a.y + 40.0, z: a.z, dir: -a.vx.signum(), fx: "wall".into(), power: 0.8, dmg: 0.0, team: 9 });
        }
    }

    pub(crate) fn crash(&mut self, a: &mut Actor, inp: Input) {
        let speed = -a.vy;
        let kit_weight = self.kits[a.kit].def.stats.weight;
        a.y = 0.0;
        if a.land_dmg > 0.0 {
            let d = a.land_dmg;
            a.land_dmg = 0.0;
            a.hp -= d;
            a.flash = 5;
            self.credit(a.by, d, true);
            self.events.push(Ev::Hit { x: a.x, y: 8.0, z: a.z, dir: 0.0, fx: "slam".into(), power: 1.0, dmg: d, team: a.team ^ 1 });
            self.sfx("slam", a.x);
            self.events.push(Ev::Shake(6.0));
            let hold = clamp(5.0 + d * 0.22, 6.0, 13.0) as u32;
            a.stop = hold;
            if let Some(i) = self.find(a.by).filter(|i| self.actors[*i].st == St::Attack) {
                self.actors[i].stop = hold;
            }
            if a.quake > 0.0 {
                let q = a.quake;
                a.quake = 0.0;
                self.quake(a.x, a.z, q, 9.0, a.by, a.team ^ 1, a.id);
            }
        }
        // Tap jump as you land to roll out of it.
        if a.team == 0 && a.buf[B_JUMP] > 0 && a.hp > 0.0 {
            a.buf[B_JUMP] = 0;
            let (dx, _) = inp.axis();
            self.go(a, St::Dodge, "dodge");
            a.vx = if dx != 0.0 { dx } else { -a.face } * 3.2;
            a.vy = 0.0;
            a.inv = 22;
            a.spin = 0.0;
            self.sfx("dodge", a.x);
            return;
        }
        self.events.push(Ev::Dust { x: a.x, z: a.z, big: speed > 4.0 });
        if speed > 2.6 {
            self.rock(a.x, speed * kit_weight);
        }
        if !a.bounced && speed > 2.6 {
            a.bounced = true;
            a.vy = (speed * 0.40).min(3.6);
            a.vx *= 0.55;
            a.clip = self.kits[a.kit].clip("bounce");
            a.ct = 0.0;
            a.spin = 0.0;
            a.spin_v = 0.0;
            self.sfx("thud", a.x);
            return;
        }
        self.sfx("thud_s", a.x);
        a.vy = 0.0;
        a.spin = 0.0;
        a.bowl = false;
        a.jug = 0;
        self.go(a, St::Down, "down");
        if a.hp <= 0.0 {
            self.fell(a);
        }
    }

    /// Called once when a body with no health left hits the floor.
    pub(crate) fn fell(&mut self, a: &mut Actor) {
        a.hp = 0.0;
        a.mind.slot = false;
        if let Some(h) = a.item.take() {
            self.drop_item(&h.item, h.uses, a.x, a.z);
        }
        if a.team == 1 {
            let s = self.kits[a.kit].def.stats.score;
            if let Some(i) = self.find(a.by).filter(|i| self.actors[*i].team == 0) {
                self.actors[i].score += s;
                self.actors[i].kos += 1;
            }
            self.events.push(Ev::Ko { boss: a.boss });
        } else {
            self.sfx("hero_down", a.x);
        }
    }

    /// A ring of force along the ground.
    pub fn quake(&mut self, x: f32, z: f32, r: f32, dmg: f32, by: u32, team: u8, skip: u32) {
        self.events.push(Ev::Ring { x, y: 0.0, z, r });
        self.events.push(Ev::Shake(7.0));
        self.sfx("quake", x);
        for i in 0..self.actors.len() {
            let v = &self.actors[i];
            if v.id == 0 || v.team == team || v.id == skip || !v.hittable() || v.y > 26.0 {
                continue;
            }
            let d = ((v.x - x).powi(2) + ((v.z - z) * 2.2).powi(2)).sqrt();
            if d < r {
                let h = Hit { dmg, react: React::Launch, lift: 5.0, push: 2.2, stop: 5, fx: "spark".into(), sfx: "hit_heavy".into(), ..Hit::default() };
                let dir = if v.x >= x { 1.0 } else { -1.0 };
                let mut v = std::mem::take(&mut self.actors[i]);
                let (hx, hz) = (v.x, v.z);
                self.wound(&mut v, &h, dmg, dir, by, team, (hx, 20.0, hz));
                self.actors[i] = v;
            }
        }
    }
}
