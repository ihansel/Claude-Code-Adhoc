//! Hands on somebody: clinch, hold, pummel, carry and throw.

use super::*;

impl World {
    /// How far off the nearest enemy in front stands, if there is one to hit.
    pub(crate) fn ahead(&self, a: &Actor, r: f32) -> Option<f32> {
        let z = self.data.tuning.depth_range;
        self.actors.iter().filter(|f| f.id != 0 && f.team != a.team && f.alive() && f.y < 90.0 && f.inv == 0 && f.st != St::Down && (f.z - a.z).abs() < z).map(|f| (f.x - a.x) * a.face - f.bulwark(a.face)).filter(|d| *d > 0.0 && *d < r).min_by(f32::total_cmp)
    }
    pub(crate) fn near_foe(&self, a: &Actor, r: f32) -> Option<usize> {
        let mut best = (r, None);
        for (i, f) in self.actors.iter().enumerate() {
            if f.id != 0 && f.team != a.team && f.alive() {
                let d = (f.x - a.x).abs() + (f.z - a.z).abs() * 1.5;
                if d < best.0 {
                    best = (d, Some(i));
                }
            }
        }
        best.1
    }

    // ---- holds ------------------------------------------------------------------

    pub(crate) fn try_clinch(&mut self, a: &mut Actor, dx: f32, kit: &Kit) {
        if a.item.is_some() || kit.def.binds.throw_fwd.is_empty() {
            return;
        }
        let hit = self.actors.iter().position(|f| {
            f.id != 0
                && f.team != a.team
                && f.alive()
                && !f.untouchable()
                && f.grounded()
                // Not through a shield, but round the back of it.
                && (f.guard <= 0.0 || f.face * dx > 0.0 || f.st == St::Stun)
                && self.kits[f.kit].def.stats.grab
                && matches!(f.st, St::Idle | St::Walk | St::Run | St::Hit | St::Stun)
                && (f.x - a.x) * dx > 0.0
                && (f.x - a.x).abs() < 25.0 + self.kits[f.kit].half * 0.5
                && (f.z - a.z).abs() < 9.0
        });
        let Some(i) = hit else {
            a.touch = 0;
            return;
        };
        a.touch += 1;
        if a.touch < 5 {
            return;
        }
        a.touch = 0;
        a.victim = self.actors[i].id;
        a.pummels = 0;
        a.vx = 0.0;
        a.vz = 0.0;
        self.go(a, St::Hold, "clinch");
        self.sfx("grab", a.x);
        let mut v = std::mem::take(&mut self.actors[i]);
        v.by = a.id;
        v.vx = 0.0;
        v.vz = 0.0;
        v.mind.slot = false;
        self.go(&mut v, St::Held, if kit.def.binds.hoist > 0.0 { "dangle" } else { "held" });
        self.pin(a, &mut v);
        self.actors[i] = v;
        self.events.push(Ev::Hit { x: a.x + a.face * 18.0, y: 78.0, z: a.z + 1.0, dir: a.face, fx: "grab".into(), power: 0.2, dmg: 0.0, team: 0 });
    }

    pub(crate) fn pin(&self, a: &Actor, v: &mut Actor) {
        let (k, q) = (&self.kits[a.kit], &self.kits[v.kit]);
        // A fist in the collar, and as far off as the arm behind it reaches: a
        // blow that pulls the arm in pulls them in with it.
        let hand = k.clips[a.clip].at(a.ct).hand_l[0] as f32;
        let gap = clamp(hand + q.clips[q.clip("held")].at(0.0).head[0] as f32 * 0.5 + 6.0, 30.0, 92.0);
        let was = (v.x - a.x) * a.face;
        v.x = a.x + a.face * (was + clamp(gap - was, -6.0, 6.0));
        v.z = a.z - 0.5;
        v.y = 0.0;
        v.face = -a.face;
    }

    pub(crate) fn holding(&mut self, a: &mut Actor, inp: Input, kit: &Kit) {
        a.ct += 1.0;
        let Some(i) = self.find(a.victim) else {
            self.idle(a);
            return;
        };
        if self.actors[i].st != St::Held || !self.actors[i].alive() {
            self.idle(a);
            return;
        }
        let b = &kit.def.binds;
        let (dx, _) = inp.axis();
        let mut v = std::mem::take(&mut self.actors[i]);
        self.pin(a, &mut v);
        self.actors[i] = v;
        if a.buf[B_HIT] > 0 {
            a.buf[B_HIT] = 0;
            let n = if dx == a.face {
                &b.throw_fwd
            } else if dx == -a.face && !b.throw_back.is_empty() {
                &b.throw_back
            } else if a.pummels >= 2 {
                &b.throw_fwd
            } else {
                a.pummels += 1;
                &b.pummel
            };
            let throwing = self.kits[a.kit].move_ix.get(n).is_some_and(|m| self.kits[a.kit].moves[*m].throw.is_some());
            if self.start(a, n) && throwing {
                self.actors[i].st = St::Thrown;
                self.actors[i].t = 0;
                self.actors[i].clip = self.kits[self.actors[i].kit].clip("held");
            }
            return;
        }
        if a.buf[B_JUMP] > 0 || a.buf[B_SPECIAL] > 0 || a.buf[B_DODGE] > 0 || a.t > 130 {
            // Let go, with a shove.
            let id = self.actors[i].id;
            self.actors[i].vx = a.face * 2.4;
            self.actors[i].touch = 14;
            self.actors[i].st = St::Hit;
            self.actors[i].t = 0;
            let _ = id;
            self.idle(a);
        }
    }

    pub(crate) fn carry_throw(&mut self, a: &mut Actor, th: &Throw, t0: f32, t1: f32) {
        let t = t1;
        if th.net[1] > 0.0 && t0 < th.net[0] && t >= th.net[0] {
            // Everybody goes in, but for those nobody lifts.
            let kits = self.kits.clone();
            for v in self.actors.iter_mut().filter(|v| v.id != 0 && v.team != a.team && v.alive() && kits[v.kit].def.stats.grab) {
                if (v.x - a.x).abs() < th.net[1] && !matches!(v.st, St::Enter | St::Pose | St::Dead) && !v.lost {
                    (v.st, v.by, v.t, v.stop, v.jug) = (St::Thrown, a.id, 0, 0, 0);
                    // How far from the middle of it all they were.
                    v.touch = ((v.x - a.x) * a.face + 2000.0) as u32;
                }
            }
        }
        if let Some(z) = th.onto_belt.then(|| self.near_belt(a.x, a.z)).flatten().filter(|_| t < th.release as f32) {
            a.z += clamp(z - a.z, -1.5, 1.5);
        }
        let bag: Vec<usize> = (0..self.actors.len()).filter(|i| self.actors[*i].st == St::Thrown && self.actors[*i].by == a.id && self.actors[*i].id != 0).collect();
        let Some(&i) = bag.first() else { return };
        let tr = &th.track;
        let (mut x, mut y, mut s) = tr.first().map(|k| (k[1], k[2], k[3])).unwrap_or((24.0, 0.0, 0.0));
        for w in tr.windows(2) {
            if t >= w[0][0] {
                let k = clamp((t - w[0][0]) / (w[1][0] - w[0][0]).max(1.0), 0.0, 1.0);
                x = w[0][1] + (w[1][1] - w[0][1]) * k;
                y = w[0][2] + (w[1][2] - w[0][2]) * k;
                s = w[0][3] + (w[1][3] - w[0][3]) * k;
            }
        }
        // From wherever he was held, not from a mark on the floor.
        if let ([p, q, ..], true) = (&tr[..], th.net[1] == 0.0) {
            let was = (self.actors[i].x - a.x) * a.face;
            if t0 <= 0.0 {
                a.touch = clamp(was - p[1], 0.0, 40.0) as u32;
            }
            x += a.touch as f32 * (1.0 - clamp((t - p[0]) / (q[0] - p[0]).max(1.0), 0.0, 1.0));
        }
        let kits = self.kits.clone();
        let mods = (a.mods.get("throw"), a.mods.has("blast_throw"), self.data.tuning.hero_damage);
        let freed = t0 < th.release as f32 && t >= th.release as f32;
        for (n, &i) in bag.iter().enumerate() {
            let v = &mut self.actors[i];
            v.t = 0;
            (v.x, v.y, v.z, v.spin) = (a.x + a.face * x, y, a.z - 0.5, s);
            if th.net[1] > 0.0 {
                // Drawn together first, then a heap of them, all ways up.
                let k = clamp((t - th.net[0]) / (tr.first().map_or(0.0, |k| k[0]) - th.net[0]).max(1.0), 0.0, 1.0);
                let from = v.touch as f32 - 2000.0;
                let lay = [[0.0, 0.0, 0.0], [-15.0, 7.0, 38.0], [14.0, 9.0, -44.0], [-3.0, 22.0, 82.0], [-22.0, 24.0, -20.0], [18.0, 28.0, 130.0], [2.0, 38.0, -100.0]][n % 7];
                let to = x + lay[0];
                v.x = a.x + a.face * (from + (to - from) * k * k);
                v.y = y + lay[1] * k;
                v.z = a.z - 1.0 - (n % 3) as f32 * 2.0;
                v.spin = (s + lay[2]) * k;
            }
            v.face = -a.face;
            if th.net[1] > 0.0 || th.sweep {
                let (lo, hi) = self.run.rim();
                v.x = clamp(v.x, lo.max(self.cam + 16.0), hi.min(self.cam + VIEW_W - 16.0));
            }
            v.clip = kits[v.kit].clip(if s.abs() > 8.0 || y > 6.0 { "tumble" } else if th.net[1] > 0.0 { "hauled" } else { "held" });
            if freed {
                v.st = St::Fly;
                v.vx = a.face * th.vx * if n % 2 == 1 { 0.6 } else { 1.0 };
                v.vy = th.vy + (n % 4) as f32 * 0.5;
                v.spin_v = if th.vx.abs() > 2.0 { 17.0 } else { 6.0 };
                v.bowl = true;
                v.bounced = false;
                v.by = a.id;
                v.jug = 1;
                v.land_dmg = th.dmg * if a.team == 0 { mods.0 * mods.2 } else { self.data.tuning.enemy_damage };
                v.quake = if n == 0 { th.quake.max(if mods.1 { 70.0 } else { 0.0 }) } else { 0.0 };
                v.clip = kits[v.kit].clip("tumble");
                let mut v = std::mem::take(&mut self.actors[i]);
                self.lay(&mut v, 1.0, 60.0);
                self.actors[i] = v;
            }
        }
        if th.sweep {
            let (x, y, z) = (self.actors[i].x, self.actors[i].y, self.actors[i].z);
            self.mow(x, y, z, if x >= a.x { 1.0 } else { -1.0 }, self.actors[i].id, a.id, a.team);
        }
        if freed {
            a.linked = true;
            self.sfx("whoosh", a.x);
        }
    }
}
