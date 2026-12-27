//! The skeleton: named pose channels, body proportions and the solver that
//! turns one into joint positions for the other.
//!
//! Hands and feet are placed by inverse kinematics in units of arm and leg
//! length, so one animation library fits a wiry courier and a barrel-chested
//! wrestler alike.

use crate::math::*;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// name, first slot, slot count
pub const CHANNELS: &[(&str, usize, usize)] = &[
    ("o", 0, 3),     // whole-body offset
    ("r", 3, 3),     // whole-body spin (screen plane), yaw, roll
    ("hip", 6, 3),   // pelvis position, leg lengths
    ("pel", 9, 3),   // pelvis yaw, pitch, roll
    ("ch", 12, 3),   // chest yaw, pitch, roll
    ("hd", 15, 3),   // head yaw, pitch, roll
    ("hr", 18, 3),   // right (near) hand, arm lengths from the neck base
    ("hl", 21, 3),   // left (far) hand
    ("er", 24, 3),   // right elbow pole
    ("el", 27, 3),   // left elbow pole
    ("fr", 30, 3),   // right (near) foot, leg lengths
    ("fl", 33, 3),   // left (far) foot
    ("kr", 36, 3),   // right knee pole
    ("kl", 39, 3),   // left knee pole
    ("tr", 42, 2),   // right foot pitch (toe down +), yaw
    ("tl", 44, 2),   // left foot pitch, yaw
    ("gr", 46, 1),   // right grip 0 open .. 1 fist
    ("gl", 47, 1),   // left grip
    ("wp", 48, 2),   // held item angle, lean
    ("face", 50, 3), // mouth open, eyes shut, brow anger
    ("sq", 53, 1),   // squash (<1) and stretch (>1)
    ("wr", 54, 1),   // right wrist roll, degrees, palm down is about 80
    ("wl", 55, 1),   // left wrist roll
    ("rod", 56, 4),  // a long thing in both hands: left hand on it, how far up, how far out, turned to you
];
pub const SLOTS: usize = 60;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pose(pub [f32; SLOTS]);

impl Default for Pose {
    fn default() -> Self {
        let mut p = Pose([0.0; SLOTS]);
        p.set("hip", &[0.0, 0.97, 0.0]);
        p.set("pel", &[30.0, 0.0, 0.0]);
        p.set("ch", &[35.0, 2.0, 0.0]);
        p.set("hd", &[38.0, 0.0, 0.0]);
        p.set("hr", &[0.05, -0.85, 0.35]);
        p.set("hl", &[0.05, -0.85, -0.35]);
        p.set("er", &[-0.5, -0.8, 0.5]);
        p.set("el", &[-0.3, -0.8, -0.6]);
        p.set("fr", &[-0.12, 0.0, 0.14]);
        p.set("fl", &[0.14, 0.0, -0.14]);
        p.set("kr", &[1.0, 0.0, 0.45]);
        p.set("kl", &[1.0, 0.0, 0.1]);
        p.set("tr", &[0.0, 38.0]);
        p.set("tl", &[0.0, 12.0]);
        p.set("gr", &[0.8]);
        p.set("gl", &[0.8]);
        p.set("wp", &[60.0, 0.0]);
        p.set("sq", &[1.0]);
        p
    }
}

impl Pose {
    fn set(&mut self, name: &str, v: &[f32]) {
        let c = CHANNELS.iter().find(|c| c.0 == name).expect("channel");
        self.0[c.1..c.1 + c.2].copy_from_slice(v);
    }
    pub fn v(&self, i: usize) -> V3 {
        v3(self.0[i], self.0[i + 1], self.0[i + 2])
    }
    /// Overlays the channels named in a JSON object. A name with a plus in front
    /// adds to what is there, so one walk can carry everybody's own stance.
    pub fn apply(&mut self, v: &Value) -> Result<(), String> {
        let Some(o) = v.as_object() else { return Err("pose must be an object".into()) };
        for (k, val) in o {
            let (name, keep) = match k.strip_prefix('+') {
                Some(n) => (n, 1.0),
                None => (k.as_str(), 0.0),
            };
            let Some(c) = CHANNELS.iter().find(|c| c.0 == name) else {
                if matches!(name, "p" | "d" | "n" | "e") {
                    continue;
                }
                return Err(format!("no channel called \"{name}\""));
            };
            let mut put = |i: usize, n: &Value| -> Result<(), String> {
                let n = n.as_f64().ok_or_else(|| format!("{k}: not a number"))? as f32;
                self.0[c.1 + i] = self.0[c.1 + i] * keep + n;
                Ok(())
            };
            match val {
                Value::Number(_) => put(0, val)?,
                Value::Array(a) => {
                    for (i, n) in a.iter().take(c.2).enumerate() {
                        put(i, n)?;
                    }
                }
                _ => return Err(format!("{k}: expected number or list")),
            }
        }
        Ok(())
    }
    /// How far a rod has been let out through the hand, in metres.
    pub fn let_out(&self, b: &Build) -> f32 {
        self.0[58] * 0.58 * b.height / 1.82 * b.arm_len
    }
    pub fn mix(&self, o: &Pose, t: f32) -> Pose {
        let mut r = *self;
        for i in 0..SLOTS {
            r.0[i] = mix(self.0[i], o.0[i], t);
        }
        r
    }
}

/// Proportions. Everything is a multiplier around a heroic default except
/// `height`, which is in metres.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct Build {
    pub height: f32,
    pub head: f32,
    pub neck: f32,
    pub shoulders: f32,
    pub chest: f32,
    pub waist: f32,
    pub belly: f32,
    pub hips: f32,
    pub bust: f32,
    pub arms: f32,
    pub forearms: f32,
    pub hands: f32,
    pub thighs: f32,
    pub calves: f32,
    pub feet: f32,
    /// Degrees that a shoe tips the foot, for those who fight in heels.
    pub heel: f32,
    pub arm_len: f32,
    pub leg_len: f32,
    pub torso_len: f32,
    pub muscle: f32,
    pub jaw: f32,
    pub nose: f32,
    /// How far the brow juts, and how hollow the cheeks are.
    pub brow: f32,
    pub gaunt: f32,
    /// The shape of the skull: how tall the crown is, how far the chin comes
    /// out to meet you, and how much fat hangs under the jaw.
    pub crown: f32,
    pub chin: f32,
    pub jowls: f32,
    /// The drawn face: how wide the eyes open, how far their outer corners
    /// lift (below zero they droop), the weight of the brows, the width of
    /// the mouth.
    pub eyes: f32,
    pub slant: f32,
    pub brows: f32,
    pub mouth: f32,
}
impl Default for Build {
    fn default() -> Self {
        Build {
            height: 1.82,
            head: 1.0,
            neck: 1.0,
            shoulders: 1.0,
            chest: 1.0,
            waist: 1.0,
            belly: 0.0,
            hips: 1.0,
            bust: 0.0,
            arms: 1.0,
            forearms: 1.0,
            hands: 1.0,
            thighs: 1.0,
            calves: 1.0,
            feet: 1.0,
            heel: 0.0,
            arm_len: 1.0,
            leg_len: 1.0,
            torso_len: 1.0,
            muscle: 1.0,
            jaw: 1.0,
            nose: 1.0,
            brow: 1.0,
            gaunt: 0.5,
            crown: 1.0,
            chin: 1.0,
            jowls: 0.0,
            eyes: 1.0,
            slant: 0.0,
            brows: 1.0,
            mouth: 1.0,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Limb {
    pub a: V3,
    pub b: V3,
    pub c: V3,
    /// Frame at the end effector: Y points down the limb.
    pub end: M3,
    /// Which way the elbow or knee points.
    pub n: V3,
}

impl Limb {
    fn sized(self, k: f32) -> Limb {
        Limb { a: self.a * k, b: self.b * k, c: self.c * k, ..self }
    }
}
impl Skel {
    /// The same bones on a larger or a smaller page.
    pub fn sized(self, k: f32) -> Skel {
        Skel {
            s: self.s * k,
            pelvis: self.pelvis * k,
            chest: self.chest * k,
            neck: self.neck * k,
            head: self.head * k,
            arm_r: self.arm_r.sized(k),
            arm_l: self.arm_l.sized(k),
            leg_r: self.leg_r.sized(k),
            leg_l: self.leg_l.sized(k),
            rod: self.rod.map(|(p, m)| (p * k, m)),
            ..self
        }
    }
}

/// Solved joints, in metres, x forward, y up from the ground, z to the viewer.
#[derive(Clone, Copy, Debug)]
pub struct Skel {
    pub s: f32,
    pub pelvis: V3,
    pub rp: M3,
    pub chest: V3,
    pub rc: M3,
    pub neck: V3,
    pub head: V3,
    pub rh: M3,
    pub arm_r: Limb,
    pub arm_l: Limb,
    pub leg_r: Limb,
    pub leg_l: Limb,
    pub grip_r: f32,
    pub grip_l: f32,
    pub weapon: (f32, f32),
    /// A long thing held as such (the channel `rod`): where its grip is, and
    /// its frame, X towards the point.
    pub rod: Option<(V3, M3)>,
    pub face: V3,
    pub root: M3,
}

pub fn ik(a: V3, target: V3, l1: f32, l2: f32, pole: V3) -> (V3, V3, V3) {
    let d = target - a;
    let max = (l1 + l2) * 0.998;
    let min = (l1 - l2).abs() + 0.12 * (l1 + l2);
    let len = clamp(d.len(), min, max);
    let dir = if d.len() < 1e-4 { v3(0.0, -1.0, 0.0) } else { d.norm() };
    let x = (l1 * l1 - l2 * l2 + len * len) / (2.0 * len);
    let h = (l1 * l1 - x * x).max(0.0).sqrt();
    let mut n = pole - dir * pole.dot(dir);
    if n.len() < 1e-3 {
        n = v3(0.3, 0.2, 1.0) - dir * v3(0.3, 0.2, 1.0).dot(dir);
    }
    let n = n.norm();
    (a + dir * x + n * h, a + dir * len, n)
}

pub fn solve(b: &Build, p: &Pose) -> Skel {
    let s = b.height / 1.82;
    let leg = 0.90 * s * b.leg_len;
    let ankle = 0.075 * s * b.feet;
    let (th, sh) = ((leg - ankle) * 0.50, (leg - ankle) * 0.50);
    let arm_u = 0.305 * s * b.arm_len;
    let arm_f = 0.275 * s * b.arm_len;
    let arm = arm_u + arm_f;
    let root = M3::rot_z(-p.0[3] * std::f32::consts::PI / 180.0)
        .mul(&M3::body(p.0[4], 0.0, p.0[5]));
    let pivot = v3(0.0, leg * 0.98, 0.0);
    let off = p.v(0) * leg;
    let place = |v: V3| root.apply(v - pivot) + pivot + off;

    // High heels lift all of her, not only her ankles.
    let tip = b.heel.to_radians().sin() * s * b.feet;
    let pelvis = p.v(6).mul_el(v3(leg, leg, leg)) + v3(0.0, tip * 0.095, 0.0);
    let rp = M3::body(p.0[9], p.0[10], p.0[11]);
    let rc = M3::body(p.0[12], p.0[13], p.0[14]);
    let rh = M3::body(p.0[15], p.0[16], p.0[17]);
    let t = 0.52 * s * b.torso_len;
    let waist = pelvis + rp.y * (t * 0.26);
    let chest = waist + rc.y * (t * 0.40);
    let neck = chest + rc.y * (t * 0.34);
    let head = neck + (rc.y * 0.4 + rh.y * 0.6).norm() * ((0.105 + 0.092 * b.head) * s * clamp(1.25 - 0.28 * b.neck, 0.72, 1.0))
        + rh.x * (0.040 * s);
    let sw = 0.205 * s * b.shoulders;
    let limb = |h: V3, pole: V3, side: f32| {
        let tgt = neck + h * arm;
        let mut sh = neck + rc.apply(v3(-0.012 * s, -0.052 * s, side * sw));
        // Shoulders follow a reaching hand.
        let d = tgt - sh;
        let reach = clamp(d.len() / arm, 0.0, 1.0);
        sh += d.norm() * (0.055 * s * reach * reach);
        if h.y > 0.0 {
            sh += rc.y * (0.05 * s * clamp(h.y, 0.0, 1.0));
        }
        let (e, w, n) = ik(sh, tgt, arm_u, arm_f, pole);
        (sh, e, w, n)
    };
    let (ra, rb, rcx, rn) = limb(p.v(18), p.v(24), 1.0);
    let (la, lb, lc, ln) = limb(p.v(21), p.v(27), -1.0);
    let hw = 0.092 * s * b.hips;
    let legf = |f: V3, pole: V3, side: f32, tp: f32, ty: f32| {
        let hip = pelvis + rp.apply(v3(0.0, -0.02 * s, side * hw));
        let tp = tp + b.heel;
        let toe = M3::body(ty, tp, 0.0);
        // The target is the sole under the ankle; the heel lifts with pitch.
        let ground = v3(f.x * leg, f.y * leg, f.z * leg);
        let lift = (tp.max(0.0).to_radians().sin() * 0.13 * s * b.feet - tip * 0.035).max(0.0);
        let an = ground + v3(0.0, ankle + lift, 0.0);
        let (k, a, n) = ik(hip, an, th, sh, pole);
        (hip, k, a, toe, n)
    };
    let (r0, r1, r2, rt, rkn) = legf(p.v(30), p.v(36), 1.0, p.0[42], p.0[43]);
    let (l0, l1, l2, lt, lkn) = legf(p.v(33), p.v(39), -1.0, p.0[44], p.0[45]);
    let hand = |a: V3, b: V3, roll: f32| M3::along(b - a, v3(0.2, 1.0, 0.1)).mul(&M3::rot_y(roll.to_radians()));
    let g = |m: M3| root.mul(&m);
    let (mut er, mut el) = (hand(rb, rcx, -p.0[54]), hand(lb, lc, p.0[55]));
    let (mut lb, mut lc, mut la, mut ln, mut rod) = (lb, lc, la, ln, None);
    if p.0[56..60].iter().any(|v| *v != 0.0) {
        // A spear is held, not carried along: the near hand has it, and the
        // far hand is wherever on the shaft it has been told to be.
        let w = M3::rot_y(-p.0[59].to_radians()).mul(&M3::rot_z(p.0[48].to_radians())).mul(&M3::rot_x(p.0[49].to_radians()));
        let hs = s * b.hands;
        let palm = |m: &M3, side: f32| m.y * (0.060 * hs) + m.z * (0.026 * hs * side);
        er = clasp(rcx - rb, &er, w.x);
        let at = rcx + palm(&er, 1.0);
        let k = clamp(p.0[56], 0.0, 1.0);
        if k > 0.001 {
            let sh = neck + rc.apply(v3(-0.012 * s, -0.052 * s, -sw));
            // As far up it as the arm goes, if it was told further.
            let near = (sh - at).dot(w.x);
            let off = (sh - at - w.x * near).len();
            let room = ((arm * 1.06).powi(2) - off * off).max(0.0).sqrt();
            let q = at + w.x * clamp(p.0[57] * arm, near - room, near + room);
            let mut to = q - (q - sh).norm() * (0.060 * hs);
            let free = lc;
            for _ in 0..3 {
                let h = (free.lerp(to, k) - neck) * (1.0 / arm);
                (la, lb, lc, ln) = limb(h, p.v(27), -1.0);
                let m = clasp(lc - lb, &hand(lb, lc, p.0[55]), w.x);
                to = q - palm(&m, -1.0);
                if k > 0.5 {
                    el = m;
                }
            }
        }
        rod = Some((place(at + w.x * (p.0[58] * arm)), root.mul(&w)));
    }
    Skel {
        s,
        pelvis: place(pelvis),
        rp: g(rp),
        chest: place(chest),
        rc: g(rc),
        neck: place(neck),
        head: place(head),
        rh: g(rh),
        arm_r: Limb { a: place(ra), b: place(rb), c: place(rcx), end: g(er), n: root.apply(rn) },
        arm_l: Limb { a: place(la), b: place(lb), c: place(lc), end: g(el), n: root.apply(ln) },
        leg_r: Limb { a: place(r0), b: place(r1), c: place(r2), end: g(rt), n: root.apply(rkn) },
        leg_l: Limb { a: place(l0), b: place(l1), c: place(l2), end: g(lt), n: root.apply(lkn) },
        grip_r: p.0[46],
        grip_l: p.0[47],
        weapon: (p.0[48], p.0[49]),
        rod,
        face: p.v(50),
        root,
    }
}

/// The end of an arm that closes on a rod: the hand's thumb side lies along it,
/// whichever way round is less of a twist, and the wrist gives a little.
fn clasp(fore: V3, was: &M3, rod: V3) -> M3 {
    let x = if was.x.dot(rod) < 0.0 { -rod } else { rod };
    let f = fore.norm();
    let mut y = f - x * f.dot(x);
    if y.len() < 0.35 {
        // Straight down the line of the arm: it lies across the palm instead.
        y = y + was.y.cross(x).cross(x) * -0.35;
    }
    M3::along(y.norm(), x)
}

/// The pose every body is sculpted in: upright, arms out at an easy angle,
/// joints a touch bent so the skinning knows which way they fold.
pub fn bind_pose() -> Pose {
    let mut p = Pose::default();
    p.set("hip", &[0.0, 0.985, 0.0]);
    p.set("pel", &[0.0, 0.0, 0.0]);
    p.set("ch", &[0.0, 0.0, 0.0]);
    p.set("hd", &[0.0, 0.0, 0.0]);
    p.set("hr", &[0.03, -0.80, 0.98]);
    p.set("hl", &[0.03, -0.80, -0.98]);
    p.set("er", &[-1.0, 0.0, 0.0]);
    p.set("el", &[-1.0, 0.0, 0.0]);
    p.set("fr", &[-0.01, 0.0, 0.17]);
    p.set("fl", &[-0.01, 0.0, -0.17]);
    p.set("kr", &[1.0, 0.0, 0.0]);
    p.set("kl", &[1.0, 0.0, 0.0]);
    p.set("tr", &[0.0, 0.0]);
    p.set("tl", &[0.0, 0.0]);
    p.set("gr", &[0.0]);
    p.set("gl", &[0.0]);
    p
}
