//! What gives when a body does not: a raised shield that takes a blow and goes
//! back with it, and a boss who has had enough of being hit for now.

use crate::data::Brain;
use crate::sim::*;

impl World {
    /// The shield has taken it, and the whole of him goes back behind it: so far
    /// for an ordinary blow, up to twice that for a heavy one. `cost` is what it
    /// took out of the shield.
    pub(crate) fn jar(&mut self, v: &mut Actor, cost: f32, dir: f32) {
        let b = &self.data.tuning.block;
        v.stop = b.hold;
        v.jolt = 4.0;
        v.vx = 0.0;
        v.mind.rock = b.ticks;
        v.mind.give = dir * b.slide * (cost / 12.0).clamp(1.0, b.heavy.max(1.0));
        // Whatever he was about to do, he does it later.
        v.mind.act = 0;
        v.mind.cool = v.mind.cool.max(b.ticks);
        if let Some(&c) = self.kits[v.kit].clip_ix.get("blocked") {
            (v.clip, v.ct) = (c, 0.0);
        }
    }

    /// Heels in, sliding: most of the way at once, and then to a stop. True while
    /// it lasts. The shield stays up.
    pub(crate) fn sliding(&self, a: &mut Actor) -> bool {
        if a.mind.rock == 0 {
            return false;
        }
        a.mind.rock -= 1;
        // Shares of the way that add up to all of it: n, n-1, .. 1 of n(n+1)/2.
        let n = self.data.tuning.block.ticks as f32;
        a.vx = a.mind.give * (a.mind.rock + 1) as f32 / (n * (n + 1.0) * 0.5);
        a.vz = 0.0;
        a.st = St::Idle;
        true
    }

    /// How much of a blow a boss takes: nothing takes him past the next of his
    /// `floors` before he has had his say. The blow that gets there is the last
    /// of its string, whoever throws it.
    pub(crate) fn bottoms(&mut self, v: &mut Actor, dmg: f32) -> f32 {
        if let Some(left) = self.shared(v, dmg) {
            return left;
        }
        let Some(at) = self.kits[v.kit].def.brain.floors.get(v.mind.phase).filter(|_| v.boss && !self.calm) else { return dmg };
        let low = v.max_hp * at;
        if v.hp - dmg > low {
            return dmg;
        }
        // Out of reach while he gathers himself: no string of blows goes on for
        // nothing, and none of them keeps him from it.
        v.mind.owed = true;
        v.inv = v.inv.max(34);
        (v.hp - low).max(0.0)
    }

    /// He has had his say, or something better: the floors above him are done with.
    pub(crate) fn settle(&self, a: &mut Actor, br: &Brain) {
        a.mind.owed = false;
        while br.floors.get(a.mind.phase).is_some_and(|at| a.hp <= a.max_hp * at + 0.01) {
            a.mind.phase += 1;
        }
    }

    /// Whether a boss in the air has been kept there long enough: then he comes
    /// down, and nothing holds him up.
    pub(crate) fn drops_out(&self, v: &mut Actor) {
        let br = &self.kits[v.kit].def.brain;
        if v.boss && br.juggles > 0 && v.jug > br.juggles && v.hp > 0.0 {
            v.vy = v.vy.min(-2.0);
            v.inv = v.inv.max(30);
        }
    }

    /// The two things a boss does for the sake of the fight: a first blow that
    /// says who he is, announced, as soon as the talking is over; and an answer,
    /// in armour, whenever he has been beaten down to a floor or out of his
    /// guard. True if he does one of them now.
    pub(crate) fn has_a_say(&mut self, a: &mut Actor, br: &Brain, dx: f32) -> bool {
        if !a.boss {
            return false;
        }
        let first = !a.mind.opened && !br.opener.is_empty();
        if first && (!self.run.speak.is_empty() || a.mind.cool > 0) {
            return false;
        }
        let mv = if first {
            a.mind.opened = true;
            br.opener.clone()
        } else if a.mind.owed {
            self.settle(a, br);
            br.answer.clone()
        } else {
            return false;
        };
        (a.vx, a.vz) = (0.0, 0.0);
        a.face = if dx >= 0.0 { 1.0 } else { -1.0 };
        if !self.start(a, &mv) {
            return false;
        }
        a.poise = self.kits[a.kit].def.stats.poise;
        a.mind.cool = 40;
        a.mind.slot = true;
        self.swung = self.tick;
        true
    }
}
