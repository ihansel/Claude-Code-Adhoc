//! Enemy minds. The rule that makes a crowd fun instead of unfair: only a few
//! may attack at once, one from each side, and never on the same beat. The rest
//! stand in a ring where each can be told from the next, and wait their turn.

use crate::data::*;
use crate::kit::Kit;
use crate::sim::*;
use crate::stage::Phase;
use haymaker_forge::exact;
use haymaker_forge::math::clamp;

/// Ticks before the end of `alone` at which they swallow.
const GULP: u32 = 24;
/// Ticks before the end of `swipe` at which the thing is in the hand.
const SCOOP: u32 = 18;

/// Whether somebody is standing in line, rather than fighting or on the floor.
fn waits(o: &Actor) -> bool {
    !o.mind.slot && matches!(o.st, St::Idle | St::Walk | St::Run | St::Land)
}

impl World {
    /// How much further out this fight reaches than a page is wide: nothing for
    /// four of them, all of `mob.wing` for seven.
    pub fn wing(&self) -> f32 {
        // Where the floor ends there is nowhere to stand.
        if self.run.brink[1] > self.run.brink[0] {
            return 0.0;
        }
        let n = self.actors.iter().filter(|o| o.id != 0 && o.team == 1 && o.alive() && !o.boss).count() as f32;
        self.data.tuning.mob.wing * clamp((n - 4.0) / 3.0, 0.0, 1.0)
    }

    /// Whether a fight wants its next group: with one more standing than it says
    /// itself (`overlap`, and `crowding` on top), so that there is no end of a
    /// fight in the middle of one. Whoever lies on the floor is nobody to fight:
    /// the next ones do not wait for them to get up.
    pub(crate) fn wanted(&self, e: &Encounter) -> bool {
        if self.run.wave == 0 {
            return true;
        }
        let left = self.live_foes();
        let up = self.actors.iter().filter(|a| a.team == 1 && a.alive() && !matches!(a.st, St::Down | St::Fly | St::GetUp | St::Thrown)).count();
        if e.overlap == 0 {
            // Somebody who is to be met alone, until there is little left of him.
            let early = self.data.tuning.mob.early;
            return left == 0 || left == 1 && self.foes().any(|a| a.hp > 0.0 && a.hp < a.max_hp * early);
        }
        left.min(up + if left > 2 { left } else { 0 }) <= (e.overlap + self.data.tuning.crowding) as usize
    }

    /// Whether whoever comes now had better run: hardly anybody is there.
    pub(crate) fn thin(&self) -> bool {
        self.run.phase == Phase::Fight && self.actors.iter().filter(|o| o.id != 0 && o.team == 1 && o.alive() && o.st != St::Enter).count() <= 2
    }

    pub fn think(&mut self, a: &mut Actor, kit: &Kit) {
        let br = &kit.def.brain;
        // Held on to, not copied: this runs for everybody, every tick.
        let data = self.data.clone();
        let t = &data.tuning;
        let m = &t.mob;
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
        if self.sliding(a) {
            return;
        }
        if let Some((at, mv)) = br.once.get(a.mind.vowed).filter(|_| !self.calm) {
            if a.hp <= a.max_hp * at {
                a.mind.vowed += 1;
                self.settle(a, br);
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
        // All of them, not a shoulder: a blow nobody could see coming is no fight.
        let on_screen = a.x > self.cam + 36.0 && a.x < self.cam + VIEW_W - 36.0;
        if on_screen && self.has_a_say(a, br, dx) {
            return;
        }
        let mut resting = matches!(tst, St::Down | St::GetUp | St::Dead | St::Enter | St::Pose | St::Thrown);
        // With a hose coming through at neck height nobody else swings: held up
        // by one and reaped by the other would be no fault of the player's.
        resting |= self.run.tether.as_ref().is_some_and(|t| matches!(t.haul, crate::tether::Haul::Brace | crate::tether::Haul::Run)) || self.due(a.id);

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

        // Nobody is left but him: then he comes, and he comes now. No circling, no
        // waiting for a turn, and what he thinks of it he says on the way.
        let sole = !br.boss && !self.actors.iter().any(|o| o.id != 0 && o.team == 1 && o.alive() && self.kits[o.kit].def.brain.flees == 0);
        if sole && a.mind.alone == 0 && self.forsaken() {
            a.mind.alone = 1;
            if !br.last.is_empty() {
                let n = self.rng.int(br.last.len() as u32) as usize;
                self.events.push(Ev::Bark(a.id, br.last[n].clone()));
            }
        }
        if sole && !resting {
            a.mind.act = 0;
            a.mind.cool = a.mind.cool.min(m.sole).saturating_sub(1);
            (a.mind.slot, a.mind.think) = (true, a.mind.think.min(2));
        } else if a.mind.alone == 1 && resting && a.mind.act == 0 && on_screen && adx > 72.0 {
            // The hero is on the floor, and nobody hits anybody there. So that is
            // the moment to look left, look right, and understand.
            a.mind.alone = 2;
            self.act(a, "alone");
        }

        // Somebody on the floor gets the floor: whoever stands over them, or
        // between them and whoever is watching, stops what he is doing and goes.
        if resting && !a.boss && a.free() && adx < 100.0 && (dz.abs() < 36.0 || dz < 0.0 && dz > -70.0) && (a.mind.gx - a.x).abs() < 20.0 {
            a.mind.act = 0;
            a.mind.think = 0;
        }

        // A start, a jeer, a beckoning hand: things people do while they wait.
        if a.mind.act > 0 {
            a.mind.act -= 1;
            if a.mind.act == GULP && kit.clip_ix.get("alone") == Some(&a.mind.play) {
                self.events.push(Ev::Sfx("gulp".into(), a.x));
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

        let hot = t.press > 0 && !br.boss && self.tick > self.swung + t.press as u64;
        // The same goes for whoever has the stage to themselves, a little later:
        // people came to see them do something.
        let vain = t.press > 0 && br.boss && !resting && self.tick > self.swung + t.press as u64;
        if vain {
            a.mind.cool = a.mind.cool.saturating_sub(6);
            a.mind.think = a.mind.think.min(3);
        }
        // One or two of them are no gang, and nobody is waiting for his turn:
        // there is nothing to stand about for.
        let few = t.press > 0 && !br.boss && !resting && self.actors.iter().filter(|o| o.team == 1 && o.id != 0 && o.alive()).count() <= 2;
        if few {
            a.mind.cool = a.mind.cool.saturating_sub(3);
            a.mind.think = a.mind.think.min(4);
        }
        if hot && !a.mind.slot && a.mind.act == 0 {
            // They have all seen that nobody is doing anything.
            a.mind.think = a.mind.think.min(5);
            a.mind.cool = a.mind.cool.saturating_sub(3);
        }
        if a.mind.think > 0 {
            a.mind.think -= 1;
        } else {
            a.mind.think = if a.mind.slot && !br.boss && t.press > 0 { 4 } else { 9 + self.rng.int(10) };
            a.mind.drift = 1.0;
            if a.mind.side.abs() != 1.0 {
                a.mind.side = if dx > 0.0 { -1.0 } else { 1.0 };
            }
            let peers = |o: &&Actor| o.team == 1 && o.id != 0 && o.alive() && o.mind.target == tid;
            let mob = self.actors.iter().filter(peers).count();
            // Whoever is in the middle of a blow has not finished his turn either:
            // so many at one hero at once, and never one more.
            let slots = self.actors.iter().filter(peers).filter(|o| o.mind.slot || o.st == St::Attack).count();
            if !a.mind.slot && a.mind.cool == 0 && !resting && (br.boss || slots < t.attackers as usize) {
                let eager = 0.36 + br.nerve * 0.45 * (0.5 + t.aggression);
                // Whoever stands nearest on his side goes: nobody has to push
                // through his own friends to get there.
                let line: Vec<&Actor> = self.actors.iter().filter(peers).filter(|o| o.id != a.id && o.mind.side == a.mind.side && waits(o)).collect();
                let first = hot || few || br.far > 0.0 || self.place(a, &line, tx, tid).1 == 0;
                if br.boss || first && (hot || few || self.rng.chance(eager)) {
                    a.mind.slot = true;
                    a.mind.slot_t = 0;
                }
            }
            // A friend is being beaten on this side: not through him.
            let shut = |s: f32| self.actors.iter().filter(peers).any(|o| o.id != a.id && matches!(o.st, St::Hit | St::Stun | St::Reel) && (o.x - tx) * s > 0.0 && (o.x - tx).abs() < 100.0);
            let wing = self.wing();
            let lane = |s: f32| wing + if s > 0.0 { self.cam + VIEW_W - 26.0 - tx } else { tx - self.cam - 26.0 };
            // Between the hero and the edge of the page there is no room for
            // anybody: whoever is there comes out, and nobody else goes in.
            let pinned = |s: f32| lane(s) < m.pinch;
            if a.mind.slot && !resting {
                let near = if br.far > 0.0 { br.far } else { self.sweet(br) };
                // One from the left and one from the right: a pincer can be
                // read. A second pair of fists on one side only waits behind.
                a.mind.side = if dx > 0.0 { -1.0 } else { 1.0 };
                if pinned(a.mind.side) && !sole {
                    a.mind.side = -a.mind.side;
                }
                let taken = |s: f32| self.actors.iter().filter(peers).any(|o| o.mind.side == s && br.far <= 0.0 && (o.st == St::Attack || o.mind.slot && (o.mind.slot_t, a.id) > (a.mind.slot_t, o.id)));
                if taken(a.mind.side) {
                    if !taken(-a.mind.side) && lane(-a.mind.side) > 90.0 {
                        a.mind.side = -a.mind.side;
                    } else if !br.boss {
                        // Only one side to come from, and it is taken: back in line.
                        a.mind.slot = false;
                        a.mind.cool = 24;
                        a.mind.think = 0;
                        return;
                    }
                }
                // Not through a friend who is being beaten: from the other side.
                if !br.boss && br.far <= 0.0 && shut(a.mind.side) && !shut(-a.mind.side) && !taken(-a.mind.side) && lane(-a.mind.side) > m.pinch {
                    a.mind.side = -a.mind.side;
                }
                a.mind.gx = tx + a.mind.side * if mob > 2 && shut(a.mind.side) && !br.boss { near.max(br.ring + m.rear) } else { near };
                a.mind.gz = clamp(tz + self.rng.range(-5.0, 0.5), 1.0, self.depth() - 1.0);
            } else {
                // The hero has walked past: then this is the side, unless there are
                // more here already. Nobody runs round him just to get back.
                let count = |s: f32| self.actors.iter().filter(peers).filter(|o| o.id != a.id && o.mind.side == s && waits(o)).count();
                if (a.x - tx) * a.mind.side < 0.0 && count(-a.mind.side) <= count(a.mind.side) && !pinned(-a.mind.side) {
                    a.mind.side = -a.mind.side;
                }
                let (gx, gz) = self.spot(a, (tx, tz), tid, lane(-1.0), lane(1.0));
                a.mind.side = if gx >= tx { 1.0 } else { -1.0 };
                // Once there, stay there. Milling about is what makes a crowd a blur.
                if gx != a.mind.gx || gz != a.mind.gz {
                    a.mind.gx = gx;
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
        let beat = br.boss && !(br.fair && (tst == St::Fly || tst == St::Stun && tby != a.id)) || !br.boss && self.tick >= self.swung + t.beat as u64 && !matches!(tst, St::Fly | St::Stun | St::Hit);
        if a.face == want && a.mind.slot && a.mind.cool == 0 && on_screen && !resting && beat && dz.abs() < 12.5 {
            if let Some((n, cool)) = self.pick(a, br, adx) {
                self.swung = self.tick;
                a.mind.slot = br.boss;
                a.mind.slot_t = 0;
                let calm = 1.35 - t.aggression * 0.7;
                a.mind.cool = (cool as f32 * calm * self.rng.range(0.75, 1.25)) as u32;
                a.vx = 0.0;
                a.vz = 0.0;
                if br.tactics.iter().any(|t| t.trick && t.mv == n) {
                    a.mind.trick = Name::of(&n);
                }
                self.start(a, &n);
                return;
            }
        }

        // Too far for that, but not too far for a run at it.
        let near = self.sweet(br);
        if a.face == want && a.mind.slot && a.mind.cool == 0 && on_screen && !resting && beat && !br.boss && br.far <= 0.0 && t.rush > 0.0 && a.st != St::Land && dz.abs() < if sole { 60.0 } else { 44.0 } && (if dz.abs() > 12.0 { -8.0 } else { 6.0 }..t.rush * if sole { 2.0 } else if few || hot { 1.5 } else { 1.0 }).contains(&(adx - near)) {
            if let Some((n, cool)) = self.pick(a, br, near).filter(|p| self.kits[a.kit].move_ix.get(&p.0).is_some_and(|m| self.kits[a.kit].moves[*m].shot.is_none())) {
                self.swung = self.tick;
                a.mind.slot = false;
                a.mind.slot_t = 0;
                a.mind.cool = (cool as f32 * (1.35 - t.aggression * 0.7) * self.rng.range(0.75, 1.25)) as u32;
                (a.vx, a.vz) = (0.0, 0.0);
                self.start(a, &n);
                a.mind.rush = (adx - near).max(8.0);
                return;
            }
        }

        // Somebody that big does not walk round anybody. The hero has gone past?
        // Then he turns, and comes from here.
        if vain && a.mind.slot && br.far <= 0.0 {
            if (a.mind.gx - tx) * (a.x - tx) < 0.0 {
                a.mind.gx = 2.0 * tx - a.mind.gx;
            }
            a.mind.gz = tz;
        }
        // Walk it, but never loiter where the heroes cannot follow.
        a.mind.gx = clamp(a.mind.gx, self.cam + 26.0 - self.wing(), self.cam + VIEW_W - 26.0 + self.wing());
        a.mind.gz = clamp(a.mind.gz, 1.0, self.depth() - 1.0);
        let (mut gx, mut gz) = (a.mind.gx - a.x, a.mind.gz - a.z);
        let round = (a.mind.gx - tx) * (a.x - tx) < 0.0;
        if round || !a.mind.slot {
            // Nobody walks through the hero's light. Going round means round
            // the back, and stepping off first when that is not where you are.
            // Behind him if there is any floor there: who passes in front of
            // a hero hides them, and the bigger the worse.
            let back = tz > 22.0;
            let clear = if back { a.z < tz - 15.0 } else { a.z > tz + 17.0 };
            let out = if a.x >= tx { 1.0 } else { -1.0 };
            if round {
                gz = if back { (tz - 40.0).max(1.0) } else { tz + 52.0 } - a.z;
            }
            let wall = (a.x + out * 90.0 - self.cam - VIEW_W * 0.5).abs() > VIEW_W * 0.5 + 50.0;
            if adx < 82.0 && !(round && clear) && !wall {
                gx = out * (88.0 - adx);
            }
        }
        // Nobody waits like a cardboard cut-out: each paces about his own spot,
        // stops, looks, and paces back, to a beat of his own.
        if !a.mind.slot && !a.boss && !round && !resting && waits(a) && adx > 92.0 && gx.abs() < t.prowl * 2.2 && gz.abs() < t.prowl * 1.6 {
            let beat = 150.0 + (a.id * 37 % 70) as f32;
            let s = exact::sin(self.tick as f32 / beat * std::f32::consts::TAU + a.id as f32 * 2.4);
            let s = clamp(s * 1.9, -1.0, 1.0) * t.prowl;
            gx += s * if (a.x + s - tx).abs() < 100.0 { 0.0 } else { 1.0 };
            gz += clamp(exact::cos(self.tick as f32 / (beat * 1.37) * std::f32::consts::TAU + a.id as f32) * 1.7, -1.0, 1.0) * t.prowl * 0.45;
        }
        let turn = a.mind.slot && !resting && !br.boss && t.press > 0;
        // Eyes open on the way there: round whoever stands in it, round whoever
        // lies in it, and no treading on the heels of whoever is walking ahead.
        let mut brake = 1.0f32;
        if !a.boss {
            let go = if gx >= 0.0 { 1.0 } else { -1.0 };
            for o in self.actors.iter().filter(|o| o.id != 0 && o.team == 1 && !o.gone && o.y <= 0.0) {
                let (ox, oz) = ((o.x - a.x) * go, o.z - a.z);
                let floored = matches!(o.st, St::Down | St::GetUp | St::Reel);
                // The last few steps to a blow are straight ones.
                if turn && !round && adx < 120.0 || ox < -20.0 || ox > 86.0 || oz.abs() > if floored { 24.0 } else { 36.0 } || !floored && !waits(o) && !o.mind.slot {
                    continue;
                }
                if !floored && gx.abs() < ox + 40.0 {
                    // He is where I am going, or nearly: after him, then.
                    if ox > 0.0 && ox < 74.0 && !a.mind.slot {
                        brake = brake.min(if ox < 56.0 { 0.0 } else { 0.4 });
                    }
                    continue;
                }
                if floored && gx.abs() < 6.0 && ox.abs() > 50.0 {
                    continue;
                }
                // Behind him, where he hides nobody, unless there is no room for it.
                let by = if floored { 27.0 } else { 40.0 };
                let to = if o.z > by + 2.0 && (a.z <= o.z || o.z + by > self.depth()) { o.z - by } else { o.z + by };
                gz = clamp(to, 1.0, self.depth() - 1.0) - a.z;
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
        let gait = if turn && (sole || hot || round || adx > 130.0) { 2.1 } else if vain && adx > 70.0 { 1.9 } else if round || a.mind.slot && !resting || resting && adx < br.ring { 1.8 } else if adx < 76.0 || self.tick < self.awe && !a.mind.slot && gx * dx < 0.0 { 1.9 } else if gx.abs() > 70.0 { 1.05 } else { 0.78 };
        let sp = if run { st.run * 0.85 } else { st.walk * gait } * a.mind.drift.max(1.0) * (0.5 + 0.5 * self.data.tuning.pace);
        let still = gx.abs() < 5.0 && gz.abs() < 4.0;
        if still {
            a.vx = 0.0;
            a.vz = 0.0;
            a.st = St::Idle;
            // Whoever has not been called stands easy, each in their own way, and
            // only picks it up again when it is their turn or the fight comes
            // to them: hands that are up are hands to watch.
            let easy = t.ease > 0.0 && !a.mind.slot && !a.boss && !resting && adx > if a.clip == kit.clip("relax") { t.ease - 26.0 } else { t.ease };
            self.set_clip(a, if borne && kit.clip_ix.contains_key("ride") { "ride" } else if easy { "relax" } else { "idle" });
        } else {
            let vx = clamp(gx * 0.12, -sp, sp) * if adx < 76.0 || round || resting && adx < br.ring { 1.0 } else { brake };
            // Up or down into the hero's lane is the last step before a blow, and
            // the one that is not to be dawdled over.
            let quick = if vain { 2.4 } else if turn { 1.7 } else { 1.0 };
            let vz = clamp(gz * 0.12 * quick, -st.depth * quick, st.depth * quick) * a.mind.drift.max(1.0);
            a.vx += (vx - a.vx) * 0.25;
            a.vz += (vz - a.vz) * 0.25;
            a.st = St::Walk;
            if run {
                a.face = gx.signum();
            }
            // Nobody whose turn it is not crouches about the street: he strolls,
            // and it is the crouch that says who is coming.
            let easy = t.ease > 0.0 && !a.mind.slot && !a.boss && !resting && a.mind.drift <= 1.0 && adx > if a.clip == kit.clip("walk") { 116.0 } else { 98.0 } && kit.clip_ix.contains_key("stroll");
            self.set_clip(a, if run { "run" } else if easy { "stroll" } else { "walk" });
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

    /// Where somebody waits among those who wait on the same side: how far off,
    /// and which place in line. They stand in the order they came in, so nobody
    /// has to cross anybody to get there, and each as far from the next as the
    /// two of them are wide.
    fn place(&self, a: &Actor, line: &[&Actor], tx: f32, tid: u32) -> (f32, usize) {
        let wide = |o: &Actor| self.kits[o.kit].half;
        let key = |o: &Actor| ((o.x - tx) * a.mind.side).max(0.0);
        let mut before: Vec<&&Actor> = line.iter().filter(|o| (key(o), o.id) < (key(a), a.id)).collect();
        before.sort_by(|p, q| (key(p), p.id).partial_cmp(&(key(q), q.id)).unwrap());
        // Somebody is about to swing over there: leave him the room for it.
        let busy = self.actors.iter().any(|o| o.id != 0 && o.id != a.id && o.team == 1 && o.alive() && o.mind.target == tid && o.mind.side == a.mind.side && (o.mind.slot || o.st == St::Attack));
        let m = &self.data.tuning.mob;
        let mut far = self.kits[a.kit].def.brain.ring + if busy { m.rear } else { 0.0 } + if self.tick < self.awe { m.gasp } else { 0.0 };
        for (i, o) in before.iter().enumerate() {
            // Two who stand on different lanes may stand closer: there is floor
            // between them.
            let air = m.elbow * 0.75;
            far += air + wide(o) + before.get(i + 1).map_or(wide(a), |n| wide(n));
        }
        (far, before.len())
    }

    /// Where to wait. Whoever has a good place keeps it, and whoever has not
    /// takes the nearest one that is free: a crowd that shuffles every time the
    /// hero takes a step walks through itself all day. `left` and `right` are how
    /// much floor there is either side of the hero.
    fn spot(&self, a: &Actor, (tx, tz): (f32, f32), tid: u32, left: f32, right: f32) -> (f32, f32) {
        let wide = |o: &Actor| self.kits[o.kit].half;
        let others: Vec<&Actor> = self.actors.iter().filter(|o| o.id != 0 && o.id != a.id && o.team == 1 && !o.gone && o.mind.target == tid).collect();
        let m = &self.data.tuning.mob;
        let near = self.kits[a.kit].def.brain.ring + if self.tick < self.awe { m.gasp } else { 0.0 };
        let far = self.depth();
        // Better shoulder to shoulder than over somebody on the floor.
        let floor = self.find(tid).is_some_and(|i| matches!(self.actors[i].st, St::Down | St::GetUp));
        let crush = if floor { 14.0 } else { 4.0 };
        // Two or three of them stay close; only a crowd needs the whole street.
        let n = others.iter().filter(|o| waits(o)).count() as f32;
        let reach = near + n * if n > 2.0 { 44.0 } else { 26.0 };
        let cost = |x: f32, z: f32| -> f32 {
            let (side, d) = (if x >= tx { 1.0 } else { -1.0 }, (x - tx).abs());
            let mut c = (x - a.x).abs() + (z - a.z).abs() * 0.8 + (d - near).max(0.0) * 0.35 + (d - reach).max(0.0) * 1.3 + (near - d).max(0.0) * crush;
            // To the other side is a walk round the hero.
            if (a.x - tx) * side < 0.0 {
                c += 90.0;
            }
            // The hero's own lane is for whoever's turn it is.
            c += (1.0 - (z - tz).abs() / 22.0).max(0.0) * 40.0;
            // And nobody waits between the hero and whoever is watching.
            if z > tz + 6.0 && d < 150.0 {
                c += 70.0;
            }
            for o in &others {
                if matches!(o.st, St::Down | St::GetUp | St::Reel | St::Dead) {
                    if (o.x - x).abs() < 56.0 && (o.z - z).abs() < 28.0 {
                        c += 60.0;
                    }
                    continue;
                }
                // Where they are going, if they are going anywhere.
                let (ox, oz) = if waits(o) { (o.mind.gx, o.mind.gz) } else { (o.x, o.z) };
                let sep = wide(a) + wide(o) + m.elbow;
                let twin = if o.kit == a.kit { 1.25 } else { 1.0 };
                let k = 1.0 - (ox - x).abs() / sep;
                if k > 0.0 {
                    c += k * twin * if (oz - z).abs() < 30.0 { 260.0 } else { 150.0 };
                }
                if (ox - tx) * side > 0.0 {
                    c += 16.0;
                }
            }
            c
        };
        let mut best = (f32::MAX, (a.mind.gx, a.mind.gz));
        let mut look = |x: f32, z: f32, keep: f32| {
            let d = if x >= tx { right } else { left };
            if (x - tx).abs() > d.max(m.pinch) && d >= m.pinch || d < m.pinch {
                return;
            }
            let c = cost(x, z) - keep;
            if c < best.0 {
                best = (c, (x, z));
            }
        };
        // What they have, or are on the way to, is worth a good deal.
        look(a.mind.gx, a.mind.gz, 70.0);
        look(a.x, clamp(a.z, 2.0, far - 2.0), 30.0);
        for side in [-1.0, 1.0] {
            for i in 0..9 {
                for lane in [0.05, 0.35, 0.65, 0.95] {
                    look(tx + side * (near + i as f32 * 26.0), far * lane, 0.0);
                }
            }
        }
        best.1
    }

    /// Waiting is acting too. One at a time, or it is a chorus line. In a crowd
    /// now and then one of them comes in as if it were his turn, and thinks
    /// better of it: a ring that only stands there threatens nobody.
    fn fidget(&mut self, a: &mut Actor, floored: bool) {
        let mob = self.actors.iter().filter(|o| o.id != 0 && o.team == 1 && o.alive()).count();
        if mob > 3 && !floored && !a.boss && self.tick >= self.awe && self.rng.chance(0.20) {
            a.mind.gx -= a.mind.side * self.rng.range(26.0, 40.0);
            a.mind.think = 16;
            a.mind.drift = 1.9;
            return;
        }
        // One turn at a time, and two in a crowd: a chorus line is not a threat.
        let turns = self.actors.iter().filter(|o| o.team == 1 && o.id != 0 && o.mind.act > 0).count();
        if turns > (mob > 4) as usize && !floored {
            return;
        }
        if self.rng.chance(if floored { 0.45 } else if mob > 4 { 0.42 } else { 0.26 }) {
            let n = if floored { "jeer" } else { ["jeer", "dare", "limber", "spar", "goad"][self.rng.int(5) as usize] };
            // Nobody does what the one beside them is doing.
            if self.actors.iter().any(|o| o.mind.act > 0 && Some(&o.mind.play) == self.kits[o.kit].clip_ix.get(n)) {
                return;
            }
            self.act(a, n);
            if a.mind.act > 0 {
                self.events.push(Ev::Cry(a.id, match n {
                    "jeer" => "cry_laugh",
                    "spar" => "cry_hup",
                    _ => "cry_hey",
                }));
            }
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
            if o.id == 0 || o.team != 1 || !o.alive() || o.boss || !matches!(o.st, St::Idle | St::Walk) || o.guard > 0.0 {
                continue;
            }
            let (dx, slot) = (o.x - x, o.mind.slot);
            let close = dx.abs() < 115.0;
            if dx.abs() < 170.0 && (o.z - z).abs() < 70.0 && (close || !slot && self.rng.chance(0.7)) {
                let mut o = std::mem::take(&mut self.actors[i]);
                self.act(&mut o, "flinch");
                if close {
                    // And back: a blow like that opens the ring, and whoever
                    // threw it stands in the middle of it, to be seen.
                    let out = self.actors.iter().find(|h| h.id != 0 && h.team == 0 && h.alive()).map_or(dx, |h| o.x - h.x);
                    o.vx = if out >= 0.0 { 1.0 } else { -1.0 } * self.data.tuning.recoil * (1.0 - dx.abs() / 230.0);
                }
                if slot {
                    // Whose turn it is gets over it sooner.
                    o.mind.act = 13;
                }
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
            (s / n).min(120.0).max(self.data.tuning.mob.reach)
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
                // Several ways to put it, and never two of them in chorus.
                let ways: Vec<&str> = line.split('|').collect();
                let say = ways[self.rng.int(ways.len() as u32) as usize];
                self.events.push(Ev::Bark(a.id, say.into()));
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
