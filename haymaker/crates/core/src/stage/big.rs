//! Things as big as a car: in the way, to be taken apart, and by when.

use super::*;

impl World {
    /// Big things are in the way.
    pub(super) fn bulk(&mut self) {
        for k in 0..self.props.len() {
            let p = &self.props[k];
            let Some(d) = self.data.items.get(&p.item).filter(|d| d.half[0] > 0.0) else { continue };
            let (px, pz, w, deep) = (p.x, p.z, d.half[0] + 12.0, d.half[1]);
            let far = self.depth();
            for a in &mut self.actors {
                let (dx, dz) = (a.x - px, a.z - pz);
                let (ox, oz) = (w - dx.abs(), deep - dz.abs());
                if ox <= 0.0 || oz <= 0.0 || a.y > 74.0 || a.st == St::Enter {
                    continue;
                }
                // Out by the nearest side that has room to stand.
                let side = if dz >= 0.0 { 1.0 } else { -1.0 };
                let z = pz + side * deep;
                if oz * 3.0 < ox && z >= 0.0 && z <= far {
                    a.z = z;
                } else {
                    a.x += if dx >= 0.0 { ox } else { -ox };
                }
            }
        }
    }

    /// Damage to something big, in points, where it was hit.
    pub fn batter(&mut self, k: usize, dmg: f32, at: [f32; 3], dir: f32, by: usize) {
        let [x, y, z] = at;
        let item = self.props[k].item.clone();
        let def = self.data.items.get(&item).cloned().unwrap_or_default();
        let was = def.worn(self.props[k].hp);
        self.props[k].hp = (self.props[k].hp - dmg).max(0.0);
        self.props[k].jolt = if dmg >= 10.0 { 8 } else { 5 };
        self.actors[by].score += (dmg * 20.0) as u32;
        let power = clamp(dmg / 16.0, 0.35, 1.0);
        self.events.push(Ev::Hit { x, y, z: z + 2.0, dir, fx: def.fx.clone(), power, dmg, team: 9 });
        self.sfx(&def.sfx, x);
        let now = def.worn(self.props[k].hp);
        if now == was {
            return;
        }
        // It gives.
        self.events.push(Ev::Break { x, y: 60.0, z: z + 4.0, item: item.clone() });
        self.sfx("glass", x);
        self.sfx("crate", x);
        if self.props[k].hp > 0.0 {
            self.events.push(Ev::Shake(7.0));
            self.actors[by].stop = 10;
            return;
        }
        let (px, pz) = (self.props[k].x, self.props[k].z);
        self.actors[by].stop = 16;
        self.sfx("boom", px);
        self.events.push(Ev::Burst { x: px, y: 40.0, z: pz, r: def.half[0] });
        self.events.push(Ev::Shake(14.0));
        self.events.push(Ev::Flash(0.8));
        self.events.push(Ev::Slow(34));
    }

    /// The clock of a bonus round.
    pub(super) fn bonus(&mut self) {
        let def = self.run.def.clone();
        let Some(b) = &def.bonus else { return };
        if self.run.phase != Phase::Roam {
            return;
        }
        if !self.run.begun {
            self.run.begun = true;
            self.run.clock = (b.seconds * 60.0) as u32;
        }
        let data = self.data.clone();
        let left: f32 = self.props.iter().filter(|p| data.items.get(&p.item).is_some_and(|d| d.half[0] > 0.0)).map(|p| p.hp).sum();
        if self.run.after == 0 {
            // The first moments are for reading the call.
            if self.run.t > 70 && left > 0.0 {
                self.run.clock = self.run.clock.saturating_sub(1);
                let c = self.run.clock;
                if c > 0 && c <= 300 && c % 60 == 0 {
                    self.sfx("count", self.cam + VIEW_W * 0.5);
                }
            }
            if left > 0.0 && self.run.clock > 0 {
                return;
            }
            self.run.won = left <= 0.0;
            if self.run.won {
                let n = b.score + b.spare * (self.run.clock / 60);
                for a in self.actors.iter_mut().filter(|a| a.team == 0) {
                    a.score += n;
                }
            }
        }
        self.run.after += 1;
        let scene = if self.run.won { &b.win } else { &b.lose };
        if self.run.after == 100 && !scene.is_empty() {
            self.paused = true;
            self.events.push(Ev::Scene(scene.clone()));
        }
        if self.run.after > 104 {
            self.run.phase = Phase::Clear;
            self.run.t = 0;
        }
    }
}
