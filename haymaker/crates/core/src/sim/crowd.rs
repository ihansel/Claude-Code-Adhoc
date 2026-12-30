//! Room for everybody: nobody stands inside anybody else.

use super::*;

impl World {
    /// Bodies keep a little room between them, on the page above all: a step
    /// deeper into the street hardly shows, a step to the side does.
    /// A fight has a clear front: whoever is only waiting and has ended up
    /// between it and the viewer gets out of the picture, to the nearer side.
    pub(crate) fn clear(&mut self) {
        for h in 0..self.actors.len() {
            let o = &self.actors[h];
            if o.id == 0 || o.team != 0 || !o.alive() {
                continue;
            }
            // From the hero to whoever they are busy with.
            let (z, mut lo, mut hi) = (o.z, o.x, o.x);
            for v in self.actors.iter().filter(|v| v.team == 1 && v.id != 0 && v.by == o.id && matches!(v.st, St::Hit | St::Stun | St::Held | St::Attack) && (v.x - o.x).abs() < 130.0) {
                (lo, hi) = (lo.min(v.x), hi.max(v.x));
            }
            for e in self.actors.iter_mut().filter(|e| e.team == 1 && e.id != 0 && e.free() && !e.mind.slot && !e.boss && e.z > z + 6.0) {
                let wide = 44.0 + self.kits[e.kit].half;
                let (l, r) = (e.x - (lo - wide), hi + wide - e.x);
                if l <= 0.0 || r <= 0.0 {
                    continue;
                }
                // Not off the page: then it is the long way round.
                let left = if lo - wide < self.cam + 22.0 { false } else if hi + wide > self.cam + VIEW_W - 22.0 { true } else { l < r };
                e.x += if left { -(l * 0.10).min(2.0) } else { (r * 0.10).min(2.0) };
            }
        }
    }

    /// Two heroes do not stand in one another, and nobody stands in the picture
    /// of somebody else's heavy blow.
    pub(crate) fn share(&mut self, i: usize, k: usize) {
        let (a, b) = (&self.actors[i], &self.actors[k]);
        if a.gone || b.gone || a.id == 0 || b.id == 0 {
            return;
        }
        let (dx, dz) = (b.x - a.x, b.z - a.z);
        let side = if dx >= 0.0 { 1.0 } else { -1.0 };
        if a.team == 0 && b.team == 0 {
            let loose = |o: &Actor| o.grounded() && o.stop == 0 && matches!(o.st, St::Idle | St::Walk | St::Run | St::Attack | St::Land);
            let (la, lb) = (loose(a), loose(b));
            if self.hush > 0 && (a.id == self.super_by || b.id == self.super_by) && dx.abs() < 118.0 {
                // It is the other one's page: out of the picture.
                let (o, away) = if a.id == self.super_by { (k, side) } else { (i, -side) };
                let o = &mut self.actors[o];
                if o.grounded() && !matches!(o.st, St::Down | St::GetUp) {
                    o.x += away * ((118.0 - dx.abs()) * 0.16).min(5.0);
                }
                return;
            }
            if dx.abs() < 84.0 && dz.abs() < 62.0 && a.grounded() && b.grounded() && (la || lb) {
                // A shoulder, not a wall: walking on wins. Whoever is held in a
                // blow stays put, and the other makes all of the room.
                let (p, far) = ((1.0 - dx.abs() / 84.0) * 3.4, self.run.def.depth);
                // One in front and one behind can both be seen; two in one place
                // are nobody. At the kerb it is the other who gives.
                let z = if dz >= 0.0 { 1.5 } else { -1.5 } * (1.0 - dz.abs() / 34.0).max(0.0);
                let (wa, wb) = match (la, lb) {
                    (true, true) => (1.0, 1.0),
                    (true, false) => (1.6, 0.0),
                    _ => (0.0, 1.6),
                };
                // Nobody is held up by a friend: who walks into one goes round.
                let give = |o: &Actor, d: f32| if o.vx * d < -0.2 { 0.0 } else { d };
                let (da, db) = (give(a, -side * p * wa), give(b, side * p * wb));
                self.actors[i].x += da;
                self.actors[k].x += db;
                self.actors[i].z = clamp(self.actors[i].z - z * wa, 0.0, far);
                self.actors[k].z = clamp(self.actors[k].z + z * wb, 0.0, far);
            }
            return;
        }
        // Whoever is held in a big hit, and whoever happens to be next to them.
        let held = |o: &Actor| o.stop >= 4 && matches!(o.st, St::Hit | St::Fly | St::Stun | St::Attack);
        let by = |o: &Actor| o.team == 1 && !o.boss && o.stop == 0 && o.grounded() && (o.free() || o.st == St::Hit);
        let (one, away) = if held(a) && by(b) { (k, side) } else if held(b) && by(a) { (i, -side) } else { return };
        if dx.abs() < 58.0 && dz.abs() < 46.0 {
            let far = self.run.def.depth;
            let o = &mut self.actors[one];
            o.x += away * (58.0 - dx.abs()).min(3.4);
            // Better behind it than in front of it.
            o.z = clamp(o.z - 0.7, 0.0, far);
        }
    }

    pub(crate) fn separate(&mut self) {
        const WIDE: f32 = 100.0;
        // Whoever is doubled over a fist takes up more room in front.
        const DOUBLED: f32 = 10.0;
        self.clear();
        for i in 0..self.actors.len() {
            for k in i + 1..self.actors.len() {
                self.share(i, k);
                let (a, b) = (&self.actors[i], &self.actors[k]);
                if a.team != b.team && a.id != 0 && b.id != 0 && a.grounded() && b.grounded() {
                    let (h, f) = if a.team == 0 { (i, k) } else { (k, i) };
                    let (o, e) = (&self.actors[h], &self.actors[f]);
                    let (dx, dz) = (e.x - o.x, (e.z - o.z).abs());
                    let away = if dx >= 0.0 { 1.0 } else { -1.0 };
                    // Nobody is worn by anybody. Whoever can be caught hold of may
                    // come close enough for it, and a boss may not even do that.
                    let loose = |o: &Actor| matches!(o.st, St::Idle | St::Walk | St::Run | St::Land | St::Hit | St::Stun | St::Attack | St::Parry) || o.st == St::Dodge && o.t > 14;
                    let open = e.guard <= 0.0 || e.face * -away < 0.0 || e.st == St::Stun;
                    // Only by walking into them: everybody else gets a body's width.
                    let holds = matches!(o.st, St::Walk | St::Run) && o.vx * away > 0.2;
                    let body = if self.kits[e.kit].def.stats.grab && !e.boss && open && holds { 28.0 } else { (self.kits[o.kit].half + self.kits[e.kit].half + 14.0).max(46.0) + if matches!(e.st, St::Hit | St::Stun) && !e.boss { DOUBLED } else { 0.0 } + if open { 0.0 } else { e.bulwark(away) * 0.8 } };
                    if dx.abs() < body && dz < 16.0 && loose(o) && loose(e) && (o.stop == 0 || e.stop == 0) {
                        let short = body - dx.abs();
                        // The one who is swinging keeps their feet.
                        let (p, q) = match (matches!(o.st, St::Attack | St::Parry), e.st == St::Attack) {
                            // Whoever is held in a blow is not moved at all.
                            _ if o.stop > 0 => (0.0, 1.0),
                            _ if e.stop > 0 => (1.0, 0.0),
                            (true, false) => (0.0, 1.0),
                            (false, true) => (1.0, 0.0),
                            _ => (0.5, 0.5),
                        };
                        self.actors[h].x -= away * (short * 0.7).min(7.0) * p;
                        self.actors[f].x += away * (short * 0.7).min(7.0) * q;
                        continue;
                    }
                    // A broad one hides more of the street than a thin one, and
                    // most of all from in front.
                    // A boss goes where a boss is going.
                    let hides = 64.0 + if e.boss { 0.0 } else { ((self.kits[e.kit].half - 15.0).max(0.0) + if e.z > o.z { 10.0 } else { 0.0 }) * 1.2 };
                    if dz >= 16.0 && dz < if e.boss { 54.0 } else { 70.0 } && dx.abs() < hides && e.free() && (o.free() || o.st == St::Attack) {
                        // One behind the other is one picture of two people:
                        // whoever is not busy steps out of it, boss or no boss.
                        let step = ((hides - dx.abs()) * 0.12).clamp(0.3, 3.6);
                        self.actors[f].x += away * step;
                    }
                    let (o, e) = (&self.actors[h], &self.actors[f]);
                    if o.free() && e.free() {
                        // Fighters size each other up at arm's length. Only the
                        // hero may close that gap, by walking into a hold.
                        let gap = self.data.tuning.room + (self.kits[o.kit].half + self.kits[e.kit].half - 32.0) * 0.6 + e.bulwark(-e.face);
                        if dx.abs() < gap && dz < 9.0 && o.vx * dx <= 0.1 {
                            self.actors[f].x += away * (gap - dx.abs()).min(1.9);
                        }
                    } else if e.free() && matches!(o.st, St::Down | St::GetUp | St::Hit | St::Fly | St::Stun) && dx.abs() < 72.0 && dz < 34.0 {
                        // Nobody stands on, or in front of, somebody who is down.
                        self.actors[f].x += away * ((72.0 - dx.abs()) * 0.14).min(2.4);
                    } else if matches!(e.st, St::Down) && matches!(o.st, St::Idle | St::Walk | St::Land | St::Attack) && dx.abs() < 62.0 && dz < 26.0 && e.stop == 0 {
                        // Nor does a hero stand in whoever they have just put
                        // there: the fallen slide on a little, and a hero with
                        // nothing else to do takes half a step back.
                        let short = 62.0 - dx.abs();
                        let edge = |x: f32| (x - self.cam).min(self.cam + VIEW_W - x);
                        let slides = e.t < 30 && edge(e.x) > 60.0;
                        let back = matches!(o.st, St::Idle | St::Attack) && !slides;
                        // With the edge of the page behind them: over the body.
                        let away = if edge(o.x) < 70.0 { (o.x - self.cam - VIEW_W * 0.5).signum() } else { away };
                        if slides {
                            self.actors[f].x += away * (short * 0.10).min(2.2);
                        }
                        if back {
                            self.actors[h].x -= away * (short * 0.10).clamp(0.6, 1.9);
                        }
                    } else if e.boss && !e.free() && matches!(o.st, St::Down | St::GetUp) && dx.abs() < 60.0 && dz < 30.0 {
                        // A boss with something to say is not moved. The hero is.
                        self.actors[h].x -= away * ((60.0 - dx.abs()) * 0.12).min(3.0);
                    }
                    continue;
                }
                // The fallen, and those on their way down, roll clear of each other.
                let limp = |o: &Actor| o.team == 1 && o.id != 0 && o.y <= 0.0 && o.stop == 0 && matches!(o.st, St::Down | St::Reel | St::GetUp);
                if limp(a) && limp(b) {
                    let (dx, dz) = (b.x - a.x, b.z - a.z);
                    let near = 1.0 - dx.abs() / 104.0;
                    if near > 0.0 && dz.abs() < 26.0 {
                        let (x, z) = (if dx >= 0.0 { 1.5 } else { -1.5 } * near, if dz >= 0.0 { 0.9 } else { -0.9 });
                        let far = self.run.def.depth;
                        for (n, s) in [(i, -1.0), (k, 1.0)] {
                            let o = &mut self.actors[n];
                            // Only while they still slide, not once they lie there.
                            let slides = if o.st == St::Down && o.t > 22 { 0.0 } else { 1.0 };
                            o.x += s * x * slides;
                            o.z = clamp(o.z + s * z * slides, 0.0, far);
                        }
                    }
                    continue;
                }
                // And nobody stands on a friend who is down: a step to the side.
                let stands = |o: &Actor| o.team == 1 && o.id != 0 && !o.boss && o.stop == 0 && o.y <= 0.0 && matches!(o.st, St::Idle | St::Walk);
                if limp(a) && stands(b) || limp(b) && stands(a) {
                    let (s, l) = if stands(a) { (i, k) } else { (k, i) };
                    let (dx, dz) = (self.actors[s].x - self.actors[l].x, self.actors[s].z - self.actors[l].z);
                    if dx.abs() < 58.0 && dz.abs() < 26.0 {
                        let far = self.run.def.depth;
                        let o = &mut self.actors[s];
                        o.x += if dx >= 0.0 { 1.0 } else { -1.0 } * (1.0 - dx.abs() / 58.0) * 2.6;
                        // Behind, if it is all the same: a body on the floor is low.
                        o.z = clamp(o.z + if dz > 4.0 && front(o.z, far) { 0.7 } else { -0.7 }, 0.0, far);
                    }
                    continue;
                }
                // Two in the air together part, far enough to be told from each
                // other and near enough for one more blow to find them both.
                let airs = |o: &Actor| o.team == 1 && o.id != 0 && o.stop == 0 && o.st == St::Fly && !o.lost && !o.boss;
                if self.hush == 0 && airs(a) && airs(b) {
                    let (dx, dy, dz) = (b.x - a.x, (b.y - a.y).abs(), b.z - a.z);
                    let near = 1.0 - dx.abs() / 72.0;
                    if near > 0.0 && dy < 70.0 {
                        let (x, z) = (if dx >= 0.0 { 3.4 } else { -3.4 } * near, if dz >= 0.0 { 0.5 } else { -0.5 });
                        let far = self.run.def.depth;
                        for (n, s) in [(i, -1.0), (k, 1.0)] {
                            self.actors[n].x += s * x;
                            self.actors[n].z = clamp(self.actors[n].z + s * z, 0.0, far);
                        }
                    }
                    continue;
                }
                // Two caught by the same fist drift apart as they reel.
                let gives = |o: &Actor| o.free() || matches!(o.st, St::Hit | St::Stun) && o.stop == 0;
                // Whoever is in the middle of a blow, or of falling over, is not
                // moved, but is made room for.
                let swings = |o: &Actor| matches!(o.st, St::Attack | St::Reel) && o.grounded();
                let up = |o: &Actor| o.team == 1 && o.id != 0 && (gives(o) || swings(o));
                if !up(a) || !up(b) || self.ringed.who.contains(&a.id) && self.ringed.who.contains(&b.id) {
                    continue;
                }
                let (dx, dz) = (b.x - a.x, b.z - a.z);
                // Those taking the same beating fan out, but not out of reach
                // of the blow that finishes it.
                let taking = |o: &Actor| matches!(o.st, St::Hit | St::Stun);
                let wide = if taking(a) && taking(b) { if self.hush > 0 { 26.0 } else { 78.0 } } else { WIDE } + (self.kits[a.kit].half + self.kits[b.kit].half - 32.0) * 0.8 + if a.boss != b.boss { 26.0 } else { 0.0 };
                let near = 1.0 - dz.abs() / 160.0;
                if dx.abs() < wide && near > 0.0 {
                    // Whoever's turn it is walks on; the other makes way.
                    let (p, q) = match (a.mind.slot || swings(a), b.mind.slot || swings(b)) {
                        // Two blows at once out of one place are nobody's blow.
                        _ if swings(a) && swings(b) => (0.35, 0.35),
                        _ if swings(a) => (0.0, 1.0),
                        _ if swings(b) => (1.0, 0.0),
                        // A body knocked into the next one takes his place.
                        _ if a.free() != b.free() => if a.free() { (1.0, 0.0) } else { (0.0, 1.0) },
                        (true, false) => (0.0, 1.0),
                        (false, true) => (1.0, 0.0),
                        _ => (0.5, 0.5),
                    };
                    let k0 = (1.0 - dx.abs() / wide) * near.max(0.3);
                    let hard = if a.free() || b.free() { 4.6 } else { 3.0 };
                    // Two who are going opposite ways pass, one behind the other,
                    // instead of holding each other up.
                    let walks = |o: &Actor| matches!(o.st, St::Walk | St::Run);
                    let pass = walks(a) && walks(b) && (b.vx - a.vx) * dx < 0.0 && dz.abs() < 34.0;
                    let s = if dx >= 0.0 { hard } else { -hard } * if pass { k0 * 0.25 } else { k0 };
                    let z = if dz >= 0.0 { 1.0 } else { -1.0 } * if pass { 2.4 } else { 0.8 * k0 };
                    let far = self.run.def.depth;
                    let (lo, hi) = (self.cam + 22.0 - self.wing(), self.cam + VIEW_W - 22.0 + self.wing());
                    let push = |x: f32, d: f32| if d < 0.0 && x < lo || d > 0.0 && x > hi { x } else { x + d };
                    self.actors[i].x = push(self.actors[i].x, -s * p);
                    self.actors[k].x = push(self.actors[k].x, s * q);
                    self.actors[i].z = clamp(self.actors[i].z - z * p, 0.0, far);
                    self.actors[k].z = clamp(self.actors[k].z + z * q, 0.0, far);
                }
            }
        }
    }
}
