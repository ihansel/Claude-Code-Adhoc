//! Animation clips: named key poses in, timed frames with joints out.

use crate::bake::{self, project, Sprite, PPM};
use crate::body::*;
use crate::look::Look;
use crate::math::*;
use crate::rig::*;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::collections::BTreeMap;

/// JSON with `//` comments, because animation data deserves notes.
pub fn parse_jsonc(s: &str) -> Result<Value, String> {
    let mut out = String::with_capacity(s.len());
    let mut in_str = false;
    let mut esc = false;
    let mut it = s.chars().peekable();
    while let Some(c) = it.next() {
        if in_str {
            out.push(c);
            if esc {
                esc = false;
            } else if c == '\\' {
                esc = true;
            } else if c == '"' {
                in_str = false;
            }
            continue;
        }
        if c == '"' {
            in_str = true;
            out.push(c);
        } else if c == '/' && it.peek() == Some(&'/') {
            for d in it.by_ref() {
                if d == '\n' {
                    out.push('\n');
                    break;
                }
            }
        } else {
            out.push(c);
        }
    }
    serde_json::from_str(&out).map_err(|e| format!("line {}, column {}: {}", e.line(), e.column(), e))
}

#[derive(Clone, Debug, Default)]
pub struct Library {
    pub poses: Map<String, Value>,
    pub clips: Map<String, Value>,
}

impl Library {
    pub fn parse(v: &Value) -> Library {
        let g = |k: &str| v.get(k).and_then(|x| x.as_object()).cloned().unwrap_or_default();
        Library { poses: g("poses"), clips: g("clips") }
    }
    /// A copy with another library's entries laid over it. Poses merge channel
    /// by channel, so a character can restyle one hand of a shared stance.
    pub fn with(&self, o: &Library) -> Library {
        let mut r = self.clone();
        for (k, v) in &o.poses {
            match (r.poses.get_mut(k).and_then(|x| x.as_object_mut()), v.as_object()) {
                (Some(a), Some(b)) => a.extend(b.clone()),
                _ => {
                    r.poses.insert(k.clone(), v.clone());
                }
            }
        }
        r.clips.extend(o.clips.clone());
        r
    }
    pub fn pose(&self, name: &str, depth: u32) -> Result<Pose, String> {
        let v = self.poses.get(name).ok_or_else(|| format!("no pose called \"{name}\""))?;
        let mut p = match v.get("p").and_then(|x| x.as_str()) {
            Some(b) if depth < 6 => self.pose(b, depth + 1)?,
            _ => Pose::default(),
        };
        p.apply(v).map_err(|e| format!("pose {name}: {e}"))?;
        Ok(p)
    }
}

#[derive(Clone, Debug)]
pub struct Frame {
    pub pose: Pose,
    pub ticks: u16,
}
#[derive(Clone, Debug, Default)]
pub struct Clip {
    pub frames: Vec<Frame>,
    pub looped: bool,
    /// Air speed felt by hair and cloth, metres per second.
    pub wind: [f32; 2],
}
impl Clip {
    pub fn ticks(&self) -> u32 {
        self.frames.iter().map(|f| f.ticks as u32).sum()
    }
}

fn ease(kind: &str, t: f32) -> f32 {
    match kind {
        "in" => t * t,
        "out" => 1.0 - (1.0 - t) * (1.0 - t),
        "snap" => 1.0 - (1.0 - t).powi(3),
        "io" => t * t * (3.0 - 2.0 * t),
        _ => t,
    }
}

/// Expands keys and inbetweens. A key lasts `d` ticks in total, split over
/// itself and its `n` inbetweens towards the next key.
pub fn expand(lib: &Library, name: &str) -> Result<Clip, String> {
    let v = lib.clips.get(name).ok_or_else(|| format!("no clip called \"{name}\""))?;
    let err = |e: String| format!("clip {name}: {e}");
    let keys = v.get("keys").and_then(|k| k.as_array()).ok_or_else(|| err("needs a \"keys\" list".into()))?;
    let looped = v.get("loop").and_then(|x| x.as_bool()).unwrap_or(false);
    let mut poses = vec![];
    let mut cur = Pose::default();
    for k in keys {
        if let Some(p) = k.get("p").and_then(|x| x.as_str()) {
            cur = lib.pose(p, 0).map_err(err)?;
        }
        cur.apply(k).map_err(err)?;
        poses.push(cur);
    }
    let mut frames = vec![];
    // `turn` spins a single limp pose through a full circle.
    if let Some(n) = v.get("turn").and_then(|x| x.as_u64()) {
        for i in 0..n {
            let mut p = poses[0];
            p.0[3] = 360.0 * i as f32 / n as f32;
            frames.push(Frame { pose: p, ticks: 3 });
        }
        return Ok(Clip { frames, looped, wind: [0.0, 0.0] });
    }
    for (i, k) in keys.iter().enumerate() {
        let d = k.get("d").and_then(|x| x.as_u64()).unwrap_or(6).max(1) as u32;
        let n = (k.get("n").and_then(|x| x.as_u64()).unwrap_or(0) as u32).min(d - 1);
        let e = k.get("e").and_then(|x| x.as_str()).unwrap_or("lin");
        let last = i + 1 == keys.len();
        let next = if last { if looped { Some(0) } else { None } } else { Some(i + 1) };
        let n = if next.is_none() { 0 } else { n };
        let mut left = d;
        for j in 0..=n {
            let share = left / (n + 1 - j);
            left -= share;
            let pose = match next {
                Some(q) if j > 0 => poses[i].mix(&poses[q], ease(e, j as f32 / (n + 1) as f32)),
                _ => poses[i],
            };
            frames.push(Frame { pose, ticks: share as u16 });
        }
    }
    let wind = v
        .get("wind")
        .and_then(|w| w.as_array())
        .map(|a| [a[0].as_f64().unwrap_or(0.0) as f32, a.get(1).and_then(|x| x.as_f64()).unwrap_or(0.0) as f32])
        .unwrap_or([0.0, 0.0]);
    Ok(Clip { frames, looped, wind })
}

/// Joint positions in sprite pixels from the ground point: x forward, y up.
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct Joints {
    pub head: [i16; 2],
    pub chest: [i16; 2],
    pub hip: [i16; 2],
    pub hand_r: [i16; 2],
    pub hand_l: [i16; 2],
    pub foot_r: [i16; 2],
    pub foot_l: [i16; 2],
    pub knee_r: [i16; 2],
    pub elbow_r: [i16; 2],
    /// Held item angle in degrees, 0 forward, 90 up.
    pub item: i16,
}

pub fn joints(k: &Skel) -> Joints {
    let q = |p: V3| {
        let s = project(p, PPM);
        [s[0].round() as i16, (-s[1]).round() as i16]
    };
    let hand = |l: &Limb| q(l.c + l.end.y * (0.055 * k.s));
    let foot = |l: &Limb| q(l.c + l.end.x * (0.075 * k.s));
    let spin = {
        let f = k.root.x;
        f.y.atan2(f.x).to_degrees()
    };
    Joints {
        head: q(k.head),
        chest: q(k.chest),
        hip: q(k.pelvis),
        hand_r: hand(&k.arm_r),
        hand_l: hand(&k.arm_l),
        foot_r: foot(&k.leg_r),
        foot_l: foot(&k.leg_l),
        knee_r: q(k.leg_r.b),
        elbow_r: q(k.arm_r.b),
        item: (k.weapon.0 + spin) as i16,
    }
}

pub type Chains = Vec<(ChainSpec, Vec<V3>)>;

/// Runs hair and cloth through a clip and reports their shape at every frame.
pub fn simulate(look: &Look, clip: &Clip) -> Vec<Chains> {
    let specs = chains(look);
    if specs.is_empty() {
        return clip.frames.iter().map(|_| vec![]).collect();
    }
    let n = clip.frames.len();
    let start = solve(&look.build, &clip.frames[0].pose);
    let mut st: Vec<(Vec<V3>, Vec<V3>)> = specs
        .iter()
        .map(|c| {
            let (a, d) = c.root(&start);
            let pts: Vec<V3> = (0..=c.segs)
                .map(|i| a + d.lerp(v3(0.0, -1.0, 0.0), (i as f32 * 0.3).min(0.95)).norm() * (i as f32 * c.len * start.s))
                .collect();
            (pts.clone(), pts)
        })
        .collect();
    let mut out: Vec<Chains> = vec![vec![]; n];
    let loops = if clip.looped { 4 } else { 1 };
    // Settle before a one-shot starts, so nothing pops.
    let settle = if clip.looped { 0 } else { 30 };
    let step = |k: &Skel, st: &mut Vec<(Vec<V3>, Vec<V3>)>, wind: [f32; 2]| {
        let dt = 1.0 / 60.0f32;
        for (c, (pts, old)) in specs.iter().zip(st.iter_mut()) {
            let (a, d) = c.root(k);
            let seg = c.len * k.s;
            let light = if c.kind == ChainKind::Cloth { 0.55 } else { 1.0 };
            for i in 1..pts.len() {
                let v = (pts[i] - old[i]) * 0.86;
                old[i] = pts[i];
                let drag = v3(-wind[0], -wind[1], 0.0) * (3.4 / light);
                pts[i] += v + (v3(0.0, -9.8 * light, 0.0) + drag) * (dt * dt);
            }
            pts[0] = a;
            old[0] = a;
            for _ in 0..5 {
                let mut dir = d;
                for i in 1..pts.len() {
                    // Stiffness pulls each link towards the one before it.
                    let want = pts[i - 1] + dir * seg;
                    let stiff = c.stiff * (1.0 - i as f32 / pts.len() as f32 * 0.7);
                    pts[i] = pts[i].lerp(want, stiff);
                    let l = pts[i] - pts[i - 1];
                    pts[i] = pts[i - 1] + l.norm() * seg;
                    dir = (pts[i] - pts[i - 1]).norm();
                    for (o, r) in [(k.head, 0.120 * k.s * look.build.head), (k.chest, 0.165 * k.s * look.build.chest), (k.pelvis, 0.13 * k.s), (k.neck, 0.10 * k.s)] {
                        let q = pts[i] - o;
                        if q.len() < r && c.kind != ChainKind::Coat {
                            pts[i] = o + q.norm() * r;
                        }
                    }
                    if c.kind == ChainKind::Coat {
                        for l in [&k.leg_r, &k.leg_l] {
                            let m = l.a.lerp(l.b, 0.6);
                            let q = pts[i] - m;
                            let r = 0.105 * k.s;
                            if q.len() < r {
                                pts[i] = m + q.norm() * r;
                            }
                        }
                    }
                    if pts[i].y < 0.02 {
                        pts[i].y = 0.02;
                    }
                }
            }
        }
    };
    for _ in 0..settle {
        step(&start, &mut st, [0.0, 0.0]);
    }
    for lp in 0..loops {
        for i in 0..n {
            if lp == loops - 1 {
                out[i] = specs.iter().cloned().zip(st.iter().map(|s| s.0.clone())).collect();
            }
            let nx = if i + 1 < n { i + 1 } else if clip.looped { 0 } else { i };
            let t = clip.frames[i].ticks;
            for j in 0..t {
                let p = clip.frames[i].pose.mix(&clip.frames[nx].pose, (j + 1) as f32 / t as f32);
                step(&solve(&look.build, &p), &mut st, clip.wind);
            }
        }
    }
    out
}

/// One frame, ready for the atlas.
pub fn bake_frame(look: &Look, pose: &Pose, chains: &Chains, ppm: f32, ss: usize) -> (Sprite, Joints) {
    let k = solve(&look.build, pose);
    let mut s = bake::bake(&sculpt(look, &k, chains), ppm, ss);
    let sq = pose.0[53];
    if (sq - 1.0).abs() > 0.01 {
        s = stretch(&s, 1.0 / sq.sqrt(), sq);
    }
    (s, joints(&k))
}

/// Nearest-pixel squash and stretch about the ground point.
fn stretch(s: &Sprite, fx: f32, fy: f32) -> Sprite {
    let w = (s.w as f32 * fx).round().max(1.0) as usize;
    let h = (s.h as f32 * fy).round().max(1.0) as usize;
    let mut px = vec![[0; 4]; w * h];
    for y in 0..h {
        for x in 0..w {
            let sx = ((x as f32 + 0.5) / fx) as usize;
            let sy = ((y as f32 + 0.5) / fy) as usize;
            px[y * w + x] = s.px[sy.min(s.h - 1) * s.w + sx.min(s.w - 1)];
        }
    }
    Sprite { w, h, ox: (s.ox as f32 * fx).round() as i32, oy: (s.oy as f32 * fy).round() as i32, px }
}

pub fn names(m: &BTreeMap<String, Value>) -> Vec<String> {
    m.keys().cloned().collect()
}
