//! Everything that is not a body: missiles, lines, pickups, crates and fires.

use super::*;

impl World {
    pub fn hurt_prop(&mut self, k: usize, dmg: f32, y: f32) {
        if self.data.items.get(&self.props[k].item).is_some_and(|d| d.half[0] > 0.0) {
            return;
        }
        if let Some(n) = self.winch(self.props[k].id) {
            // Whoever is in the middle of hitting somebody did not mean the winch.
            let sure = dmg < 90.0 && !self.actors.iter().any(|a| a.team == 0 && a.st == St::Attack && a.done.iter().any(|d| self.actors.iter().any(|v| v.id != 0 && v.id == d.1)));
            let (p, went) = (&self.props[k], self.run.rigs[n].load == crate::hoist::Load::Up);
            let (x, z) = (p.x, p.z);
            self.props[k].jolt = 8;
            self.events.push(Ev::Hit { x, y, z: z + 1.0, dir: 0.0, fx: "spark".into(), power: 0.5, dmg: 0.0, team: 9 });
            self.sfx("hit_metal", x);
            if went {
                self.let_go(n, sure);
            }
            return;
        }
        let p = &mut self.props[k];
        p.hp -= if dmg > 10.0 { 2.0 } else { 1.0 };
        p.jolt = 8;
        let (x, z, item) = (p.x, p.z, p.item.clone());
        let broke = p.hp <= 0.0;
        let holds = p.holds.clone();
        self.events.push(Ev::Hit { x, y, z: z + 1.0, dir: 0.0, fx: "wood".into(), power: 0.4, dmg: 0.0, team: 9 });
        let def = self.data.items.get(&item).cloned().unwrap_or_default();
        self.sfx(if broke { "crate" } else { "knock" }, x);
        if broke {
            self.props[k].gone = true;
            self.events.push(Ev::Break { x, y: 20.0, z, item: item.clone() });
            self.events.push(Ev::Shake(3.0));
            if !holds.is_empty() {
                let uses = self.data.items.get(&holds).map(|d| d.uses).unwrap_or(1);
                let id = self.drop_item(&holds, uses, x, z);
                if let Some(t) = self.things.iter_mut().find(|t| t.id == id) {
                    t.vy = 3.6;
                    t.y = 16.0;
                }
            }
            if def.blast > 0.0 {
                self.blast(x, z, def.blast, def.dmg, 0);
            }
        }
    }

    // ---- items ----------------------------------------------------------------------------

    pub fn drop_item(&mut self, item: &str, uses: u32, x: f32, z: f32) -> u32 {
        let id = self.id();
        let uses = if uses == 0 { self.data.items.get(item).map(|d| d.uses).unwrap_or(1) } else { uses };
        self.things.push(Thing { id, item: Name::of(item), x: clamp(x, self.cam + 20.0, self.cam + VIEW_W - 20.0), z: z + 0.5, y: 10.0, vy: 2.6, uses, team: 9, ..Thing::default() });
        id
    }

    pub(crate) fn try_pickup(&mut self, a: &mut Actor) -> bool {
        if a.item.is_some() {
            return false;
        }
        let near = self.things.iter().position(|t| {
            t.team == 9 && t.y < 4.0 && self.data.items.get(&t.item).is_some_and(|d| d.kind == "weapon") && (t.x - a.x).abs() < 28.0 && (t.z - a.z).abs() < 14.0
        });
        let Some(i) = near else { return false };
        let flick = &self.kits[a.kit].def.binds.flick;
        if !flick.is_empty() {
            // No hand free: up off the floor with it, and `shoot` finds it
            // again. If nobody does, it falls back to where it lay.
            let flick = flick.clone();
            let t = &mut self.things[i];
            (t.vy, t.vx, t.y, t.age) = (6.4, 0.0, 1.0, 0);
            t.x = a.x + a.face * 26.0;
            t.z = a.z + 1.0;
            return self.start(a, &flick);
        }
        let t = self.things.remove(i);
        a.item = Some(Held { item: t.item, uses: t.uses });
        a.vx = 0.0;
        a.vz = 0.0;
        self.go(a, St::Pickup, "pickup");
        self.sfx("pickup", a.x);
        true
    }

    /// Food and money come up just by walking over them.
    pub(crate) fn scoop(&mut self, a: &mut Actor) {
        for i in 0..self.things.len() {
            let t = &self.things[i];
            if t.team != 9 || t.gone || t.age < 16 || t.y > 20.0 || (t.x - a.x).abs() > 22.0 || (t.z - a.z).abs() > 13.0 {
                continue;
            }
            let Some(d) = self.data.items.get(&t.item).cloned() else { continue };
            if d.kind != "food" && d.kind != "cash" {
                continue;
            }
            if d.heal > 0.0 && a.hp >= a.max_hp && d.score == 0 {
                continue;
            }
            let (x, z) = (t.x, t.z);
            self.things[i].gone = true;
            a.hp = (a.hp + d.heal).min(a.max_hp);
            a.green = a.green.min(a.max_hp - a.hp);
            a.meter = (a.meter + d.meter).min(100.0);
            a.score += d.score;
            self.sfx(if d.heal > 0.0 { "eat" } else { "coin" }, x);
            let text = if d.heal > 0.0 { format!("+{}", d.heal as i32) } else if d.meter > 0.0 { "STAR".into() } else { format!("{}", d.score) };
            self.events.push(Ev::Text { x, y: 40.0, z, text, kind: if d.heal > 0.0 { 3 } else { 0 } });
            if let Some(p) = a.player {
                self.events.push(Ev::Pickup(p, t_name(&d)));
            }
        }
    }

    pub(crate) fn shoot(&mut self, a: &mut Actor, s: &Shot, kit: &Kit) {
        let c = &kit.clips[a.clip];
        let j = *c.at(a.ct);
        if s.item == "floor" {
            let near = |t: &&mut Thing| t.team == 9 && !t.gone && (t.x - a.x).abs() < 52.0 && (t.z - a.z).abs() < 18.0;
            let weapon = |t: &&mut Thing| self.data.items.get(&t.item).is_some_and(|d| d.kind == "weapon");
            if let Some(t) = self.things.iter_mut().filter(near).find(weapon) {
                (t.team, t.owner, t.age) = (a.team, a.id, 0);
                (t.vx, t.vy, t.vz) = (a.face * s.vx, s.vy, 0.0);
                t.y = if s.y > 0.0 { s.y } else { t.y.max(40.0) };
                a.stop = 4;
                let own = self.data.items.get(&t.item).map(|d| d.fx.clone()).filter(|f| !f.is_empty());
                self.events.push(Ev::Hit { x: a.x + a.face * 30.0, y: if s.y > 0.0 { s.y + 8.0 } else { 70.0 }, z: a.z + 1.0, dir: a.face, fx: own.unwrap_or("wood".into()), power: 0.4, dmg: 0.0, team: 9 });
                self.sfx("knock", a.x);
            }
            return;
        }
        // A held weapon is what leaves the hand; otherwise the move's own item.
        let (item, uses) = match a.item.take() {
            Some(h) if s.item == "held" || a.team == 0 => (h.item, h.uses),
            Some(h) => {
                a.item = Some(h);
                (s.item.clone(), 1)
            }
            None => (s.item.clone(), 1),
        };
        let tgt = self.find(a.mind.target).map(|i| (self.actors[i].x, self.actors[i].z));
        for n in 0..s.count.max(1) {
            let id = self.id();
            let fan = n as f32 - (s.count.max(1) - 1) as f32 * 0.5;
            let (mut vx, mut vy, mut vz) = (a.face * s.vx, s.vy, fan * 0.8);
            let y = if s.y > 0.0 { s.y } else { j.hand_r[1] as f32 };
            let mut x = a.x + a.face * j.hand_r[0] as f32;
            if let (true, Some((tx, tz))) = (s.lob, tgt) {
                // Solve for a landing at the target's feet.
                let g = self.data.tuning.gravity;
                let time = (vy + (vy * vy + 2.0 * g * y).sqrt()) / g;
                vx = clamp((tx + fan * 46.0 - x) / time, -7.0, 7.0);
                vz = (tz - a.z) / time;
            }
            let mut over = 0.0;
            if a.team == 0 {
                if let Some(d) = self.data.items.get(&item).filter(|d| d.reels) {
                    // A line is thrown at somebody, or at least at something. It
                    // is met with the point, which is a good way from the hand,
                    // unless there is somebody nearer than that.
                    let tip = j.hand_r[0] as f32 + if d.butt > 0.0 { d.reach } else { 0.0 };
                    x = a.x + a.face * tip;
                    if let Some([far, z, high]) = self.mark(a, d.line, d.reach * 0.9) {
                        over = if far > d.reach * 0.9 { far - 16.0 } else { 0.0 };
                        x = a.x + a.face * tip.min(far - 6.0).max(4.0);
                        let time = ((far - tip) / s.vx.abs().max(1.0)).max(1.0);
                        vz = clamp((z - a.z) / time, -2.4, 2.4);
                        vy = clamp((high - y) / time, -7.0, 5.0);
                    }
                }
            }
            self.things.push(Thing { id, item: item.clone(), x, y, z: a.z + 0.5, vx, vy, vz, uses, team: a.team, owner: a.id, over, ..Thing::default() });
        }
        self.sfx("whoosh", a.x);
    }

    /// What a line would be thrown at: how far off it is, its row, its middle.
    /// The nearest body that is out of `arm`'s reach: those within it are only
    /// in the way, and will be sorry when the line comes back.
    pub(crate) fn mark(&self, a: &Actor, far: f32, arm: f32) -> Option<[f32; 3]> {
        let ok = |x: f32, z: f32, y: f32| ((x - a.x) * a.face > 12.0 && (x - a.x).abs() < far && (z - a.z).abs() < 34.0).then_some([(x - a.x).abs(), z, y]);
        let least = |a: [f32; 3], b: [f32; 3]| if (b[0] < arm, b[0]) < (a[0] < arm, a[0]) { b } else { a };
        let foe = self.actors.iter().filter(|v| v.id != 0 && v.team != a.team && v.hittable() && !matches!(v.st, St::Down | St::Enter));
        let foe = foe.filter_map(|v| ok(v.x, v.z, v.y + self.kits[v.kit].tall * 0.62)).reduce(least);
        foe.or_else(|| self.things.iter().filter(|t| self.tows(t)).chain(self.props.iter().filter(|p| self.tows(p))).filter_map(|t| ok(t.x, t.z, 20.0)).reduce(least))
    }
    /// Whether something without a will of its own comes along on a line.
    pub(crate) fn tows(&self, t: &Thing) -> bool {
        !t.gone && self.data.items.get(&t.item).is_some_and(|d| if t.hp > 0.0 { d.half[0] == 0.0 } else { t.team == 9 && matches!(d.kind.as_str(), "weapon" | "food" | "cash") })
    }

    pub(crate) fn step_things(&mut self) {
        let g = self.data.tuning.gravity;
        for i in 0..self.things.len() {
            let mut t = std::mem::take(&mut self.things[i]);
            t.age += 1;
            let d = self.data.items.get(&t.item).cloned().unwrap_or_default();
            let live = t.team != 9;
            let rolls = live && d.fuse > 0;
            let mut spent = rolls && t.age >= d.fuse;
            if live && d.reels && self.reel(&mut t) {
                self.things[i] = t;
                continue;
            }
            if t.y > 0.0 || t.vy > 0.0 || live {
                t.x += t.vx;
                if t.team == 9 {
                    // What is to be picked up stays where somebody can stand.
                    let (lo, hi) = self.run.rim();
                    t.x = clamp(t.x, lo, hi);
                }
                t.z = clamp(t.z + t.vz, 0.0, self.depth());
                t.vy -= g * if live { d.gravity } else { 1.0 };
                t.y += t.vy;
                t.spin += t.vx * 5.0 + d.spin * t.vx.signum();
                if rolls && !spent {
                    self.roll(&mut t);
                }
            }
            if spent {
                (t.y, t.vy) = (0.0, -1.0);
            }
            if live {
                for k in 0..self.actors.len() {
                    let v = &self.actors[k];
                    if v.team == t.team || !v.alive() || matches!(v.st, St::Down | St::GetUp | St::Thrown | St::Pose | St::Enter) || v.st == St::Fly && d.uses > 1 && rolls {
                        continue;
                    }
                    let kk = &self.kits[v.kit];
                    if t.over > 0.0 && self.find(t.owner).is_some_and(|o| (v.x - self.actors[o].x).abs() < t.over) {
                        continue;
                    }
                    if (v.x - t.x).abs() > kk.half + 9.0 || (v.z - t.z).abs() > 14.0 || t.y > v.y + kk.tall || t.y < v.y - 4.0 {
                        continue;
                    }
                    if v.untouchable() {
                        if v.st == St::Dodge && v.t < 10 && !v.perfect {
                            self.perfect_dodge(k, f32::NAN);
                        }
                        continue;
                    }
                    if v.st == St::Parry && v.t <= self.data.tuning.parry_window {
                        // Send it back where it came from.
                        let v = &mut self.actors[k];
                        t.team = v.team;
                        t.owner = v.id;
                        t.vx = -t.vx * 1.4;
                        t.vz = 0.0;
                        t.vy = t.vy.max(1.0);
                        v.stop = 8;
                        v.perfect = true;
                        v.meter = (v.meter + 10.0).min(100.0);
                        self.events.push(Ev::Hit { x: t.x, y: t.y, z: t.z, dir: t.vx.signum(), fx: "parry".into(), power: 0.7, dmg: 0.0, team: 0 });
                        self.sfx("parry", t.x);
                        break;
                    }
                    let owner = self.find(t.owner);
                    let mul = owner.map(|o| if self.actors[o].team == 0 { self.actors[o].mods.get("weapon") * self.actors[o].mods.get("power") * self.data.tuning.hero_damage } else { self.data.tuning.enemy_damage }).unwrap_or(1.0);
                    let h = Hit {
                        react: if d.react == React::High { React::Low } else { d.react },
                        lift: 4.6,
                        push: 2.8,
                        stop: 7,
                        stun: 24,
                        fx: d.fx.clone(),
                        sfx: d.sfx.clone(),
                        ..Hit::default()
                    };
                    let dmg = d.dmg * 1.2 * mul;
                    let dir = if t.vx == 0.0 { 1.0 } else { t.vx.signum() };
                    let mut v = std::mem::take(&mut self.actors[k]);
                    let at = (t.x, t.y, t.z.max(v.z));
                    let met = self.shield(&mut v, dmg, dir, at);
                    if !met {
                        self.wound(&mut v, &h, dmg, dir, t.owner, t.team, at);
                    }
                    let mut caught = d.reels && !met && v.alive() && v.st == St::Stun;
                    if let (true, true, Some(o)) = (d.reels, v.alive(), owner.filter(|o| self.actors[*o].team == 0)) {
                        let st = &self.kits[v.kit].def.stats;
                        let ok = st.grab && !v.boss && st.weight <= d.pulls;
                        let mut a = std::mem::take(&mut self.actors[o]);
                        a.linked = true;
                        a.victim = v.id;
                        a.stop = 7;
                        let on = self.kits[a.kit].moves[a.mv].shot.as_ref().map(|s| s.pull.clone()).filter(|_| a.st == St::Attack && a.y <= 0.0).unwrap_or_default();
                        if ok && !met {
                            // Out of the air too, if that is where they are.
                            caught = true;
                            (v.st, v.t, v.touch, v.ct, v.vx, v.spin, v.spin_v) = (St::Stun, 0, 40, 0.0, 0.0, 0.0, 0.0);
                            v.clip = self.kits[v.kit].clip("hauled");
                            v.stop = v.stop.max(8);
                            self.events.push(Ev::Shake(4.0));
                            self.sfx("snap", t.x);
                        } else if self.start(&mut a, &on) {
                            // Nobody shifts him. So be it.
                            t.pull = true;
                            t.gone = false;
                            a.stop = 9;
                            self.events.push(Ev::Shake(5.0));
                            self.sfx("snap", t.x);
                        }
                        self.actors[o] = a;
                    }
                    let vid = v.id;
                    self.actors[k] = v;
                    if d.reels {
                        t.hook = if caught || t.pull { vid } else { BACK };
                        t.vx = 0.0;
                        t.age = 0;
                    } else if d.burns > 0 || d.blast > 0.0 {
                        t.y = 0.0;
                        t.vy = -1.0;
                        spent = true;
                    } else if rolls && t.uses > 1 {
                        // Heavier than they are: on to the next.
                        t.uses -= 1;
                        t.vx *= 0.94;
                        t.vy = 2.4;
                        t.jolt = 8;
                        t.hits += 1;
                        let word = self.run.def.sluice.as_ref().map(|s| s.bowled.clone());
                        if let Some(text) = word.filter(|_| t.hits == 2 && t.team != 1) {
                            self.events.push(Ev::Text { x: t.x, y: 150.0, z: t.z, text, kind: 2 });
                        }
                    } else {
                        t.vx *= -0.25;
                        t.vy = 3.0;
                        t.team = 9;
                        t.uses = t.uses.saturating_sub(3);
                        if t.uses == 0 {
                            t.gone = true;
                            self.events.push(Ev::Break { x: t.x, y: t.y, z: t.z, item: t.item.clone() });
                        }
                    }
                    break;
                }
            }
            if t.y <= 0.0 && t.vy <= 0.0 {
                t.y = 0.0;
                if rolls && !spent {
                    t.vy = if t.vy < -2.0 { -t.vy * 0.3 } else { 0.0 };
                } else if t.team != 9 && (d.burns > 0 || d.blast > 0.0) {
                    if d.burns > 0 {
                        self.fires.push(Fire { x: t.x, z: t.z, r: 34.0, ttl: d.burns, team: t.team });
                        self.events.push(Ev::Burst { x: t.x, y: 8.0, z: t.z, r: 34.0 });
                        self.sfx("glass", t.x);
                        self.sfx("fire", t.x);
                    }
                    if d.blast > 0.0 {
                        self.blast(t.x, t.z, d.blast, d.dmg, t.owner);
                    }
                    t.gone = true;
                } else {
                    if t.vy < -2.0 {
                        t.vy = -t.vy * 0.35;
                        t.vx *= 0.5;
                        self.sfx("clink", t.x);
                    } else {
                        t.vy = 0.0;
                        t.vx = 0.0;
                        t.spin = 0.0;
                    }
                    t.team = 9;
                    if d.kind == "shot" {
                        t.gone = true;
                    }
                }
            }
            if t.x < self.cam - 120.0 || t.x > self.cam + VIEW_W + 120.0 {
                t.gone = t.gone || t.team != 9 || t.x < self.cam - 120.0;
            }
            self.things[i] = t;
        }
        for p in &mut self.props {
            p.jolt = p.jolt.saturating_sub(1);
        }
    }

    /// A hook on a line: out, home again, or with somebody on it. Returns
    /// whether it has already been moved.
    pub(crate) fn reel(&mut self, t: &mut Thing) -> bool {
        let Some(o) = self.find(t.owner) else {
            t.gone = true;
            return true;
        };
        let d = self.data.items.get(&t.item).cloned().unwrap_or_default();
        let hero = self.actors[o].team == 0;
        let (ox, oy, oz) = (self.actors[o].x + self.actors[o].face * 20.0, self.actors[o].y + 70.0, self.actors[o].z);
        // Hit whoever holds the line and it goes slack.
        let slack = !self.actors[o].alive() || matches!(self.actors[o].st, St::Hit | St::Fly | St::Stun | St::Down | St::Dead | St::Thrown | St::Held | St::Dodge | St::Reel);
        if t.pull {
            // Fast in somebody who will not budge: `ride` does the rest, and
            // once the blow is in it comes out again.
            let a = &self.actors[o];
            let on = !slack && a.st == St::Attack && t.age < 80 && self.kits[a.kit].moves[a.mv].hits.first().is_some_and(|h| a.ct < h.to as f32 + 1.0);
            match self.find(t.hook) {
                Some(k) if on => {
                    let v = &self.actors[k];
                    (t.x, t.y, t.z) = (v.x - self.actors[o].face * (v.bulwark(self.actors[o].face) + 8.0), v.y + self.kits[v.kit].tall * 0.6, v.z + 1.0);
                }
                _ => t.gone = true,
            }
            return true;
        }
        if t.hook == 0 {
            if slack || (t.x - ox).abs() > d.line {
                t.hook = BACK;
                t.age = 0;
                (t.vx, t.vy) = (0.0, 0.0);
                if d.butt > 0.0 {
                    // From now on it is the hand's end of it that is coming.
                    t.x -= (t.x - ox).signum() * d.reach.min((t.x - ox).abs());
                }
            } else if hero {
                let at = |q: &&Thing| (q.x - t.x).abs() < 9.0 + t.vx.abs() * 0.5 && (q.z - t.z).abs() < 15.0;
                let load = self.props.iter().filter(|p| self.tows(p)).find(at).or_else(|| self.things.iter().filter(|q| self.tows(q)).find(at)).map(|q| (q.id, q.x));
                if let Some((id, x)) = load {
                    (t.load, t.hook, t.age, t.x, t.vx) = (id, BACK, 0, x, 0.0);
                    let a = &mut self.actors[o];
                    (a.linked, a.stop) = (true, 4);
                    self.events.push(Ev::Hit { x, y: 24.0, z: t.z + 1.0, dir: t.vx.signum(), fx: "wood".into(), power: 0.4, dmg: 0.0, team: 9 });
                    self.sfx("snap", x);
                }
            }
            return false;
        }
        if t.hook == BACK {
            let (dx, dy) = (ox - t.x, oy - t.y);
            if t.load != 0 {
                return self.tow(t, o, &d, slack);
            }
            t.x += clamp(dx * 0.25, -d.home, d.home);
            t.y += dy * 0.25;
            t.z += (oz + 0.5 - t.z) * 0.25;
            t.gone = slack || dx.abs() < 14.0 || t.age > 60;
            return true;
        }
        let Some(k) = self.find(t.hook) else {
            t.hook = BACK;
            return true;
        };
        let near = (self.actors[k].x - ox).abs() < d.near;
        if slack || near || self.actors[k].st != St::Stun || t.age > 70 {
            if slack && !near {
                self.sfx("snap", t.x);
            }
            let v = &mut self.actors[k];
            if v.st == St::Stun {
                v.vx = 0.0;
                v.touch = v.t + if near && hero { 46 } else if near { 26 } else { 4 };
                v.clip = self.kits[v.kit].clip("stun");
            }
            if near && !slack && !hero {
                // Straight into whatever is waiting there.
                let m = &mut self.actors[o].mind;
                m.cool = 0;
                m.slot = true;
                m.slot_t = 0;
            }
            t.hook = BACK;
            t.gone = slack || near && hero;
            return true;
        }
        let v = &mut self.actors[k];
        if v.stop == 0 {
            // It bites, it takes up the slack, and then there is no arguing.
            let fast = if hero { (3.0 + v.t as f32 * 1.1).min(d.haul) } else { d.haul };
            v.vx = (ox - v.x).signum() * fast;
            v.vz = clamp((oz - v.z) * 0.2, -2.0, 2.0);
            v.z += v.vz;
            v.face = (ox - v.x).signum();
            v.touch = v.t + 40;
            // On a line nobody stands there: they lean against it with both heels.
            if let Some(&c) = self.kits[v.kit].clip_ix.get("skid").filter(|_| v.team == 0) {
                (v.clip, v.ct) = (c, 4.0 + (v.t % 6) as f32 * 0.25);
            }
            if hero {
                let (x, y, z, dir, id) = (v.x, v.y, v.z, v.face, v.id);
                if v.t % 4 == 0 {
                    self.events.push(Ev::Dust { x, z, big: false });
                }
                let (by, team) = (t.owner, t.team);
                self.mow(x, y, z, dir, id, by, team);
            } else if v.team == 0 {
                // Whoever hauls a hero in hauls him through whoever stands there,
                // friends or not: nobody hangs on a line behind a broad back.
                let (x, y, z, dir, id) = (v.x, v.y, v.z, v.face, v.id);
                // Bodies keep a body's width between them: it has to reach that far.
                let (by, team) = (t.owner, u8::MAX);
                self.mow(x + dir * 30.0, y, z, dir, id, by, team);
            }
        }
        let v = &self.actors[k];
        (t.x, t.y, t.z) = (v.x + v.face * 6.0, v.y + 84.0, v.z + 1.0);
        true
    }

    /// Something on the line that has no say in it, through whoever is in the way.
    pub(crate) fn tow(&mut self, t: &mut Thing, o: usize, d: &ItemDef, slack: bool) -> bool {
        let (ax, az, face) = (self.actors[o].x, self.actors[o].z, self.actors[o].face);
        let to = ax + face * (d.near + 4.0);
        let step = clamp(to - t.x, -d.haul, d.haul);
        let done = slack || step.abs() < 1.0 || t.age > 70;
        t.x += step;
        t.z += clamp((az - t.z) * 0.2, -2.0, 2.0);
        t.y = 18.0;
        let (x, z, dir, by, team) = (t.x, t.z, if step >= 0.0 { 1.0 } else { -1.0 }, t.owner, t.team);
        let mut heavy = false;
        if let Some(q) = self.props.iter_mut().find(|q| q.id == t.load && !q.gone) {
            (q.x, q.z, q.jolt) = (x, z, 4);
            heavy = true;
        } else if let Some(q) = self.things.iter_mut().find(|q| q.id == t.load && !q.gone && q.team == 9) {
            (q.x, q.z, q.y, q.vx, q.vy, q.vz) = (x, z, 6.0, 0.0, 0.0, 0.0);
            q.age = q.age.max(16);
        } else {
            t.load = 0;
            return true;
        }
        if heavy {
            self.mow(x, 0.0, z, dir, 0, by, team);
        }
        if done {
            t.load = 0;
            t.gone = true;
        }
        true
    }

    pub(crate) fn step_fires(&mut self) {
        for f in &mut self.fires {
            f.ttl = f.ttl.saturating_sub(1);
        }
        self.fires.retain(|f| f.ttl > 0);
        if self.tick % 20 != 0 {
            return;
        }
        for fi in 0..self.fires.len() {
            let f = self.fires[fi].clone();
            for i in 0..self.actors.len() {
                let v = &self.actors[i];
                if v.id == 0 || v.team == f.team || !v.hittable() || v.y > 14.0 || matches!(v.st, St::Fly | St::Down | St::Held) {
                    continue;
                }
                if (v.x - f.x).abs() < f.r && (v.z - f.z).abs() < f.r * 0.45 {
                    let mut v = std::mem::take(&mut self.actors[i]);
                    // Once it makes a hero jump, and clear of it. After that it
                    // only hurts: nobody is held in a fire by the fire.
                    if v.team == 0 {
                        let out = if v.x >= f.x { 1.0 } else { -1.0 };
                        if v.burnt > 0 && self.tick < v.burnt + 90 {
                            v.hp = (v.hp - 2.0).max(1.0);
                            v.flash = 3;
                            self.events.push(Ev::Hit { x: v.x, y: 30.0, z: v.z + 1.0, dir: out, fx: "fire".into(), power: 0.1, dmg: 2.0, team: f.team });
                        } else {
                            v.burnt = self.tick.max(1);
                            let h = Hit { react: React::Low, stun: 10, push: 5.0, stop: 3, fx: "fire".into(), sfx: "burn".into(), ..Hit::default() };
                            let at = (v.x, 30.0, v.z + 1.0);
                            self.wound(&mut v, &h, 5.0, out, 0, f.team, at);
                        }
                        self.actors[i] = v;
                        continue;
                    }
                    let h = Hit { react: React::Low, stun: 14, push: 0.6, stop: 2, fx: "fire".into(), sfx: "burn".into(), ..Hit::default() };
                    let at = (v.x, 30.0, v.z + 1.0);
                    let who = self.actors.iter().find(|a| a.id != 0 && a.team == f.team).map(|a| a.id).unwrap_or(0);
                    self.wound(&mut v, &h, 5.0, 0.0, who, f.team, at);
                    self.actors[i] = v;
                }
            }
        }
    }

    /// Nobody walks through a crate. A step deeper or nearer takes them round
    /// it, whichever way is shorter and has room.
    pub(crate) fn furniture(&mut self) {
        let far = self.run.def.depth;
        for k in 0..self.props.len() {
            let p = &self.props[k];
            if p.hp <= 0.0 || p.gone || !self.data.items.get(&p.item).is_some_and(|d| d.solid && d.half[0] <= 0.0) {
                continue;
            }
            let (px, pz) = (p.x, p.z);
            for i in 0..self.actors.len() {
                let a = &self.actors[i];
                if a.id == 0 || !a.grounded() || !(a.free() || a.st == St::Land) {
                    continue;
                }
                let (rx, rz) = (14.0 + self.kits[a.kit].half * 0.5, 11.0);
                let (dx, dz) = ((a.x - px) / rx, (a.z - pz) / rz);
                let d = (dx * dx + dz * dz).sqrt();
                if d >= 1.0 {
                    continue;
                }
                if a.boss && a.st != St::Land && a.vx.abs() + a.vz.abs() > 0.3 {
                    // They did not get where they are by walking round things.
                    self.props[k].hp = 1.0;
                    self.hurt_prop(k, 99.0, 30.0);
                    break;
                }
                let side = if pz < rz + 2.0 { 1.0 } else if pz > far - rz - 2.0 { -1.0 } else if dz.abs() > 0.05 { dz.signum() } else if pz > far * 0.5 { -1.0 } else { 1.0 };
                let z = pz + side * rz * (1.0 - dx * dx).max(0.0).sqrt();
                let (step, into) = (clamp(z - a.z, -1.7, 1.7), a.vx * (px - a.x) > 0.0);
                let a = &mut self.actors[i];
                a.z = clamp(a.z + step, 0.0, far);
                if into && (z - a.z).abs() > 3.0 {
                    // Not round it yet: no further until they are.
                    a.x -= a.vx * 0.85;
                }
            }
        }
    }
}
