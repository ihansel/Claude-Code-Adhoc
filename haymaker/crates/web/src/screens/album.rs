//! Pictures taken of a fight as it goes by, for the page after it.

use super::*;

impl App {
    /// Takes a picture for the album when one is due: the same instant, seen
    /// from wherever both of them can be seen best.
    pub(crate) fn keepsake(&mut self, v: &mut View) {
        let Some((kind, ids, last)) = self.album.due() else { return };
        let Some((cam, cut, faces, bad)) = self.portrait(v, ids, kind) else {
            if last {
                self.album.drop_it();
            }
            return;
        };
        // Backs of heads and faces behind an arm are not worth paper: a tick
        // later may be better, and the blow that ends a night is always kept.
        if bad > if last { 1.0 } else { 0.6 } && kind != "last" {
            if last {
                self.album.drop_it();
            }
            return;
        }
        let Some(slot) = self.album.take(cut, faces.clone(), bad) else { return };
        let sets = std::mem::take(&mut v.sets);
        let (front, back): (Vec<_>, Vec<_>) = sets.into_iter().partition(|s| s.front);
        let was = (v.cam, v.stark, v.tint, v.grey, v.shake, v.sweep, v.flash, v.white, v.spot, v.punch, v.danger, v.plate);
        v.sets = back;
        v.cam = cam;
        // Stars and smoke go where no face is.
        let clear = |p: &Prim| {
            let q = cam.project(v3(p.at[0], p.at[1], p.at[2]));
            let r = p.half[0].max(p.half[1]) * q[2];
            p.flat || p.add > 0.9 || r > 200.0 || faces.iter().all(|f| (q[0] - W * 0.5 - f[0]).hypot(q[1] - H * 0.5 - f[1]) > r * 0.8 + f[2] * 0.5)
        };
        let (fx, over): (Vec<_>, Vec<_>) = std::mem::take(&mut v.fx).into_iter().partition(clear);
        v.fx = fx;
        (v.shake, v.sweep, v.flash, v.white, v.danger, v.punch) = ([0.0; 2], [0.0; 3], 0.0, 0.0, 0.0, [0.0; 4]);
        // The great blows leave nothing behind them but one flat colour: the
        // hero's own, and red for the one that ended it.
        let field = match kind {
            "last" => Some(BLOOD),
            "super" => self.world.find(ids[0]).map(|i| view::trail_color(&self.world.kits[self.world.actors[i].kit].def)),
            _ => None,
        };
        (v.stark, v.tint, v.grey, v.plate) = ([0.0; 3], [1.0; 3], 0.0, field.map(linear));
        // Nobody is still white from the blow by the time it is on paper.
        let lit: Vec<_> = v.bodies.iter_mut().map(|b| (std::mem::take(&mut b.tint), std::mem::take(&mut b.glow))).collect();
        self.gfx.scene(v);
        self.gfx.page(&[Page::Keep(slot)], v.t);
        v.bodies.iter_mut().zip(lit).for_each(|(b, l)| (b.tint, b.glow) = l);
        v.sets.extend(front);
        v.fx.extend(over);
        (v.cam, v.stark, v.tint, v.grey, v.shake, v.sweep, v.flash, v.white, v.spot, v.punch, v.danger, v.plate) = was;
    }
    /// Where to stand to have two people in one picture, both faces to be seen
    /// and no head cut. Gives the box round them in it, their faces, and how
    /// bad it is: nothing in the way and nobody's back turned is 0.
    fn portrait(&self, v: &View, ids: [u32; 2], kind: &str) -> Option<(Cam, [f32; 4], Vec<[f32; 4]>, f32)> {
        use crate::leaf::BOX;
        let flat = kind == "splat";
        let two = [self.crew.act(ids[0])?, self.crew.act(ids[1])?];
        let heads = [self.head(v, ids[0])?, self.head(v, ids[1])?];
        // What has to be in it, and what could be in the way, as balls.
        let (mut all, mut balls): (Vec<(V3, f32)>, Vec<(V3, f32, usize)>) = (vec![], vec![]);
        let mut others = vec![];
        for b in v.bodies.iter().filter(|b| b.head[3] > 0.0 && b.fade > 0.4) {
            let Some(s) = self.crew.act(b.smear[1] as u32) else { continue };
            let own = ids.iter().position(|i| *i as f32 == b.smear[1]).unwrap_or(2);
            let k = &s.sk;
            let put = |p: V3| b.at + v3(p.x * s.side, p.y, p.z);
            let hand = |l: &haymaker_forge::rig::Limb| l.c + l.end.y * (0.08 * k.s);
            for (p, r) in [(k.chest, 0.24), (k.pelvis, 0.20), (k.arm_r.b, 0.08), (k.arm_l.b, 0.08), (hand(&k.arm_r), 0.15), (hand(&k.arm_l), 0.15), (k.arm_r.b.lerp(k.arm_r.c, 0.5), 0.08), (k.arm_l.b.lerp(k.arm_l.c, 0.5), 0.08)] {
                balls.push((put(p), r * k.s, own));
                if own < 2 {
                    all.push((put(p), r * k.s * 0.9));
                }
            }
            for l in [&k.leg_r, &k.leg_l] {
                balls.push((put(l.c), 0.13 * k.s, own));
                balls.push((put(l.b), 0.12 * k.s, own));
                if own < 2 {
                    all.push((put(l.b), 0.10));
                    // A foot on the ground can be left out, one in the air cannot.
                    if l.c.y > 0.45 {
                        all.push((put(l.c), 0.16));
                    }
                }
            }
            // A coil of rope on a back is as wide as the back.
            if let Some(i) = self.data.items.get(&self.world.kits[s.kit()].def.wields).filter(|i| !i.coil.is_empty()) {
                for a in 0..10 {
                    let (y, z) = (a as f32 * 0.6283).sin_cos();
                    balls.push((put(k.chest + k.rc.apply(v3(-i.hang[0], i.hang[1] + y * 0.36, z * 0.36) * k.s)), 0.09, own));
                }
            }
            if own < 2 {
                // Room for what is worn on it.
                all.push((heads[own], 0.21 * k.s));
                let worn = self.world.kits[s.kit()].def.look.headroom(None);
                all.push((heads[own] + v3(0.0, 0.14 + worn, 0.0), 0.20 * k.s));
            } else {
                balls.push((put(k.head), 0.17, own));
                others.push(put(k.head));
                // A great blow is about everybody it sends up.
                let (h, to) = (put(k.head), (heads[0] + heads[1]) * 0.5);
                if kind == "super" && (h.x - to.x).abs() < 1.3 && (h.y - to.y).abs() < 1.3 {
                    all.push((h + v3(0.0, 0.06, 0.0), 0.26));
                }
            }
        }
        if (heads[0] - heads[1]).len() > 2.7 {
            return None;
        }
        let turn = |i: usize, p: V3| v3(p.x * two[i].side, p.y, p.z);
        let face = [0, 1].map(|i| turn(i, two[i].p.skel.rh.apply(v3(1.0, 0.0, 0.0))));
        let mid = (heads[0] + heads[1]) * 0.5;
        let mut best: Option<(Cam, [f32; 4], Vec<[f32; 4]>, f32)> = None;
        for i in -5i32..=5 {
            for j in -1i32..=2 {
                let mut cam = Cam::new(v3(mid.x, 1.1, mid.z), 14.0);
                (cam.yaw, cam.pitch) = (i as f32 * 0.12, j as f32 * 0.10);
                if flat {
                    cam = v.cam;
                    cam.roll = 0.0;
                }
                // The box round them on the page; then the lens moves to fit it.
                let mut cut = [0.0; 4];
                for n in 0..if flat { 1 } else { 4 } {
                    let mut b = [f32::MAX, f32::MAX, f32::MIN, f32::MIN];
                    for (p, r) in &all {
                        let q = cam.project(*p);
                        let r = r * q[2];
                        b = [b[0].min(q[0] - r), b[1].min(q[1] - r), b[2].max(q[0] + r), b[3].max(q[1] + r)];
                    }
                    cut = [(b[0] + b[2] - W) * 0.5, (b[1] + b[3] - H) * 0.5, (b[2] - b[0]) * 0.5, (b[3] - b[1]) * 0.5];
                    if !flat && n < 3 {
                        let k = (BOX[0] / cut[2] / 2.0).min(BOX[1] / cut[3] / 2.0);
                        let m = cam.project(cam.at)[2];
                        let t = cam.turn();
                        cam.at = cam.at + t.x * (cut[0] / m) - t.y * (cut[1] / m);
                        cam.zoom = (cam.zoom * k).clamp(0.8, 3.4);
                    }
                }
                let far = (heads[0] - heads[1]).len();
                let mut bad = 0.10 * (cam.yaw.abs() + cam.pitch.abs()) + (far - 1.7).max(0.0);
                for n in 0..2 {
                    let to = (cam.eye() - heads[n]).norm();
                    let mut hid = 0.0;
                    for (p, r, own) in &balls {
                        let along = (*p - heads[n]).dot(to);
                        if along > 0.05 {
                            let off = (*p - heads[n] - to * along).len();
                            hid += (1.0 - off / (r + if *own == n { 0.08 } else { 0.15 })).max(0.0);
                        }
                    }
                    bad += hid.min(1.5) * 1.2 + (0.10 - to.dot(face[n])).max(0.0) * if n == 0 { 1.4 } else { 0.8 };
                }
                let at = [0, 1].map(|n| {
                    let q = cam.project(heads[n]);
                    [q[0] - W * 0.5, q[1] - H * 0.5, 0.20 * q[2], 1.0]
                });
                // One behind the other is one of them too few.
                bad += (1.0 - (at[0][0] - at[1][0]).hypot(at[0][1] - at[1][1]) / (at[0][2] * 2.0)).max(0.0) * 1.2;
                if best.as_ref().is_none_or(|b| bad < b.3) {
                    let rest = others.iter().map(|p| cam.project(*p)).map(|q| [q[0] - W * 0.5, q[1] - H * 0.5, 0.18 * q[2], 0.35]);
                    best = Some((cam, cut, at.into_iter().chain(rest).collect(), bad));
                }
            }
        }
        best
    }
}
