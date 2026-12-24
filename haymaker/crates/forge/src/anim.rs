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
    /// The tick each key is reached.
    pub keys: Vec<f32>,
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
    if v.get("turn").is_some() {
        return Ok(Track { p: vec![pose[0]], looped, turn: true, wind, stride, keys: vec![0.0] });
    }
    let n = pose.len();
    let start: Vec<f32> = span.iter().scan(0.0, |a, s| { let r = *a; *a += s.0; Some(r) }).collect();
    let total: f32 = span.iter().map(|s| s.0).sum();
    // The raw curve, at any time.
    let raw = |t: f32| -> Pose {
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
                let (a, b) = (pose[i].0[s], pose[next].0[s]);
                let m1 = (b - p0.0[s]) / (d0 + d) * d;
                let m2 = (p3.0[s] - a) / (d + d2) * d;
                let (u2, u3) = (u * u, u * u * u);
                out.0[s] = (2.0 * u3 - 3.0 * u2 + 1.0) * a + (u3 - 2.0 * u2 + u) * m1 + (3.0 * u2 - 2.0 * u3) * b + (u3 - u2) * m2;
            }
            for s in [31, 34] {
                out.0[s] = out.0[s].max(0.0);
            }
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
                    out[i % ticks].0[s] = st[s].0;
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
    Ok(Track { p: out, looped, turn: false, wind, stride, keys: start })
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
    pub stop: bool,
    /// Limp in the air.
    pub limp: bool,
}

/// One body on stage.
#[derive(Clone, Debug)]
pub struct Puppet {
    clip: usize,
    t: f32,
    pub pose: Pose,
    off: [f32; SLOTS],
    age: f32,
    len: f32,
    face: f32,
    turn: f32,
    lean: Spring,
    vis: f32,
    hit: [Spring; 3],
    pub squash: Spring,
    air: bool,
    flail: f32,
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
            off: [0.0; SLOTS],
            age: 0.0,
            len: 1.0,
            face: 0.0,
            turn: 0.0,
            lean: Spring::default(),
            vis: 0.0,
            hit: [Spring::default(); 3],
            squash: Spring::default(),
            air: false,
            flail: 0.0,
            hair: bind.chains.iter().map(|c| (c.1.clone(), c.1.clone())).collect(),
            skel: bind.skel,
            now: vec![],
            was: vec![],
            fresh: true,
        }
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
        let mut p = tr.at(c.t);
        if tr.turn {
            p.0[3] = c.spin;
        }
        // Join clips by carrying the difference and letting it fade.
        let jump = c.clip != self.clip || (!tr.looped && c.t + 1.5 < self.t);
        if self.fresh {
            self.off = [0.0; SLOTS];
        } else if jump {
            for i in 0..SLOTS {
                self.off[i] = self.pose.0[i] - p.0[i];
            }
            for i in 3..6 {
                self.off[i] -= (self.off[i] / 360.0).round() * 360.0;
                if tr.turn {
                    self.off[i] *= 0.4;
                }
            }
            self.age = 0.0;
            self.len = c.join.max(1.0);
            // A blow lands on the first frame of the freeze, not after it.
            if c.stop {
                self.age = self.len;
            }
        }
        self.clip = c.clip;
        self.t = c.t;
        if !c.stop {
            self.age += 1.0;
        }
        let k = 1.0 - clamp(self.age / self.len, 0.0, 1.0);
        let k = k * k * (3.0 - 2.0 * k);
        if k > 0.0 {
            for i in 0..SLOTS {
                p.0[i] += self.off[i] * k;
            }
        }
        self.pose = p;

        // Facing about: swing round through the front.
        if self.face == 0.0 {
            self.face = c.face;
        }
        if c.face != self.face {
            self.face = c.face;
            self.turn = 1.0;
            for s in &mut self.hair {
                for v in s.0.iter_mut().chain(s.1.iter_mut()) {
                    v.x = -v.x;
                }
            }
        }
        if c.stop {
            // Frozen flesh still shivers.
            for h in &mut self.hit {
                h.x += h.v * 0.35;
                h.v *= -0.55;
            }
        }
        if !c.stop {
            self.turn *= 0.62;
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
        let mut p = self.pose;
        p.0[4] += 100.0 * self.turn;
        let lean = clamp(self.lean.x, -16.0, 16.0);
        p.0[13] += lean + self.hit[0].x;
        p.0[10] += lean * 0.35 + self.hit[0].x * 0.30;
        p.0[16] += self.hit[0].x * 0.9 - lean * 0.4;
        p.0[12] += self.hit[1].x;
        p.0[15] += self.hit[1].x * 1.5;
        p.0[14] += self.hit[2].x;
        p.0[17] += self.hit[2].x * 1.4;
        p.0[53] = clamp(p.0[53] + self.squash.x, 0.80, 1.22);
        // A body with nobody in it: limbs trail the way it flies.
        if c.limp && !c.stop {
            self.flail += 1.0;
        } else if !c.limp {
            self.flail = 0.0;
        }
        if self.flail > 0.0 {
            let (a, k) = (self.flail * 0.31, (self.flail / 6.0).min(1.0));
            let r = p.0[3].to_radians();
            // Air rushing past, seen from inside the tumbling body.
            let (x, y) = (-c.v[0] * 5.0, -c.v[1] * 5.0);
            let (x, y) = (clamp(x * r.cos() - y * r.sin(), -0.6, 0.6) * k, clamp(x * r.sin() + y * r.cos(), -0.6, 0.6) * k);
            for (i, (s, ph, g)) in [(18, 0.0f32, 1.0f32), (21, 2.1, 1.0), (30, 1.0, 0.5), (33, 3.4, 0.6)].into_iter().enumerate() {
                p.0[s] += x * g + (a + ph).sin() * 0.16 * k * g;
                p.0[s + 1] += y * g + (a * 1.3 + ph).cos() * 0.16 * k * g;
                p.0[s + 2] += (a * 0.8 + ph + i as f32).sin() * 0.10 * k;
            }
            p.0[16] += (a * 0.9).sin() * 12.0 * k;
            p.0[13] += (a * 0.7 + 1.0).sin() * 9.0 * k;
        }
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
    let light = match c.kind { ChainKind::Cloth => 0.55, ChainKind::Coat => 0.80, _ => 1.0 };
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
        let v = (pts[i] - old[i]) * if sheet { 0.93 } else { 0.90 };
        old[i] = pts[i];
        // A wave that travels down the cloth, stronger the faster it is dragged.
        let gust = (t * 0.13 - i as f32 * 0.8).sin() * (0.5 + 0.10 * (air[0].abs() + air[1].abs()).min(9.0));
        let drag = v3(-air[0] + gust * light, -air[1], gust * 0.4) * (2.9 / light);
        pts[i] += v + (v3(0.0, -9.8 * light, 0.0) + drag) * (dt * dt);
    }
    pts[0] = a;
    old[0] = a;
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
            if pts[i].y < 0.02 {
                pts[i].y = 0.02;
            }
            if c.kind == ChainKind::Coat {
                // It may stream out behind, but it does not turn inside out.
                pts[i].y = pts[i].y.min(a.y + 0.03 * k.s);
            }
            dir = (pts[i] - pts[i - 1]).norm();
            if sheet {
                // Cloth leaves the waist the way it was cut, then just hangs.
                dir = dir.lerp(v3(0.0, -1.0, 0.0), 0.35).norm();
            }
        }
    }
}
