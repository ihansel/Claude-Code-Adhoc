//! The pak: baked sprites on disk. Three planes, each with only the precision
//! the shader can tell apart: material and line (a byte), normal (four bits an
//! axis, stored as row deltas so it squeezes), occlusion (two bits). That is
//! what lets seventeen hundred sprites travel in a few megabytes.

use crate::bake::{Sprite, LINE_OUT};
use std::collections::HashMap;

#[derive(Default, Clone)]
pub struct Set {
    pub key: String,
    /// Fingerprint of whatever the frames were baked from.
    pub stamp: u32,
    pub frames: Vec<Sprite>,
}

pub const fn stamp_bytes(b: &[u8], mut h: u32) -> u32 {
    let mut i = 0;
    while i < b.len() {
        h = (h ^ b[i] as u32).wrapping_mul(0x0100_0193);
        i += 1;
    }
    h
}
pub fn stamp(s: &str) -> u32 {
    stamp_bytes(s.as_bytes(), 0x811c_9dc5)
}

fn squeeze(p: [u8; 4]) -> (u8, u8, u8) {
    if p[3] == 0 {
        return (0, 0, 0);
    }
    if p[0] >> 5 == LINE_OUT {
        return (p[0], 0, 0);
    }
    (p[0], (p[1] >> 4) << 4 | p[2] >> 4, p[3] >> 6)
}

pub fn write(sets: &[Set]) -> Vec<u8> {
    let mut o = b"HAY2".to_vec();
    o.extend((sets.len() as u32).to_le_bytes());
    for s in sets {
        o.push(s.key.len() as u8);
        o.extend(s.key.as_bytes());
        o.extend(s.stamp.to_le_bytes());
        o.extend((s.frames.len() as u32).to_le_bytes());
        for f in &s.frames {
            for v in [f.w as i32, f.h as i32, f.ox, f.oy] {
                o.extend((v as i16).to_le_bytes());
            }
        }
    }
    let all = || sets.iter().flat_map(|s| &s.frames);
    for f in all() {
        o.extend(f.px.iter().map(|p| squeeze(*p).0));
    }
    for f in all() {
        let n: Vec<u8> = f.px.iter().map(|p| squeeze(*p).1).collect();
        o.extend((0..n.len()).map(|i| n[i].wrapping_sub(if i >= f.w { n[i - f.w] } else { 0 })));
    }
    for f in all() {
        for c in f.px.chunks(4) {
            o.push(c.iter().enumerate().fold(0, |b, (i, p)| b | squeeze(*p).2 << (i * 2)));
        }
    }
    o
}

#[derive(Clone, Copy)]
struct Head {
    w: usize,
    h: usize,
    ox: i32,
    oy: i32,
    at: usize,
    ao: usize,
}
struct Entry {
    stamp: u32,
    heads: Vec<Head>,
}

/// An opened pak. Sprites stay packed until something asks for them.
#[derive(Default)]
pub struct Pak {
    data: Vec<u8>,
    sets: HashMap<String, Entry>,
    /// Sets baked since, which win over what shipped.
    pub fresh: HashMap<String, Set>,
}

impl Pak {
    pub fn open(mut data: Vec<u8>) -> Result<Pak, &'static str> {
        if data.get(0..4) != Some(b"HAY2") {
            return Err("not a haymaker pak");
        }
        let mut at = 4;
        let mut sets = HashMap::new();
        let mut heads: Vec<(String, u32, Vec<Head>)> = vec![];
        {
            let mut take = |n: usize| {
                at += n;
                data.get(at - n..at).ok_or("pak ends early")
            };
            let n = u32::from_le_bytes(take(4)?.try_into().unwrap());
            let (mut px, mut ao) = (0, 0);
            for _ in 0..n {
                let l = take(1)?[0] as usize;
                let key = String::from_utf8_lossy(take(l)?).into_owned();
                let stamp = u32::from_le_bytes(take(4)?.try_into().unwrap());
                let c = u32::from_le_bytes(take(4)?.try_into().unwrap());
                let mut hs = vec![];
                for _ in 0..c {
                    let b = take(8)?;
                    let v = |i: usize| i16::from_le_bytes([b[i * 2], b[i * 2 + 1]]) as i32;
                    let (w, h) = (v(0) as usize, v(1) as usize);
                    hs.push(Head { w, h, ox: v(2), oy: v(3), at: px, ao });
                    px += w * h;
                    ao += (w * h).div_ceil(4);
                }
                heads.push((key, stamp, hs));
            }
            let total = px;
            for (_, _, hs) in &mut heads {
                for h in hs {
                    h.at += at;
                    h.ao += at + total * 2;
                }
            }
            if data.len() < at + total * 2 + ao {
                return Err("pak ends early");
            }
            for (_, _, hs) in &heads {
                for h in hs {
                    let n = h.at + total;
                    for i in n + h.w..n + h.w * h.h {
                        data[i] = data[i].wrapping_add(data[i - h.w]);
                    }
                }
            }
            for (k, stamp, hs) in heads {
                sets.insert(k, Entry { stamp, heads: hs });
            }
            // Every head needs to reach its normals: remember the stride.
            data.extend((total as u64).to_le_bytes());
        }
        Ok(Pak { data, sets, fresh: HashMap::new() })
    }
    pub fn stamp(&self, key: &str) -> Option<u32> {
        self.fresh.get(key).map(|s| s.stamp).or_else(|| self.sets.get(key).map(|s| s.stamp))
    }
    /// Every set, opened out.
    pub fn sets(&self) -> Vec<Set> {
        self.sets.iter().map(|(k, e)| Set { key: k.clone(), stamp: e.stamp, frames: (0..e.heads.len()).filter_map(|i| self.sprite(k, i)).collect() }).collect()
    }
    pub fn count(&self, key: &str) -> usize {
        self.fresh.get(key).map(|s| s.frames.len()).or_else(|| self.sets.get(key).map(|s| s.heads.len())).unwrap_or(0)
    }
    pub fn sprite(&self, key: &str, i: usize) -> Option<Sprite> {
        if let Some(s) = self.fresh.get(key) {
            return s.frames.get(i).cloned();
        }
        let h = *self.sets.get(key)?.heads.get(i)?;
        let n = self.data.len();
        let total = u64::from_le_bytes(self.data[n - 8..].try_into().unwrap()) as usize;
        let px = (0..h.w * h.h)
            .map(|k| {
                let m = self.data[h.at + k];
                let q = self.data[h.at + total + k];
                let a = self.data[h.ao + k / 4] >> (k % 4 * 2) & 3;
                if m == 0 {
                    [0; 4]
                } else {
                    [m, q & 0xf0 | 8, q << 4 | 8, a * 64 + 60]
                }
            })
            .collect();
        Some(Sprite { w: h.w, h: h.h, ox: h.ox, oy: h.oy, px })
    }
}
