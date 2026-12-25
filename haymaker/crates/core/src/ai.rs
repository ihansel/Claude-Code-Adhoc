//! Enemy minds. The rule that makes a crowd fun instead of unfair: only a few
//! may attack at once, one from each side, and never on the same beat. The rest
//! stand in a ring where each can be told from the next, and wait their turn.

use crate::data::*;
use crate::kit::Kit;
use crate::sim::*;
use crate::stage::Phase;
use haymaker_forge::math::clamp;

/// How far apart two people stand on the page before they read as two.
const ELBOW: f32 = 66.0;
/// The nearest anybody waits. Closer is for whoever's turn it is.
const RING: f32 = 104.0;
/// Less than this between the hero and the edge of the page, and nobody goes there.
const PINCH: f32 = 80.0;
/// Where the ring stands in depth: behind the hero first, who must be seen.
const LANES: [f32; 4] = [-24.0, 20.0, -44.0, 38.0];
/// Ticks between two people starting a swing at the same hero.
const BEAT: u64 = 32;
/// Ticks before the end of `alone` at which they swallow.
const GULP: u32 = 24;
/// Ticks of quiet before the last of a gang notices that they are.
const LULL: u32 = 34;
/// Ticks before the end of `swipe` at which the thing is in the hand.
const SCOOP: u32 = 18;

impl World {
    pub fn think(&mut self, a: &mut Actor, kit: &Kit) {
        let br = &kit.def.brain;
        let t = self.data.tuning.clone();
        a.mind.age = a.mind.age.saturating_add(1);
        a.mind.cool = a.mind.cool.saturating_sub(1);
        if a.mind.slot {
            a.mind.slot_t += 1;
            if a.mind.slot_t > 200 && !br.boss {
                a.mind.slot = false;
                a.mind.cool = 50;
            }
        }
        a.mind.signal = a.mind.signal.saturating_sub(1);
        if let Some(x) = self.orphaned(a) {
            // Is that... is she...?
            (a.vx, a.vz, a.st, a.mind.slot, a.mind.act) = (0.0, 0.0, St::Idle, false, 0);
            a.face = if x >= a.x { 1.0 } else { -1.0 };
            self.set_clip(a, "idle");
            return;
        }
        self.threshold(a, br);
        if let Some((at, mv)) = br.once.get(a.mind.vowed).filter(|_| !self.calm) {
            if a.hp <= a.max_hp * at {
                a.mind.vowed += 1;
                (a.vx, a.vz) = (0.0, 0.0);
                self.start(a, mv);
                return;
            }
        }
        if br.flees > 0 && !self.calm {
            self.scram(a, kit);
            return;
        }

        // Feet planted while there is somebody on the line.
        if self.things.iter().any(|t| t.owner == a.id && t.team == a.team && t.hook != 0 && t.hook != BACK) {
            a.vx = 0.0;
            a.vz = 0.0;
            a.st = St::Idle;
            self.set_clip(a, "haul");
            return;
        }

        // Stick with one target, switch if another is much closer.
        let mut best = (f32::MAX, None);
        for h in self.actors.iter().filter(|h| h.id != 0 && h.team == 0 && h.alive()) {
            let d = (h.x - a.x).abs() + (h.z - a.z).abs() - if h.id == a.mind.target { 60.0 } else { 0.0 };
            if d < best.0 {
                best = (d, Some((h.id, h.x, h.z, h.by, h.st, h.face)));
            }
        }
        let Some((tid, tx, tz, tby, tst, tface)) = best.1 else {
            a.vx = 0.0;
            a.vz = 0.0;
            a.st = St::Idle;
            self.set_clip(a, "idle");
            return;
        };
        a.mind.target = tid;
        let (dx, dz) = (tx - a.x, tz - a.z);
        if self.calm {
            a.vx = 0.0;
            a.vz = 0.0;
            a.st = St::Idle;
            a.face = if dx > 0.0 { 1.0 } else { -1.0 };
            self.set_clip(a, "idle");
            return;
        }
        if self.hauls(a) {
            return;
        }
        let adx = dx.abs();
        let on_screen = a.x > self.cam + 10.0 && a.x < self.cam + VIEW_W - 10.0;
        let resting = matches!(tst, St::Down | St::GetUp | St::Dead | St::Enter | St::Pose | St::Thrown);

        // The belt under them is about to run out, and they know a remedy.
        if let Some(t) = br.tactics.iter().find(|t| t.mouth > 0.0).filter(|_| a.mind.signal == 0 && on_screen) {
            let hp = a.hp / a.max_hp.max(1.0);
            let v = self.belt(a.x, a.z).abs().max(1.0);
            if hp <= t.below && hp >= t.above && self.run.works.order.is_none() && self.mouth(a.x, a.z).is_some_and(|d| d < t.mouth * v && d > 0.0) {
                a.mind.signal = t.cool;
                (a.vx, a.vz) = (0.0, 0.0);
                a.face = if dx >= 0.0 { 1.0 } else { -1.0 };
                self.start(a, &t.mv);
                return;
            }
        }

        // The last one of a gang looks left, looks right, and understands.
        if a.mind.alone < LULL && !br.boss && self.forsaken() {
            // Not with somebody's fist in their face.
            let room = a.mind.act == 0 && on_screen && !resting && adx > ELBOW + 20.0;
            a.mind.alone += (a.mind.alone + 1 < LULL || room) as u32;
        }
        if a.mind.alone == LULL {
            a.mind.alone += 1;
            a.mind.slot = false;
            self.act(a, "alone");
            if !br.last.is_empty() {
                let n = self.rng.int(br.last.len() as u32) as usize;
                self.events.push(Ev::Bark(a.id, br.last[n].clone()));
            }
        }

        // A start, a jeer, a beckoning hand: things people do while they wait.
        if a.mind.act > 0 {
            a.mind.act -= 1;
            if a.mind.alone > LULL && kit.clip_ix.get("alone") == Some(&a.mind.play) {
                if a.mind.act == GULP {
                    self.events.push(Ev::Sfx("gulp".into(), a.x));
                }
                if a.mind.act == 0 {
                    // Nothing for it, then.
                    (a.mind.slot, a.mind.slot_t, a.mind.cool, a.mind.think) = (true, 0, 0, 0);
                }
            }
            a.vx *= 0.7;
            a.vz *= 0.7;
            a.st = St::Idle;
            a.face = if dx >= 0.0 { 1.0 } else { -1.0 };
            a.clip = a.mind.play;
            return;
        }

        // Step out of the way of a swing.
        if br.evade > 0.0 && tst == St::Attack && adx < 80.0 && dz.abs() < 14.0 && dx * tface < 0.0 && a.mind.think == 0 && self.rng.chance(br.evade * 0.16) {
            a.mind.gz = clamp(a.z + if a.z > self.depth() * 0.5 { -46.0 } else { 46.0 }, 0.0, self.depth());
            a.mind.gx = a.x - dx.signum() * 26.0;
            a.mind.think = 26;
            a.mind.drift = 1.7;
        }

        if a.mind.think > 0 {
            a.mind.think -= 1;
        } else {
            a.mind.think = 9 + self.rng.int(10);
            a.mind.drift = 1.0;
            if a.mind.side.abs() != 1.0 {
                a.mind.side = if dx > 0.0 { -1.0 } else { 1.0 };
            }
            let peers = |o: &&Actor| o.team == 1 && o.id != 0 && o.alive() && o.mind.target == tid;
            let slots = self.actors.iter().filter(peers).filter(|o| o.mind.slot).count();
            if !a.mind.slot && a.mind.cool == 0 && !resting && (br.boss || slots < t.attackers as usize) {
                let eager = 0.10 + br.nerve * 0.45 * (0.5 + t.aggression);
                if br.boss || self.rng.chance(eager) {
                    a.mind.slot = true;
                    a.mind.slot_t = 0;
                }
            }
            let lane = |s: f32| if s > 0.0 { self.cam + VIEW_W - 26.0 - tx } else { tx - self.cam - 26.0 };
            // Between the hero and the edge of the page there is no room for
            // anybody: whoever is there comes out, and nobody else goes in.
            let pinned = |s: f32| lane(s) < PINCH;
            if a.mind.slot && !resting {
                let near = if br.far > 0.0 { br.far } else { self.sweet(br) };
                // One from the left and one from the right: a pincer can be
                // read. A second pair of fists on one side only waits behind.
                a.mind.side = if dx > 0.0 { -1.0 } else { 1.0 };
                if pinned(a.mind.side) {
                    a.mind.side = -a.mind.side;
                }
                let taken = |s: f32| self.actors.iter().filter(peers).any(|o| o.mind.slot && o.mind.side == s && (o.mind.slot_t, a.id) > (a.mind.slot_t, o.id) && br.far <= 0.0);
                let mut back = 0.0;
                if taken(a.mind.side) {
                    if !taken(-a.mind.side) && lane(-a.mind.side) > 90.0 {
                        a.mind.side = -a.mind.side;
                    } else if pinned(-a.mind.side) && !br.boss {
                        // Only one side to come from, and it is taken: back in line.
                        a.mind.slot = false;
                        a.mind.cool = 24;
                    } else {
                        back = ELBOW;
                    }
                }
                a.mind.gx = tx + a.mind.side * (near + back);
                a.mind.gz = clamp(tz + self.rng.range(-5.0, 0.5), 1.0, self.depth() - 1.0);
            } else {
                // Even out the two sides, a man at a time.
                let on = |s: f32| self.actors.iter().filter(peers).filter(|o| o.id != a.id && o.mind.side == s).count();
                let free = !resting && !self.actors.iter().filter(peers).any(|o| o.id != a.id && (o.x - tx) * o.mind.side < 0.0);
                if free && on(a.mind.side) > on(-a.mind.side) + 1 && lane(-a.mind.side) > RING && self.rng.chance(0.5) {
                    a.mind.side = -a.mind.side;
                }
                if pinned(a.mind.side) {
                    a.mind.side = -a.mind.side;
                }
                let mut spot = self.post(a, br, tid, a.mind.side);
                if free && spot.0 > lane(a.mind.side) && lane(-a.mind.side) > lane(a.mind.side) {
                    a.mind.side = -a.mind.side;
                    spot = self.post(a, br, tid, a.mind.side);
                }
                let (far, row) = spot;
                // No room for a longer line: a second one, further back.
                let full = far > lane(a.mind.side).max(RING);
                let far = if full { RING + (far - RING) % (2.0 * ELBOW) } else { far };
                let mut off = if full { -58.0 } else { LANES[row % 4] };
                if tz + off < 2.0 || tz + off > self.depth() - 2.0 {
                    off = -off;
                }
                let (gx, gz) = (tx + a.mind.side * far, clamp(tz + off, 2.0, self.depth() - 2.0));
                // Once there, stay there. Milling about is what makes a crowd a blur.
                if (gx - a.mind.gx).abs() > 16.0 || (gz - a.mind.gz).abs() > 11.0 {
                    a.mind.gx = gx + self.rng.range(-5.0, 5.0);
                    a.mind.gz = gz;
                } else if a.st == St::Idle && on_screen {
                    self.fidget(a, resting);
                }
            }
        }

        // A shield takes a moment to bring round, which is the way past it.
        let want = if dx >= 0.0 { 1.0 } else { -1.0 };
        a.mind.turn = if a.guard > 0.0 && want != a.face { a.mind.turn + 1 } else { 0 };
        if a.guard <= 0.0 || a.mind.turn > 26 {
            a.face = want;
        }

        // Attack if a tactic fits right now.
        // One blow at a time, and none for somebody already on the way down.
        let beat = br.boss && !(br.fair && (tst == St::Fly || tst == St::Stun && tby != a.id)) || !br.boss && self.tick >= self.swung + BEAT && !matches!(tst, St::Fly | St::Stun);
        if a.face == want && a.mind.slot && a.mind.cool == 0 && on_screen && !resting && beat && dz.abs() < 11.0 {
            if let Some((n, cool)) = self.pick(a, br, adx) {
                self.swung = self.tick;
                a.mind.slot = br.boss;
                a.mind.slot_t = 0;
                let calm = 1.35 - t.aggression * 0.7;
                a.mind.cool = (cool as f32 * calm * self.rng.range(0.75, 1.25)) as u32;
                a.vx = 0.0;
                a.vz = 0.0;
                if br.tactics.iter().any(|t| t.trick && t.mv == n) {
                    a.mind.trick = n.clone();
                }
                self.start(a, &n);
                return;
            }
        }

        // Walk it, but never loiter where the heroes cannot follow.
        a.mind.gx = clamp(a.mind.gx, self.cam + 26.0, self.cam + VIEW_W - 26.0);
        a.mind.gz = clamp(a.mind.gz, 1.0, self.depth() - 1.0);
        let (mut gx, mut gz) = (a.mind.gx - a.x, a.mind.gz - a.z);
        let round = (a.mind.gx - tx) * (a.x - tx) < 0.0;
        if round || !a.mind.slot {
            // Nobody walks through the hero's light. Going round means round
            // the back, and stepping off first when that is not where you are.
            let back = tz > 36.0;
            let clear = if back { a.z < tz - 15.0 } else { a.z > tz + 17.0 };
            let out = if a.x >= tx { 1.0 } else { -1.0 };
            if round {
                gz = if back { tz - 40.0 } else { tz + 42.0 } - a.z;
            }
            let wall = (a.x + out * 90.0 - self.cam - VIEW_W * 0.5).abs() > VIEW_W * 0.5 + 50.0;
            if adx < 82.0 && !(round && clear) && !wall {
                gx = out * (88.0 - adx);
            }
        }
        // Something to kick, and time to get behind it.
        if let Some((x, z)) = self.underfoot(a, 130.0, 40.0).filter(|_| adx > 74.0 && br.tactics.iter().any(|t| t.loose)) {
            (gx, gz) = (x - (tx - a.x).signum() * 18.0 - a.x, z - a.z);
        }
        // Why walk, in a place like this?
        let mut borne = false;
        if br.rides && gx.abs() > 46.0 {
            if self.belt(a.x, a.z) * gx > 0.0 {
                (gx, gz, borne) = (0.0, 0.0, true);
            } else if let Some(z) = self.lift_for(a.x, a.z, gx) {
                (gx, gz) = (gx * 0.4, z - a.z);
            }
        }
        if br.rides && !borne {
            (gx, gz) = self.wary(a, (gx, gz));
        }
        let st = &kit.def.stats;
        let far = gx.abs() > 150.0;
        let run = br.runs && far;
        // In quickly when it is their turn, and no hurry to get back in line.
        // And back a step, smartly, from somebody on the floor.
        let gait = if round || a.mind.slot && !resting || resting && adx < RING { 1.35 } else if gx.abs() > 70.0 { 1.05 } else { 0.78 };
        let sp = if run { st.run * 0.85 } else { st.walk * gait } * a.mind.drift.max(1.0) * (0.5 + 0.5 * self.data.tuning.pace);
        let still = gx.abs() < 5.0 && gz.abs() < 4.0;
        if still {
            a.vx = 0.0;
            a.vz = 0.0;
            a.st = St::Idle;
            self.set_clip(a, if borne && kit.clip_ix.contains_key("ride") { "ride" } else { "idle" });
        } else {
            let vx = clamp(gx * 0.12, -sp, sp);
            let vz = clamp(gz * 0.12, -st.depth, st.depth) * a.mind.drift.max(1.0);
            a.vx += (vx - a.vx) * 0.25;
            a.vz += (vz - a.vz) * 0.25;
            a.st = St::Walk;
            if run {
                a.face = gx.signum();
            }
            self.set_clip(a, if run { "run" } else { "walk" });
        }
    }

    /// Is this one the last of a gang of three or more, with nobody to come and
    /// nobody still in the air?
    fn forsaken(&self) -> bool {
        self.run.phase == Phase::Fight
            && self.run.queue.is_empty()
            && self.run.def.encounters.get(self.run.enc).is_some_and(|e| self.run.wave >= e.waves.len() && e.waves.iter().map(|w| w.len()).sum::<usize>() > 2)
            && !self.actors.iter().any(|o| o.id != 0 && o.team == 1 && !o.gone && (o.hp > 0.0 && self.kits[o.kit].def.brain.flees == 0 || matches!(o.st, St::Fly | St::Thrown)))
    }

    /// Where somebody waits on side `s`: how far off, and which place in line.
    /// Those who like to be close stand close, and nobody stands in anybody.
    fn post(&self, a: &Actor, br: &Brain, tid: u32, s: f32) -> (f32, usize) {
        let key = |ring: f32, id: u32| ring * 1000.0 + id as f32;
        let mine = key(br.ring, a.id);
        let (mut far, mut row, mut last) = (RING - ELBOW, 0, f32::MIN);
        loop {
            // The next in line after `last`, up to and including me.
            let mut next = (mine, br.ring);
            for o in self.actors.iter().filter(|o| o.team == 1 && o.id != 0 && o.alive() && !o.mind.slot && o.mind.side == s && o.mind.target == tid && o.st != St::Enter) {
                let ring = self.kits[o.kit].def.brain.ring;
                let k = key(ring, o.id);
                if k > last && k < next.0 {
                    next = (k, ring);
                }
            }
            far = (far + ELBOW).max(next.1);
            if next.0 == mine {
                return (far, row);
            }
            last = next.0;
            row += 1;
        }
    }

    /// Waiting is acting too. One at a time, or it is a chorus line.
    fn fidget(&mut self, a: &mut Actor, floored: bool) {
        if self.actors.iter().any(|o| o.team == 1 && o.id != 0 && o.mind.act > 0) && !floored {
            return;
        }
        if self.rng.chance(if floored { 0.45 } else { 0.10 }) {
            let n = if floored || self.rng.chance(0.4) { "jeer" } else { "dare" };
            self.act(a, n);
        }
    }

    /// Plays a clip through while waiting, if this fighter has it.
    pub fn act(&self, a: &mut Actor, clip: &str) {
        let k = &self.kits[a.kit];
        if let Some(&c) = k.clip_ix.get(clip) {
            a.mind.play = c;
            a.mind.act = k.clips[c].total;
            a.clip = c;
            a.ct = 0.0;
        }
    }

    /// Somebody's friend has just been sent flying: whoever is near and not
    /// busy jumps.
    pub fn startle(&mut self, x: f32, z: f32) {
        for i in 0..self.actors.len() {
            let o = &self.actors[i];
            if o.id == 0 || o.team != 1 || !o.alive() || o.boss || !matches!(o.st, St::Idle | St::Walk) || o.mind.slot || o.guard > 0.0 {
                continue;
            }
            if (o.x - x).abs() < 170.0 && (o.z - z).abs() < 70.0 && self.rng.chance(0.7) {
                let mut o = std::mem::take(&mut self.actors[i]);
                self.act(&mut o, "flinch");
                self.actors[i] = o;
            }
        }
    }

    /// Somebody who came for the loot, not for the fight.
    fn scram(&mut self, a: &mut Actor, kit: &Kit) {
        let st = &kit.def.stats;
        let (lo, hi) = (self.cam, self.cam + VIEW_W);
        let leaving = a.mind.age > kit.def.brain.flees || self.run.phase != crate::stage::Phase::Fight && !self.still;
        if leaving {
            let out = if a.x < (lo + hi) * 0.5 { -1.0 } else { 1.0 };
            if a.mind.side.abs() != 2.0 {
                a.mind.side = out * 2.0;
                if !a.mind.sack.is_empty() {
                    self.events.push(Ev::Bark(a.id, kit.def.brain.barks.last().map(|b| b.1.clone()).unwrap_or("HA!".into())));
                }
            }
            a.mind.gx = if a.mind.side > 0.0 { hi + 90.0 } else { lo - 90.0 };
            a.mind.gz = a.z;
            if a.x < lo - 40.0 || a.x > hi + 40.0 {
                a.gone = true;
                return;
            }
            a.mind.age = GONE;
        } else {
            // Anything lying about goes into the sack.
            let loot = |t: &Thing| t.team == 9 && !t.gone && t.age > 40 && t.y < 2.0 && t.x > lo + 24.0 && t.x < hi - 24.0;
            let kinds = |d: &ItemDef| d.kind == "food" || d.kind == "cash";
            let find = (0..self.things.len()).filter(|i| loot(&self.things[*i]) && self.data.items.get(&self.things[*i].item).is_some_and(kinds)).min_by_key(|i| (self.things[*i].x - a.x).abs() as i32);
            let near = |t: &Thing, r: f32| (t.x - a.x).abs() < r && (t.z - a.z).abs() < 14.0;
            // Bent over it: that is the moment to hit him.
            if a.mind.act > 0 {
                a.mind.act -= 1;
                a.vx *= 0.8;
                a.vz *= 0.8;
                if a.mind.act == SCOOP && kit.clip_ix.get("swipe") == Some(&a.mind.play) {
                    if let Some(i) = find.filter(|i| near(&self.things[*i], 40.0)) {
                        self.things[i].gone = true;
                        a.mind.sack.insert(0, self.things[i].item.clone());
                        self.sfx("coin", a.x);
                        a.mind.think = 0;
                    }
                }
                a.st = St::Walk;
                a.clip = a.mind.play;
                return;
            }
            let foe = self.actors.iter().filter(|h| h.id != 0 && h.team == 0 && h.alive()).min_by_key(|h| ((h.x - a.x).abs() + (h.z - a.z).abs()) as i32).map(|h| (h.x, h.z));
            if a.mind.think > 0 {
                a.mind.think -= 1;
            } else {
                a.mind.think = 8;
                if let Some(i) = find {
                    (a.mind.gx, a.mind.gz) = (self.things[i].x, self.things[i].z);
                } else if let Some((hx, hz)) = foe {
                    let close = (hx - a.x).abs() < 120.0;
                    let there = (a.mind.gx - a.x).abs() < 14.0;
                    if close || there {
                        // Off to the roomier side, round the back if need be.
                        let side = if hx - lo > hi - hx { lo + 30.0 } else { hi - 30.0 };
                        a.mind.gx = side + self.rng.range(-10.0, 10.0);
                        a.mind.gz = if (side - a.x) * (hx - a.x) > 0.0 { if hz > self.depth() * 0.5 { 4.0 } else { self.depth() - 4.0 } } else { self.rng.range(6.0, self.depth() - 6.0) };
                    }
                }
            }
            if let Some(i) = find.filter(|i| near(&self.things[*i], 34.0)) {
                a.face = if self.things[i].x < a.x { -1.0 } else { 1.0 };
                self.act(a, "swipe");
                if a.mind.act > 0 {
                    return;
                }
                // No clip for it: it is simply gone.
                self.things[i].gone = true;
                a.mind.sack.insert(0, self.things[i].item.clone());
                self.sfx("coin", a.x);
                a.mind.think = 0;
            }
        }
        let (gx, gz) = (a.mind.gx - a.x, a.mind.gz - a.z);
        let sp = st.run * (0.5 + 0.5 * self.data.tuning.pace);
        a.vx += (clamp(gx * 0.2, -sp, sp) - a.vx) * 0.22;
        a.vz += (clamp(gz * 0.2, -st.depth * 2.2, st.depth * 2.2) - a.vz) * 0.25;
        if a.vx.abs() > 0.4 {
            a.face = a.vx.signum();
        }
        a.st = St::Walk;
        // Slow to start and slow to stop, or he would twitch between the two.
        let still = if kit.clip_ix.get("run") == Some(&a.clip) { 0.4 } else { 1.0 };
        self.set_clip(a, if a.vx.abs() + a.vz.abs() < still { "idle" } else { "run" });
    }

    /// The distance at which most of this fighter's close attacks work.
    fn sweet(&self, br: &Brain) -> f32 {
        let mut s = 0.0;
        let mut n = 0.0;
        for t in &br.tactics {
            s += (t.min * 0.35 + t.max * 0.65) * t.weight;
            n += t.weight;
        }
        if n > 0.0 {
            (s / n).min(120.0)
        } else {
            40.0
        }
    }

    /// The nearest weapon lying about within that much of them.
    fn underfoot(&self, a: &Actor, dx: f32, dz: f32) -> Option<(f32, f32)> {
        let lies = |t: &&Thing| t.team == 9 && !t.gone && t.y < 4.0 && (t.x - a.x).abs() < dx && (t.z - a.z).abs() < dz && self.data.items.get(&t.item).is_some_and(|d| d.kind == "weapon");
        self.things.iter().filter(lies).map(|t| (t.x, t.z)).min_by(|p, q| (p.0 - a.x).abs().total_cmp(&(q.0 - a.x).abs()))
    }

    fn pick(&mut self, a: &Actor, br: &Brain, adx: f32) -> Option<(String, u32)> {
        let hp = a.hp / a.max_hp.max(1.0);
        // Crowded for too long? Swing from wherever you are.
        let fed_up = a.mind.slot_t > 80 && adx < 40.0;
        // Close work starts at arm's length: the step in is part of the blow.
        let spare = (self.data.tuning.room - 48.0).max(0.0);
        let loose = self.underfoot(a, 52.0, 18.0).is_some();
        // Nothing that would still be going on under the press.
        let room = self.mouth(a.x, a.z).map_or(f32::MAX, |d| d / self.belt(a.x, a.z).abs());
        let brief = |t: &Tactic| {
            let k = &self.kits[a.kit];
            k.move_ix.get(&t.mv).map(|m| &k.moves[*m]).is_none_or(|m| ((m.windup + k.clips[k.clip(&m.clip)].total) as f32) < room)
        };
        let fit: Vec<&Tactic> = br.tactics.iter().filter(|t| self.apt(a, t) && (!t.loose || loose) && (!br.rides || brief(t)) && (adx >= t.min || fed_up) && adx <= t.max + if t.max < 100.0 { spare } else { 0.0 } && hp <= t.below && hp >= t.above).collect();
        // Armed goons use what they carry.
        if a.item.is_some() && adx < 62.0 {
            let k = &self.kits[a.kit].def.binds;
            let n = if k.swing.is_empty() { &k.stab } else { &k.swing };
            if !n.is_empty() && self.rng.chance(0.75) {
                return Some((n.clone(), 80));
            }
        }
        let sum: f32 = fit.iter().map(|t| t.weight).sum();
        if sum <= 0.0 {
            return None;
        }
        let mut r = self.rng.range(0.0, sum);
        for t in &fit {
            r -= t.weight;
            if r <= 0.0 {
                return Some((t.mv.clone(), t.cool));
            }
        }
        fit.last().map(|t| (t.mv.clone(), t.cool))
    }

    fn threshold(&mut self, a: &mut Actor, br: &Brain) {
        let hp = a.hp / a.max_hp.max(1.0);
        if let Some((at, line)) = br.barks.get(a.mind.barked) {
            if hp <= *at {
                a.mind.barked += 1;
                self.events.push(Ev::Bark(a.id, line.clone()));
            }
        }
        if let Some((at, cue)) = br.cues.get(a.mind.cued) {
            if hp <= *at {
                a.mind.cued += 1;
                self.raise(cue);
            }
        }
        if let Some((at, who, n)) = br.calls.get(a.mind.called).cloned() {
            if hp <= at {
                a.mind.called += 1;
                for i in 0..n {
                    let from = if !br.send.is_empty() { &br.send } else if i % 2 == 0 { "left" } else { "right" };
                    self.spawn(&Spawn { who: who.clone(), from: from.into(), hp: 0.7, ..Spawn::default() });
                }
            }
        }
    }
}
