//! Coat skirts, aprons and scarf ends, woven as sheets.
//!
//! A sheet is a surface with two numbers to a point: `u` round the body and
//! `t` from the waist to the hem. It is stretched over the chains that carry
//! it, thrown into pleats that deepen on the way down, faced on the outside,
//! lined on the inside and bound along its edges. Being a surface and not a
//! solid, it has clean edges, a cut hem, and a lining that shows when it flies.

use crate::body::ChainKind;
use crate::look::{mat, Look};
use crate::math::*;
use crate::mesh::*;
use crate::skin::{mingle, seal, Bind, CHAIN};
use std::f32::consts::PI;

struct Run<'a> {
    base: u8,
    pts: &'a [V3],
}

/// What the sheet is cut from and how.
struct Cutting<'a> {
    runs: Vec<Run<'a>>,
    /// Goes round this point rather than straight from chain to chain.
    round: Option<V3>,
    face: u8,
    lining: u8,
    /// The binding along the edges, and its width in metres.
    trim: u8,
    trim_w: f32,
    pleats: f32,
    depth: f32,
    /// Extra swing outwards at the hem, metres.
    flare: f32,
    /// How long it clings before pleats and flare begin: 0 not at all.
    fit: f32,
    torn: bool,
    /// The hem has run, like the edge of a candle.
    run: bool,
    /// Cut as the tail of a fish, scales and all: half the wearer's size.
    fluke: Option<f32>,
    /// Drawn in under the belt at the top.
    tuck: f32,
    /// Another colour let into the middle: how much of the way round, and what.
    panel: Option<(f32, u8)>,
    thick: f32,
    seed: u32,
}

fn cat(a: f32, b: f32, c: f32, d: f32, t: f32) -> f32 {
    let (t2, t3) = (t * t, t * t * t);
    0.5 * (2.0 * b + (c - a) * t + (2.0 * a - 5.0 * b + 4.0 * c - d) * t2 + (3.0 * b - a - 3.0 * c + d) * t3)
}

impl Cutting<'_> {
    fn on(&self, k: usize, t: f32) -> V3 {
        let p = self.runs[k].pts;
        let n = p.len() - 1;
        let x = clamp(t, 0.0, 1.0) * n as f32;
        let i = (x as usize).min(n - 1);
        p[i].lerp(p[i + 1], x - i as f32)
    }
    /// The sheet before it is pleated.
    fn flat(&self, u: f32, t: f32) -> V3 {
        let n = self.runs.len();
        let x = clamp(u, 0.0, 1.0) * (n - 1) as f32;
        let i = (x as usize).min(n - 2);
        let f = x - i as f32;
        let id = |k: i32| k.clamp(0, n as i32 - 1) as usize;
        let ks = [id(i as i32 - 1), i, i + 1, id(i as i32 + 2)];
        let p = ks.map(|k| self.on(k, t));
        let Some(c) = self.round else {
            return v3(cat(p[0].x, p[1].x, p[2].x, p[3].x, f), cat(p[0].y, p[1].y, p[2].y, p[3].y, f), cat(p[0].z, p[1].z, p[2].z, p[3].z, f));
        };
        // Angle and distance, unwound from one chain to the next.
        let mut a = p.map(|q| q.z.atan2(q.x - c.x));
        for k in [0, 2, 3] {
            while a[k] - a[1] > PI { a[k] -= 2.0 * PI; }
            while a[k] - a[1] < -PI { a[k] += 2.0 * PI; }
        }
        let r = p.map(|q| v3(q.x - c.x, 0.0, q.z).len());
        let tuck = 1.0 - self.tuck * (1.0 - smoothstep(0.0, 0.16, t));
        let (a, r) = (mix(a[1], a[2], f), cat(r[0], r[1], r[2], r[3], f) * tuck);
        v3(c.x + a.cos() * r, cat(p[0].y, p[1].y, p[2].y, p[3].y, f), a.sin() * r)
    }
    /// -1 at the bottom of a fold, 1 on its crown.
    fn fold(&self, u: f32) -> (f32, f32) {
        let x = u * self.pleats + 0.42 * (noise2(u * self.pleats * 0.45, 3.0, self.seed) - 0.5);
        let c = (x * 2.0 * PI).cos();
        // Broad crowns, tight valleys.
        let k = 1.0 - 2.0 * (0.5 - 0.5 * c).powf(1.8);
        (k, 0.65 + 0.7 * hash2(x.round() as i32, 5, self.seed))
    }
    fn out(&self, u: f32, t: f32) -> V3 {
        let (du, dt) = (0.004, 0.01);
        let a = self.flat(u + du, t) - self.flat(u - du, t);
        let b = self.flat(u, t + dt) - self.flat(u, t - dt);
        let n = a.cross(b).norm();
        let p = self.flat(u, t);
        let away = self.round.map(|c| v3(p.x - c.x, 0.0, p.z)).unwrap_or(v3(if self.runs[0].pts[0].x < 0.0 { -1.0 } else { 1.0 }, 0.0, 0.0));
        if n.dot(away) < 0.0 { n * -1.0 } else { n }
    }
    fn at(&self, u: f32, t: f32) -> V3 {
        let (k, amp) = self.fold(u);
        // The edges hang straight, and the folds start below the waist.
        let edge = smoothstep(0.0, 0.05, u.min(1.0 - u));
        let grow = 0.06 + 0.94 * smoothstep(0.02, 1.0, t).powf(0.8 + self.fit * 0.5);
        let o = v3(self.out(u, t).x, 0.0, self.out(u, t).z).norm();
        self.flat(u, t) + o * (k * amp * self.depth * grow * edge + self.flare * t.powf(2.0 + self.fit))
    }
    fn normal(&self, u: f32, t: f32) -> V3 {
        let (du, dt) = (0.0025, 0.012);
        let a = self.at((u + du).min(1.0), t) - self.at((u - du).max(0.0), t);
        let b = self.at(u, (t + dt).min(1.0)) - self.at(u, (t - dt).max(0.0));
        let n = a.cross(b).norm();
        if n.dot(self.out(u, t)) < 0.0 { n * -1.0 } else { n }
    }
    fn weights(&self, u: f32, t: f32) -> ([u8; 4], [u8; 4]) {
        let n = self.runs.len();
        let x = clamp(u, 0.0, 1.0) * (n - 1).max(1) as f32;
        let i = (x as usize).min(n.saturating_sub(2));
        let f = x - i as f32;
        let mut w = vec![];
        for (k, share) in [(i, 1.0 - f), ((i + 1).min(n - 1), f)] {
            let r = &self.runs[k];
            let m = r.pts.len() - 1;
            let y = clamp(t * m as f32 - 0.5, 0.0, m as f32 - 1.0);
            let j = y as usize;
            let g = y - j as f32;
            mingle(&mut w, &[(r.base + j as u8, (1.0 - g) * share), (r.base + (j + 1).min(m - 1) as u8, g * share), (0, 0.0), (0, 0.0)], 1.0);
        }
        seal(w)
    }
    /// Where the cloth stops: 1 at a sewn hem, less where it is torn.
    fn hem(&self, u: f32) -> f32 {
        if self.fluke.is_some() {
            // Two lobes behind with a bite between them, and short in front.
            let g = |c: f32, w: f32| (-((u - c) / w).powi(2)).exp();
            return 1.0 - 0.20 * g(0.40, 0.055) - 0.10 * smoothstep(0.60, 1.0, u) - 0.10 * smoothstep(0.18, 0.0, u);
        }
        if self.run {
            // Rounded tongues, no two as long as each other.
            let x = u * 15.0 + 0.5 * noise2(u * 8.0, 1.0, self.seed + 1);
            let (i, f) = (x.floor(), (x - x.floor()) * 2.0 - 1.0);
            return 0.76 + (0.05 + 0.19 * hash2(i as i32, 3, self.seed)) * (1.0 - f * f).max(0.0).sqrt();
        }
        if !self.torn {
            return 1.0;
        }
        let x = u * 17.0 + 0.6 * noise2(u * 9.0, 1.0, self.seed + 1);
        let (i, f) = (x.floor(), x - x.floor());
        let (a, b) = (hash2(i as i32, 1, self.seed), hash2(i as i32 + 1, 1, self.seed));
        // Long tongues with a bite between them.
        let tongue = mix(a, b, f) * 0.20;
        let bite = (1.0 - (f - 0.5).abs() * 2.0).powf(0.55) * (0.06 + 0.26 * hash2(i as i32, 7, self.seed));
        1.0 - tongue - 0.30 + bite.min(0.30)
    }

    fn weave(&self, m: &mut Mesh, cols: usize, rows: usize) {
        let th = self.thick;
        // How long a row is, so that a binding has the same width all the way.
        let long: Vec<f32> = (0..=rows).map(|r| { let t = r as f32 / rows as f32; (0..24).map(|i| (self.flat((i + 1) as f32 / 24.0, t) - self.flat(i as f32 / 24.0, t)).len()).sum::<f32>().max(0.02) }).collect();
        let tall = (0..12).map(|i| (self.flat(0.5, (i + 1) as f32 / 12.0) - self.flat(0.5, i as f32 / 12.0)).len()).sum::<f32>().max(0.02);
        let bind_t = (self.trim_w / tall).min(0.2);
        let long_at = |b: f32| long[((b * rows as f32) as usize).min(rows)];
        // `s` runs across the row in three spans (binding, cloth, binding),
        // `r` down it in two.
        // A panel is a span of its own, so that its edge is as clean as a seam.
        let cloth: Vec<(usize, f32)> = match self.panel {
            None => (0..=cols).map(|c| (1, c as f32 / cols as f32)).collect(),
            Some((w, _)) => [(1, 0.0, 0.5 - w * 0.5), (3, 0.5 - w * 0.5, 0.5 + w * 0.5), (4, 0.5 + w * 0.5, 1.0)]
                .iter()
                .flat_map(|(id, a, b)| {
                    let n = ((b - a) * cols as f32).round().max(2.0) as usize;
                    (0..=n).map(move |i| (*id, a + (b - a) * i as f32 / n as f32))
                })
                .collect(),
        };
        let us: Vec<(usize, f32)> = [0.0, 1.0].iter().map(|x| (0, *x)).chain(cloth).chain([0.0, 1.0].iter().map(|x| (2, *x))).collect();
        let body_rows = rows - 1;
        let ts: Vec<(usize, f32)> = (0..=body_rows).map(|r| (0, r as f32 / body_rows as f32)).chain([(1, 0.0), (1, 1.0)]).collect();
        let place = |(span, x): (usize, f32), (part, y): (usize, f32)| {
            let b = if part == 0 { y * (1.0 - bind_t) } else { 1.0 - bind_t + y * bind_t };
            let d = (self.trim_w / long_at(b)).min(0.12);
            let u = match span { 0 => x * d, 2 => 1.0 - d + x * d, _ => d + x * (1.0 - 2.0 * d) };
            (u, b * self.hem(u), d, b)
        };
        let vert = |m: &mut Mesh, u: f32, t: f32, p: V3, n: V3, f: V3, mt: u8, fold: f32, open: f32, seam: f32, line: f32| {
            let (b, w) = self.weights(u, t);
            let (nn, ff) = (pack_n(n), pack_n(f));
            // Scales go round the wearer, so they are measured from the middle.
            let o = self.on(0, 0.0);
            let o = if let (Some(_), Some(c)) = (self.fluke, self.round) { v3(c.x, o.y, 0.0) } else { o };
            let q = (p - o) * (32767.0 / 2.0);
            m.v.push(Vtx {
                p: [p.x, p.y, p.z],
                n: [nn[0], nn[1], nn[2], (clamp(fold, -1.0, 1.0) * 127.0) as i8],
                m: [mt, (clamp(open, 0.0, 1.0) * 255.0) as u8, if self.fluke.is_some() { crate::sdf::Bump::Scales(0.0).code()[0] } else { SHEET }, if self.panel.is_some_and(|p| p.1 == mt) { 1 } else if mt == self.lining { 0 } else { (self.fluke.unwrap_or(0.0) * 100.0) as u8 }],
                b,
                w,
                q: [q.x as i16, q.y as i16, q.z as i16, (line * 8192.0) as i16],
                f: [ff[0], ff[1], ff[2], (clamp(seam / 0.03, 0.0, 1.0) * 127.0) as i8],
            });
            m.v.len() as u32 - 1
        };
        for inside in [false, true] {
            let base = m.v.len() as u32;
            for t_ in &ts {
                for u_ in &us {
                    let (u, t, d, b) = place(*u_, *t_);
                    let let_in = self.panel.filter(|_| u_.0 == 3);
                    let bound = matches!(u_.0, 0 | 2) || t_.0 == 1;
                    let n = self.normal(u, t);
                    let (k, _) = self.fold(u);
                    let deep = smoothstep(0.10, 0.70, t) * smoothstep(0.0, 0.06, u.min(1.0 - u));
                    let valley = smoothstep(0.55, 1.0, -k) * deep;
                    let l = long_at(b);
                    let mut seam = ((u - d).abs().min((u - 1.0 + d).abs()) * l).min((b - 1.0 + bind_t).abs() * tall);
                    if let Some((w, _)) = self.panel {
                        seam = seam.min(((u_.1 - 0.5).abs() - w * 0.5).abs() * l);
                    }
                    let p = self.at(u, t);
                    if inside {
                        vert(m, u, t, p - n * th, n * -1.0, n * -1.0, if bound { self.trim } else { self.lining }, 0.0, 0.62 + 0.2 * t, if bound || !self.torn { seam } else { 1.0 }, 1.0);
                    } else {
                        vert(m, u, t, p, n, n, if let Some((_, m)) = let_in { m } else if bound { self.trim } else { self.face }, 0.30 * smoothstep(0.3, 1.0, k) * deep - valley, 1.0 - 0.45 * valley, if self.torn { 1.0 } else { seam }, 1.0);
                    }
                }
            }
            let (w, h) = (us.len() as u32, ts.len() as u32);
            for r in 0..h - 1 {
                if ts[r as usize].0 != ts[r as usize + 1].0 {
                    continue;
                }
                for c in 0..w - 1 {
                    if us[c as usize].0 != us[c as usize + 1].0 {
                        continue;
                    }
                    let q = [base + r * w + c, base + r * w + c + 1, base + (r + 1) * w + c + 1, base + (r + 1) * w + c];
                    let at = |i: u32| v3(m.v[i as usize].p[0], m.v[i as usize].p[1], m.v[i as usize].p[2]);
                    let up = (at(q[1]) - at(q[0])).cross(at(q[2]) - at(q[0]));
                    if up.dot(unpack_n(m.v[q[0] as usize].n) + unpack_n(m.v[q[2] as usize].n)) >= 0.0 {
                        m.quad(q[0], q[1], q[2], q[3]);
                    } else {
                        m.quad(q[3], q[2], q[1], q[0]);
                    }
                }
            }
        }
        // The cut edge, rounded, all the way down, along and up again.
        let mut loop_: Vec<(f32, f32, V3)> = vec![];
        for t_ in &ts {
            let (u, t, ..) = place((0, 0.0), *t_);
            loop_.push((u, t, (self.at(0.0, t) - self.at(0.02, t)).norm()));
        }
        for u_ in &us {
            let (u, t, ..) = place(*u_, (1, 1.0));
            loop_.push((u, t, (self.at(u, t) - self.at(u, t - 0.05)).norm()));
        }
        for t_ in ts.iter().rev() {
            let (u, t, ..) = place((2, 1.0), *t_);
            loop_.push((u, t, (self.at(1.0, t) - self.at(0.98, t)).norm()));
        }
        let base = m.v.len() as u32;
        for (u, t, e) in &loop_ {
            let (p, n) = (self.at(*u, *t), self.normal(*u, *t));
            vert(m, *u, *t, p, n, n, self.trim, 0.2, 1.0, 1.0, 1.0);
            vert(m, *u, *t, p - n * (th * 0.5) + *e * (th * 0.5), *e, n, self.trim, 0.2, 1.0, 1.0, 1.0);
            vert(m, *u, *t, p - n * th, n * -1.0, n * -1.0, self.trim, 0.0, 0.7, 1.0, 1.0);
        }
        for i in 0..loop_.len() as u32 - 1 {
            for k in 0..2 {
                let q = [base + i * 3 + k, base + i * 3 + 3 + k, base + i * 3 + 4 + k, base + i * 3 + 1 + k];
                let at = |i: u32| v3(m.v[i as usize].p[0], m.v[i as usize].p[1], m.v[i as usize].p[2]);
                let up = (at(q[2]) - at(q[0])).cross(at(q[3]) - at(q[1]));
                if up.len() < 1e-10 {
                    continue;
                }
                if up.dot(loop_[i as usize].2) + up.dot(unpack_n(m.v[q[0] as usize].n) * if k == 0 { 1.0 } else { 0.0 }) + up.dot(unpack_n(m.v[q[3] as usize].n) * if k == 1 { 1.0 } else { 0.0 }) >= 0.0 {
                    m.quad(q[0], q[1], q[2], q[3]);
                } else {
                    m.quad(q[3], q[2], q[1], q[0]);
                }
            }
        }
    }
}

/// Pattern number by which the shader knows woven cloth.
pub const SHEET: u8 = 20;

/// A tail of cloth on a single chain: broad side to the reader, a ripple down
/// its length, and a fork cut into the end.
fn ribbon(m: &mut Mesh, base: u8, pts: &[V3], w: f32, s: f32, seed: f32) {
    let n = pts.len() - 1;
    let (rows, cols) = (n * 2 + 1, 4usize);
    let at = |t: f32, u: f32| {
        // The fork: the middle of the end is cut back.
        let t = t * (1.0 - 0.16 * (1.0 - u.abs()) * smoothstep(0.45, 1.0, t));
        let x = t * n as f32;
        let i = (x as usize).min(n - 1);
        let d = (pts[i + 1] - pts[i]).norm();
        let side = v3(0.25, 0.80, 0.55) - d * v3(0.25, 0.80, 0.55).dot(d);
        let side = if side.len() < 0.3 { v3(0.5, 0.0, 0.9) - d * v3(0.5, 0.0, 0.9).dot(d) } else { side }.norm();
        let out = d.cross(side).norm();
        let wide = w * (0.55 + 0.75 * smoothstep(0.0, 0.5, t));
        let wave = (t * 11.0 + seed * 1.7 + u * 0.9).sin();
        (pts[i].lerp(pts[i + 1], x - i as f32) + side * (wide * u) + out * (0.016 * s * wave * t.sqrt()), out, wave, t)
    };
    for back in [false, true] {
        let first = m.v.len() as u32;
        for r in 0..rows {
            for c in 0..=cols {
                let (t, u) = (r as f32 / (rows - 1) as f32, c as f32 / cols as f32 * 2.0 - 1.0);
                let (p, _, wave, tt) = at(t, u);
                let (du, dt) = ((at(t, (u + 0.1).min(1.0)).0 - at(t, (u - 0.1).max(-1.0)).0), at((t + 0.03).min(1.0), u).0 - at((t - 0.03).max(0.0), u).0);
                let n3 = dt.cross(du).norm();
                let (n3, p) = if back { (n3 * -1.0, p - n3 * (0.006 * s)) } else { (n3, p) };
                let y = clamp(tt * n as f32 - 0.5, 0.0, n as f32 - 1.0);
                let j = y as usize;
                let mut wt = vec![];
                mingle(&mut wt, &[(base + j as u8, 1.0 - (y - j as f32)), (base + (j + 1).min(n - 1) as u8, y - j as f32), (0, 0.0), (0, 0.0)], 1.0);
                let (b, wt) = seal(wt);
                let nn = pack_n(n3);
                let q = (p - pts[0]) * (32767.0 / 2.0);
                m.v.push(Vtx { p: [p.x, p.y, p.z], n: [nn[0], nn[1], nn[2], (clamp(wave * if back { -0.5 } else { 0.5 }, -0.45, 0.4) * 127.0) as i8], m: [mat::ACCENT, 255, SHEET, 0], b, w: wt, q: [q.x as i16, q.y as i16, q.z as i16, 8192], f: [nn[0], nn[1], nn[2], 127] });
            }
        }
        let k = cols as u32 + 1;
        for r in 0..rows as u32 - 1 {
            for c in 0..cols as u32 {
                let q = [first + r * k + c, first + r * k + c + 1, first + (r + 1) * k + c + 1, first + (r + 1) * k + c];
                if back { m.quad(q[0], q[1], q[2], q[3]) } else { m.quad(q[3], q[2], q[1], q[0]) }
            }
        }
    }
}

/// Everything somebody wears that hangs.
pub fn sheets(l: &Look, bind: &Bind) -> Mesh {
    let s = bind.skel.s;
    let mut m = Mesh::default();
    let mut base = CHAIN;
    let (mut coat, mut apron) = (vec![], vec![]);
    for (i, (c, pts)) in bind.chains.iter().enumerate() {
        if c.kind == ChainKind::Cloth {
            let base = CHAIN + bind.chains[..i].iter().map(|c| c.0.segs as u8).sum::<u8>();
            ribbon(&mut m, base, pts, c.r * s, s, i as f32);
        }
    }
    for (c, pts) in &bind.chains {
        let run = Run { base, pts };
        match c.kind {
            ChainKind::Coat => coat.push(run),
            ChainKind::Apron => apron.push(run),
            _ => {}
        }
        base += c.segs as u8;
    }
    if coat.len() == 5 {
        // From the near front edge round the back to the far one.
        let mut it = coat.into_iter();
        let (a, b, c, d, e) = (it.next().unwrap(), it.next().unwrap(), it.next().unwrap(), it.next().unwrap(), it.next().unwrap());
        let torn = l.has("torn");
        let (robe, gown, cloak, bell) = (l.over == "robe", l.over == "gown", l.over == "cloak" || l.has("cape"), l.over == "bell");
        let cut = Cutting {
            runs: vec![d, a, b, c, e],
            round: Some(if cloak { bind.skel.neck } else { bind.skel.pelvis }),
            face: mat::OVER,
            lining: mat::OVER2,
            trim: if l.over == "oilskin" { mat::EYE } else if robe || (cloak || l.has("highcollar")) && !torn { mat::OVER2 } else { mat::OVER },
            trim_w: if robe { 0.028 } else { 0.019 } * s,
            pleats: if bell { 7.0 } else if robe { 8.0 } else if gown { 11.0 } else if cloak { 6.0 } else { 9.0 },
            depth: if gown { 0.036 } else if cloak { 0.042 } else { 0.030 } * s,
            flare: if bell { 0.10 } else if robe { 0.05 } else if gown { 0.20 } else if cloak { 0.10 } else if l.over == "oilskin" { 0.03 } else { 0.07 } * s,
            fit: if gown { 4.0 } else { 0.0 },
            torn,
            run: l.over == "oilskin",
            fluke: gown.then_some(s * 0.5),
            tuck: if gown || bell { 0.05 } else if cloak { 0.0 } else { 0.16 },
            panel: bell.then_some((0.30, mat::LEATHER)),
            thick: 0.009 * s,
            seed: 11 + (l.build.height * 100.0) as u32,
        };
        cut.weave(&mut m, 88, 20);
    }
    if apron.len() == 6 {
        // The skirts of a surcoat, one in front and one behind.
        let pale = l.has("pale").then_some((0.30, mat::OVER2));
        let back = apron.split_off(3);
        for (runs, seed) in [(apron, 5), (back, 8)] {
            let cut = Cutting {
                runs,
                round: None,
                face: mat::OVER,
                lining: mat::OVER,
                trim: if l.has("torn") { mat::OVER } else { mat::OVER2 },
                trim_w: 0.020 * s,
                pleats: 3.0,
                depth: 0.016 * s,
                flare: 0.02 * s,
                fit: 0.0,
                torn: l.has("torn"),
                run: false,
                fluke: None,
                tuck: 0.0,
                panel: pale,
                thick: 0.009 * s,
                seed,
            };
            cut.weave(&mut m, 30, 16);
        }
    } else if apron.len() == 3 {
        let cut = Cutting {
            runs: apron,
            round: None,
            face: mat::LEATHER,
            lining: mat::LEATHER,
            trim: mat::LEATHER,
            trim_w: 0.020 * s,
            pleats: 2.6,
            depth: 0.013 * s,
            flare: 0.02 * s,
            fit: 0.0,
            torn: false,
            run: false,
            fluke: None,
            tuck: 0.0,
            panel: None,
            thick: 0.010 * s,
            seed: 5,
        };
        cut.weave(&mut m, 30, 18);
    }
    m
}
