//! Where the page looks: ahead of whoever is walking, and no further than a
//! fight has room.

use super::*;

/// How far a fight at the end of its room is looked after, in units.
pub const PAST: f32 = 110.0;

impl World {
    pub(super) fn follow(&mut self) {
        let up: Vec<(f32, f32)> = self.heroes().filter(|h| h.alive() && h.st != St::Enter).map(|h| (h.x, h.face)).collect();
        let next = self.run.def.encounters.get(self.run.enc).map(|e| e.x).unwrap_or(self.run.def.length - VIEW_W);
        if !up.is_empty() {
            let n = up.len() as f32;
            let mean = up.iter().map(|u| u.0).sum::<f32>() / n;
            let lead = up.iter().map(|u| u.1).sum::<f32>() / n * 34.0;
            let (lo, hi) = match self.run.phase {
                Phase::Roam => (self.cam, next.max(self.cam)),
                // A fight has a room, and the room has some give.
                _ => {
                    let (give, end) = (self.data.tuning.give, (self.run.def.length - VIEW_W).max(0.0));
                    let hi = (self.run.right - VIEW_W).max(self.run.left);
                    // Not as far as the next one, or that would begin on top of it.
                    let then = self.run.def.encounters.get(self.run.enc + 1).map_or(end, |e| if e.x > self.run.left { e.x - 12.0 } else { end });
                    ((self.run.left - give).max(0.0).min(self.run.left), (hi + give).min(end).min(then).max(hi))
                }
            };
            let want = clamp(mean + lead - VIEW_W * if self.run.phase == Phase::Roam { 0.42 } else { 0.5 }, lo, hi);
            self.cam += clamp((want - self.cam) * 0.09, -5.0, 5.0);
            if (want - self.cam).abs() < 0.3 {
                self.cam = want;
            }
            let fight = self.run.phase == Phase::Fight;
            // Beyond a brink there is nothing underfoot, but plenty to look at.
            let airy = self.run.brink[1] > 0.0;
            let past = |stuck: bool, spare: f32| if fight && stuck { if airy { PAST } else { clamp(spare, 0.0, PAST) } } else { 0.0 };
            self.run.past = [past(self.cam <= lo + 2.0, self.cam), past(self.cam >= hi - 2.0, self.run.def.length - VIEW_W - self.cam)];
        }
    }
}
