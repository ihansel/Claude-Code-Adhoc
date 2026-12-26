//! Bones, and which vertex listens to which.
//!
//! Between every pair of limb bones sits a helper that takes half the turn, so
//! elbows, knees, shoulders and hips fold without collapsing, and forearms
//! wring from the wrist the way real ones do.

use crate::body::{ChainKind, ChainSpec};
use crate::look::Stature;
use crate::math::*;
use crate::rig::*;

pub const PELVIS: u8 = 0;
pub const BELLY: u8 = 1;
pub const CHEST: u8 = 2;
pub const NECK: u8 = 3;
pub const HEAD: u8 = 4;
/// Arms: shoulder helper, upper, elbow helper, fore, wrist end, hand, then two
/// bones for each of five fingers. The right arm first, then the left.
pub const ARM: u8 = 5;
pub const ARM_N: u8 = 16;
/// Legs: hip helper, thigh, knee helper, shin, foot, toes.
pub const LEG: u8 = 37;
pub const LEG_N: u8 = 6;
pub const CHAIN: u8 = 49;
pub const MAX: usize = 128;

/// Zones a primitive can belong to.
pub mod zone {
    pub const TORSO: u8 = 0;
    pub const HEAD: u8 = 1;
    /// +1 for the left.
    pub const ARM: u8 = 2;
    pub const HAND: u8 = 4;
    pub const LEG: u8 = 6;
    /// The pelvis alone, whatever the height: belts, holsters, pouches.
    pub const HIPS: u8 = 8;
    /// The chest alone.
    pub const CHEST: u8 = 9;
    /// + side * 10 + finger * 2 + joint
    pub const FINGER: u8 = 10;
    /// The cap of a shoulder, stiff, halfway between chest and arm. +1 for the left.
    pub const PAD: u8 = 30;
    /// + chain index
    pub const CHAIN: u8 = 40;
}

#[derive(Clone, Copy, Debug)]
pub struct Xf {
    pub r: M3,
    pub p: V3,
}
/// A row-major 3x4 matrix, as the vertex shader reads it.
pub type Mat = [[f32; 4]; 3];

/// Joints of a finger in hand space (thumb side X, fingertips Y): knuckle,
/// middle joint, tip, and the frames of its two bones. Finger 0 is the thumb.
pub fn finger(f: usize, side: f32, curl: f32) -> ([V3; 3], [M3; 2]) {
    let palm = side;
    if f == 0 {
        let base = v3(0.030, 0.026, 0.012 * palm);
        let open = v3(0.62, 0.74, 0.10 * palm);
        let shut = v3(0.10, 0.70, 0.95 * palm);
        let d = open.lerp(shut, curl).norm();
        let a = M3::along(d, v3(0.0, 0.0, -palm));
        let mid = base + d * 0.044;
        let e = open.lerp(v3(-0.85, 0.35, 0.45 * palm), curl).norm();
        let b = M3::along(e, a.x);
        return ([base, mid, mid + e * 0.036], [a, b]);
    }
    let i = f - 1;
    let x = [0.0355, 0.0120, -0.0115, -0.0345][i];
    let y = [0.084, 0.090, 0.086, 0.076][i];
    let l = [0.047, 0.053, 0.050, 0.041][i];
    let splay = [0.10, 0.02, -0.07, -0.16][i] * (1.0 - curl);
    let fold = |a: f32| M3::rot_z(-splay).mul(&M3::rot_x(a * palm));
    let (c1, c2) = (0.14 + curl * 1.42, 0.26 + curl * 3.0);
    let (a, b) = (fold(c1), fold(c2));
    let k = v3(x, y, 0.0);
    let mid = k + a.y * l;
    ([k, mid, mid + b.y * (l * 0.92)], [a, b])
}

fn limb_frames(l: &Limb, front: f32) -> (M3, M3) {
    (M3::along(l.b - l.a, l.n * front), M3::along(l.c - l.b, l.n * front))
}

/// Absolute frames of the bones that have one of their own; helpers are left
/// for [`skin`] to fill in.
pub fn frames(b: &Build, k: &Skel) -> Vec<Xf> {
    let s = k.s;
    let mut v = vec![Xf { r: M3::ID, p: V3::ZERO }; CHAIN as usize];
    v[PELVIS as usize] = Xf { r: k.rp, p: k.pelvis };
    v[BELLY as usize] = Xf { r: k.rp.blend(&k.rc, 0.5), p: k.pelvis.lerp(k.chest, 0.42) };
    v[CHEST as usize] = Xf { r: k.rc, p: k.chest };
    v[NECK as usize] = Xf { r: k.rc.blend(&k.rh, 0.45), p: k.neck };
    v[HEAD as usize] = Xf { r: k.rh, p: k.head };
    for (i, (a, grip, side)) in [(&k.arm_r, k.grip_r, 1.0f32), (&k.arm_l, k.grip_l, -1.0)].into_iter().enumerate() {
        let o = (ARM + ARM_N * i as u8) as usize;
        let (u, f) = limb_frames(a, -1.0);
        v[o + 1] = Xf { r: u, p: a.a };
        v[o + 3] = Xf { r: f, p: a.b };
        v[o + 5] = Xf { r: a.end, p: a.c };
        v[o + 4] = Xf { r: a.end, p: a.c };
        let hs = b.hands * s;
        for fi in 0..5 {
            // Fingers close one after another, little finger last to open.
            let c = clamp(grip * 1.25 - 0.05 * fi as f32, 0.0, 1.0);
            let (j, m) = finger(fi, side, c);
            for q in 0..2 {
                v[o + 6 + fi * 2 + q] = Xf { r: a.end.mul(&m[q]), p: a.c + a.end.apply(j[q] * hs) };
            }
        }
    }
    for (i, l) in [&k.leg_r, &k.leg_l].into_iter().enumerate() {
        let o = (LEG + LEG_N * i as u8) as usize;
        let (t, h) = limb_frames(l, 1.0);
        v[o + 1] = Xf { r: t, p: l.a };
        v[o + 3] = Xf { r: h, p: l.b };
        v[o + 4] = Xf { r: l.end, p: l.c };
        // Toes stay flat on the floor while the heel comes up.
        let ball = l.c + l.end.apply(v3(0.088, -0.052, 0.0) * (b.feet * s));
        let down = clamp(-l.end.x.y, 0.0, 0.94).asin();
        let near = 1.0 - smoothstep(0.03 * s, 0.10 * s, ball.y);
        v[o + 5] = Xf { r: l.end.mul(&M3::rot_z(down * 0.92 * near + if l.end.x.y < -0.5 { -0.2 * (1.0 - near) } else { 0.0 })), p: ball };
    }
    v
}

/// Frames for the links of a chain.
pub fn chain_frames(root: &M3, pts: &[V3], out: &mut Vec<Xf>) {
    let mut fwd = root.x;
    for w in pts.windows(2) {
        let r = M3::along(w[1] - w[0], fwd);
        fwd = r.x;
        out.push(Xf { r, p: w[0] });
    }
}

/// The skeleton at rest, ready to measure poses against.
#[derive(Clone, Debug)]
pub struct Bind {
    pub build: Build,
    pub skel: Skel,
    pub frames: Vec<Xf>,
    pub chains: Vec<(ChainSpec, Vec<V3>)>,
    /// How big each fist is, near and far, in metres from its middle.
    pub fist: [f32; 2],
}
impl Bind {
    pub fn new(build: &Build, specs: Vec<ChainSpec>) -> Bind {
        let skel = solve(build, &bind_pose());
        let mut fr = frames(build, &skel);
        let chains: Vec<_> = specs
            .into_iter()
            .map(|c| {
                let (a, d) = c.root(&skel);
                // Laid out along its own direction, curving down.
                let pts: Vec<V3> = {
                    let mut v = vec![a];
                    let mut p = a;
                    for i in 0..c.segs {
                        let t = (i as f32 + 0.5) / c.segs as f32;
                        let dir = d.lerp(v3(d.x * 0.3, -1.0, d.z * 0.3), if matches!(c.kind, ChainKind::Hair | ChainKind::Braid | ChainKind::Whip) { t } else { 0.0 }).norm();
                        p += dir * (c.len * skel.s);
                        v.push(p);
                    }
                    v
                };
                (c, pts)
            })
            .collect();
        for (c, p) in &chains {
            chain_frames(&c.frame(&skel), p, &mut fr);
        }
        Bind { build: build.clone(), skel, frames: fr, chains, fist: [0.052 * build.hands * skel.s; 2] }
    }
    pub fn count(&self) -> usize {
        self.frames.len()
    }
}

/// The shortest turn that takes one direction to another.
fn swing(u: V3, v: V3) -> M3 {
    let (u, v) = (u.norm(), v.norm());
    let (w, c) = (u.cross(v), u.dot(v));
    if c < -0.999 {
        return M3::ID;
    }
    let k = 1.0 / (1.0 + c);
    M3 {
        x: v3(c + k * w.x * w.x, w.z + k * w.x * w.y, k * w.x * w.z - w.y),
        y: v3(k * w.x * w.y - w.z, c + k * w.y * w.y, w.x + k * w.y * w.z),
        z: v3(w.y + k * w.x * w.z, k * w.y * w.z - w.x, c + k * w.z * w.z),
    }
}

/// Keeps a limb out of the floor. Whoever is knocked flat lies in a pose made
/// for somebody else's build, and an elbow under the boards leaves a hand
/// lying about by itself: so each joint that has sunk is turned up about the
/// one before it. `r` is how thick the limb is at its middle, its end and at
/// `tip`, which sits in the frame of the hand or foot.
fn lie(l: &Limb, r: [f32; 3], tip: V3) -> Limb {
    let up = |o: V3, p: V3, r: f32| {
        if p.y >= r {
            return M3::ID;
        }
        let d = p - o;
        let (len, flat) = (d.len(), v3(d.x, 0.0, d.z));
        let y = clamp(r - o.y, -len, len);
        let flat = if flat.len() < 0.02 { v3(1.0, 0.0, 0.0) } else { flat.norm() };
        swing(d, flat * (len * len - y * y).max(0.0).sqrt() + v3(0.0, y, 0.0))
    };
    let mut l = *l;
    let q = up(l.a, l.b, r[0]);
    (l.b, l.c) = (l.a + q.apply(l.b - l.a), l.a + q.apply(l.c - l.a));
    (l.end, l.n) = (q.mul(&l.end), q.apply(l.n));
    let q = up(l.b, l.c, r[1]);
    l.c = l.b + q.apply(l.c - l.b);
    l.end = q.mul(&l.end);
    l.end = up(l.c, l.c + l.end.apply(tip), r[2]).mul(&l.end);
    l
}

/// Matrices that carry the bind pose to `k`. `extra` holds chain links.
pub fn skin(bind: &Bind, k: &Skel, chains: &[Vec<V3>], out: &mut Vec<Mat>) {
    let (mut k, b) = (*k, &bind.build);
    let s = k.s;
    let r = [0.052 * s * b.forearms, 0.042 * s * b.forearms, 0.034 * s * b.hands];
    for l in [&mut k.arm_r, &mut k.arm_l] {
        *l = lie(l, r, v3(0.0, 0.095 * s * b.hands, 0.0));
    }
    // Legs only of those who are down: a jump tucks and points its feet.
    if k.pelvis.y < 0.34 * s {
        let r = [0.062 * s * b.calves, 0.050 * s * b.calves, 0.030 * s];
        for l in [&mut k.leg_r, &mut k.leg_l] {
            *l = lie(l, r, v3(0.10 * s * b.feet, -0.030 * s * b.feet, 0.0));
        }
    }
    let k = &k;
    let mut fr = frames(b, k);
    for ((c, _), p) in bind.chains.iter().zip(chains) {
        chain_frames(&c.frame(k), p, &mut fr);
    }
    let turn = |i: usize| fr[i].r.mul(&bind.frames[i].r.t());
    let start = out.len();
    let mut q: Vec<M3> = (0..fr.len()).map(turn).collect();
    let mut pivot: Vec<(V3, V3)> = (0..fr.len()).map(|i| (bind.frames[i].p, fr[i].p)).collect();
    let mut half = |i: usize, a: usize, b: usize, t: f32, at: usize| {
        q[i] = q[a].blend(&q[b], t);
        pivot[i] = pivot[at];
    };
    for s in 0..2 {
        let o = (ARM + ARM_N * s) as usize;
        half(o, CHEST as usize, o + 1, 0.55, o + 1);
        half(o + 2, o + 1, o + 3, 0.5, o + 3);
        half(o + 4, o + 3, o + 5, 0.75, o + 5);
        let o = (LEG + LEG_N * s) as usize;
        half(o, PELVIS as usize, o + 1, 0.5, o + 1);
        half(o + 2, o + 1, o + 3, 0.5, o + 3);
    }
    for (m, (p0, p1)) in q.iter().zip(&pivot) {
        let t = *p1 - m.apply(*p0);
        out.push([[m.x.x, m.y.x, m.z.x, t.x], [m.x.y, m.y.y, m.z.y, t.y], [m.x.z, m.y.z, m.z.z, t.z]]);
    }
    debug_assert!(out.len() - start <= MAX);
}

/// Gives a posed body the proportions of one of the gang: each bone stretches
/// its share of the skin about its own axis before it carries it off. Hands and
/// feet stay where the pose has them, but for what longer legs lift. Returns
/// that lift, in metres.
pub fn stature(bind: &Bind, q: &Stature, m: &mut [Mat]) -> f32 {
    let (q, k) = (q.sane(), &bind.skel);
    let s = k.s;
    let at = |m: &Mat, p: V3| v3(m[0][0] * p.x + m[0][1] * p.y + m[0][2] * p.z + m[0][3], m[1][0] * p.x + m[1][1] * p.y + m[1][2] * p.z + m[1][3], m[2][0] * p.x + m[2][1] * p.y + m[2][2] * p.z + m[2][3]);
    // The skin about `o` goes through `a`, then along with the bone, then by `d`.
    let warp = |m: &mut Mat, a: &M3, o: V3, d: V3| {
        let t = o - a.apply(o);
        for (r, d) in m.iter_mut().zip([d.x, d.y, d.z]) {
            let c = v3(r[0], r[1], r[2]);
            *r = [c.dot(a.x), c.dot(a.y), c.dot(a.z), r[3] + c.dot(t) + d];
        }
    };
    let flat = |x: f32, y: f32, z: f32| M3 { x: v3(x, 0.0, 0.0), y: v3(0.0, y, 0.0), z: v3(0.0, 0.0, z) };
    // `w` times as thick, `l` times as long along `u`.
    let limb = |u: V3, w: f32, l: f32| {
        let e = |a: V3| a * w + u * ((l - w) * u.dot(a));
        M3 { x: e(v3(1.0, 0.0, 0.0)), y: e(v3(0.0, 1.0, 0.0)), z: e(v3(0.0, 0.0, 1.0)) }
    };

    // Shoulders carry the arms out, and the arms find their way back to the fist.
    for (i, a) in [&k.arm_r, &k.arm_l].into_iter().enumerate() {
        let o = (ARM + ARM_N * i as u8) as usize;
        let c = &m[CHEST as usize];
        let d = v3(c[0][2], c[1][2], c[2][2]) * ((q.shoulders - 1.0) * a.a.z);
        let (u, f) = ((a.b - a.a).norm(), (a.c - a.b).norm());
        for (j, ax, o1, share) in [(0, u, a.a, 1.0), (1, u, a.a, 0.85), (2, (u + f).norm(), a.b, 0.55), (3, f, a.b, 0.35), (4, f, a.b, 0.10)] {
            warp(&mut m[o + j], &limb(ax, q.arms, 1.0), o1, d * share);
        }
        let h = 1.0 + (q.arms - 1.0) * 0.45;
        for j in 5..ARM_N as usize {
            warp(&mut m[o + j], &flat(h, h, h), a.c, V3::ZERO);
        }
    }
    // Longer legs go down from the hip; then all of him comes up by as much.
    let mut foot = (f32::MAX, 0.0);
    for (i, l) in [&k.leg_r, &k.leg_l].into_iter().enumerate() {
        let o = (LEG + LEG_N * i as u8) as usize;
        let (h, n, f) = (at(&m[o + 1], l.a), at(&m[o + 3], l.b), at(&m[o + 4], l.c));
        let (dn, df) = ((n - h) * (q.leg_len - 1.0), (f - h) * (q.leg_len - 1.0));
        if f.y < foot.0 {
            foot = (f.y, -df.y);
        }
        let (t, c) = ((l.b - l.a).norm(), (l.c - l.b).norm());
        for (j, ax, o1, long, d) in [(0, t, l.a, q.leg_len, V3::ZERO), (1, t, l.a, q.leg_len, V3::ZERO), (2, (t + c).norm(), l.b, 1.0, dn), (3, c, l.b, q.leg_len, dn)] {
            warp(&mut m[o + j], &limb(ax, q.legs, long), o1, d);
        }
        let w = 1.0 + (q.legs - 1.0) * 0.35;
        for j in 4..LEG_N as usize {
            warp(&mut m[o + j], &flat(w, 1.0, w), l.c, df);
        }
    }
    let hip = 1.0 + (q.legs - 1.0) * 0.45;
    let gut = v3(0.034 * q.belly * s, 0.0, 0.0);
    let ahead = |m: &Mat, v: V3| v3(m[0][0] * v.x, m[1][0] * v.x, m[2][0] * v.x);
    let d = ahead(&m[BELLY as usize], gut);
    warp(&mut m[PELVIS as usize], &flat(hip + 0.16 * q.belly.max(0.0), 1.0, hip + 0.10 * q.belly), k.pelvis, d * 0.35);
    warp(&mut m[BELLY as usize], &flat(0.5 + 0.5 * q.chest + 0.62 * q.belly, 1.0, 0.45 + 0.25 * q.shoulders + 0.30 * q.chest + 0.42 * q.belly), bind.frames[BELLY as usize].p, d);
    warp(&mut m[CHEST as usize], &flat(q.chest + 0.16 * q.belly, 1.0, q.shoulders), k.chest, d * 0.30);
    warp(&mut m[NECK as usize], &flat(0.7 + 0.3 * q.chest, 1.0, 0.65 + 0.35 * q.shoulders), k.neck, V3::ZERO);
    for r in m.iter_mut() {
        r[1][3] += foot.1;
    }
    foot.1
}

type W = [(u8, f32); 4];

/// Position along a run of bones: `at` holds (coordinate, bone) stops, and a
/// point between two stops listens to both.
fn stops(x: f32, at: &[(f32, u8)]) -> W {
    let mut w = [(0u8, 0.0f32); 4];
    if x <= at[0].0 {
        w[0] = (at[0].1, 1.0);
        return w;
    }
    for q in at.windows(2) {
        if x < q[1].0 {
            let t = smoothstep(q[0].0, q[1].0, x);
            w[0] = (q[0].1, 1.0 - t);
            w[1] = (q[1].1, t);
            return w;
        }
    }
    w[0] = (at[at.len() - 1].1, 1.0);
    w
}

impl Bind {
    /// Bones and weights for a point of a zone.
    pub fn weigh(&self, p: V3, z: u8) -> W {
        let k = &self.skel;
        let s = k.s;
        match z {
            zone::HEAD => [(HEAD, 1.0), (0, 0.0), (0, 0.0), (0, 0.0)],
            zone::HIPS => [(PELVIS, 1.0), (0, 0.0), (0, 0.0), (0, 0.0)],
            zone::CHEST => [(CHEST, 1.0), (0, 0.0), (0, 0.0), (0, 0.0)],
            2 | 3 => {
                let side = z - zone::ARM;
                let o = ARM + ARM_N * side;
                let a = if side == 0 { &k.arm_r } else { &k.arm_l };
                let (u, f) = (a.b - a.a, a.c - a.b);
                let (lu, lf) = (u.len(), f.len());
                let (tu, tf) = ((p - a.a).dot(u) / lu, (p - a.b).dot(f) / lf);
                if tu < lu * 0.6 {
                    stops(tu, &[(-0.075 * s, CHEST), (0.005 * s, o), (0.10 * s, o + 1)])
                } else {
                    let x = if tu < lu { tu - lu } else { tf.max(0.0) };
                    // A thick arm needs a longer bend, or it kinks like a hose.
                    let e = (0.034 + 0.024 * self.build.forearms.max(self.build.arms)) * s;
                    stops(x, &[(-e, o + 1), (0.0, o + 2), (e, o + 3), (lf * 0.40, o + 3), (lf * 0.92, o + 4), (lf * 1.02, o + 5)])
                }
            }
            30 | 31 => [(ARM + ARM_N * (z - zone::PAD), 1.0), (0, 0.0), (0, 0.0), (0, 0.0)],
            4 | 5 => [(ARM + ARM_N * (z - zone::HAND) + 5, 1.0), (0, 0.0), (0, 0.0), (0, 0.0)],
            6 | 7 => {
                let side = z - zone::LEG;
                let o = LEG + LEG_N * side;
                let l = if side == 0 { &k.leg_r } else { &k.leg_l };
                let (u, f) = (l.b - l.a, l.c - l.b);
                let (lu, lf) = (u.len(), f.len());
                let (tu, tf) = ((p - l.a).dot(u) / lu, (p - l.b).dot(f) / lf);
                if tu < lu * 0.55 {
                    stops(tu, &[(-0.09 * s, PELVIS), (0.01 * s, o), (0.13 * s, o + 1)])
                } else if tf < lf * 0.80 {
                    let x = if tu < lu { tu - lu } else { tf.max(0.0) };
                    stops(x, &[(-0.07 * s, o + 1), (0.0, o + 2), (0.07 * s, o + 3)])
                } else {
                    let fs = self.build.feet * s;
                    // What lies ahead of the ankle is foot, however high it stands.
                    let ahead = (p - l.c).dot(l.end.x);
                    let w = stops(tf + (ahead - 0.040 * fs).max(0.0), &[(lf * 0.86, o + 3), (lf * 1.0, o + 4)]);
                    if w[1].1 > 0.0 {
                        return w;
                    }
                    if w[0].0 == o + 4 {
                        return stops(ahead, &[(0.060 * fs, o + 4), (0.105 * fs, o + 5)]);
                    }
                    w
                }
            }
            10..=29 => {
                let side = (z - 10) / 10;
                let i = (z - 10) % 10;
                let o = ARM + ARM_N * side;
                let b = o + 6 + i;
                let f = &self.frames[b as usize];
                let t = (p - f.p).dot(f.r.y);
                let before = if i & 1 == 1 { b - 1 } else { o + 5 };
                stops(t, &[(-0.008 * s, before), (0.009 * s, b)])
            }
            z if z >= zone::CHAIN => {
                let mut base = CHAIN;
                for (i, (c, pts)) in self.chains.iter().enumerate() {
                    if i as u8 == z - zone::CHAIN {
                        return Self::along(pts, base, p);
                    }
                    base += c.segs as u8;
                }
                [(HEAD, 1.0), (0, 0.0), (0, 0.0), (0, 0.0)]
            }
            _ => {
                let waist = k.pelvis.lerp(k.chest, 0.42).y;
                let w = stops(p.y, &[(k.pelvis.y + 0.01 * s, PELVIS), (waist, BELLY), (k.chest.y - 0.02 * s, CHEST), (k.neck.y - 0.005 * s, CHEST), (k.neck.y + 0.05 * s, NECK), (k.head.y - 0.055 * s, HEAD)]);
                // Close to a shoulder the cloth follows the arm a little.
                let (a, side) = if p.z > 0.0 { (&k.arm_r, 0) } else { (&k.arm_l, 1) };
                let q = (a.a - p).mul_el(v3(0.8, 1.0, 1.0)).len();
                let f = 0.72 * (1.0 - smoothstep(0.045 * s, 0.150 * s, q));
                if f <= 0.0 {
                    return w;
                }
                let mut w = w;
                for q in &mut w {
                    q.1 *= 1.0 - f;
                }
                w[3] = (ARM + ARM_N * side, f);
                w
            }
        }
    }
    fn along(pts: &[V3], base: u8, p: V3) -> W {
        // Nearest point on the run, then share between the links beside it.
        let mut best = (f32::MAX, 0.0f32);
        for (i, q) in pts.windows(2).enumerate() {
            let d = q[1] - q[0];
            let t = clamp((p - q[0]).dot(d) / d.dot(d), 0.0, 1.0);
            let e = (q[0] + d * t - p).len();
            if e < best.0 {
                best = (e, i as f32 + t);
            }
        }
        let n = pts.len() - 1;
        let x = clamp(best.1 - 0.5, 0.0, n as f32 - 1.0);
        let i = x as usize;
        let t = x - i as f32;
        let j = (i + 1).min(n - 1);
        [(base + i as u8, 1.0 - t), (base + j as u8, t), (0, 0.0), (0, 0.0)]
    }
}
/// Adds one set of weights to another.
pub fn mingle(a: &mut Vec<(u8, f32)>, w: &W, k: f32) {
    for (b, x) in w {
        if *x > 0.0 {
            match a.iter_mut().find(|q| q.0 == *b) {
                Some(q) => q.1 += x * k,
                None => a.push((*b, x * k)),
            }
        }
    }
}
/// The four strongest, as bytes that sum to 255.
pub fn seal(mut a: Vec<(u8, f32)>) -> ([u8; 4], [u8; 4]) {
    a.sort_by(|p, q| q.1.partial_cmp(&p.1).unwrap());
    a.truncate(4);
    let s: f32 = a.iter().map(|q| q.1).sum::<f32>().max(1e-6);
    let (mut b, mut w) = ([0u8; 4], [0u8; 4]);
    let mut left = 255i32;
    for (i, q) in a.iter().enumerate() {
        b[i] = q.0;
        let v = ((q.1 / s) * 255.0).round() as i32;
        let v = v.min(left);
        w[i] = v as u8;
        left -= v;
    }
    w[0] = (w[0] as i32 + left) as u8;
    (b, w)
}
