//! Limbs with nobody in them. Hands, feet and head become weights on strings:
//! they stay behind when the body is hit, swing round when it spins, and slap
//! the ground after it lands. Everybody falls the same way on paper and never
//! twice the same way on the street.
//!
//! The drawn pose still pulls, so a fall reads as what the animator meant.

use crate::anim::Cue;
use crate::math::*;
use crate::rig::*;

/// Near hand, far hand, near foot, far foot, head.
const N: usize = 5;

#[derive(Clone, Copy, Debug, Default)]
pub struct Limp {
    /// How slack they are now, from 0 to 1.
    pub k: f32,
    on: bool,
    /// Where each weight is and was, and where the pose last wanted it: metres,
    /// in the body's own space as it is this tick.
    at: [V3; N],
    old: [V3; N],
    aim: [V3; N],
    beat: f32,
}

impl Limp {
    /// The same body seen from the other side.
    pub fn flip(&mut self) {
        for l in [&mut self.at, &mut self.old, &mut self.aim] {
            for v in l.iter_mut() {
                v.x = -v.x;
            }
            l.swap(0, 1);
            l.swap(2, 3);
        }
    }

    /// One tick. `fresh` when the picture is a new one, drawn to be seen as it is.
    pub fn step(&mut self, b: &Build, p: &mut Pose, c: &Cue, fresh: bool) {
        if !c.stop {
            self.k += (c.slack - self.k) * if c.slack > self.k { 0.5 } else { 0.20 };
        }
        if c.slack == 0.0 && self.k < 0.02 {
            (self.on, self.k) = (false, 0.0);
            return;
        }
        let s = b.height / 1.82;
        let (leg, arm) = (0.90 * s * b.leg_len, 0.58 * s * b.arm_len);
        let shin = leg - 0.075 * s * b.feet;
        let j = solve(b, p);
        let aim = [j.arm_r.c, j.arm_l.c, j.leg_r.c, j.leg_l.c, j.head];
        let peg = [j.arm_r.a, j.arm_l.a, j.leg_r.a, j.leg_l.a, j.neck];
        let long = [arm, arm, shin, shin, (j.head - j.neck).len()];
        if !self.on || c.stop && fresh {
            // At rest in the world: whatever takes the body away leaves them.
            (self.at, self.old, self.aim, self.on) = (aim, aim, aim, true);
        }
        if !c.stop {
            self.beat += 0.31;
            let go = v3(c.v[0], c.v[1], c.side);
            let hold = 0.020 + 0.50 * (1.0 - self.k).powi(2);
            // Whoever is awake up there is rowing with everything he has.
            let row = if c.limp && c.slack < 0.95 { 0.15 * s * self.k } else { 0.0 };
            for i in 0..N {
                let (at, old, was) = (self.at[i] - go, self.old[i] - go, self.aim[i] - go);
                let ph = self.beat + i as f32 * 2.1;
                let to = if i < 4 { aim[i] + v3(ph.sin(), (ph * 1.3).cos(), 0.6 * (ph * 0.8).sin()) * row } else { aim[i] };
                let mut v = at - old;
                // Joints rub: a limb takes on some of the way the body goes.
                v += (aim[i] - was - v) * 0.10;
                let k = if i == 4 { hold.max(0.16) } else { hold };
                let mut q = at + v + v3(0.0, -c.fall, 0.0) + (to - at) * k;
                // As far as a limb is long, and no further.
                let d = q - peg[i];
                let l = clamp(d.len(), long[i] * if i == 4 { 1.0 } else { 0.38 }, long[i] * 0.985);
                q = peg[i] + d.norm() * l;
                if i < 2 {
                    // Not through the ribs, and not up behind the back.
                    for (o, r) in [(j.chest + j.rc.y * (0.04 * s), 0.215 * b.chest), (j.pelvis.lerp(j.chest, 0.4), 0.17 + 0.05 * b.belly), (j.head, 0.15 * b.head)] {
                        let d = q - o;
                        if d.len() < r * s {
                            q = o + d.norm() * (r * s);
                        }
                    }
                    let back = (q - peg[i]).dot(j.rc.x) + 0.62 * arm;
                    if back < 0.0 {
                        q = q - j.rc.x * back;
                    }
                } else if i < 4 {
                    // Hips have an end to them, and knees do not cross.
                    let d = q - peg[i];
                    let (up, back) = (d.dot(j.rp.y) - 0.25 * shin, d.dot(j.rp.x) + 0.55 * shin);
                    q = q - j.rp.y * up.max(0.0) - j.rp.x * back.min(0.0);
                    let side = if i == 2 { 1.0 } else { -1.0 };
                    q = q - j.rp.z * ((d.dot(j.rp.z) * side + 0.02 * s).min(0.0) * side);
                }
                // The street.
                let floor = -c.high + [0.055, 0.055, 0.075, 0.075, 0.13][i] * s;
                let mut from = at;
                if q.y < floor {
                    let hard = at.y - q.y;
                    q.y = floor;
                    // It bounces a little, and drags.
                    from = v3(mix(from.x, q.x, 0.4), q.y - (hard * 0.30).max(0.0), mix(from.z, q.z, 0.4));
                }
                (self.at[i], self.old[i], self.aim[i]) = (q, from, aim[i]);
            }
        }
        // Back into the pose, as so much further than it was drawn.
        let w = clamp(self.k * 4.0, 0.0, 1.0);
        for (i, (q, l)) in [(18, arm), (21, arm), (30, leg), (33, leg)].into_iter().enumerate() {
            let d = j.root.unapply(self.at[i] - aim[i]) * (w / l);
            p.0[q] += d.x;
            p.0[q + 1] += d.y;
            p.0[q + 2] += d.z;
        }
        let f = M3::body(p.0[15], 0.0, 0.0);
        let look = |q: V3| {
            let e = f.unapply(j.root.unapply(q - j.neck));
            (e.x.atan2(e.y).to_degrees(), e.z.atan2(e.y).to_degrees())
        };
        let ((a, r), (a0, r0)) = (look(self.at[4]), look(aim[4]));
        let near = |d: f32| clamp(d - (d / 360.0).round() * 360.0, -46.0, 46.0) * w;
        p.0[16] += near(a - a0);
        p.0[17] += near(r - r0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Sent flying, landed, and up again: nothing leaves its joint, nothing
    /// goes through the street, and in the end the pose is the drawn one.
    #[test]
    fn a_fall_ends_where_it_was_drawn() {
        let b = Build::default();
        let (mut l, mut y, mut vy) = (Limp::default(), 0.0f32, 0.075f32);
        let mut far = 0.0f32;
        for t in 0..160 {
            let down = y <= 0.0 && t > 0;
            let mut p = Pose::default();
            let v = if down { [0.0; 2] } else { [-0.05, vy] };
            if !down {
                p.0[3] = -90.0;
                y = (y + vy).max(0.0);
                vy -= 0.0045;
            }
            let drawn = p;
            let slack = if !down { 0.9 } else if t < 100 { 0.85 } else { 0.0 };
            l.step(&b, &mut p, &Cue { v, slack, limp: !down, high: y, fall: 0.0045, ..Cue::default() }, t == 0);
            assert!(p.0.iter().all(|x| x.is_finite()));
            let k = solve(&b, &p);
            for q in [k.arm_r.c, k.arm_l.c, k.leg_r.c, k.leg_l.c] {
                assert!(q.y > -y - 0.03, "tick {t}: {} below a street at {}", q.y, -y);
            }
            let off = (0..SLOTS).map(|i| (p.0[i] - drawn.0[i]).abs()).fold(0.0, f32::max);
            far = far.max(if t < 60 { (p.v(18) - drawn.v(18)).len() } else { 0.0 });
            if t > 140 {
                assert!(off < 1e-3, "tick {t}: still {off} off");
            }
        }
        assert!(far > 0.25, "nothing moved: {far}");
    }
}
