//! Blows: how far one reaches, whom it finds, and what it does to them.

use super::*;

/// What a blow is by the time it has found somebody: the hit out of the move,
/// what it takes off them, which way it goes, who threw it and for which side
/// (0 for nobody), and where it lands.
#[derive(Clone, Copy)]
pub(crate) struct Blow {
    pub h: Hit,
    pub dmg: f32,
    pub dir: f32,
    pub by: u32,
    pub team: u8,
    pub at: (f32, f32, f32),
}

/// What a body does to whoever stands where it comes flying.
pub(crate) const BOWLED: Hit = Hit { dmg: 18.0, react: React::Launch, lift: 4.4, push: 3.0, stop: 5, fx: Name::word("spark"), sfx: Name::word("hit_heavy"), ..Hit::PLAIN };

/// The longest freeze there is, in ticks, and how much of one a point of damage adds.
const FREEZE: u32 = 18;
const FREEZE_DMG: f32 = 0.12;
/// Ticks within which sending one more off his feet counts as the same go.
const ONE_GO: u64 = 40;
/// From three on it is a sweep: points for each of them times how many, and meter for each.
const SWEEP: u32 = 3;
const SWEEP_PAY: u32 = 100;
const SWEEP_METER: f32 = 4.0;

impl World {
    // ---- strikes -----------------------------------------------------------------------

    /// Where the striking limb ends this instant, on stage, or the business
    /// end of what is in the hand. None for blows that go all the way round.
    pub(crate) fn knuckle(&self, a: &Actor, h: &Hit) -> Option<[f32; 2]> {
        self.knuckle_at(a, h, a.ct)
    }
    /// The same at another tick of the clip, with what is in the hand by then.
    pub(crate) fn knuckle_at(&self, a: &Actor, h: &Hit, ct: f32) -> Option<[f32; 2]> {
        let j = self.kits[a.kit].clips[a.clip].at(ct);
        let p = match h.joint {
            Joint::HandR => j.hand_r,
            Joint::HandL => j.hand_l,
            Joint::FootR => j.foot_r,
            Joint::FootL => j.foot_l,
            Joint::KneeR => j.knee_r,
            Joint::ElbowR => j.elbow_r,
            Joint::Head => j.head,
            Joint::Chest => j.chest,
            Joint::Item | Joint::Butt => {
                // A thing of their own meets you with its end. Held level and at
                // seven tenths, a swordfish comes out of your back.
                let [c, s, out] = j.along();
                let l = if h.joint == Joint::Butt {
                    out - self.item(a, ct).map_or(0.0, |i| i.butt)
                } else if j.rod != [0; 3] {
                    self.long(a, ct) * 0.90 + out
                } else {
                    self.long(a, ct) * if a.item.is_none() { 0.7 + 0.27 * clamp((c - 0.8) * 8.0, 0.0, 1.0) } else { 0.7 }
                };
                return Some([a.x + a.face * (j.hand_r[0] as f32 + c * l), a.y + j.hand_r[1] as f32 + s * l]);
            }
            Joint::Around => return None,
        };
        Some([a.x + a.face * p[0] as f32, a.y + p[1] as f32])
    }
    /// Times a tumbling body's turn so that it comes down flat on its back.
    pub(crate) fn lay(&self, v: &mut Actor, way: f32, least: f32) {
        self.lid(v);
        let ticks = self.aloft(v.y + self.kits[v.kit].tall * 0.36, v.vy, self.weigh(v)).max(6.0);
        let mut turn = ((-90.0 - v.spin) * way).rem_euclid(360.0);
        if turn < least {
            turn += 360.0;
        }
        v.spin_v = way * turn / ticks;
    }
    /// Stands a struck body where the blow meets it: the jaw on the knuckles,
    /// not the chest on the elbow. Done on the first tick of the freeze, so
    /// the picture that is held is the one with contact in it.
    pub(crate) fn seat(&self, v: &mut Actor, tip: [f32; 2], dir: f32, most: f32) {
        let k = &self.kits[v.kit];
        let j = k.clips[v.clip].at(0.0);
        let b = &k.def.look.build;
        let y = tip[1] - v.y;
        let (part, r) = if y > (j.head[1] + j.chest[1]) as f32 * 0.5 { (j.head, 7.0 * b.head) } else { (j.chest, 11.0 * b.chest) };
        let want = tip[0] + dir * r - v.face * part[0] as f32;
        v.x += dir * clamp((want - v.x) * dir, -6.0, most);
    }

    /// Where a hit reaches: x range in facing direction, and height range.
    pub fn reach(&self, a: &Actor, h: &Hit) -> ([f32; 2], [f32; 2]) {
        let kit = &self.kits[a.kit];
        let c = &kit.clips[a.clip];
        let j = c.at(a.ct);
        let long = a.mods.get("reach");
        let p = match h.joint {
            Joint::HandR => j.hand_r,
            Joint::HandL => j.hand_l,
            Joint::FootR => j.foot_r,
            Joint::FootL => j.foot_l,
            Joint::KneeR => j.knee_r,
            Joint::ElbowR => j.elbow_r,
            Joint::Head => j.head,
            Joint::Chest => j.chest,
            Joint::Around => return ([-h.r * long, h.r * long], [a.y, a.y + kit.tall]),
            Joint::Item | Joint::Butt => {
                let [c, s, out] = j.along();
                let l = if h.joint == Joint::Butt { out - self.item(a, a.ct).map_or(0.0, |i| i.butt) } else { self.long(a, a.ct) + out };
                return self.span(a, j.hand_r[0] as f32 + c * l, j.hand_r[1] as f32 + s * l * 0.6, h.r * long);
            }
        };
        self.span(a, p[0] as f32, p[1] as f32, h.r * long)
    }
    fn item(&self, a: &Actor, ct: f32) -> Option<&ItemDef> {
        self.data.items.get(self.tool_at(a, ct))
    }
    fn long(&self, a: &Actor, ct: f32) -> f32 {
        self.item(a, ct).map_or(24.0, |i| i.reach)
    }
    /// What is in the hand: what they picked up, what this move brings with it,
    /// or what they always carry.
    pub fn tool(&self, a: &Actor) -> Name {
        self.tool_at(a, a.ct)
    }
    fn tool_at(&self, a: &Actor, ct: f32) -> Name {
        let with = self.kits[a.kit].moves.get(a.mv).filter(|m| a.st == St::Attack && m.shot.as_ref().is_none_or(|s| ct < s.at as f32)).map(|m| m.with);
        match a.item {
            Some(h) => h.item,
            None => with.filter(|w| !w.is_empty()).unwrap_or(self.wields(a)),
        }
    }
    /// What they always carry, or have since taken up instead.
    pub fn wields(&self, a: &Actor) -> Name {
        if a.wield.is_empty() { self.kits[a.kit].def.wields } else { a.wield }
    }
    pub(crate) fn span(&self, a: &Actor, x: f32, y: f32, r: f32) -> ([f32; 2], [f32; 2]) {
        // From the body out to the limb, so nobody hides inside a punch.
        let (lo, hi) = if x >= 0.0 { (2.0, x + r) } else { (x - r, -2.0) };
        ([lo, hi], [a.y + y - r * 1.3, a.y + y + r * 1.3])
    }

    pub(crate) fn strikes(&mut self) {
        let kits = self.kits.clone();
        for i in 0..self.actors.len() {
            if self.actors[i].st != St::Attack || self.actors[i].stop > 0 || self.actors[i].id == 0 {
                continue;
            }
            let mv = &kits[self.actors[i].kit].moves[self.actors[i].mv];
            let ct = self.actors[i].ct as u32;
            for (hi, h) in mv.hits.iter().enumerate() {
                if ct < h.at || ct > h.to {
                    continue;
                }
                let (rx, ry) = self.reach(&self.actors[i], h);
                let (ax, az, face, team, id) = {
                    let a = &self.actors[i];
                    (a.x, a.z, a.face, a.team, a.id)
                };
                let zr = if h.z > 0.0 { h.z } else { self.data.tuning.depth_range };
                let mut any = false;
                for k in 0..self.actors.len() {
                    let v = &self.actors[k];
                    if k == i || v.id == 0 || v.team == team || self.actors[i].done.contains(&(hi as u8, v.id)) {
                        continue;
                    }
                    let held = matches!(v.st, St::Held) && v.by != id;
                    if held || (v.z - az).abs() > zr || v.st == St::Thrown || !v.alive() && v.st != St::Fly {
                        continue;
                    }
                    let vk = &kits[v.kit];
                    let low = v.st == St::Down;
                    if low && !h.otg || h.spares && v.st == St::Fly || matches!(v.st, St::GetUp | St::Pose | St::Dead) {
                        continue;
                    }
                    let (vy0, vy1) = if low { (0.0, 26.0) } else if v.st == St::Fly { lofted(v, vk) } else { (v.y, v.y + vk.tall) };
                    let d = (v.x - ax) * face - v.bulwark(face);
                    if d + vk.half < rx[0] || d - vk.half > rx[1] || ry[1] < vy0 || ry[0] > vy1 {
                        continue;
                    }
                    if v.untouchable() {
                        // Dodged through it with nothing to spare?
                        if v.st == St::Dodge && v.t < SLIPS && !v.perfect {
                            self.perfect_dodge(k, ax);
                        }
                        continue;
                    }
                    let px = ax + face * clamp(rx[1].min(d + vk.half * 0.4).max(rx[0]), -90.0, 140.0);
                    let py = clamp((ry[0] + ry[1]) * 0.5, vy0 + 6.0, vy1);
                    // The mark goes where the knuckles are.
                    let (px, py) = match self.knuckle(&self.actors[i], h) {
                        // Somebody inside the swing of a long thing is hit by
                        // the shaft of it, not out where its point is.
                        Some(t) if matches!(h.joint, Joint::Item | Joint::Butt) => {
                            let (far, at) = ((t[0] - ax) * face, (v.x - ax) * face);
                            (ax + face * if at >= 0.0 { far.min(at + vk.half * 0.6) } else { far.max(at - vk.half * 0.6) }, clamp(t[1], vy0 + 6.0, vy1 + 4.0))
                        }
                        Some(t) if h.joint != Joint::Chest => (t[0], clamp(t[1], vy0 + 6.0, vy1 + 4.0)),
                        _ => (px, py),
                    };
                    // A super goes off behind the one who does it.
                    let pz = if h.joint == Joint::Around && mv.cost_meter > 0.0 { az - 14.0 } else { az.max(v.z) };
                    any |= self.land(i, k, hi, h, (px, py, pz));
                }
                if team == 0 {
                    any |= self.smash(i, hi, h, rx, ry, zr);
                    any |= self.bat(i, h, rx, ry, zr);
                }
                if any {
                    self.actors[i].linked = true;
                    if let Some(n) = &mv.then {
                        self.lend(i, |w, a| {
                            let vi = a.victim;
                            if w.start(a, n) && kits[a.kit].moves[a.mv].throw.is_some() {
                                if let Some(v) = w.find(vi).map(|v| &mut w.actors[v]).filter(|v| v.alive()) {
                                    (v.st, v.by, v.t, v.spin) = (St::Thrown, a.id, 0, 0.0);
                                }
                            }
                        });
                        break;
                    }
                }
            }
        }
        self.bowled();
    }

    /// Flying bodies knock over whoever they meet.
    fn bowled(&mut self) {
        for i in 0..self.actors.len() {
            let f = &self.actors[i];
            if f.st != St::Fly || !f.bowl || f.stop > 0 || f.vx.abs() < 1.1 {
                continue;
            }
            let (fx, fy, fz, vx, by, team) = (f.x, f.y, f.z, f.vx, f.by, f.team);
            for k in 0..self.actors.len() {
                let v = &self.actors[k];
                if k == i || v.team != team || !v.hittable() || v.st == St::Down || v.st == St::Fly || v.st == St::Held {
                    continue;
                }
                if (v.x - fx).abs() < 40.0 && (v.z - fz).abs() < 34.0 && (v.y - fy).abs() < 70.0 {
                    let at = ((v.x + fx) * 0.5, fy + 40.0, v.z);
                    self.lend(k, |w, v| w.wound(v, &BOWLED, BOWLED.dmg, vx.signum(), by, team ^ 1, at));
                    self.actors[i].vx *= 0.75;
                    self.actors[i].stop = 4;
                }
            }
        }
    }

    /// Where a body will lie that is in the air now: over the ground, up and
    /// down once more, and how long till it first touches.
    pub(crate) fn landing(&self, a: &Actor) -> (f32, f32, f32) {
        let g = self.weigh(a);
        let n = self.aloft(a.y, a.vy, g);
        let v = if a.cruise * a.vx > 0.0 { a.cruise } else { a.vx };
        let skid = if a.bounced { v * 4.0 } else { v * 0.55 * (self.aloft(0.0, (0.4 * (a.vy * a.vy + 2.0 * g * a.y.max(0.0)).sqrt()).min(3.6), g) + 4.0) };
        (a.x + v * n + skid, a.z + a.vz * n, n)
    }

    /// Bodies come down where there is floor. Each in the air knows where it is
    /// going to lie, and if somebody lies there already, or is about to, it
    /// drifts to the nearest row that is free: a body on the floor is wide and
    /// low, and in rows each of them can be seen.
    pub(crate) fn strew(&mut self) {
        if self.hush > 0 {
            return;
        }
        let flies = |a: &Actor| a.id != 0 && a.team == 1 && a.st == St::Fly && !a.lost && !a.boss && a.stop == 0;
        let far = self.run.def.depth;
        // Where everybody lies, or will.
        let mut taken: Vec<(u32, f32, f32)> = self.actors.iter().filter(|a| a.id != 0 && a.team == 1 && !a.gone && matches!(a.st, St::Down | St::GetUp | St::Reel)).map(|a| (a.id, a.x, a.z)).collect();
        for i in 0..self.actors.len() {
            if !flies(&self.actors[i]) {
                continue;
            }
            let a = &self.actors[i];
            // First of all: is there anybody left to knock down? A body thrown at
            // a crowd finds one, a lane or two off if need be. Nobody sees it
            // drift, but everybody feels like a good shot.
            if a.bowl && !a.bounced && a.vx.abs() > 2.0 {
                let dir = a.vx.signum();
                let pin = self.actors.iter().filter(|o| o.id != 0 && o.id != a.id && o.team == 1 && !o.boss && o.hittable() && o.grounded() && o.hp > 0.0 && matches!(o.st, St::Idle | St::Walk | St::Run | St::Land | St::Hit | St::Stun | St::Attack));
                let pin = pin.map(|o| ((o.x - a.x) * dir, o.z - a.z)).filter(|(d, z)| (16.0..210.0).contains(d) && z.abs() < 24.0 + d * 0.32).min_by(|p, q| (p.0 + p.1.abs()).total_cmp(&(q.0 + q.1.abs())));
                if let Some((d, z)) = pin {
                    let n = (d / a.vx.abs()).max(3.0);
                    let a = &mut self.actors[i];
                    a.vz += (clamp(z / n, -3.0, 3.0) - a.vz) * 0.4;
                    continue;
                }
            }
            let (x, z, n) = self.landing(a);
            let crush = |x: f32, z: f32| taken.iter().map(|t| (1.0 - (t.1 - x).abs() / 96.0).max(0.0) * (1.0 - (t.2 - z).abs() / 34.0).max(0.0)).sum::<f32>();
            let mut best = (crush(x, z) * 100.0 - 6.0, z, 1.0);
            for lane in 0..8 {
                for pull in [1.0, 1.25, 0.75] {
                    let q = 6.0 + lane as f32 * (far - 12.0) / 7.0;
                    let to = a.x + (x - a.x) * pull;
                    let c = crush(to, q) * 100.0 + (q - z).abs() * 0.22 + if pull != 1.0 { 5.0 } else { 0.0 };
                    if c < best.0 {
                        best = (c, q, pull);
                    }
                }
            }
            let a = &mut self.actors[i];
            if n > 3.0 {
                let want = clamp((best.1 - a.z) / n, -2.1, 2.1);
                a.vz += (want - a.vz) * 0.35;
                let k = 1.0 + (best.2 - 1.0) * 0.12;
                a.vx *= k;
                a.cruise *= k;
            }
            let (id, x) = (a.id, a.x + (x - a.x) * best.2);
            taken.push((id, x, best.1));
        }
    }

    /// One more off his feet, and who by. Three in one go open the ring.
    pub(crate) fn count_in(&mut self, by: u32) {
        if by == 0 {
            return;
        }
        let last = self.lately.sweep;
        let n = if last.by == by && self.tick < last.at + ONE_GO { last.n + 1 } else { 1 };
        self.lately.sweep = Sweep { by, n, at: self.tick };
        self.awe = self.tick + if n > 1 { 64 } else { 40 };
        if n == SWEEP {
            // Time enough to see all of them go.
            self.slow = self.slow.max(16);
            self.events.push(Ev::Shake(7.0));
        }
    }
    /// Says how many it was, once no more of them are coming.
    pub(crate) fn tally(&mut self) {
        let Sweep { by, n, at } = self.lately.sweep;
        if n < SWEEP || self.tick < at + ONE_GO {
            return;
        }
        self.lately.sweep = Sweep::default();
        let Some(h) = self.actors.iter_mut().find(|h| h.id == by && h.team == 0) else { return };
        h.score += SWEEP_PAY * n * n;
        h.meter = (h.meter + SWEEP_METER * n as f32).min(100.0);
        self.events.push(Ev::Swept { by, n });
    }

    pub(crate) fn perfect_dodge(&mut self, k: usize, from: f32) {
        let v = &mut self.actors[k];
        v.perfect = true;
        // All the way past them, not half: whoever slips a blow comes out at
        // their back with room to swing.
        let (dir, n) = (v.vx.signum(), 20.0 - v.t as f32);
        if v.vx.abs() > 1.0 && (from - v.x) * dir > -20.0 {
            v.vx = dir * clamp((from + dir * 72.0 - v.x) * dir / n, 4.3, 9.0);
        }
        let (x, y, z) = (self.actors[k].x, self.actors[k].y, self.actors[k].z);
        if self.actors[k].team == 0 {
            self.actors[k].meter = (self.actors[k].meter + self.data.tuning.meter.slip).min(100.0);
            self.slow = self.slow.max(if self.actors[k].mods.has("slow_dodge") { 90 } else { 14 });
            self.events.push(Ev::Text { x, y: y + 130.0, z, text: "SLIP!".into(), kind: 1 });
            self.sfx("perfect", x);
        }
    }

    /// Resolves one attacker, one victim, one hit. Returns whether it connected.
    pub(crate) fn land(&mut self, i: usize, k: usize, hi: usize, h: &Hit, at: (f32, f32, f32)) -> bool {
        let data = self.data.clone();
        let t = &data.tuning;
        // Parry: the last instant before a blow is the best defence.
        let v = &self.actors[k];
        if v.st == St::Parry && v.t <= t.parry_window && !h.heavy {
            self.deflect(i, k, hi, at);
            return false;
        }
        let vid = v.id;
        self.actors[i].done.push((hi as u8, vid));
        {
            let (a, v) = (&self.actors[i], &self.actors[k]);
            // Less than no push: a blow at whoever is behind, and off that way.
            let dir = if h.joint == Joint::Around { if v.x >= a.x { 1.0 } else { -1.0 } } else if h.push < 0.0 { -a.face } else { a.face };
            // From above there is nothing in the way.
            if v.guard > 0.0 && !(h.react == React::Slam && a.y > 20.0) {
                let heavy = if h.heavy || h.shake >= 5.0 { 2.6 } else if matches!(h.react, React::Launch | React::Slam) || h.joint == Joint::Item { 1.7 } else { 1.0 };
                // Three of a chain are enough for any door.
                let cost = h.dmg.max(9.0) * heavy;
                if self.lend(k, |w, v| w.shield(v, cost, dir, at)) {
                    let held = self.actors[k].stop;
                    let a = &mut self.actors[i];
                    a.stop = held;
                    // Like hitting a wall: the arm stops, and a little of it comes back.
                    a.vx = -dir * 2.6;
                    self.credit_block(i);
                    return true;
                }
            }
        }
        let a = &self.actors[i];
        let kit = &self.kits[a.kit];
        let mut dmg = h.dmg * kit.def.stats.power * if a.team == 0 { t.hero_damage * a.mods.get("power") } else { t.enemy_damage };
        let mut h = *h;
        if h.joint == Joint::Item {
            if let Some(it) = data.items.get(self.tool(a)) {
                dmg = (h.dmg + it.dmg) * kit.def.stats.power * if a.team == 0 { a.mods.get("weapon") * a.mods.get("power") * t.hero_damage } else { t.enemy_damage };
                if a.item.is_some() {
                    h.sfx = it.sfx;
                    if h.react == React::High {
                        h.react = it.react;
                        if it.react == React::Launch && h.lift == 0.0 {
                            h.lift = 4.6;
                            h.push = 3.4;
                        }
                    }
                }
            }
        }
        // Later links of a long juggle do less; the crowd still counts them.
        let jug = self.actors[k].jug as f32;
        dmg *= 1.0 / (1.0 + jug * t.juggle_scale);
        let (face, id, team, burn, shock) = (
            if h.joint == Joint::Around { if self.actors[k].x >= a.x { 1.0 } else { -1.0 } } else if h.push < 0.0 { -a.face } else { a.face },
            a.id,
            a.team,
            a.mods.has("burn_air") && a.y > 0.0,
            a.mods.has("shock_finish") && h.react == React::Launch && a.y <= 0.0,
        );
        h.push = h.push.abs();
        self.actors[i].victim = self.actors[k].id;
        self.actors[i].stop = freeze(&h, dmg, t);
        let tip = self.knuckle(&self.actors[i], &h);
        let mut v = std::mem::take(&mut self.actors[k]);
        let flew = v.st == St::Fly;
        let fresh = !matches!(v.st, St::Hit | St::Stun);
        self.wound(&mut v, &h, dmg, face, id, team, at);
        if let Some(t) = tip.filter(|_| v.t == 0 && matches!(v.st, St::Hit | St::Fly | St::Stun)) {
            if flew {
                // Mid-air there is no pose to match: bring the middle to the blow.
                let mid = v.y + self.kits[v.kit].tall * 0.5;
                v.x += face * clamp((t[0] + face * 14.0 - v.x) * face, -14.0, 24.0);
                v.y += clamp(t[1] + 6.0 - mid, -26.0, 26.0);
            } else {
                // A long thing of one's own shoves them further.
                let own = matches!(h.joint, Joint::Item | Joint::Butt) && self.actors[i].item.is_none();
                self.seat(&mut v, t, face, if own { 52.0 } else { 38.0 });
                // One fist, several faces: each next one stands a body further.
                // Placed once, at the first blow, or a flurry walks them out of
                // reach of its own last one; and a super keeps whoever it has.
                let n = self.actors.iter().filter(|o| o.id != 0 && o.id != id && o.by == id && o.t < 5 && matches!(o.st, St::Hit | St::Stun | St::Fly) && (o.x - v.x).abs() < 30.0).count() as f32;
                v.x += if fresh && self.hush == 0 { face * 20.0 * n.min(3.0) } else { 0.0 };
            }
            self.keep_in(&mut v);
        } else if h.joint == Joint::Around && v.t == 0 && v.st == St::Fly && !flew {
            // A blow all round clears a space: whoever is in it goes to the
            // edge, one behind the other, and the striker stands in the middle.
            let a = &self.actors[i];
            let n = a.done.iter().filter(|d| d.0 == hi as u8).count() as f32;
            let want = 34.0 + (h.r * 0.16).min(24.0) + (n - 1.0) * 14.0;
            v.x += face * clamp(want - (v.x - a.x) * face, 0.0, 40.0);
            if self.kits[a.kit].moves[a.mv].cost_meter > 0.0 {
                // The one whose page it is stands in front.
                v.z = v.z.min((a.z - 4.0).max(1.0));
            }
            self.keep_in(&mut v);
        }
        self.actors[k] = v;
        // Weapons wear out.
        if h.joint == Joint::Item {
            if let Some(it) = self.actors[i].item.as_mut() {
                it.uses = it.uses.saturating_sub(1);
                if it.uses == 0 {
                    let item = it.item;
                    self.actors[i].item = None;
                    self.events.push(Ev::Break { x: at.0, y: at.1, z: at.2, item });
                    self.sfx("snap", at.0);
                }
            }
        }
        if burn {
            self.fires.push(Fire { x: at.0, z: at.2, r: 26.0, ttl: 90, team: 0 });
        }
        if shock {
            self.quake(at.0, at.2, 80.0, 7.0, id, team, self.actors[k].id);
        }
        let a = &mut self.actors[i];
        if a.y > 0.0 {
            a.vy = a.vy.max(1.4);
        }
        true
    }

    /// Turned aside at the last instant: they are wide open, and whoever did it is not.
    fn deflect(&mut self, i: usize, k: usize, hi: usize, at: (f32, f32, f32)) {
        let most = self.data.tuning.meter.parry;
        let (ax, vid) = (self.actors[i].x, self.actors[k].id);
        self.actors[i].done.push((hi as u8, vid));
        let v = &mut self.actors[k];
        let (vx, face) = (v.x, if ax >= v.x { 1.0 } else { -1.0 });
        (v.face, v.stop, v.perfect, v.inv) = (face, 12, true, 16);
        v.meter = (v.meter + most).min(100.0);
        let echo = v.mods.has("echo_parry");
        let a = &mut self.actors[i];
        (a.st, a.t, a.ct, a.stop) = (St::Stun, 0, 0.0, 14);
        a.touch = if a.boss { 34 } else { 62 };
        a.clip = self.kits[a.kit].clip("stun");
        a.vx = face * 2.8;
        a.jolt = 4.0;
        self.events.push(Ev::Hit { x: at.0, y: at.1, z: at.2, dir: face, fx: "parry".into(), power: 1.0, dmg: 0.0, team: 0 });
        self.events.push(Ev::Text { x: vx, y: 132.0, z: at.2, text: "DEFLECT!".into(), kind: 1 });
        self.events.push(Ev::Shake(4.0));
        self.sfx("parry", at.0);
        self.events.push(Ev::Beat(Beat::Deflect, vid, self.actors[i].id));
        if echo {
            self.quake(vx, at.2, 110.0, 12.0, vid, 0, vid);
        }
    }

    /// Whether a shield took the blow. It faces one way, and it does not last.
    pub fn shield(&mut self, v: &mut Actor, cost: f32, dir: f32, at: (f32, f32, f32)) -> bool {
        if v.guard <= 0.0 || v.face * dir >= 0.0 || v.y > 4.0 || !matches!(v.st, St::Idle | St::Walk | St::Run | St::Land) {
            return false;
        }
        let full = self.kits[v.kit].def.stats.guard.max(1.0);
        let state = |g: f32| ((1.0 - g.max(0.0) / full) * 3.0) as u32;
        let was = state(v.guard);
        v.guard -= cost;
        if v.guard > 0.0 && state(v.guard) > was {
            // Seen and heard: this is getting somewhere.
            self.events.push(Ev::Hit { x: at.0, y: at.1, z: at.2 + 1.5, dir, fx: "dent".into(), power: 1.0, dmg: 0.0, team: 0 });
            self.events.push(Ev::Shake(3.0));
        }
        self.jar(v, cost, dir);
        self.events.push(Ev::Hit { x: at.0, y: at.1, z: at.2 + 1.0, dir, fx: "block".into(), power: clamp(cost / 24.0, 0.2, 1.0), dmg: 0.0, team: 0 });
        self.sfx("block", at.0);
        if v.guard <= 0.0 {
            // Torn out of the hands: theirs a moment ago, yours if you like.
            let kits = self.kits.clone();
            let kit = &kits[v.kit];
            v.st = St::Stun;
            v.t = 0;
            v.touch = 100;
            v.clip = kit.clip("stun");
            v.ct = 0.0;
            let data = self.data.clone();
            let b = &data.tuning.block;
            // What is left of the way after so much friction is a sixth of it.
            v.vx = dir * b.fling * 0.16;
            v.mind.rock = 0;
            v.mind.slot = false;
            v.stop = b.shatter;
            self.slow = self.slow.max(b.slow);
            self.events.push(Ev::Hit { x: at.0, y: at.1, z: at.2 + 1.5, dir, fx: "dent".into(), power: 1.0, dmg: 0.0, team: 0 });
            self.events.push(Ev::Ring { x: v.x, y: 0.0, z: v.z, r: 84.0 });
            if v.team != 0 && !kit.def.wields.is_empty() {
                let id = self.id();
                let uses = self.data.items.get(&kit.def.wields).map(|d| d.uses).unwrap_or(6);
                self.things.push(Thing { id, item: kit.def.wields, x: v.x, y: 60.0, z: v.z + 0.5, vx: dir * 2.6, vy: 7.2, uses, team: 9, ..Thing::default() });
            }
            self.events.push(Ev::Text { x: v.x, y: kit.tall + 12.0, z: v.z, text: "WIDE OPEN".into(), kind: 2 });
            self.events.push(Ev::Shake(9.0));
            self.sfx("guard_break", v.x);
        }
        true
    }

    /// A blocked blow keeps a combo alive but adds nothing to it.
    pub(crate) fn credit_block(&mut self, i: usize) {
        let w = self.data.tuning.combo_timeout;
        let a = &mut self.actors[i];
        if a.team == 0 && a.combo > 0 {
            a.combo_t = a.combo_t.max(w / 2);
        }
    }

    /// Damage, reaction, credit. Everything that hurts goes through here.
    #[allow(clippy::too_many_arguments)]
    pub fn wound(&mut self, v: &mut Actor, h: &Hit, dmg: f32, dir: f32, by: u32, team: u8, at: (f32, f32, f32)) {
        if v.st == St::Tinned {
            return self.clang(v, h, dmg, dir, by, team, at);
        }
        let (h, dmg) = self.duet(v, h, dmg, dir, by, team, at).unwrap_or((*h, dmg));
        let h = self.spite(v, &h, dmg, by, team, at).unwrap_or(h);
        let first = v.hp > 0.0;
        let b = Blow { h, dmg, dir, by, team, at };
        // Nobody goes down before the count is over.
        let b = if self.spared(v) { Blow { dmg: dmg.min((v.hp - 1.0).max(0.0)), ..b } } else { b };
        let b = Blow { dmg: self.bottoms(v, b.dmg), ..b };
        self.hurt(v, &b);
        let dead = v.hp <= 0.0;
        if dead && first {
            self.last_blow(v, &b);
        }
        // Armour and poise decide whether it staggers at all.
        let airborne = v.st == St::Fly || v.y > 4.0;
        if !dead && !airborne && v.st != St::Held && self.stands(v, &b) {
            return;
        }
        if let Some(i) = self.actors.iter().position(|a| a.id != 0 && a.id == v.victim && a.by == v.id && matches!(a.st, St::Held | St::Thrown)) {
            // Whoever was being held gets away.
            self.lend(i, |w, f| {
                w.idle(f);
                f.spin = 0.0;
            });
        }
        v.mind.slot = false;
        v.mind.act = 0;
        let launch = dead || airborne || matches!(h.react, React::Launch | React::Slam);
        if v.st == St::Held && !launch {
            v.ct = 0.0;
            v.clip = self.kits[v.kit].clip(if h.react == React::Low { "jack" } else { "socked" });
            return;
        }
        if dir != 0.0 {
            v.face = -dir;
        }
        let push = h.push * self.data.tuning.knockback * self.heft(v);
        if dead && first {
            // The one that does it holds a moment longer.
            v.stop = (v.stop + 3).min(FREEZE);
            if v.team == 1 && !v.boss && !airborne && self.ending(v, &h, b.dmg, dir, by, push) {
                return;
            }
        }
        if launch {
            self.launched(v, &b, push, airborne);
        } else if h.react == React::Stun {
            v.st = St::Stun;
            v.t = 0;
            v.touch = h.stun.max(50);
            v.clip = self.kits[v.kit].clip("stun");
            v.ct = 0.0;
            v.vx = dir * push;
        } else {
            self.rocked(v, &b, push);
        }
    }

    /// How far a push gets with somebody of this weight, against the usual.
    fn heft(&self, v: &Actor) -> f32 {
        1.0 / (0.6 + 0.4 * self.kits[v.kit].def.stats.weight)
    }

    /// What it takes off them, what it is worth to whoever did it, and what
    /// everybody sees and hears of it.
    fn hurt(&mut self, v: &mut Actor, b: &Blow) {
        let &Blow { ref h, dmg, dir, by, team, at } = b;
        let data = self.data.clone();
        let t = &data.tuning;
        let first = v.hp > 0.0;
        v.hp -= dmg;
        if self.tough && v.team == 0 {
            v.hp = v.hp.max(1.0);
        }
        v.by = by;
        v.taken += dmg;
        v.jolt = 5.0 + dmg * 0.2;
        let stop = freeze(h, dmg, t);
        // Whoever is playing has to feel it, whatever it was.
        let felt = v.team == 0 && h.stop >= 4;
        let stop = if felt { stop.max(8) } else { stop };
        v.stop = stop;
        // A jab blinks white, a haymaker burns: one picture, two, or three.
        v.flash = 3 + (stop >= 7) as u32 + (stop >= 11) as u32;
        if v.team == 0 {
            // Green health is only a loan until you are hit.
            v.green = 0.0;
            v.meter = (v.meter + dmg * t.meter.hurt).min(100.0);
            self.bank_combo(v);
            if v.mods.has("thorns") && team == 1 {
                if let Some(i) = self.find(by) {
                    let f = &mut self.actors[i];
                    f.hp -= dmg * 0.4;
                    f.flash = 5;
                    f.by = v.id;
                }
            }
        }
        self.credit(by, dmg, false);
        if !v.mind.sack.is_empty() {
            // A runaway spills something with every blow, and all of it at the last.
            for n in 0..if v.hp <= 0.0 { v.mind.sack.len() } else { 1 } {
                let it = v.mind.sack.remove(0);
                let (id, x) = (self.id(), clamp(v.x, self.cam + 20.0, self.cam + VIEW_W - 20.0));
                let vx = self.rng.range(-1.6, 1.6) + dir * 0.6;
                self.things.push(Thing { id, item: it, x, y: 40.0, z: v.z + 0.5, vx, vy: 4.0 + 0.5 * n as f32, vz: self.rng.range(-0.5, 0.5), uses: 1, team: 9, ..Thing::default() });
            }
        }
        let power = clamp(dmg / 22.0, 0.15, 1.0);
        self.events.push(Ev::Hit { x: at.0, y: at.1, z: at.2, dir, fx: h.fx, power, dmg, team });
        self.sfx(h.sfx, at.0);
        // Hits have three parts: the fist, the body, and a moment later the
        // person. Not with every tap, or it is a farmyard.
        if v.hp <= 0.0 && first && !(v.team == 0 && self.tough) {
            self.events.push(Ev::Cry(v.id, "cry_ko"));
        } else if h.react == React::Launch || dmg >= 11.0 || self.rng.chance(if v.team == 0 { 0.8 } else { 0.35 }) {
            self.events.push(Ev::Cry(v.id, "cry_pain"));
        }
        if h.shake > 0.0 || dmg > 14.0 {
            self.events.push(Ev::Shake(h.shake.max(dmg * 0.18)));
        }
    }

    /// The one that beat them. The last of a fight has the page to itself.
    fn last_blow(&mut self, v: &Actor, b: &Blow) {
        let (by, at, slowmo) = (b.by, b.at, self.data.tuning.slowmo_ko);
        // The first of a pair is not the end of anything.
        if v.boss && self.mate(v.id).is_none() {
            self.slow = slowmo * 2;
            // No silence after it: the page has had its moment, now they fly.
            self.hush = 0;
            self.super_by = 0;
            self.events.push(Ev::Flash(1.0));
            self.events.push(Ev::Last { by, who: v.id, x: at.0, y: at.1, z: at.2, boss: true });
        } else if v.team == 1 && self.actors.iter().filter(|a| a.id != 0 && a.id != v.id && a.team == 1 && a.alive()).count() == 0 && self.run.last_wave() {
            self.slow = self.slow.max(slowmo / 2);
            self.events.push(Ev::Last { by, who: v.id, x: at.0, y: at.1, z: at.2, boss: false });
        } else if v.team == 1 && v.stop >= 9 {
            self.events.push(Ev::Beat(Beat::Fell, v.id, by));
        }
    }

    /// Whether they take it standing: in the armoured part of a move, or
    /// because there is poise left. When the last of a boss's goes, that is
    /// the opening everybody has been working for.
    fn stands(&mut self, v: &mut Actor, b: &Blow) -> bool {
        let &Blow { ref h, dmg, dir, team, at, .. } = b;
        let (kits, stop) = (self.kits.clone(), v.stop);
        let kit = &kits[v.kit];
        let ct = v.ct as u32;
        if v.st == St::Attack && kit.moves[v.mv].armor.is_some_and(|w| ct >= w[0] && ct <= w[1]) || self.braced(v.id) {
            v.stop = stop / 2;
            self.events.push(Ev::Hit { x: at.0, y: at.1, z: at.2, dir, fx: "armor".into(), power: 0.3, dmg: 0.0, team });
            return true;
        }
        if kit.def.stats.poise > 0.0 && v.st != St::Stun {
            let blow = dmg * if matches!(h.react, React::Launch | React::Slam) { 1.6 } else { 1.0 };
            v.poise -= blow;
            if v.poise > 0.0 {
                v.stop = stop / 2;
                // They stand it, but they are not furniture: every blow
                // moves them, and every third of the way to breaking them
                // is answered with a face. Nobody stands through a finisher.
                let third = kit.def.stats.poise / 3.0;
                let reels = self.hush > 0 && v.boss;
                let shows = reels || (v.poise / third).ceil() < ((v.poise + blow) / third).ceil() || self.finisher() && v.st != St::Hit;
                if matches!(v.st, St::Idle | St::Walk | St::Run) || reels && v.st == St::Hit {
                    v.x += dir * (h.push.abs() * self.heft(v) * 4.0).clamp(5.0, 17.0);
                    if shows {
                        v.st = St::Hit;
                        v.t = 0;
                        v.ct = 0.0;
                        v.touch = if v.boss { 20 } else { 14 };
                        v.reels += 1;
                        // The larger they are, the further it has to be seen:
                        // thrown back, folded, turned round, chin in the air.
                        v.clip = kit.clip(match v.reels % 4 {
                            _ if !v.boss => if h.react == React::Low { "hit_low" } else { "hit_high" },
                            0 => "hit_turn",
                            1 => "hit_out",
                            2 => "hit_low",
                            _ => "hit_up",
                        });
                    }
                    self.keep_in(v);
                }
                return true;
            }
            v.poise = kit.def.stats.poise;
            if v.boss {
                // A broken guard is a real opening.
                v.st = St::Stun;
                v.t = 0;
                v.touch = if v.mind.owed { 36 } else { 95 };
                v.clip = kit.clip("stun");
                v.ct = 0.0;
                v.vx = dir * 1.6;
                v.mind.owed |= !kit.def.brain.answer.is_empty();
                self.events.push(Ev::Text { x: v.x, y: kit.tall + 12.0, z: v.z, text: "GUARD BREAK".into(), kind: 2 });
                self.sfx("guard_break", v.x);
                return true;
            }
        }
        false
    }

    /// Off their feet: every launch, every blow on somebody in the air, and
    /// the last one for whoever has no other way to go down.
    fn launched(&mut self, v: &mut Actor, b: &Blow, push: f32, airborne: bool) {
        let &Blow { ref h, dmg, dir, by, at, .. } = b;
        let (data, kits, dead) = (self.data.clone(), self.kits.clone(), v.hp <= 0.0);
        let (f, kit) = (&data.tuning.flight, &kits[v.kit]);
        if v.item.is_some() && dmg > 8.0 {
            let it = v.item.take().unwrap();
            self.drop_item(&it.item, it.uses, v.x, v.z);
        }
        let slam = h.react == React::Slam;
        let was = v.st == St::Fly;
        if v.team == 1 && !was {
            self.startle(v.x, v.z);
        }
        v.st = St::Fly;
        v.t = 0;
        v.clip = kit.clip("tumble");
        if v.bounced {
            v.y = v.y.max(2.0) - kit.tall * 0.30;
        }
        if v.team == 1 && !was {
            self.count_in(by);
        } else if v.team == 0 && !was {
            // They open the ring for a hero as well, to have a look.
            self.awe = self.awe.max(self.tick + 56);
        }
        v.bounced = false;
        v.jug += 1;
        v.y = if was { v.y } else { v.y.max(1.0) };
        if slam {
            v.vy = -6.0;
            v.vx = dir * push * 0.6;
            v.land_dmg = 0.0;
        } else {
            let lift = if h.lift > 0.0 { h.lift } else if airborne { f.again } else { f.lift };
            v.vy = lift * self.heft(v).min(1.15) / (1.0 + (v.jug as f32 - 1.0) * 0.06) + if dead && !airborne { 0.8 } else { 0.0 };
            v.vx = dir * push.max(if airborne { 1.0 } else { 1.6 });
        }
        self.drops_out(v);
        if !was {
            v.spin = 0.0;
        }
        // Being hit from the front rolls the body backwards, and it always
        // comes down on its back: once over for a lift, laid flat for a shove.
        let shove = !was && !slam && push > 4.2 && h.lift < 6.0;
        // What it was decides how they go: folded round a boot, spun by a hook.
        let middle = at.1 - v.y < kit.tall * 0.54;
        v.clip = kit.clip(match h.joint {
            _ if was => "juggled",
            _ if h.lift >= 6.0 => "tumble",
            Joint::HandL | Joint::ElbowR | Joint::Around if !middle => "wound",
            _ if middle => "folded",
            _ if shove => "blown",
            _ => "tumble",
        });
        v.ct = 0.0;
        if shove {
            v.spin = -8.0;
        }
        self.lay(v, -1.0, if shove { 60.0 } else { 150.0 });
        v.bowl = h.bowl || v.vx.abs() > 3.2;
        // Several sent off by one blow go like skittles, not like a parcel:
        // each a little further, a little lower, and into another lane.
        let n = self.actors.iter().filter(|o| o.id != 0 && o.id != v.id && o.st == St::Fly && o.by == by && o.t < 9 && (o.x - v.x).abs() < 70.0).count() as f32;
        v.vz = 0.0;
        if n > 0.0 && !was {
            // A super may not have finished with them yet.
            if self.hush == 0 {
                v.vx *= 1.0 + 0.44 * n;
                v.vy *= 1.0 - (0.09 * n).min(0.3);
            }
            let to = if n as u32 % 2 == 1 { -1.0 } else { 1.0 } * if v.z < 30.0 { -1.0 } else { 1.0 };
            v.vz = to * (0.5 + 0.25 * n).min(1.1);
        }
        // Off the fist like a shot, and then only as far as before.
        v.cruise = if slam || push < 3.0 { 0.0 } else { v.vx * f.cruise };
        if v.cruise != 0.0 {
            v.vx *= f.burst;
        }
        if v.team == 1 && h.lift >= 7.0 {
            self.sfx("launch", at.0);
        }
    }

    /// Still on their feet, and somewhere else: which way the head goes, how
    /// far the shoes slide, and out to the end of the arm that did it.
    fn rocked(&mut self, v: &mut Actor, b: &Blow, push: f32) {
        let &Blow { ref h, dir, by, at, .. } = b;
        let (data, kits) = (self.data.clone(), self.kits.clone());
        let (t, kit) = (&data.tuning, &kits[v.kit]);
        v.reels = if v.st == St::Hit { v.reels + 1 } else { 1 };
        v.st = St::Hit;
        v.t = 0;
        v.touch = h.stun;
        // It goes by where the blow lands, what it comes with, and how many
        // there have been: folded by one in the body, spun by whatever comes
        // round the side, and the fourth finds nobody at home.
        let up = (at.1 - v.y) / kit.tall;
        let was = v.clip;
        v.clip = kit.clip(match (h.react, h.joint) {
            _ if v.reels >= 4 && v.reels % 2 == 0 => "hit_out",
            _ if up < 0.34 => "hit_leg",
            (React::Low, _) => "hit_low",
            (_, Joint::KneeR | Joint::ElbowR | Joint::Head) if up > 0.55 => "hit_up",
            (_, Joint::HandL | Joint::Around) if h.stop >= 5 => "hit_turn",
            _ if up < 0.56 => "hit_low",
            _ if v.reels == 3 => "hit_out",
            _ => "hit_high",
        });
        // Nor does anybody take the second like the first: head, body, head.
        if v.reels > 1 && v.clip == was {
            let low = kit.clip("hit_low");
            v.clip = if was != low { low } else { kit.clip(if v.reels % 2 == 0 { "hit_turn" } else { "hit_high" }) };
        }
        // Two of a trade struck by one blow do not take it as twins.
        let kit_ = v.kit;
        if self.actors.iter().any(|o| o.id != 0 && o.id != v.id && o.kit == kit_ && o.st == St::Hit && o.clip == v.clip && o.ct < 3.0) {
            v.clip = kit.clip(if h.react == React::Low { "hit_high" } else if v.clip == kit.clip("hit_turn") { "hit_low" } else { "hit_turn" });
        }
        v.ct = 0.0;
        // Being hit sends people somewhere, on their feet as well.
        // More with every one of a string, and by whoever has the weight for it.
        let mass = self.find(by).map_or(1.0, |i| self.kits[self.actors[i].kit].def.stats.weight.clamp(0.9, 1.3));
        v.vx = dir * push * if v.team == 1 { t.shove * mass * (0.85 + 0.3 * (v.reels as f32 - 1.0).min(3.0)) } else { 1.7 };
        // Blows land at the end of an arm, not chest to chest.
        // Two broad people need more of it.
        if let Some(i) = self.find(by) {
            let o = &self.actors[i];
            let arm = t.arm + (self.kits[o.kit].half + kit.half - 32.0).max(0.0) * 0.8;
            let short = clamp(arm - (v.x - o.x) * dir, 0.0, 44.0);
            // Some of the way at once, under the flash of it.
            v.x += dir * (short * 0.4).min(12.0);
            v.vx += dir * short * 0.14;
        }
        v.vz = 0.0;
    }

    /// Picks how somebody beaten on their feet goes down, never the same way
    /// twice running. False when it is the ordinary way: through the air.
    pub(crate) fn ending(&mut self, v: &mut Actor, h: &Hit, dmg: f32, dir: f32, by: u32, push: f32) -> bool {
        self.lately.since += 1;
        let hard = matches!(h.react, React::Launch | React::Slam) || push > 4.2;
        let hero = self.find(by).filter(|i| self.actors[*i].team == 0).map(|i| self.actors[i].x);
        let pick = if hard {
            // Now and then one of them leaves the street altogether.
            // Not while anybody is about to do something the player must see.
            let page = hero.is_some() && self.live_foes() < 3 && !self.foes().any(|f| f.st == St::Attack) && self.lately.since > 11 && dmg > 9.0 && h.react == React::Launch && self.hush == 0 && self.rng.chance(0.4);
            if !page { return false } else { GLASS }
        } else {
            let n = self.rng.int(4) as u8;
            if n == self.lately.end { (n + 1) % 4 } else { n }
        };
        if !self.kits[v.kit].clip_ix.contains_key(ENDS[pick as usize].0) {
            return false;
        }
        if pick == GLASS {
            self.lately.since = 0;
        } else {
            self.lately.end = pick;
        }
        self.go_down(v, pick, dir * push);
        if pick == GLASS {
            // On the side of the page the hero is not using.
            v.face = if hero.unwrap_or(v.x) - self.cam > VIEW_W * 0.5 { -1.0 } else { 1.0 };
        }
        true
    }
    /// Starts one of [`ENDS`].
    pub fn go_down(&mut self, v: &mut Actor, way: u8, push: f32) {
        self.startle(v.x, v.z);
        v.end = way;
        v.st = St::Reel;
        v.t = 0;
        v.ct = 0.0;
        v.y = 0.0;
        v.vy = 0.0;
        v.vz = 0.0;
        v.vx = if way == GLASS { 0.0 } else { clamp(push, -2.6, 2.6) };
        v.clip = self.kits[v.kit].clip(ENDS[way as usize].0);
    }

    /// Rewards for whoever did the hurting.
    pub(crate) fn credit(&mut self, by: u32, dmg: f32, quiet: bool) {
        let data = self.data.clone();
        let t = &data.tuning;
        let Some(i) = self.find(by) else { return };
        let a = &mut self.actors[i];
        if a.team != 0 {
            return;
        }
        if !quiet {
            a.combo += 1;
            a.best = a.best.max(a.combo);
        }
        a.combo_t = t.combo_timeout;
        a.score += (dmg * (10.0 + a.combo.min(40) as f32 * 0.5)) as u32;
        a.meter = (a.meter + (t.meter.hit + dmg * t.meter.dmg) * a.mods.get("meter")).min(100.0);
        let back = (dmg * t.regain * a.mods.get("regain")).min(a.green);
        a.green -= back;
        a.hp += back;
    }

    pub(crate) fn bank_combo(&mut self, a: &mut Actor) {
        if a.combo >= 5 {
            a.score += a.combo * a.combo * 5;
        }
        a.combo = 0;
        a.combo_t = 0;
    }

    /// Hits on crates and barrels.
    pub(crate) fn smash(&mut self, i: usize, hi: usize, h: &Hit, rx: [f32; 2], ry: [f32; 2], zr: f32) -> bool {
        let (ax, az, face) = (self.actors[i].x, self.actors[i].z, self.actors[i].face);
        // What they always carry counts here as it does on people.
        let own = self.data.items.get(self.wields(&self.actors[i])).filter(|_| h.joint == Joint::Item && self.actors[i].item.is_none());
        let dmg = h.dmg + own.map_or(0.0, |d| d.dmg);
        let mut any = false;
        for k in 0..self.props.len() {
            let p = &self.props[k];
            let key = (hi as u8, p.id);
            let d = (p.x - ax) * face;
            let [w, deep] = self.data.items.get(&p.item).map(|d| d.half).unwrap_or_default();
            let (w, deep, top) = (w.max(16.0), deep + 4.0, if w > 0.0 { 110.0 } else { 60.0 });
            if self.actors[i].done.contains(&key) || (p.z - az).abs() > zr + deep || d + w < rx[0] || d - w > rx[1] || ry[0] > top || p.hp <= 0.0 {
                continue;
            }
            if w > 16.0 {
                // Where the blow lands on something this size.
                let (at, big) = (clamp(ax + face * (rx[0] + rx[1]) * 0.5, p.x - w, p.x + w), dmg >= 10.0);
                let to = [at, clamp((ry[0] + ry[1]) * 0.5, 16.0, 96.0), clamp(az, p.z - deep, p.z + deep)];
                self.actors[i].done.push(key);
                self.actors[i].stop = if big { 8 } else { 4 };
                self.batter(k, dmg, to, face, i);
                any = true;
                continue;
            }
            self.actors[i].done.push(key);
            self.actors[i].stop = 4;
            any = true;
            self.hurt_prop(k, dmg, ry[0].clamp(10.0, 44.0));
        }
        any
    }
    /// An explosion: hurts everybody, sets nothing apart.
    pub fn blast(&mut self, x: f32, z: f32, r: f32, dmg: f32, by: u32) {
        self.events.push(Ev::Burst { x, y: 26.0, z, r });
        self.events.push(Ev::Shake(12.0));
        self.sfx("boom", x);
        for i in 0..self.actors.len() {
            let v = &self.actors[i];
            if v.id == 0 || !v.hittable() {
                continue;
            }
            let d = ((v.x - x).powi(2) + ((v.z - z) * 1.8).powi(2)).sqrt();
            if d < r {
                let k = if v.team == 0 { 0.5 } else { 1.0 };
                let dir = if v.x >= x { 1.0 } else { -1.0 };
                let at = (v.x, 50.0, v.z);
                let h = Hit { react: React::Launch, lift: 6.8, push: 3.6, stop: 8, fx: "fire".into(), sfx: "".into(), ..Hit::default() };
                // Whoever set it off gets the credit; if that was nobody, a hero.
                let who = if v.team != 1 { 0 } else if by != 0 { by } else { self.heroes().find(|a| a.id != 0).map_or(0, |a| a.id) };
                self.lend(i, |w, v| w.wound(v, &h, dmg * k, dir, who, 9, at));
            }
        }
        for k in 0..self.props.len() {
            if self.props[k].hp > 0.0 && (self.props[k].x - x).abs() < r && !self.props[k].gone {
                self.props[k].hp = 0.5;
                self.hurt_prop(k, 20.0, 20.0);
            }
        }
    }
}

/// How long a blow stands still in the air, for both of them.
fn freeze(h: &Hit, dmg: f32, t: &Tuning) -> u32 {
    (((h.stop as f32 + dmg * FREEZE_DMG) * t.hitstop) as u32).min(FREEZE)
}
