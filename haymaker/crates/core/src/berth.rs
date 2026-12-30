//! Room in depth. Two bodies on the same spot are one lump on the page whatever
//! they are doing, and shoving sideways does not help those who may not go
//! sideways: whoever is held, whoever is in the middle of a blow, whoever is
//! getting up. A step deeper into the street always does.

use crate::sim::*;
use haymaker_forge::math::clamp;

impl World {
    /// Two of a gang who stand, reel, get up or go down on nearly the same spot
    /// part until there is a lane between them. Whoever is busy stays where they
    /// are and the other makes all of the room.
    pub(crate) fn berth(&mut self) {
        let m = &self.data.tuning.mob;
        let (lane, close) = (m.lane, m.close);
        if lane <= 0.0 || self.hush > 0 {
            return;
        }
        let far = self.depth();
        let here = |o: &Actor| o.id != 0 && o.team == 1 && !o.gone && !o.lost && o.y <= 4.0 && !matches!(o.st, St::Enter | St::Tinned | St::Pose | St::Dead | St::Thrown);
        // Not to be moved: in hand, in a blow, in the freeze of one, or lying there.
        let fixed = |o: &Actor| o.boss || o.stop > 0 || matches!(o.st, St::Held | St::Attack) || o.st == St::Down && o.t > 22;
        // A string of blows that has found three of them goes on finding three:
        // whoever reels next to somebody who reels steps aside half as far.
        let reels = |o: &Actor| matches!(o.st, St::Hit | St::Stun);
        for i in 0..self.actors.len() {
            for k in i + 1..self.actors.len() {
                let (a, b) = (&self.actors[i], &self.actors[k]);
                if !here(a) || !here(b) || self.ringed.who.contains(&a.id) && self.ringed.who.contains(&b.id) {
                    continue;
                }
                let lane = if reels(a) && reels(b) { lane * 0.5 } else { lane };
                let (dx, dz) = (b.x - a.x, b.z - a.z);
                if dx.abs() >= close || dz.abs() >= lane {
                    continue;
                }
                let (p, q) = match (fixed(a), fixed(b)) {
                    (true, true) => continue,
                    (true, false) => (0.0, 1.0),
                    (false, true) => (1.0, 0.0),
                    _ => (0.5, 0.5),
                };
                // Of two in one place the later comer goes behind: he hides nobody there.
                let mut way = if dz.abs() > 0.5 { dz.signum() } else { -1.0 };
                // At the kerb there is only one way to go.
                let (za, zb) = (a.z, b.z);
                if way > 0.0 && q > 0.0 && zb > far - 2.0 && za < lane && p == 0.0 || way < 0.0 && q > 0.0 && zb < 2.0 && p == 0.0 {
                    way = -way;
                }
                if way > 0.0 && p > 0.0 && za < 2.0 && q == 0.0 || way < 0.0 && p > 0.0 && za > far - 2.0 && q == 0.0 {
                    way = -way;
                }
                let step = ((lane - dz.abs()) * 0.3).clamp(0.4, 2.2);
                self.actors[i].z = clamp(za - way * step * p, 0.0, far);
                self.actors[k].z = clamp(zb + way * step * q, 0.0, far);
            }
        }
    }

    /// The fastest a body may still be going up from here: no higher than the
    /// `lid`, or it is off the page, behind the health bars, and nobody knows
    /// what is going on.
    pub(crate) fn lid(&self, a: &mut Actor) {
        let t = &self.data.tuning;
        if t.lid > 0.0 && a.vy > 0.0 && !a.lost {
            a.vy = a.vy.min((2.0 * self.weigh(a) * (t.lid - a.y).max(0.0)).sqrt());
        }
    }
    /// What draws a tumbling body down, on the way up.
    pub(crate) fn weigh(&self, a: &Actor) -> f32 {
        let t = &self.data.tuning;
        t.gravity * (1.0 + a.jug as f32 * t.juggle_weight) * (0.85 + 0.15 * self.kits[a.kit].def.stats.weight)
    }
    /// Ticks until a body at this height, going up this fast, is back down.
    pub(crate) fn aloft(&self, y: f32, vy: f32, pull: f32) -> f32 {
        let t = &self.data.tuning;
        let drop = pull * t.drop.max(0.1);
        let y = y.max(0.0);
        if vy <= 0.0 {
            return (vy + (vy * vy + 2.0 * drop * y).sqrt()) / (drop * t.air_speed);
        }
        (vy / pull + (2.0 * (y + vy * vy / (2.0 * pull)) / drop).sqrt()) / t.air_speed
    }
}
