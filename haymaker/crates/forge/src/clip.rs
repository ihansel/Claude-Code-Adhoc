//! Animation clips: named key poses in, timed frames with joints out. The
//! simulation plays these; [`crate::anim`] turns the same keys into motion.

use crate::math::*;
use crate::rig::*;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::collections::BTreeMap;

/// Any JSON in which nothing is said twice: of two entries by one name the
/// first would be lost, and nobody would hear of it.
struct Once(Value);
impl<'de> Deserialize<'de> for Once {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Once, D::Error> {
        use serde::de::{Error, MapAccess, SeqAccess, Visitor};
        struct V;
        impl<'de> Visitor<'de> for V {
            type Value = Once;
            fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
                f.write_str("JSON")
            }
            fn visit_bool<E>(self, v: bool) -> Result<Once, E> { Ok(Once(v.into())) }
            fn visit_i64<E>(self, v: i64) -> Result<Once, E> { Ok(Once(v.into())) }
            fn visit_u64<E>(self, v: u64) -> Result<Once, E> { Ok(Once(v.into())) }
            fn visit_f64<E>(self, v: f64) -> Result<Once, E> { Ok(Once(v.into())) }
            fn visit_str<E>(self, v: &str) -> Result<Once, E> { Ok(Once(v.into())) }
            fn visit_unit<E>(self) -> Result<Once, E> { Ok(Once(Value::Null)) }
            fn visit_seq<A: SeqAccess<'de>>(self, mut a: A) -> Result<Once, A::Error> {
                let mut v = vec![];
                while let Some(Once(x)) = a.next_element()? {
                    v.push(x);
                }
                Ok(Once(Value::Array(v)))
            }
            fn visit_map<A: MapAccess<'de>>(self, mut a: A) -> Result<Once, A::Error> {
                let mut m = Map::new();
                while let Some((k, Once(x))) = a.next_entry::<String, Once>()? {
                    if m.contains_key(&k) {
                        return Err(A::Error::custom(format!("there are two called \"{k}\"")));
                    }
                    m.insert(k, x);
                }
                Ok(Once(Value::Object(m)))
            }
        }
        d.deserialize_any(V)
    }
}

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
    serde_json::from_str::<Once>(&out).map(|v| v.0).map_err(|e| format!("line {}, column {}: {}", e.line(), e.column(), e))
}

/// Blows taken on the feet, and the one that takes them off. Everybody has a way of taking them.
pub const HITS: [&str; 4] = ["hit_high", "hit_turn", "hit_low", "blown"];

#[derive(Clone, Debug, Default)]
pub struct Library {
    pub poses: Map<String, Value>,
    pub clips: Map<String, Value>,
    /// How they take a blow: `"ox"` means `hit_high` is `hit_high_ox`, and so on.
    pub takes: String,
}

impl Library {
    pub fn parse(v: &Value) -> Library {
        let g = |k: &str| v.get(k).and_then(|x| x.as_object()).cloned().unwrap_or_default();
        Library { poses: g("poses"), clips: g("clips"), takes: v.get("takes").and_then(|x| x.as_str()).unwrap_or_default().to_string() }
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
        for k in HITS {
            if let Some(v) = self.clips.get(&format!("{k}_{}", o.takes)) {
                r.clips.insert(k.to_string(), v.clone());
            }
        }
        for (k, v) in &o.clips {
            let v = match v.get("like").and_then(|x| x.as_str()).and_then(|b| self.clips.get(b)) {
                Some(_) if HITS.contains(&k.as_str()) && v["like"] == k.as_str() => restyle(&r.clips[k], v),
                Some(b) => restyle(b, v),
                None => v.clone(),
            };
            r.clips.insert(k.clone(), v);
        }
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

/// Somebody's own way of doing what everybody does: `"like"` names a clip,
/// `"as"` the pose it is done from instead of the guard, `"set"` holds a channel
/// still all the way through, `"add"` changes every key. `"sway"` leans one way
/// on one foot and the other way on the other, `"bob"` does it on every step;
/// `"late"` and `"dip"` are the same two a beat behind, so that arms can trail
/// the legs. `"spin"` turns whatever is in the hand by so many degrees a round.
/// Anything else written beside them (`"stride"`, `"wind"`) replaces the
/// original's.
fn restyle(base: &Value, own: &Value) -> Value {
    let mut out = base.as_object().cloned().unwrap_or_default();
    for (k, v) in own.as_object().into_iter().flatten() {
        if !matches!(k.as_str(), "like" | "as" | "set" | "add" | "sway" | "late" | "bob" | "dip" | "spin") {
            out.insert(k.clone(), v.clone());
        }
    }
    let Some(keys) = out.get_mut("keys").and_then(|k| k.as_array_mut()) else { return Value::Object(out) };
    let n = keys.len().max(1) as f64;
    let list = |v: &Value| match v {
        Value::Array(v) => v.iter().map(|x| x.as_f64().unwrap_or(0.0)).collect::<Vec<f64>>(),
        v => vec![v.as_f64().unwrap_or(0.0)],
    };
    let mut last: BTreeMap<String, Vec<f64>> = BTreeMap::new();
    for (i, key) in keys.iter_mut().enumerate() {
        let Some(key) = key.as_object_mut() else { continue };
        if let (Some(p), true) = (own.get("as"), key.get("p").is_some_and(|p| p == "guard")) {
            key.insert("p".into(), p.clone());
        }
        for (ch, v) in own.get("set").and_then(|x| x.as_object()).into_iter().flatten() {
            key.remove(&format!("+{ch}"));
            key.insert(ch.clone(), v.clone());
        }
        // What the style adds to every channel of this key, all told.
        let mut now: BTreeMap<String, Vec<f64>> = BTreeMap::new();
        if let Some(d) = own.get("spin").and_then(|x| x.as_f64()) {
            now.insert("wp".into(), vec![d * i as f64 / n, 0.0]);
        }
        let a = i as f64 / n * std::f64::consts::TAU;
        for (name, k) in [("add", 1.0), ("sway", a.cos()), ("late", a.sin()), ("bob", (a * 2.0).cos()), ("dip", (a * 2.0).sin())] {
            for (ch, d) in own.get(name).and_then(|x| x.as_object()).into_iter().flatten() {
                let sum = now.entry(ch.trim_start_matches('+').to_string()).or_default();
                for (j, d) in list(d).into_iter().enumerate() {
                    sum.resize(sum.len().max(j + 1), 0.0);
                    sum[j] += d * k;
                }
            }
        }
        for (ch, d) in &now {
            // On top of whatever the key says, whichever way it says it. A key
            // that says nothing still has the last one's share, so it only gets
            // the difference.
            let fresh = key.contains_key("p") || key.contains_key(ch);
            let old = last.get(ch).filter(|_| !fresh);
            let at = if key.contains_key(ch) { ch.clone() } else { format!("+{ch}") };
            let was = key.get(&at).map(list).unwrap_or_default();
            let get = |v: &[f64], j: usize| v.get(j).copied().unwrap_or(0.0);
            let sum: Vec<Value> = (0..was.len().max(d.len())).map(|j| (get(&was, j) + get(d, j) - old.map_or(0.0, |o| get(o, j))).into()).collect();
            key.insert(at, Value::Array(sum));
        }
        last = now;
    }
    Value::Object(out)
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

pub fn ease(kind: &str, t: f32) -> f32 {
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

/// World units (the simulation's "pixels") per metre.
pub const PPM: f32 = 80.0;

/// Joint positions in world units from the ground point: x forward, y up.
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
    /// For a long thing held as such: where it points as it is seen, in
    /// thousandths of its length forward and up, and how far it has been let
    /// out through the hand. All 0 for anything else.
    pub rod: [i16; 3],
}
impl Joints {
    /// Which way what is in the hand points, and how far out of it.
    pub fn along(&self) -> [f32; 3] {
        if self.rod == [0; 3] {
            let an = (self.item as f32).to_radians();
            return [crate::exact::cos(an), crate::exact::sin(an), 0.0];
        }
        [self.rod[0] as f32 / 1000.0, self.rod[1] as f32 / 1000.0, self.rod[2] as f32]
    }
}

/// `out` is how far a rod has been let out through the hand, in metres.
pub fn joints(k: &Skel, out: f32) -> Joints {
    let q = |p: V3| {
        [(p.x * PPM).round() as i16, (p.y * PPM).round() as i16]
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
        item: match &k.rod {
            Some((_, m)) => m.x.y.atan2(m.x.x).to_degrees() as i16,
            None => (k.weapon.0 + spin) as i16,
        },
        rod: k.rod.map(|(_, m)| [(m.x.x * 1000.0) as i16, (m.x.y * 1000.0) as i16, (out * PPM) as i16]).unwrap_or_default(),
    }
}

pub fn names(m: &BTreeMap<String, Value>) -> Vec<String> {
    m.keys().cloned().collect()
}
