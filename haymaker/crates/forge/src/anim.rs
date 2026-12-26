//! Motion. Key poses go in as an animator would pencil them; what comes out
//! has arcs, overlap, follow-through and weight.
//!
//! Three things happen to every clip when it is compiled. Held keys are left
//! late and arrived at hard. Hips lead, chest follows, hands land on time and
//! the head trails. Then each part of the body chases its track on a spring of
//! its own, so stops settle instead of freezing.
//!
//! At play time a [`Puppet`] joins clips by carrying the difference and
//! letting it die away, and lays physical reactions on top.

use crate::body::{ChainKind, ChainSpec};
use crate::clip::{ease, Library};
use crate::limp::Limp;
use crate::math::*;
use crate::rig::*;
use crate::skin::{skin, Bind, Mat};

/// One pose per tick.
#[derive(Clone, Debug, Default)]
pub struct Track {
    pub p: Vec<Pose>,
    pub looped: bool,
    pub turn: bool,
    pub wind: [f32; 2],
    /// How far one loop carries the body, in leg lengths; 0 when it does not.
    pub stride: f32,
    /// Planted feet go with the body instead of staying where they were put.
    pub slide: bool,
    /// The tick each key is reached.
    pub keys: Vec<f32>,
    /// The guard this body fights from: what a wind-up strains away from.
    pub rest: Pose,
}

impl Track {
    pub fn at(&self, t: f32) -> Pose {
        let n = self.p.len();
        if n == 0 {
            return Pose::default();
        }
        let t = if self.looped { t.rem_euclid(n as f32) } else { clamp(t, 0.0, n as f32 - 1.0) };
        let i = t as usize;
        let j = if i + 1 < n { i + 1 } else if self.looped { 0 } else { i };
        self.p[i.min(n - 1)].mix(&self.p[j], t - i as f32)
    }
}

/// Spring stiffness (radians per tick), damping, and how many ticks ahead of
/// the hands a channel runs.
fn feel(slot: usize) -> (f32, f32, f32) {
    match slot {
        0..=2 => (1.5, 0.9, 0.6),
        3..=5 => (0.0, 0.0, 0.0),
        6..=8 => (1.05, 0.75, 1.5),
        9..=11 => (1.10, 0.75, 1.6),
        12..=14 => (0.95, 0.62, 1.0),
        15..=17 => (0.62, 0.62, 0.3),
        18..=23 => (1.15, 0.66, 1.1),
        24..=29 => (0.90, 1.00, 1.2),
        30..=35 => (1.35, 0.84, 1.1),
        36..=41 => (0.90, 1.00, 1.2),
        42..=45 => (1.00, 0.70, 0.9),
        46..=47 => (0.80, 0.90, 1.0),
        48..=49 => (1.10, 0.70, 1.0),
        // A rod goes where it is sent and stops there.
        56..=57 => (0.90, 1.00, 1.4),
        58..=59 => (1.25, 0.80, 1.0),
        50..=52 => (0.90, 0.95, 1.2),
        53 => (0.90, 0.50, 0.8),
        _ => (1.0, 0.8, 1.0),
    }
}

pub fn compile(lib: &Library, name: &str) -> Result<Track, String> {
    let v = lib.clips.get(name).ok_or_else(|| format!("no clip called \"{name}\""))?;
    let keys = v.get("keys").and_then(|k| k.as_array()).ok_or_else(|| format!("clip {name}: needs a \"keys\" list"))?;
    let looped = v.get("loop").and_then(|x| x.as_bool()).unwrap_or(false);
    let num = |k: &serde_json::Value, n: &str, d: f32| k.get(n).and_then(|x| x.as_f64()).map(|x| x as f32).unwrap_or(d);
    let wind = v.get("wind").and_then(|w| w.as_array()).map(|a| [a[0].as_f64().unwrap_or(0.0) as f32, a.get(1).and_then(|x| x.as_f64()).unwrap_or(0.0) as f32]).unwrap_or([0.0; 2]);
    let stride = num(v, "stride", 0.0);
    let slide = v.get("slide").and_then(|x| x.as_bool()).unwrap_or(false);
    let (mut pose, mut span) = (vec![], vec![]);
    let mut cur = Pose::default();
    for k in keys {
        if let Some(p) = k.get("p").and_then(|x| x.as_str()) {
            cur = lib.pose(p, 0)?;
        }
        cur.apply(k)?;
        pose.push(cur);
        let e = k.get("e").and_then(|x| x.as_str()).unwrap_or("");
        span.push((num(k, "d", 6.0).max(1.0), k.get("n").and_then(|x| x.as_u64()).unwrap_or(0) > 0 || !e.is_empty(), e.to_string()));
    }
    let rest = lib.pose("guard", 0).unwrap_or_default();
    if v.get("turn").is_some() {
        return Ok(Track { p: vec![pose[0]], looped, turn: true, wind, stride, slide, keys: vec![0.0], rest });
    }
    let n = pose.len();
    let start: Vec<f32> = span.iter().scan(0.0, |a, s| { let r = *a; *a += s.0; Some(r) }).collect();
    let total: f32 = span.iter().map(|s| s.0).sum();
    // Whatever is in the hand may go all the way round and carry on from there.
    let round = if looped { ((pose[n - 1].0[48] - pose[0].0[48]) / 360.0).round() * 360.0 } else { 0.0 };
    // The raw curve, at any time.
    let raw = |t: f32| -> Pose {
        let lap = if looped { (t / total).floor() * round } else { 0.0 };
        let t = if looped { t.rem_euclid(total) } else { clamp(t, 0.0, total - 0.001) };
        let i = start.iter().rposition(|s| *s <= t).unwrap_or(0);
        let (d, glide, e) = &span[i];
        let next = if i + 1 < n { i + 1 } else if looped { 0 } else { return pose[i] };
        let u = (t - start[i]) / d;
        let mut out = pose[i];
        if looped && n > 2 {
            // Smooth through every key: Catmull-Rom on a ring.
            let (p0, p3) = (&pose[(i + n - 1) % n], &pose[(next + 1) % n]);
            let (d0, d2) = (span[(i + n - 1) % n].0, span[next].0);
            for s in 0..SLOTS {
                let turn = if s == 48 { round } else { 0.0 };
                let (a, b) = (pose[i].0[s], pose[next].0[s] + if next == 0 { turn } else { 0.0 });
                let before = p0.0[s] - if i == 0 { turn } else { 0.0 };
                let after = p3.0[s] + if i + 2 >= n { turn } else { 0.0 };
                let m1 = (b - before) / (d0 + d) * d;
                let m2 = (after - a) / (d + d2) * d;
                let (u2, u3) = (u * u, u * u * u);
                out.0[s] = (2.0 * u3 - 3.0 * u2 + 1.0) * a + (u3 - 2.0 * u2 + u) * m1 + (3.0 * u2 - 2.0 * u3) * b + (u3 - u2) * m2;
            }
            for s in [31, 34] {
                out.0[s] = out.0[s].max(0.0);
            }
            out.0[48] += lap;
            return out;
        }
        let k = if *glide || looped {
            ease(if e.is_empty() { "io" } else { e }, u)
        } else {
            // Wait, then go. Longer keys leave later.
            let w = (d * 0.62).min(2.6 + 0.16 * span[next].0).max(1.0).min(*d);
            let q = clamp((t - start[i] - (d - w)) / w, 0.0, 1.0);
            // A held pose is never still: it creeps the way it is going.
            let drift = 0.11 * u * (d / 6.0).min(1.0);
            drift + (1.0 - drift) * q * q * (1.6 - 0.6 * q)
        };
        out = pose[i].mix(&pose[next], k);
        // Whole-body spins keep turning through their keys.
        for s in 3..6 {
            out.0[s] = mix(pose[i].0[s], pose[next].0[s], u);
        }
        out
    };
    let ticks = total.round() as usize;
    let cycles = if looped { 3 } else { 1 };
    let mut st = [(0.0f32, 0.0f32); SLOTS];
    let first = raw(0.0);
    for s in 0..SLOTS {
        st[s].0 = first.0[s];
    }
    let mut out = vec![Pose::default(); ticks];
    const SUB: usize = 4;
    for i in 0..ticks * cycles {
        for q in 0..SUB {
            let t = i as f32 + q as f32 / SUB as f32;
            // Channels share a handful of leads; sample once for each.
            let mut seen: Vec<(f32, Pose)> = Vec::with_capacity(12);
            for s in 0..SLOTS {
                let (w, z, lead) = feel(s);
                let ix = match seen.iter().position(|x| x.0 == lead) {
                    Some(i) => i,
                    None => {
                        seen.push((lead, raw(t + lead)));
                        seen.len() - 1
                    }
                };
                let x = seen[ix].1 .0[s];
                if w == 0.0 {
                    st[s].0 = x;
                    continue;
                }
                if q == 0 && i >= ticks * (cycles - 1) {
                    out[i % ticks].0[s] = st[s].0 - if s == 48 { round * (cycles - 1) as f32 } else { 0.0 };
                }
                let h = 1.0 / SUB as f32;
                st[s].1 += (w * w * (x - st[s].0) - 2.0 * z * w * st[s].1) * h;
                st[s].0 += st[s].1 * h;
            }
            if q == 0 && i >= ticks * (cycles - 1) {
                let o = &mut out[i % ticks];
                for s in 3..6 {
                    o.0[s] = st[s].0;
                }
                o.0[31] = o.0[31].max(0.0);
                o.0[34] = o.0[34].max(0.0);
            }
        }
    }
    Ok(Track { p: out, looped, turn: false, wind, stride, slide, keys: start, rest })
}

/// A damped spring with a velocity that can be kicked.
#[derive(Clone, Copy, Debug, Default)]
pub struct Spring {
    pub x: f32,
    pub v: f32,
}
impl Spring {
    pub fn step(&mut self, to: f32, w: f32, z: f32) {
        for _ in 0..2 {
            self.v += (w * w * (to - self.x) - 2.0 * z * w * self.v) * 0.5;
            self.x += self.v * 0.5;
        }
    }
    /// One tick towards nought, exactly, however stiff: `z` below one runs a
    /// little past it and comes back.
    fn settle(&mut self, w: f32, z: f32) {
        let a = z * w;
        let d = w * (1.0 - z * z).max(0.0).sqrt();
        let (e, c) = ((-a).exp(), d.cos());
        let s = if d > 1e-4 { d.sin() / d } else { 1.0 };
        (self.x, self.v) = (e * (self.x * (c + a * s) + self.v * s), e * (self.v * (c - a * s) - w * w * self.x * s));
    }
}

/// How long a channel takes to join a new clip, against the others, and how
/// springily it gets there. The eyes are there first, the hips carry the
/// weight, and the hands come last and swing past: nothing arrives together.
/// Not in a blow, where everything lands on its tick.
fn arrive(slot: usize) -> (f32, f32) {
    match slot {
        6..=11 => (0.85, 0.95),
        12..=14 => (1.05, 0.78),
        15..=17 => (0.75, 0.80),
        18..=20 | 24..=26 => (1.30, 0.62),
        21..=23 | 27..=29 => (1.60, 0.60),
        46..=49 | 54..=55 => (1.50, 0.70),
        _ => (1.0, 1.0),
    }
}

/// What the game tells a puppet each tick.
#[derive(Clone, Copy, Debug, Default)]
pub struct Cue {
    pub clip: usize,
    pub t: f32,
    /// Ticks over which to join a new clip.
    pub join: f32,
    /// Speed in metres per tick, forward and up.
    pub v: [f32; 2],
    pub face: f32,
    pub spin: f32,
    pub ground: bool,
    /// Frozen by a hit.
    /// Held at the moment a blow arrives.
    pub struck: bool,
    pub stop: bool,
    /// How far through a wind-up, from 0 to 1: the pose that is held keeps
    /// going the way it was going, and starts to shake.
    pub brace: f32,
    /// Off its feet, and not by its own doing.
    pub limp: bool,
    /// How far limbs go their own way, from 0 to 1: see [`crate::limp`].
    pub slack: f32,
    /// Metres off the ground, and what a tick of falling adds to a tick's way.
    pub high: f32,
    pub fall: f32,
    /// Metres a tick towards the viewer.
    pub side: f32,
    /// Somebody else's body to take hold of, for each hand: a point in this
    /// body's own space, in metres.
    pub grab: [Option<V3>; 2],
    /// How freely head and hands trail behind the body, from 0 to 1. A blow
    /// has none of it.
    pub loose: f32,
    /// How this one of a gang carries themselves, over whatever the rest do.
    pub bearing: Option<Pose>,
}

/// A foot that knows where it stood. Poses say where feet should be; the
/// ground says where they are. When the two drift apart, the foot steps.
#[derive(Clone, Copy, Debug, Default)]
struct Sole {
    /// Where the foot is, forward and across, in leg lengths.
    at: [f32; 2],
    /// Where the step it is taking began.
    from: [f32; 2],
    /// Ticks into that step, and how many it takes.
    t: f32,
    n: f32,
    down: bool,
}

/// One body on stage.
#[derive(Clone, Debug)]
pub struct Puppet {
    clip: usize,
    t: f32,
    pub pose: Pose,
    /// What is left of the last clip: how far off the new one, and how fast
    /// it was going.
    off: [Spring; SLOTS],
    vel: [f32; SLOTS],
    len: f32,
    soles: [Sole; 2],
    /// Which way the legs carry the body: forward, and towards the viewer.
    heading: [f32; 2],
    grip: [(V3, f32); 2],
    /// How long this body has been frozen.
    held: f32,
    /// How much of their own bearing shows: none of it in a fight.
    own: [f32; 2],
    shake: f32,
    face: f32,
    /// What is left of a turn-round, in degrees: hips, chest and head. They
    /// set off together and get there one after the other.
    turn: [Spring; 3],
    /// How far that turn had to go.
    whole: f32,
    /// Hands and head left behind by whatever the body has just done: forward
    /// and up for each hand, and a nod.
    drag: [Spring; 5],
    past: [f32; 2],
    /// The pose as it was last drawn, with everything on it.
    shown: Pose,
    lean: Spring,
    vis: f32,
    hit: [Spring; 3],
    pub squash: Spring,
    air: bool,
    limbs: Limp,
    /// How far each hand gets out of the way of its owner's eyes, in metres.
    peek: [f32; 2],
    hair: Vec<(Vec<V3>, Vec<V3>)>,
    pub skel: Skel,
    pub now: Vec<Mat>,
    pub was: Vec<Mat>,
    fresh: bool,
}

impl Puppet {
    pub fn new(bind: &Bind) -> Puppet {
        Puppet {
            clip: usize::MAX,
            t: 0.0,
            pose: Pose::default(),
            off: [Spring::default(); SLOTS],
            vel: [0.0; SLOTS],
            len: 1.0,
            soles: Default::default(),
            heading: [1.0, 0.0],
            grip: [(V3::ZERO, 0.0); 2],
            held: 0.0,
            own: [0.0; 2],
            shake: 0.0,
            face: 0.0,
            turn: [Spring::default(); 3],
            whole: 1.0,
            drag: [Spring::default(); 5],
            past: [0.0; 2],
            shown: Pose::default(),
            lean: Spring::default(),
            vis: 0.0,
            hit: [Spring::default(); 3],
            squash: Spring::default(),
            air: false,
            limbs: Limp::default(),
            peek: [0.0; 2],
            hair: bind.chains.iter().map(|c| (c.1.clone(), c.1.clone())).collect(),
            skel: bind.skel,
            now: vec![],
            was: vec![],
            fresh: true,
        }
    }
    /// For how many ticks this body has been held.
    pub fn frozen(&self) -> f32 {
        self.held
    }
    /// A blow: strength about 1 for a jab, 3 for a haymaker; `high` for the head.
    pub fn strike(&mut self, power: f32, high: bool, twist: f32) {
        let p = power.min(3.5);
        self.hit[0].v += if high { -11.0 } else { 9.0 } * p;
        self.hit[1].v += twist * 9.0 * p;
        self.hit[2].v += twist * 5.0 * p;
        self.squash.v -= 0.010 * p;
    }
    pub fn step(&mut self, bind: &Bind, tracks: &[Track], c: &Cue) {
        let Some(tr) = tracks.get(c.clip) else { return };
        // A frozen blow keeps leaning in, by about one tick's worth: a held
        // drawing breathes, a stopped film does not.
        self.held = if c.stop { self.held + 1.0 } else { 0.0 };
        let mut p = tr.at(c.t + 1.1 * (1.0 - (-0.20 * (self.held - 1.0).max(0.0)).exp()));
        if tr.turn {
            p.0[3] = c.spin;
        }
        if c.brace > 0.0 {
            // Further from the guard than the pencil went: hips, back and
            // arms, never the feet.
            let (rest, k) = (&tr.rest, 0.30 * c.brace);
            for i in 6..24 {
                p.0[i] += (p.0[i] - rest.0[i]) * if i < 18 { k * 0.7 } else { k };
            }
            self.shake = if self.shake > 0.0 { -1.0 } else { 1.0 } * (c.brace - 0.45).max(0.0) * 0.05;
            p.0[19] += self.shake;
            p.0[22] -= self.shake;
        }
        if c.struck {
            // And whoever is on the end of it is still being hit: the head
            // goes on going round for as long as the page is held.
            let (rest, k) = (&tr.rest, 0.26 * (1.0 - (-0.16 * self.held).exp()));
            for i in 6..24 {
                p.0[i] += (p.0[i] - rest.0[i]) * if (15..18).contains(&i) { k * 1.7 } else { k };
            }
        }
        // Join clips by carrying over the difference and the momentum, and
        // letting both die away: a fist on its way round keeps going round.
        if self.face == 0.0 || self.fresh {
            self.face = c.face;
        }
        let about = c.face != self.face;
        if about {
            self.face = c.face;
            self.about(bind, &p);
        }
        let jump = about || c.clip != self.clip || (!tr.looped && c.t + 1.5 < self.t);
        if self.fresh {
            self.off = [Spring::default(); SLOTS];
        } else if jump {
            let next = tr.at(c.t + 1.0);
            for i in 0..SLOTS {
                let mut d = self.pose.0[i] - p.0[i];
                let mut v = self.vel[i] - (next.0[i] - p.0[i]);
                if (3..6).contains(&i) {
                    d -= (d / 360.0).round() * 360.0;
                    v = 0.0;
                    if tr.turn {
                        d *= 0.4;
                    }
                } else if i == 48 && p.0[56..60].iter().any(|v| *v != 0.0) {
                    // Whatever has been whirled does not unwind.
                    d -= (d / 360.0).round() * 360.0;
                }
                self.off[i] = Spring { x: d, v };
            }
            self.len = c.join.max(1.0);
            // A blow lands on the first frame of the freeze, not after it.
            if c.stop {
                self.off = [Spring::default(); SLOTS];
                self.turn = [Spring::default(); 3];
            }
        }
        self.clip = c.clip;
        self.t = c.t;
        for i in 0..SLOTS {
            if !c.stop {
                let (k, z) = if self.len > 4.0 { arrive(i) } else { (1.0, 1.0) };
                self.off[i].settle(5.0 / (self.len * k), z);
            }
            p.0[i] += self.off[i].x;
        }
        for i in [31, 34] {
            p.0[i] = p.0[i].max(0.0);
        }
        if !c.stop {
            for i in 0..SLOTS {
                self.vel[i] = if self.fresh || about { 0.0 } else { p.0[i] - self.pose.0[i] };
            }
        }
        self.pose = p;
        if c.stop {
            // Frozen flesh still shivers.
            for h in &mut self.hit {
                h.x += h.v * 0.35;
                h.v *= -0.55;
            }
        }
        if !c.stop {
            for (t, k) in self.turn.iter_mut().zip([1.0, 0.82, 0.55]) {
                t.settle(5.0 / (c.join.clamp(3.0, 9.0) * 1.15 * k), 0.92);
            }
            // Whatever the body does, hands and head do a moment later.
            let a = if self.fresh { [0.0; 2] } else { [c.v[0] - self.past[0], c.v[1] - self.past[1]] };
            let kick = |s: &mut Spring, k: f32| s.v -= clamp(k, -0.16, 0.16);
            kick(&mut self.drag[0], a[0] * 2.0);
            kick(&mut self.drag[1], a[1] * 1.5);
            kick(&mut self.drag[2], a[0] * 1.6);
            kick(&mut self.drag[3], a[1] * 1.3);
            self.drag[4].v += clamp(a[1] * 120.0, -9.0, 9.0);
            for (d, w) in self.drag.iter_mut().zip([0.34, 0.36, 0.29, 0.31, 0.38]) {
                d.settle(w, 0.42);
            }
            // Weight: the chest lags a change of speed and swings back.
            self.vis += (c.v[0] - self.vis) * 0.16;
            self.lean.step((c.v[0] - self.vis) * if c.ground { 340.0 } else { 160.0 }, 0.34, 0.55);
            for (h, w) in self.hit.iter_mut().zip([0.42, 0.36, 0.36]) {
                h.step(0.0, w, 0.42);
            }
            if c.ground && self.air {
                self.squash.v -= clamp(-c.v[1].min(0.0) * 1.0 + 0.035, 0.03, 0.10);
            }
            if !c.ground && !self.air {
                self.squash.v += 0.045;
            }
            self.air = !c.ground;
            self.squash.step(0.0, 0.55, 0.42);
        }
        self.past = c.v;
        let mut p = self.pose;
        self.facing(&mut p);
        for (i, k) in [(18, 0), (19, 1), (21, 2), (22, 3), (16, 4)] {
            p.0[i] += self.drag[k].x * c.loose;
        }
        if !c.stop {
            // Legs only while they stand: a stride has its own.
            let to = [c.loose, if tr.looped && tr.stride == 0.0 { c.loose } else { 0.0 }];
            for (o, to) in self.own.iter_mut().zip(to) {
                *o += (to - *o) * if self.fresh { 1.0 } else { 0.24 };
            }
        }
        if let Some(b) = c.bearing.as_ref().filter(|_| self.own[0] > 0.01) {
            for i in 6..SLOTS {
                p.0[i] += b.0[i] * match i {
                    30..=45 => self.own[1],
                    6..=8 => 0.35 * self.own[0] + 0.65 * self.own[1],
                    _ => self.own[0],
                };
            }
        }
        let lean = clamp(self.lean.x, -16.0, 16.0);
        p.0[13] += lean + self.hit[0].x;
        p.0[10] += lean * 0.35 + self.hit[0].x * 0.30;
        p.0[16] += self.hit[0].x * 0.9 - lean * 0.4;
        p.0[12] += self.hit[1].x;
        p.0[15] += self.hit[1].x * 1.5;
        p.0[14] += self.hit[2].x;
        p.0[17] += self.hit[2].x * 1.4;
        p.0[53] = clamp(p.0[53] + self.squash.x, 0.80, 1.22);
        self.stand(bind, &mut p, c, tr, jump);
        self.take(bind, &mut p, c);
        self.eyes(bind, &mut p, c);
        if c.slack > 0.0 || self.limbs.k > 0.0 {
            self.limbs.step(&bind.build, &mut p, c, jump);
        }
        self.shown = p;
        let k = solve(&bind.build, &p);
        self.skel = k;
        self.hang(bind, &k, c, tr.wind);
        std::mem::swap(&mut self.was, &mut self.now);
        self.now.clear();
        let pts: Vec<Vec<V3>> = self.hair.iter().map(|h| h.0.clone()).collect();
        skin(bind, &k, &pts, &mut self.now);
        let (fy, fx) = (p.0[53], 1.0 / p.0[53].sqrt());
        if (fy - 1.0).abs() > 0.002 {
            for m in &mut self.now {
                for i in 0..4 {
                    m[0][i] *= fx;
                    m[1][i] *= fy;
                    m[2][i] *= fx;
                }
            }
        }
        if self.fresh || self.was.len() != self.now.len() {
            self.was = self.now.clone();
        }
        self.fresh = false;
    }

    /// What is left of a turn-round, laid over a pose: each part of the back
    /// at its own angle, the hands carried round with the chest.
    fn facing(&self, p: &mut Pose) {
        let [hips, chest, head] = self.turn.map(|t| t.x);
        if hips.abs().max(chest.abs()).max(head.abs()) < 0.05 {
            return;
        }
        p.0[9] += hips;
        p.0[12] += chest;
        p.0[15] += head;
        let m = M3::body(chest, 0.0, 0.0);
        for q in [18, 21, 24, 27] {
            let v = m.apply(p.v(q));
            (p.0[q], p.0[q + 1], p.0[q + 2]) = (v.x, v.y, v.z);
        }
        // Down into it and up out of it.
        let u = clamp(hips / self.whole, 0.0, 1.0);
        p.0[7] -= 0.20 * u * (1.0 - u);
    }

    /// Turning round, for a body that is drawn as its own mirror image. The
    /// picture before and the picture after are the same: what was the far
    /// hand is the near one now. From there it swings round through the front,
    /// eyes first, and the feet step after it.
    fn about(&mut self, bind: &Bind, to: &Pose) {
        let flip = |p: &Pose| {
            let mut q = *p;
            for i in [0, 6] {
                q.0[i] = -p.0[i];
            }
            for i in [9, 12, 15] {
                (q.0[i], q.0[i + 2]) = (180.0 - p.0[i], -p.0[i + 2]);
            }
            for (a, b) in [(18, 21), (24, 27), (30, 33), (36, 39)] {
                for (x, y) in [(a, b), (b, a)] {
                    (q.0[x], q.0[x + 1], q.0[x + 2]) = (-p.0[y], p.0[y + 1], p.0[y + 2]);
                }
            }
            (q.0[42], q.0[44]) = (p.0[44], p.0[42]);
            (q.0[43], q.0[45]) = (180.0 - p.0[45], 180.0 - p.0[43]);
            (q.0[46], q.0[47], q.0[54], q.0[55]) = (p.0[47], p.0[46], p.0[55], p.0[54]);
            if p.0[56..60].iter().any(|v| *v != 0.0) {
                // A long thing is swung round over the head, not swapped.
                q.0[48] = 180.0 - p.0[48];
            }
            q
        };
        // The last picture again, from the other side, to be moved on from.
        self.shown = flip(&self.shown);
        let chains = &bind.chains;
        let twin: Vec<usize> = chains.iter().enumerate().map(|(i, a)| {
            chains.iter().position(|b| b.0.kind == a.0.kind && b.1.len() == a.1.len() && (b.0.at.z + a.0.at.z).abs() < 0.01 && (b.0.at.x - a.0.at.x).abs() < 0.02).unwrap_or(i)
        }).collect();
        for s in &mut self.hair {
            for v in s.0.iter_mut().chain(s.1.iter_mut()) {
                v.x = -v.x;
            }
        }
        self.hair = twin.iter().map(|i| self.hair[*i].clone()).collect();
        let k = solve(&bind.build, &self.shown);
        let pts: Vec<Vec<V3>> = self.hair.iter().map(|h| h.0.clone()).collect();
        self.now.clear();
        skin(bind, &k, &pts, &mut self.now);

        let mut old = self.pose;
        self.facing(&mut old);
        let mut old = flip(&old);
        for (t, i) in self.turn.iter_mut().zip([9, 12, 15]) {
            let d = old.0[i] - to.0[i];
            *t = Spring { x: d - (d / 360.0).round() * 360.0, v: -t.v };
            old.0[i] = to.0[i];
        }
        self.whole = if self.turn[0].x.abs() < 20.0 { 20.0 } else { self.turn[0].x };
        let m = M3::body(self.turn[1].x, 0.0, 0.0);
        for q in [18, 21, 24, 27] {
            let v = m.unapply(old.v(q));
            (old.0[q], old.0[q + 1], old.0[q + 2]) = (v.x, v.y, v.z);
        }
        self.pose = old;
        self.vel = [0.0; SLOTS];
        self.limbs.flip();
        self.soles.swap(0, 1);
        for f in &mut self.soles {
            (f.at[0], f.from[0]) = (-f.at[0], -f.from[0]);
        }
        self.vis = -self.vis;
        self.past[0] = -self.past[0];
        for i in [0, 2] {
            self.drag[i] = Spring { x: -self.drag[i].x, v: -self.drag[i].v };
        }
        self.drag.swap(0, 2);
        self.drag.swap(1, 3);
        for i in [1, 2] {
            self.hit[i] = Spring { x: -self.hit[i].x, v: -self.hit[i].v };
        }
    }

    /// Keeps feet where they were put down. A foot the pose wants elsewhere
    /// stays until it is too far off, and then takes a step to get there.
    fn stand(&mut self, bind: &Bind, p: &mut Pose, c: &Cue, tr: &Track, jump: bool) {
        let stride = tr.stride;
        let b = &bind.build;
        let s = b.height / 1.82;
        let leg = 0.90 * s * b.leg_len;
        // Legs scissor the way the body goes, not always the way it faces.
        let go = (c.v[0] * c.v[0] + c.side * c.side).sqrt();
        if stride > 0.0 && go > 0.002 && !c.stop {
            let way = if c.v[0] < -0.004 { -1.0 } else { 1.0 };
            let to = [(c.v[0] / go).abs(), way * c.side / go];
            for i in 0..2 {
                self.heading[i] += (to[i] - self.heading[i]) * 0.22;
            }
        }
        let yaw = M3::body(p.0[4], 0.0, 0.0);
        let upright = p.0[3].abs() < 14.0 && p.0[5].abs() < 14.0;
        let hop = c.ground && !c.limp && upright;
        let moved = if self.fresh || tr.slide { [0.0; 2] } else { [c.v[0] / leg, c.side / leg] };
        let other = [self.soles[1].t > 0.0, self.soles[0].t > 0.0];
        for (i, q) in [(0usize, 30usize), (1, 33)] {
            let tq = if i == 0 { 42 } else { 44 };
            if stride > 0.0 {
                let x = p.0[q];
                p.0[q] = x * self.heading[0];
                p.0[q + 2] += x * self.heading[1] * 0.85;
            }
            let want = yaw.apply(v3(p.0[q], 0.0, p.0[q + 2]));
            let want = [want.x + p.0[0], want.z + p.0[2]];
            let f = &mut self.soles[i];
            if self.fresh {
                *f = Sole { at: want, ..Sole::default() };
            }
            let (mut lift, mut toe) = (0.0f32, 0.0f32);
            if !hop || p.0[q + 1] > 0.035 {
                // Off the ground: whatever is left of the old place fades.
                (f.t, f.down) = (0.0, false);
                let k = if c.stop && !jump { 1.0 } else { (-3.4 / self.len.min(6.0)).exp() };
                for n in 0..2 {
                    f.at[n] = want[n] + (f.at[n] - want[n]) * k;
                }
                // A foot on its way stays up until it is over its place.
                if hop && stride == 0.0 {
                    let e = ((f.at[0] - want[0]).powi(2) + (f.at[1] - want[1]).powi(2)).sqrt();
                    lift = clamp((e - 0.03) * 0.6, 0.0, 0.14);
                }
            } else {
                if c.stop && jump {
                    // Struck: the picture that is held is the one that was drawn.
                    *f = Sole { at: want, down: true, ..Sole::default() };
                } else {
                    for n in 0..2 {
                        f.at[n] -= moved[n];
                        f.from[n] -= moved[n];
                    }
                }
                let e = ((f.at[0] - want[0]).powi(2) + (f.at[1] - want[1]).powi(2)).sqrt();
                if stride == 0.0 && !f.down && f.t == 0.0 && e > 0.05 && !c.stop {
                    // Not there yet: the rest of the way is the end of a step.
                    (f.from, f.n) = (f.at, clamp(2.6 + e * 7.0, 3.0, 6.0));
                    f.t = 0.01;
                }
                // How far this leg can stretch before the foot has to come.
                let (hx, hy) = (p.0[6] + p.0[0], p.0[7] + p.0[1] - 0.10);
                let far = (0.94f32.powi(2) - hy * hy).max(0.04).sqrt();
                let over = (f.at[0] - hx).abs() > far.max((want[0] - hx).abs() + 0.02);
                let slack = if stride > 0.0 { 0.20 } else if other[i] { 0.24 } else { 0.10 };
                if f.t == 0.0 && !c.stop && (e > slack || over && e > 0.05) {
                    *f = Sole { from: f.at, t: 0.0, n: clamp(2.6 + e * 7.0, 3.0, 6.0), ..*f };
                    f.t = 0.01;
                }
                if f.t > 0.0 {
                    if !c.stop {
                        f.t += 1.0;
                    }
                    let u = clamp(f.t / f.n, 0.0, 1.0);
                    let k = u * u * (3.0 - 2.0 * u);
                    let arc = (u * std::f32::consts::PI).sin();
                    lift = arc * clamp(0.03 + e * 0.30, 0.04, 0.12);
                    toe = (1.0 - u) * arc * 46.0;
                    for n in 0..2 {
                        f.at[n] = mix(f.from[n], want[n], k);
                    }
                    if u >= 1.0 {
                        f.t = 0.0;
                    }
                }
                f.down = f.t == 0.0;
                // Never further than a leg is long: a foot that is pulled off its
                // place comes up at once and is put down where it belongs.
                let lim = far + 0.10;
                let x = clamp(f.at[0], hx - lim.max(hx - want[0]), hx + lim.max(want[0] - hx));
                let pull = (x - f.at[0]).abs();
                f.at[0] = x;
                if pull > 0.02 && !c.stop {
                    if f.t == 0.0 {
                        *f = Sole { from: f.at, t: 1.0, n: clamp(2.6 + e * 7.0, 3.0, 6.0), down: false, ..*f };
                    }
                    lift = lift.max(clamp(pull * 0.8, 0.04, 0.12));
                    toe = toe.max(30.0);
                }
            }
            let l = yaw.unapply(v3(f.at[0] - p.0[0], 0.0, f.at[1] - p.0[2]));
            (p.0[q], p.0[q + 2]) = (l.x, l.z);
            p.0[q + 1] = p.0[q + 1].max(lift);
            // A leg left behind comes up on its toes.
            if hop && p.0[q + 1] < 0.05 {
                let back = p.0[6] - p.0[q] - 0.34;
                toe = toe.max(clamp(back * 130.0, 0.0, 60.0));
            }
            p.0[tq] = p.0[tq].max(toe);
        }
    }

    /// A guard is held under the eyes. Whatever is on somebody's hands, and
    /// whatever the pose says, the page shows a face.
    fn eyes(&mut self, bind: &Bind, p: &mut Pose, c: &Cue) {
        let b = &bind.build;
        let k = solve(b, p);
        let arm = 0.58 * k.s * b.arm_len;
        let eye = k.head + k.rh.apply(v3(0.055, 0.010, 0.0) * (k.s * b.head));
        for (i, (l, q)) in [(k.arm_r, 18usize), (k.arm_l, 21)].into_iter().enumerate() {
            let fist = l.c + l.end.y * (0.055 * k.s);
            let d = fist - eye;
            let r = bind.fist[i] + 0.062 * k.s * b.head;
            // Only what is between the face and the reader.
            let front = clamp((d.z + 0.03) / 0.08, 0.0, 1.0) * (1.0 - c.slack).max(0.0);
            let to = if k.rod.is_some() || d.x.abs() >= r || d.y.abs() >= r {
                0.0
            } else {
                let h = (r * r - d.x * d.x).sqrt();
                // Down, unless it is nearly over the top already.
                if d.y > 0.55 * r { h - d.y } else { -h - d.y }
            };
            let to = if d.y.abs() >= (r * r - d.x * d.x).max(0.0).sqrt() { 0.0 } else { to * front };
            self.peek[i] = if self.fresh { to } else { self.peek[i] + (to - self.peek[i]) * if c.stop { 0.35 } else { 0.55 } };
            if self.peek[i].abs() < 0.002 {
                continue;
            }
            let m = k.root.unapply(v3(0.0, self.peek[i], 0.0)) * (1.0 / arm);
            p.0[q] += m.x;
            p.0[q + 1] += m.y;
            p.0[q + 2] += m.z;
        }
    }

    /// Puts hands on what they are holding.
    fn take(&mut self, bind: &Bind, p: &mut Pose, c: &Cue) {
        for (g, to) in self.grip.iter_mut().zip(c.grab) {
            match to {
                Some(t) => *g = (if g.1 < 0.05 { t } else { g.0.lerp(t, 0.85) }, g.1 + (1.0 - g.1) * 0.55),
                None => g.1 *= if c.stop { 1.0 } else { 0.45 },
            }
        }
        if self.grip.iter().all(|g| g.1 < 0.02) {
            return;
        }
        let b = &bind.build;
        let s = b.height / 1.82;
        let (leg, arm) = (0.90 * s * b.leg_len, 0.58 * s * b.arm_len);
        let k = solve(b, p);
        let pivot = v3(0.0, leg * 0.98, 0.0);
        let o = p.v(0) * leg;
        let back = |v: V3| k.root.unapply(v - pivot - o) + pivot;
        let neck = back(k.neck);
        for ((g, w), q, fist) in [(self.grip[0], 18usize, 46usize), (self.grip[1], 21, 47)] {
            let h = (back(g) - neck) * (1.0 / arm);
            for (n, v) in [h.x, h.y, h.z].into_iter().enumerate() {
                p.0[q + n] = mix(p.0[q + n], v, w);
            }
            p.0[fist] = mix(p.0[fist], 0.75, w);
        }
    }

    /// The same person in a body that has just been sculpted anew: keeps the
    /// pose, hangs the cloth afresh.
    pub fn dress(&mut self, bind: &Bind) {
        let k = solve(&bind.build, &self.pose);
        self.hair = bind.chains.iter().map(|(spec, rest)| {
            let (a, d) = spec.root(&k);
            let p: Vec<V3> = (0..rest.len()).map(|i| a + d * (spec.len * k.s * i as f32)).collect();
            (p.clone(), p)
        }).collect();
        self.skel = k;
        let pts: Vec<Vec<V3>> = self.hair.iter().map(|h| h.0.clone()).collect();
        self.now.clear();
        skin(bind, &k, &pts, &mut self.now);
        self.was = self.now.clone();
    }

    /// Neighbouring chains of one coat pull on each other, as the cloth
    /// between them does.
    fn weave(&mut self, bind: &Bind, k: &Skel) {
        let coat: Vec<usize> = bind.chains.iter().enumerate().filter(|(_, c)| c.0.kind == ChainKind::Coat).map(|(i, _)| i).collect();
        if coat.len() != 5 {
            return;
        }
        let ring = [coat[3], coat[0], coat[1], coat[2], coat[4]];
        for _ in 0..2 {
            for w in ring.windows(2) {
                for i in 1..self.hair[w[0]].0.len() {
                    let rest = (bind.chains[w[0]].1[i] - bind.chains[w[1]].1[i]).len();
                    let (p, q) = (self.hair[w[0]].0[i], self.hair[w[1]].0[i]);
                    let d = q - p;
                    let l = d.len().max(1e-4);
                    // Cloth folds up freely but does not stretch.
                    let want = clamp(l, rest * 0.55, rest * 1.06);
                    let m = d * ((l - want) / l * 0.5);
                    self.hair[w[0]].0[i] = p + m;
                    self.hair[w[1]].0[i] = q - m;
                }
            }
        }
        // The cloth between two chains lies on the thigh as well, or the
        // trousers would show through the coat.
        for w in ring.windows(2) {
            for i in 1..self.hair[w[0]].0.len() {
                for f in [0.3f32, 0.5, 0.7] {
                    let (p, q) = (self.hair[w[0]].0[i], self.hair[w[1]].0[i]);
                    let c = p.lerp(q, f);
                    let away = v3(c.x - k.pelvis.x, 0.0, c.z - k.pelvis.z).norm();
                    let c = c + away * (0.022 * k.s);
                    let mut push = V3::ZERO;
                    for l in [&k.leg_r, &k.leg_l] {
                        for (o, r) in [(l.a, 0.138), (l.a.lerp(l.b, 0.22), 0.132), (l.a.lerp(l.b, 0.45), 0.124), (l.a.lerp(l.b, 0.70), 0.112)] {
                            let d = c - o;
                            let deep = r * k.s - d.len();
                            if deep > push.len() {
                                push = d.norm() * deep;
                            }
                        }
                    }
                    // Aside, never up: a knee does not throw the coat over the belt.
                    push.y = push.y.min(0.0);
                    self.hair[w[0]].0[i] = p + push * ((1.0 - f) * 1.4);
                    self.hair[w[1]].0[i] = q + push * (f * 1.4);
                }
            }
        }
    }

    /// Hair, scarves and coat tails: a few linked points each.
    fn hang(&mut self, bind: &Bind, k: &Skel, c: &Cue, wind: [f32; 2]) {
        let b = &bind.build;
        let rounds = if self.fresh { 40 } else { 1 };
        for _ in 0..rounds {
            for (i, (spec, _)) in bind.chains.iter().enumerate() {
                let (pts, old) = &mut self.hair[i];
                step_chain(spec, b, k, pts, old, [c.v[0] * 60.0 + wind[0] * 0.5, c.v[1] * 60.0 + wind[1] * 0.3], c.stop, self.t + i as f32 * 1.7);
            }
            if !c.stop {
                self.weave(bind, k);
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn step_chain(c: &ChainSpec, b: &Build, k: &Skel, pts: &mut [V3], old: &mut [V3], air: [f32; 2], stop: bool, t: f32) {
    let dt = 1.0 / 60.0f32;
    let (a, d) = c.root(k);
    let seg = c.len * k.s;
    let sheet = matches!(c.kind, ChainKind::Coat | ChainKind::Apron);
    let light = match c.kind { ChainKind::Cloth => 0.55, ChainKind::Coat => 0.80, ChainKind::Whip => 1.9, _ => 1.0 };
    // How hard it is being swung: a stride does not count, a kick does.
    let swung = clamp((a - pts[0]).len() / k.s * 22.0 - 1.10, 0.0, 1.0);
    let n = pts.len();
    if stop {
        // Frozen with the body, but never off its peg.
        let m = a - pts[0];
        for p in pts.iter_mut().chain(old.iter_mut()) {
            *p += m;
        }
        return;
    }
    for i in 1..n {
        let v = (pts[i] - old[i]) * if sheet { 0.93 } else if c.kind == ChainKind::Whip { 0.86 } else { 0.90 };
        old[i] = pts[i];
        // A wave that travels down the cloth, stronger the faster it is dragged.
        let gust = (t * 0.13 - i as f32 * 0.8).sin() * (0.5 + 0.10 * (air[0].abs() + air[1].abs()).min(9.0));
        let drag = v3(-air[0] + gust * light, -air[1], gust * 0.4) * (2.9 / light);
        pts[i] += v + (v3(0.0, -9.8 * light, 0.0) + drag) * (dt * dt);
    }
    pts[0] = a;
    old[0] = a;
    if c.kind == ChainKind::Whip {
        // Below its knot and behind it, unless something has thrown it: it is
        // led back there, and never snaps.
        let (f, up) = (c.frame(k).x, c.frame(k).y);
        let led = 0.45 * (1.0 - swung) * clamp(up.y * 2.0, 0.0, 1.0);
        for (i, p) in pts.iter_mut().enumerate().skip(1) {
            let far = i as f32 * seg;
            p.y = mix(p.y, p.y.min(a.y + 0.02 * k.s - 0.66 * far), led);
            let fore = (*p - a).dot(f) + 0.02 * k.s;
            *p = *p - f * (fore.max(0.0) * led);
        }
    }
    let balls = [
        (k.head, 0.112 * k.s * b.head * crate::body::HEAD),
        (k.chest + k.rc.y * (0.04 * k.s), 0.170 * k.s * b.chest),
        (k.pelvis.lerp(k.chest, 0.4), (0.130 + 0.05 * b.belly) * k.s),
        (k.pelvis, 0.150 * k.s * b.hips),
        (k.neck, 0.085 * k.s),
    ];
    for _ in 0..5 {
        let mut dir = d;
        for i in 1..n {
            let want = pts[i - 1] + dir * seg;
            let stiff = c.stiff * (1.0 - i as f32 / n as f32 * 0.7);
            pts[i] = pts[i].lerp(want, stiff);
            let l = pts[i] - pts[i - 1];
            pts[i] = pts[i - 1] + l.norm() * seg;
            if !matches!(c.kind, ChainKind::Coat | ChainKind::Apron) {
                if c.kind == ChainKind::Cloth {
                    // A sash lies on the thigh; it does not come out of it.
                    for l in [&k.leg_r, &k.leg_l] {
                        for (a, b, r0, r1) in [(l.a, l.b, 0.094 * b.thighs, 0.066 * b.thighs), (l.b, l.c, 0.066 * b.calves, 0.048 * b.calves)] {
                            let ab = b - a;
                            let t = clamp((pts[i] - a).dot(ab) / ab.dot(ab), 0.0, 1.0);
                            let (o, r) = (a + ab * t, (mix(r0, r1, t) + c.pad + 0.026) * k.s);
                            let q = pts[i] - o;
                            if q.len() < r {
                                pts[i] = o + q.norm() * r;
                            }
                        }
                    }
                }
                if c.kind == ChainKind::Beard {
                    // It is balanced on a chest, and would roll off to one side.
                    let z = c.frame(k).z;
                    let (off, most) = ((pts[i] - a).dot(z), 0.018 * i as f32 * k.s);
                    pts[i] = pts[i] - z * (off - clamp(off, -most, most));
                }
                for (o, r) in balls {
                    let r = if c.kind == ChainKind::Cloth { r + c.pad * k.s } else { r };
                    let q = pts[i] - o;
                    if q.len() < r {
                        pts[i] = o + q.norm() * r;
                    }
                }
            } else {
                if c.kind == ChainKind::Coat {
                    // Nobody sits through his own coat.
                    for z in [0.068f32, -0.068] {
                        let o = k.pelvis + k.rp.apply(v3(-0.050, -0.050, z * b.hips) * k.s);
                        let q = pts[i] - o;
                        let r = 0.124 * k.s;
                        if q.len() < r {
                            pts[i] = o + q.norm() * r;
                        }
                    }
                }
                for l in [&k.leg_r, &k.leg_l] {
                    for (m, r) in [(l.a.lerp(l.b, 0.12), 0.126), (l.a.lerp(l.b, 0.45), 0.118), (l.a.lerp(l.b, 0.85), 0.098), (l.b.lerp(l.c, 0.3), 0.088)] {
                        let q = pts[i] - m;
                        let r = r * k.s;
                        if q.len() < r {
                            pts[i] = m + q.norm() * r;
                        }
                    }
                }
            }
            let floor = if c.kind == ChainKind::Mast { c.r * k.s } else { 0.02 };
            if pts[i].y < floor {
                pts[i].y = floor;
            }
            if c.kind == ChainKind::Coat {
                // It may stream out behind, but it does not turn inside out.
                pts[i].y = pts[i].y.min(a.y + 0.03 * k.s);
            }
            if c.kind == ChainKind::Coat && matches!(c.anchor, crate::body::Anchor::Neck) {
                // A cloak lies on the back, however deep the back is bent, and
                // only its two edges hang down past the arms.
                let (f, most) = (k.rc.x, (0.05 + if c.at.x > 0.0 { 0.34 * i as f32 / n as f32 } else { 0.0 }) * k.s);
                let q = (pts[i] - k.neck).dot(f);
                pts[i] = pts[i] - f * (q - most).max(0.0);
                // It is heavy: thrown out by a turn, it still droops.
                pts[i].y = pts[i].y.min(a.y - 0.24 * i as f32 * seg);
            }
            dir = (pts[i] - pts[i - 1]).norm();
            if c.kind == ChainKind::Beard {
                dir = dir.lerp(d, 0.5).norm();
            }
            if sheet {
                // Cloth leaves the waist the way it was cut, then just hangs.
                dir = dir.lerp(v3(0.0, -1.0, 0.0), 0.35).norm();
            }
        }
    }
}
