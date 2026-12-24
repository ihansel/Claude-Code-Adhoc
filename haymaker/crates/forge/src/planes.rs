//! The figure in blocks.
//!
//! An artist who spots blacks does not follow every muscle. He sees a box for
//! the ribs, a box for the hips and a square post for each limb, and gives a
//! whole side of the box to the dark. This says which way the box faces at any
//! point of a body, and ink shadows go by that.

use crate::math::*;
use crate::rig::Limb;
use crate::skin::{zone, Bind};

/// Normal of a box with rounded corners, from where a point lies around it.
fn boxed(x: f32, z: f32, a: f32, b: f32) -> (f32, f32) {
    let (x, z) = (x / a, z / b);
    let l = (x * x + z * z).sqrt().max(1e-5);
    let (x, z) = (x / l, z / l);
    let (x, z) = (x * x * x / a, z * z * z / b);
    let l = (x * x + z * z).sqrt().max(1e-9);
    (x / l, z / l)
}

/// A square post from `a` to `b`, one face turned to `front`.
fn post(p: V3, a: V3, b: V3, front: V3, turn: f32) -> V3 {
    let d = b - a;
    let up = d.norm();
    let t = clamp((p - a).dot(up), 0.0, d.len());
    let q = p - (a + up * t);
    let f = (front - up * front.dot(up)).norm();
    let o = up.cross(f);
    let (sn, cs) = turn.sin_cos();
    let (f, o) = (f * cs + o * sn, o * cs - f * sn);
    let (x, z) = boxed(q.dot(f), q.dot(o), 1.0, 1.0);
    // Over the end of a post its top takes over.
    let e = q.dot(up);
    let r = (q.dot(q) - e * e).max(0.0).sqrt();
    let k = smoothstep(0.35, 1.6, e.abs() / r.max(1e-4));
    ((f * x + o * z) * (1.0 - k) + up * (e.signum() * k)).norm()
}

fn limb(p: V3, l: &Limb, front: V3, turn: (f32, f32), soft: f32) -> V3 {
    let lo = (l.c - l.b).norm();
    let k = smoothstep(-soft, soft, (p - l.b).dot(lo));
    let u = post(p, l.a, l.b, front, turn.0);
    if k <= 0.0 {
        return u;
    }
    u.lerp(post(p, l.b, l.c, front, turn.1), k).norm()
}

/// Which way the block at `p` faces. `n` is the surface there; it decides
/// what looks up and what hangs over.
pub fn facing(bind: &Bind, p: V3, n: V3, z: u8) -> Option<V3> {
    let k = &bind.skel;
    let s = k.s;
    let x = v3(1.0, 0.0, 0.0);
    match z {
        2 | 3 => Some(limb(p, if z == 2 { &k.arm_r } else { &k.arm_l }, x, (0.0, 0.0), 0.05 * s)),
        6 | 7 => Some(limb(p, if z == 6 { &k.leg_r } else { &k.leg_l }, x, (0.0, 0.0), 0.05 * s)),
        // What is strapped on keeps its own shape: it is no part of the trunk.
        zone::TORSO | zone::HIPS => {
            // Ribs are wider than they are deep, and the belly rounder.
            let t = clamp((p.y - k.pelvis.y) / (k.neck.y - k.pelvis.y).max(1e-3), 0.0, 1.0);
            let c = k.pelvis.lerp(k.neck, t);
            let (x, z) = boxed(p.x - c.x + 0.010 * s, p.z, 0.120, 0.150 + 0.030 * t);
            let y = clamp(n.y * 0.9, -0.95, 0.95);
            let r = (1.0 - y * y).sqrt();
            Some(v3(x * r, y, z * r))
        }
        _ => None,
    }
}
