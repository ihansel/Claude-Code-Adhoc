//! Enemy minds. The rule that makes a crowd fun instead of unfair: only a few
//! may attack at once. The rest circle, look for your back, and wait their turn.

use crate::data::*;
use crate::kit::Kit;
use crate::sim::*;
use haymaker_forge::math::clamp;

impl World {
    pub fn think(&mut self, a: &mut Actor, kit: &Kit) {
        let br = &kit.def.brain;
        let t = self.data.tuning.clone();
        a.mind.age += 1;
        a.mind.cool = a.mind.cool.saturating_sub(1);
        if a.mind.slot {
            a.mind.slot_t += 1;
            if a.mind.slot_t > 200 && !br.boss {
                a.mind.slot = false;
                a.mind.cool = 50;
            }
        }
        self.threshold(a, br);

        // Stick with one target, switch if another is much closer.
        let mut best = (f32::MAX, None);
        for h in self.actors.iter().filter(|h| h.id != 0 && h.team == 0 && h.alive()) {
            let d = (h.x - a.x).abs() + (h.z - a.z).abs() - if h.id == a.mind.target { 60.0 } else { 0.0 };
            if d < best.0 {
                best = (d, Some((h.id, h.x, h.z, h.y, h.st, h.face)));
            }
        }
        let Some((tid, tx, tz, _, tst, tface)) = best.1 else {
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
        let adx = dx.abs();
        let on_screen = a.x > self.cam + 10.0 && a.x < self.cam + VIEW_W - 10.0;
        let resting = matches!(tst, St::Down | St::GetUp | St::Dead | St::Enter | St::Pose | St::Thrown);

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
            if a.mind.side == 0.0 || self.rng.chance(0.06) {
                a.mind.side = if dx > 0.0 { -1.0 } else { 1.0 };
            }
            // Surround: if this side is crowded, go round.
            let mine = self.actors.iter().filter(|o| o.team == 1 && o.id != 0 && o.alive() && o.mind.side == a.mind.side).count();
            let other = self.actors.iter().filter(|o| o.team == 1 && o.id != 0 && o.alive() && o.mind.side == -a.mind.side).count();
            if mine >= other + 2 && self.rng.chance(0.5) {
                a.mind.side = -a.mind.side;
            }
            let slots = self.actors.iter().filter(|o| o.team == 1 && o.id != 0 && o.alive() && o.mind.slot && o.mind.target == tid).count();
            if !a.mind.slot && a.mind.cool == 0 && !resting && (br.boss || slots < t.attackers as usize) {
                let eager = 0.10 + br.nerve * 0.45 * (0.5 + t.aggression);
                if br.boss || self.rng.chance(eager) {
                    a.mind.slot = true;
                    a.mind.slot_t = 0;
                }
            }
            let jitter = self.rng.range(-18.0, 18.0);
            if a.mind.slot && !resting {
                let near = if br.far > 0.0 { br.far } else { self.sweet(br) };
                // Close in on whichever side is nearer once committed.
                let side = if dx > 0.0 { -1.0 } else { 1.0 };
                a.mind.gx = tx + side * near;
                a.mind.gz = tz + self.rng.range(-3.0, 3.0);
            } else {
                a.mind.gx = tx + a.mind.side * (br.ring + (a.id * 37 % 5) as f32 * 13.0 - 20.0 + jitter * 1.4);
                a.mind.gz = clamp(tz + jitter * 1.8 + if (a.id & 1) == 0 { 22.0 } else { -22.0 }, 4.0, self.depth() - 2.0);
                // When crossing to the other side, give the hero a wide berth.
                if (a.mind.gx - tx) * (a.x - tx) < 0.0 && dz.abs() < 26.0 {
                    a.mind.gz = clamp(tz + if a.z > tz { 42.0 } else { -42.0 }, 0.0, self.depth());
                }
            }
        }

        a.face = if dx >= 0.0 { 1.0 } else { -1.0 };

        // Attack if a tactic fits right now.
        if a.mind.slot && a.mind.cool == 0 && on_screen && !resting && dz.abs() < 11.0 {
            if let Some((n, cool)) = self.pick(a, br, adx) {
                a.mind.slot = br.boss;
                a.mind.slot_t = 0;
                let calm = 1.35 - t.aggression * 0.7;
                a.mind.cool = (cool as f32 * calm * self.rng.range(0.75, 1.25)) as u32;
                a.vx = 0.0;
                a.vz = 0.0;
                self.start(a, &n);
                return;
            }
        }

        // Walk it, but never loiter where the heroes cannot follow.
        a.mind.gx = clamp(a.mind.gx, self.cam + 26.0, self.cam + VIEW_W - 26.0);
        a.mind.gz = clamp(a.mind.gz, 1.0, self.depth() - 1.0);
        let (gx, gz) = (a.mind.gx - a.x, a.mind.gz - a.z);
        let st = &kit.def.stats;
        let far = gx.abs() > 150.0;
        let run = br.runs && far;
        let sp = if run { st.run * 0.85 } else { st.walk * if a.mind.slot { 1.0 } else { 0.72 } } * a.mind.drift.max(1.0) * (0.5 + 0.5 * self.data.tuning.pace);
        let still = gx.abs() < 5.0 && gz.abs() < 4.0;
        if still {
            a.vx = 0.0;
            a.vz = 0.0;
            a.st = St::Idle;
            self.set_clip(a, "idle");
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

    fn pick(&mut self, a: &Actor, br: &Brain, adx: f32) -> Option<(String, u32)> {
        let hp = a.hp / a.max_hp.max(1.0);
        // Crowded for too long? Swing from wherever you are.
        let fed_up = a.mind.slot_t > 80 && adx < 40.0;
        let fit: Vec<&Tactic> = br.tactics.iter().filter(|t| (adx >= t.min || fed_up) && adx <= t.max && hp <= t.below && hp >= t.above).collect();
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
        if let Some((at, who, n)) = br.calls.get(a.mind.called).cloned() {
            if hp <= at {
                a.mind.called += 1;
                for i in 0..n {
                    let from = if i % 2 == 0 { "left" } else { "right" };
                    self.spawn(&Spawn { who: who.clone(), from: from.into(), hp: 0.7, ..Spawn::default() });
                }
            }
        }
    }
}
