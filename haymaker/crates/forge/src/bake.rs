//! Turns sculpted parts into an inked, palette-indexed sprite with normals.

use crate::body::{Face, Sculpt};
use crate::look::mat;
use crate::math::*;
use crate::sdf::*;

/// Pixels per metre at the game's native resolution.
pub const PPM: f32 = 80.0;
/// How far above the horizon the camera sits, radians.
pub const TILT: f32 = 0.21;

pub const LINE_NONE: u8 = 0;
pub const LINE_IN: u8 = 1;
pub const LINE_OUT: u8 = 2;
pub const LINE_SOFT: u8 = 3;

/// `px` holds, per pixel: material | line << 5, normal x, normal y, occlusion
/// (0 means empty). `ox`,`oy` locate the ground point under the root.
#[derive(Clone, Debug, Default)]
pub struct Sprite {
    pub w: usize,
    pub h: usize,
    pub ox: i32,
    pub oy: i32,
    pub px: Vec<[u8; 4]>,
}

pub fn view(p: V3) -> V3 {
    let (s, c) = TILT.sin_cos();
    v3(p.x, p.y * c - p.z * s, p.y * s + p.z * c)
}
pub fn unview(p: V3) -> V3 {
    let (s, c) = TILT.sin_cos();
    v3(p.x, p.y * c + p.z * s, -p.y * s + p.z * c)
}
/// Screen position in pixels relative to the ground point, y down.
pub fn project(p: V3, ppm: f32) -> [f32; 2] {
    let v = view(p);
    [v.x * ppm, -v.y * ppm]
}

#[derive(Clone, Copy)]
struct Hit {
    mat: u8,
    line: u8,
    group: u8,
    n: V3,
    z: f32,
    ao: f32,
}
const MISS: Hit = Hit { mat: 0, line: 0, group: 255, n: V3::ZERO, z: -99.0, ao: 0.0 };

/// A part reduced to the primitives that can matter inside one tile.
struct Local<'a> {
    src: &'a Part,
    part: Part,
}

fn march(act: &[Local], x: f32, y: f32) -> Hit {
    let (mut near, mut far) = (-99.0f32, 99.0f32);
    for l in act {
        let (c, r) = l.part.bound;
        let v = view(c);
        let d2 = r * r - (v.x - x).powi(2) - (v.y - y).powi(2);
        if d2 > 0.0 {
            let h = d2.sqrt();
            near = near.max(v.z + h);
            far = far.min(v.z - h);
        }
    }
    if near < -50.0 {
        return MISS;
    }
    let field = |p: V3| {
        let mut best = f32::MAX;
        let mut bi = 0usize;
        for (i, l) in act.iter().enumerate() {
            let lb = (p - l.part.bound.0).len() - l.part.bound.1;
            if lb >= best {
                continue;
            }
            let d = l.part.dist(p);
            if d < best {
                best = d;
                bi = i;
            }
        }
        (best, bi)
    };
    let mut z = near;
    for _ in 0..96 {
        let p = unview(v3(x, y, z));
        let (d, i) = field(p);
        if d < 0.0014 {
            let q = &act[i];
            let (n, line) = q.part.surface(p);
            let mut m = q.src.mat;
            for dc in &q.src.decals {
                if dc.vol.dist(p) < 0.0 {
                    m = dc.mat;
                }
            }
            let a1 = clamp(field(p + n * 0.030).0 / 0.030, 0.0, 1.0);
            let a2 = clamp(field(p + n * 0.085).0 / 0.085, 0.0, 1.0);
            return Hit { mat: m, line: if m == q.src.mat { line } else { 0 }, group: q.src.line_group, n: view(n), z, ao: 0.45 * a1 + 0.55 * a2 };
        }
        z -= (d * 0.95).max(0.001);
        if z < far {
            break;
        }
    }
    MISS
}

/// Distance on screen from a point to a primitive's silhouette bound.
fn near2d(p: &Prim, cx: f32, cy: f32) -> f32 {
    let g = p.grow + p.k;
    if let Shape::Cone(h, r1, r2) = p.shape {
        let a = view(p.pos);
        let b = view(p.pos + p.rot.y * h);
        let (dx, dy) = (b.x - a.x, b.y - a.y);
        let t = clamp(((cx - a.x) * dx + (cy - a.y) * dy) / (dx * dx + dy * dy).max(1e-9), 0.0, 1.0);
        return ((a.x + dx * t - cx).powi(2) + (a.y + dy * t - cy).powi(2)).sqrt() - r1.max(r2) - g;
    }
    if let Shape::Box(h, _) = p.shape {
        let (mut x0, mut y0, mut x1, mut y1) = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
        for i in 0..8 {
            let e = v3(if i & 1 == 0 { h.x } else { -h.x }, if i & 2 == 0 { h.y } else { -h.y }, if i & 4 == 0 { h.z } else { -h.z });
            let v = view(p.pos + p.rot.apply(e));
            x0 = x0.min(v.x);
            x1 = x1.max(v.x);
            y0 = y0.min(v.y);
            y1 = y1.max(v.y);
        }
        let dx = (x0 - cx).max(cx - x1).max(0.0);
        let dy = (y0 - cy).max(cy - y1).max(0.0);
        return (dx * dx + dy * dy).sqrt() - g;
    }
    let (c, r) = p.bound();
    let v = view(c);
    ((v.x - cx).powi(2) + (v.y - cy).powi(2)).sqrt() - r - p.k
}

/// Renders a sculpt. `ss` is the supersampling grid per edge pixel (1..3).
pub fn bake(sc: &Sculpt, ppm: f32, ss: usize) -> Sprite {
    bake_in(sc, ppm, ss, None)
}

/// As [`bake`], optionally clipped to x0, y0, x1, y1 in pixels around the ground
/// point (y down). Scenery is baked in strips this way, one per core.
pub fn bake_in(sc: &Sculpt, ppm: f32, ss: usize, clip: Option<[f32; 4]>) -> Sprite {
    let parts = &sc.parts;
    let (mut x0, mut y0, mut x1, mut y1) = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
    for p in parts {
        let v = view(p.bound.0);
        let r = p.bound.1;
        x0 = x0.min(v.x - r);
        x1 = x1.max(v.x + r);
        y0 = y0.min(v.y - r);
        y1 = y1.max(v.y + r);
    }
    if let Some(c) = clip {
        x0 = x0.max(c[0] / ppm);
        y1 = y1.min(-c[1] / ppm);
        x1 = x1.min(c[2] / ppm);
        y0 = y0.max(-c[3] / ppm);
        if x1 <= x0 || y1 <= y0 {
            return Sprite { w: 1, h: 1, ox: 0, oy: 0, px: vec![[0; 4]] };
        }
    }
    let ox = (-x0 * ppm).ceil() as i32 + 2;
    let oy = (y1 * ppm).ceil() as i32 + 2;
    let w = ((x1 * ppm).ceil() as i32 + ox + 3) as usize;
    let h = ((-y0 * ppm).ceil() as i32 + oy + 3) as usize;
    let mut hits = vec![MISS; w * h];
    const T: usize = 8;
    let mut tiles: Vec<Vec<Local>> = Vec::with_capacity((w / T + 1) * (h / T + 1));
    let tw = w.div_ceil(T);
    // One ray per pixel, then extra rays only where something changes.
    for ty in (0..h).step_by(T) {
        for tx in (0..w).step_by(T) {
            let cx = (tx as f32 + T as f32 * 0.5 - ox as f32) / ppm;
            let cy = (oy as f32 - ty as f32 - T as f32 * 0.5) / ppm;
            let rad = T as f32 * 0.72 / ppm;
            let mut act: Vec<Local> = vec![];
            for p in parts {
                let v = view(p.bound.0);
                let r = p.bound.1 + rad;
                if (v.x - cx).powi(2) + (v.y - cy).powi(2) >= r * r {
                    continue;
                }
                let reach = rad + 0.05;
                let prims: Vec<Prim> = p.prims.iter().filter(|q| near2d(q, cx, cy) < reach).copied().collect();
                if !prims.is_empty() {
                    let mut part = Part { prims, cuts: p.cuts.clone(), decals: vec![], ..*p };
                    part.finish();
                    act.push(Local { src: p, part });
                }
            }
            if !act.is_empty() {
                for y in ty..(ty + T).min(h) {
                    for x in tx..(tx + T).min(w) {
                        let fx = (x as f32 - ox as f32 + 0.5) / ppm;
                        let fy = (oy as f32 - y as f32 - 0.5) / ppm;
                        hits[y * w + x] = march(&act, fx, fy);
                    }
                }
            }
            tiles.push(act);
        }
    }
    if ss > 1 {
        let first = hits.clone();
        let mut sub = [MISS; 9];
        for y in 1..h - 1 {
            for x in 1..w - 1 {
                let i = y * w + x;
                let a = first[i];
                let edge = [i - 1, i + 1, i - w, i + w, i - w - 1, i - w + 1, i + w - 1, i + w + 1].iter().any(|&j| {
                    let b = first[j];
                    b.mat != a.mat || b.group != a.group || (b.mat != 0 && (b.z - a.z).abs() > 0.02)
                });
                let act = &tiles[y / T * tw + x / T];
                if !edge || act.is_empty() {
                    continue;
                }
                let mut n = 0;
                let mut cov = 0;
                for sy in 0..ss {
                    for sx in 0..ss {
                        let fx = (x as f32 - ox as f32 + (sx as f32 + 0.5) / ss as f32) / ppm;
                        let fy = (oy as f32 - y as f32 - (sy as f32 + 0.5) / ss as f32) / ppm;
                        sub[n] = march(act, fx, fy);
                        cov += (sub[n].mat != 0) as usize;
                        n += 1;
                    }
                }
                if cov * 2 < n {
                    hits[i] = MISS;
                    continue;
                }
                // The pixel takes the material most samples agree on; the
                // centre sample breaks ties.
                let mut best = (0usize, 0i32);
                for i in 0..n {
                    if sub[i].mat == 0 {
                        continue;
                    }
                    let mut v = (sub[i].mat == a.mat && sub[i].group == a.group) as i32;
                    for j in 0..n {
                        v += (sub[j].mat == sub[i].mat && sub[j].group == sub[i].group) as i32 * 2;
                    }
                    if v > best.1 {
                        best = (i, v);
                    }
                }
                let m = sub[best.0];
                let (mut nn, mut ao, mut c) = (V3::ZERO, 0.0, 0.0);
                for s in &sub[..n] {
                    if s.mat == m.mat && s.group == m.group {
                        nn += s.n;
                        ao += s.ao;
                        c += 1.0;
                    }
                }
                hits[i] = Hit { n: nn.norm(), ao: ao / c, ..m };
            }
        }
    }
    let mut s = ink(&hits, w, h, ox, oy);
    if ppm < 130.0 && sc.face.show {
        stamp_face(&mut s, &hits, &sc.face, ppm);
    }
    trim(s)
}

/// Sets eyes, brows and mouth pixel by pixel. At this size a rendered eye is
/// mush; two well-placed pixels are a stare.
fn stamp_face(s: &mut Sprite, hits: &[Hit], f: &Face, ppm: f32) {
    let up = view(f.up);
    let fwd = view(f.fwd);
    if !f.show || fwd.z < -0.15 || up.y < 0.75 {
        return;
    }
    let (w, h) = (s.w as i32, s.h as i32);
    let dir = if fwd.x >= 0.0 { 1 } else { -1 };
    let mut put = |x: i32, y: i32, z: f32, m: u8, line: u8, ao: u8| {
        if x < 0 || y < 0 || x >= w || y >= h {
            return;
        }
        let i = (y * w + x) as usize;
        let a = &hits[i];
        let on_face = matches!(a.mat, mat::SKIN | mat::EYE | mat::PUPIL | mat::LIP | mat::ACCENT) || a.mat == f.brow || a.mat == mat::HAIR;
        if on_face && (a.z - z).abs() < 0.050 && s.px[i][3] != 0 && s.px[i][0] >> 5 != LINE_OUT {
            s.px[i] = [m | line << 5, 128, 200, ao];
        }
    };
    let at = |p: V3| {
        let v = view(p);
        ((v.x * ppm).floor() as i32 + s.ox, (-v.y * ppm).floor() as i32 + s.oy, v.z)
    };
    for (n, (p, nrm)) in f.eyes.iter().enumerate() {
        let vis = view(*nrm).z;
        if vis < 0.10 || (n == 0 && f.hide_near) {
            continue;
        }
        let (x, y, z) = at(*p);
        let wd = if vis > 0.62 { 3 } else { 2 };
        // Pixel 0 is the outer corner, wd-1 is next to the nose.
        let inner = if n == 0 { 1 } else { -1 } * if fwd.x.abs() > 0.2 || fwd.z > 0.0 { dir } else { 1 };
        let x0 = x - inner * (wd / 2);
        for i in 0..wd {
            let px = x0 + inner * i;
            if f.shut > 0.5 {
                put(px, y, z, mat::PUPIL, 0, 160);
                continue;
            }
            put(px, y - 1, z, mat::PUPIL, LINE_IN, 200);
            let pupil = if wd == 3 { i == 1 + (dir == inner) as i32 } else { (i == 1) == (dir == inner) };
            put(px, y, z, if pupil { mat::PUPIL } else { mat::EYE }, 0, 255);
            if f.fem {
                put(px, y + 1, z, if pupil { mat::PUPIL } else { mat::EYE }, 0, 255);
            }
        }
        if f.fem && f.shut <= 0.5 {
            put(x0 - inner, y - 1, z, mat::PUPIL, LINE_IN, 200);
        }
        let by = y - if f.fem { 4 } else { 3 };
        for i in 0..=wd {
            let raise = if f.anger > 0.5 { i == 0 } else { false } as i32;
            let sag = if f.anger > 0.5 { i == wd } else { false } as i32;
            put(x0 + inner * i, by - raise + sag, z, f.brow, if f.brow == mat::HAIR { LINE_SOFT } else { 0 }, 255);
        }
    }
    if !f.hide_mouth && fwd.z > -0.05 {
        let (ax, ay, az) = at(f.mouth[0]);
        let (_, _, bz) = at(f.mouth[1]);
        let (cx, _, _) = at(f.mouth[2]);
        let (x0, x1) = (ax.min(cx), ax.max(cx));
        for x in x0..=x1 {
            let z = if (x - ax).abs() < 2 { az } else { bz };
            if f.open > 0.25 {
                let tall = if f.open > 0.7 { 2 } else { 1 };
                put(x, ay - 1, z, mat::EYE, 0, 255);
                for j in 0..tall {
                    put(x, ay + j, z, mat::PUPIL, 0, 120);
                }
            } else {
                put(x, ay, z, mat::LIP, if f.fem { 0 } else { LINE_SOFT }, 220);
            }
        }
    }
}

fn ink(hits: &[Hit], w: usize, h: usize, ox: i32, oy: i32) -> Sprite {
    let mut px = vec![[0u8; 4]; w * h];
    let enc = |v: f32| (clamp(v, -1.0, 1.0) * 127.0 + 128.0) as u8;
    for y in 0..h {
        for x in 0..w {
            let i = y * w + x;
            let a = hits[i];
            let mut nb = [MISS; 4];
            if x > 0 { nb[0] = hits[i - 1] }
            if x + 1 < w { nb[1] = hits[i + 1] }
            if y > 0 { nb[2] = hits[i - w] }
            if y + 1 < h { nb[3] = hits[i + w] }
            if a.mat == 0 {
                // Silhouette line, coloured by whatever it wraps.
                let mut s = MISS;
                for n in nb {
                    if n.mat != 0 && n.z > s.z {
                        s = n;
                    }
                }
                if s.mat != 0 {
                    px[i] = [s.mat | LINE_OUT << 5, enc(s.n.x), enc(s.n.y), 255];
                }
                continue;
            }
            let mut line = LINE_NONE;
            for n in nb {
                if n.mat == 0 {
                    continue;
                }
                let dz = n.z - a.z;
                if n.group != a.group {
                    if dz > 0.020 {
                        line = LINE_IN;
                    } else if dz > 0.0035 && line == LINE_NONE {
                        line = LINE_SOFT;
                    }
                } else if dz > 0.055 {
                    line = LINE_IN;
                }
            }
            if matches!(a.mat, 4 | 5 | 20) && line == LINE_SOFT {
                line = LINE_NONE;
            }
            if line == LINE_NONE {
                line = a.line;
            }
            px[i] = [a.mat | line << 5, enc(a.n.x), enc(a.n.y), (a.ao * 254.0) as u8 + 1];
        }
    }
    Sprite { w, h, ox, oy, px }
}

pub fn trim(s: Sprite) -> Sprite {
    let (mut x0, mut y0, mut x1, mut y1) = (s.w, s.h, 0, 0);
    for y in 0..s.h {
        for x in 0..s.w {
            if s.px[y * s.w + x][3] != 0 {
                x0 = x0.min(x);
                x1 = x1.max(x + 1);
                y0 = y0.min(y);
                y1 = y1.max(y + 1);
            }
        }
    }
    if x1 <= x0 {
        return Sprite { w: 1, h: 1, ox: 0, oy: 0, px: vec![[0; 4]] };
    }
    let (w, h) = (x1 - x0, y1 - y0);
    let mut px = Vec::with_capacity(w * h);
    for y in y0..y1 {
        px.extend_from_slice(&s.px[y * s.w + x0..y * s.w + x1]);
    }
    Sprite { w, h, ox: s.ox - x0 as i32, oy: s.oy - y0 as i32, px }
}
