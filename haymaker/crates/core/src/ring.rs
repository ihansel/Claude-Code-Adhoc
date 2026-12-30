//! Everybody who is in a super takes part in it. While one with a `ring` runs,
//! whoever is near stands where they can be counted, one beside the other and
//! turn about in front and behind, and reels at every blow, whoever it
//! lands on. Nobody goes down before the last one.

use crate::data::{Joint, Ring};
use crate::sim::{Actor, St, World, VIEW_W};

/// How fast they are shoved to their places, a tick.
const SHOVE: f32 = 6.5;
/// What reeling looks like, one after the other: no two neighbours alike.
const REELS: [&str; 4] = ["hit_high", "hit_low", "hit_turn", "hit_out"];

fn takes_part(o: &Actor) -> bool {
    o.id != 0 && o.team == 1 && !o.boss && !o.gone && o.hp > 0.0 && o.y <= 0.0 && matches!(o.st, St::Idle | St::Walk | St::Run | St::Attack | St::Hit | St::Stun)
}

impl World {
    /// Whose ring it is, and how it is drawn.
    fn ring_of(&self) -> Option<(usize, Ring)> {
        let i = self.find(self.super_by)?;
        let a = &self.actors[i];
        let r = self.kits[a.kit].moves.get(a.mv).filter(|_| a.st == St::Attack)?.ring?;
        (a.ct < r.to).then_some((i, r))
    }

    /// Everybody to their places.
    pub(crate) fn muster(&mut self) {
        self.ringed.who.clear();
        let Some((i, r)) = self.ring_of() else {
            self.ringed.blows = 0;
            return;
        };
        let (x, z, face) = (self.actors[i].x, self.actors[i].z, self.actors[i].face);
        let far = self.depth();
        for side in [face, -face] {
            let mut line: Vec<(f32, usize)> = self.actors.iter().enumerate().filter(|(_, o)| takes_part(o) && ((o.x - x) * side > 0.0 || o.x == x && side == face) && (o.x - x).abs() < r.reach).map(|(k, o)| ((o.x - x).abs(), k)).collect();
            line.sort_by(|a, b| a.0.total_cmp(&b.0));
            // As far as the page goes, and closer together if there are many.
            let room = if side > 0.0 { self.cam + VIEW_W - 24.0 - x } else { x - self.cam - 24.0 };
            let step = r.step.min(((room - r.first) / line.len().max(1) as f32).max(12.0));
            for (n, (_, k)) in line.iter().enumerate() {
                let o = &mut self.actors[*k];
                self.ringed.who.push(o.id);
                if o.stop > 0 {
                    continue;
                }
                // The first is in front of the fist. The rest take turns behind
                // and before, away from whichever edge of the street is near.
                let lane = match n {
                    0 => 0.0,
                    n if n % 2 == 1 => -r.lane,
                    _ => r.lane,
                };
                let lane = if z + lane < 0.0 { r.lane * 2.0 } else if z + lane > far { -r.lane * 2.0 } else { lane };
                let to = x + side * (r.first + step * n as f32);
                o.x += (to - o.x).clamp(-SHOVE, SHOVE);
                o.z += (z + lane - o.z).clamp(-SHOVE * 0.6, SHOVE * 0.6);
                (o.vx, o.vz) = (0.0, 0.0);
            }
        }
        self.ripple(i, &r);
    }

    /// Whether somebody is being kept on their feet for the last blow of it.
    pub(crate) fn spared(&self, v: &Actor) -> bool {
        self.ringed.who.contains(&v.id) && self.ring_of().is_some()
    }

    /// Every blow that is thrown is felt by all of them, found or not.
    fn ripple(&mut self, i: usize, r: &Ring) {
        let a = &self.actors[i];
        let hits = &self.kits[a.kit].moves[a.mv].hits;
        let n = hits.iter().filter(|h| h.joint != Joint::Around && a.ct >= h.at as f32).count();
        if n <= self.ringed.blows {
            return;
        }
        self.ringed.blows = n;
        let h = &hits[n - 1];
        let (x, by, dmg, stop) = (a.x, a.id, h.dmg * r.share, h.stop);
        for k in 0..self.actors.len() {
            let o = &self.actors[k];
            // Whoever has just had all of it needs no more.
            let had = o.by == by && o.t <= 1 && o.st == St::Hit;
            if had || !takes_part(o) || !self.ringed.who.contains(&o.id) {
                continue;
            }
            let clip = self.kits[o.kit].clip(REELS[(n + o.id as usize) % REELS.len()]);
            let o = &mut self.actors[k];
            o.hp = (o.hp - dmg).max(1.0);
            (o.st, o.t, o.ct, o.clip) = (St::Hit, 0, 0.0, clip);
            (o.touch, o.by, o.stop) = (r.stun, by, o.stop.max(stop));
            o.jolt = 4.0;
            o.face = if x >= o.x { 1.0 } else { -1.0 };
            o.mind.slot = false;
            o.mind.act = 0;
        }
    }
}
