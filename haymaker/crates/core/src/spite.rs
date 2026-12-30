//! Somebody is beaten and still in the air. Whoever keeps them there is doing it
//! for the look of the thing, and is paid for it: so much for every blow more, and
//! with the last of them the body goes the length of the street, through anybody
//! who stands in it, and drops what it had on it.

use crate::data::{Hit, React};
use crate::sim::*;

/// The least time between two blows that count as two, in ticks.
const APART: u64 = 7;

impl World {
    /// What a blow becomes that lands on somebody who has had enough. `None` if
    /// it is a blow like any other.
    pub(crate) fn spite(&mut self, v: &mut Actor, h: &Hit, dmg: f32, by: u32, team: u8, at: (f32, f32, f32)) -> Option<Hit> {
        let data = self.data.clone();
        let s = &data.tuning.spite;
        let flies = v.st == St::Fly && v.y > 4.0 && !v.lost;
        if s.blows == 0 || team != 0 || v.team != 1 || v.boss || v.hp > 0.0 || !flies || dmg <= 0.0 || h.z >= 30.0 || self.tick < v.spite.1 + APART {
            return None;
        }
        let i = self.find(by).filter(|i| self.actors[*i].team == 0)?;
        v.spite = (v.spite.0 + 1, self.tick);
        let n = v.spite.0;
        if n > s.blows {
            return None;
        }
        if n < s.blows {
            let pay = s.pay * n;
            self.actors[i].score += pay;
            self.events.push(Ev::Text { x: at.0, y: at.1 + 26.0, z: v.z + 2.0, text: format!("+{pay}"), kind: 0 });
            self.sfx("coin", at.0);
            return None;
        }
        self.actors[i].score += s.last;
        self.actors[i].meter = (self.actors[i].meter + s.meter).min(100.0);
        let x = at.0.clamp(self.cam + 100.0, self.cam + VIEW_W - 100.0);
        self.events.push(Ev::Text { x, y: 156.0, z: v.z, text: s.call.clone(), kind: 2 });
        self.sfx("spite", at.0);
        if self.data.items.contains_key(&s.drop) {
            let id = self.drop_item(&s.drop, 1, v.x, v.z);
            if let Some(t) = self.things.iter_mut().find(|t| t.id == id) {
                (t.y, t.vy) = (at.1, 4.2);
            }
        }
        let mut h = *h;
        (h.react, h.bowl) = (React::Launch, true);
        (h.push, h.lift) = (s.push, 4.4);
        (h.stop, h.shake) = (h.stop.max(14), h.shake.max(8.0));
        (h.fx, h.sfx) = ("bang".into(), "hit_heavy".into());
        Some(h)
    }
}
