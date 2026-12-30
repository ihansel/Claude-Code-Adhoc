//! Two heroes and one jaw. When both of them land a blow on the same body within
//! a breath of each other, the second one counts for more than the two of them:
//! the body leaves the ground, and takes along whoever stands behind it. From
//! both sides at once there is nowhere to go but up.

use crate::data::{Hit, React};
use crate::sim::*;

impl World {
    /// What a blow becomes if the other hero has only just landed one here.
    pub(crate) fn duet(&mut self, v: &mut Actor, h: &Hit, dmg: f32, dir: f32, by: u32, team: u8, at: (f32, f32, f32)) -> Option<(Hit, f32)> {
        let data = self.data.clone();
        let d = &data.tuning.duet;
        // A super has the page to itself, and a blow that does nothing is none.
        if team != 0 || v.team == 0 || d.window == 0 || dmg <= 0.0 || h.z >= 30.0 {
            return None;
        }
        let (who, when, from) = std::mem::replace(&mut v.duo, (by, self.tick, dir));
        let both = who != 0 && who != by && self.tick - when <= d.window as u64;
        if !both || self.tick < self.lately.duet + d.every as u64 {
            return None;
        }
        self.lately.duet = self.tick;
        v.duo = Default::default();
        let vice = from * dir < 0.0;
        let mut h = *h;
        h.react = React::Launch;
        h.bowl = true;
        h.stop = h.stop.max(13);
        h.shake = h.shake.max(6.0);
        (h.fx, h.sfx) = ("bang".into(), "hit_heavy".into());
        (h.push, h.lift) = if vice { (0.8, h.lift.max(d.lift + 2.4)) } else { (h.push.max(d.push), h.lift.max(d.lift)) };
        for a in self.actors.iter_mut().filter(|a| a.team == 0 && a.alive()) {
            a.meter = (a.meter + d.meter).min(100.0);
        }
        let say = if vice { &d.vice } else { &d.call };
        if !say.is_empty() {
            self.events.push(Ev::Text { x: at.0.clamp(self.cam + 90.0, self.cam + VIEW_W - 90.0), y: 150.0, z: v.z, text: say.clone(), kind: 2 });
        }
        self.sfx("duet", at.0);
        self.events.push(Ev::Ring { x: at.0, y: at.1, z: at.2, r: 110.0 });
        Some((h, dmg * d.dmg))
    }
}
