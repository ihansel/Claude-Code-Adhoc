//! Lettering: a hand-drawn 7-pixel face for reading, and a slanted stroke face
//! for shouting. Every glyph also has a baked outline.

use crate::gl::Tex;
use crate::render::UiQuad;
use haymaker_forge::letter;

pub type Rgb = [f32; 3];

#[derive(Clone, Copy, Default)]
struct Glyph {
    uv: [f32; 4],
    out: [f32; 4],
    adv: f32,
    pad: f32,
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Face {
    Small = 0,
    Head = 1,
    Big = 2,
    Huge = 3,
}
use Face::*;
#[derive(Clone, Copy, PartialEq)]
pub enum Al {
    L,
    C,
    R,
}

pub struct Type {
    g: Vec<Vec<Glyph>>,
}
const TW: usize = 1024;
const TH: usize = 512;

struct Sheet {
    px: Vec<[u8; 4]>,
    x: usize,
    y: usize,
    tall: usize,
}
impl Sheet {
    /// Stores a coverage mask and returns where it went.
    fn put(&mut self, w: usize, h: usize, m: &[u8]) -> [f32; 4] {
        if self.x + w + 1 > TW {
            self.x = 0;
            self.y += self.tall + 1;
            self.tall = 0;
        }
        for y in 0..h {
            for x in 0..w {
                let a = m[y * w + x];
                self.px[(self.y + y) * TW + self.x + x] = [a; 4];
            }
        }
        let r = [self.x as f32, self.y as f32, w as f32, h as f32];
        self.x += w + 1;
        self.tall = self.tall.max(h);
        r
    }
    fn glyph(&mut self, w: usize, h: usize, m: &[u8], ring: usize, adv: f32) -> Glyph {
        let uv = self.put(w, h, m);
        let (ow, oh) = (w + ring * 2, h + ring * 2);
        let mut o = vec![0u8; ow * oh];
        let r = ring as i32;
        for y in 0..oh as i32 {
            for x in 0..ow as i32 {
                let mut best = 0;
                for dy in -r..=r {
                    for dx in -r..=r {
                        if r > 1 && dx * dx + dy * dy > r * r + 1 {
                            continue;
                        }
                        let (sx, sy) = (x - r + dx, y - r + dy);
                        if sx >= 0 && sy >= 0 && sx < w as i32 && sy < h as i32 {
                            best = best.max(m[sy as usize * w + sx as usize]);
                        }
                    }
                }
                o[y as usize * ow + x as usize] = best;
            }
        }
        Glyph { uv, out: self.put(ow, oh, &o), adv, pad: ring as f32 }
    }
}

impl Type {
    pub fn new() -> (Type, Tex) {
        let mut s = Sheet { px: vec![[0; 4]; TW * TH], x: 0, y: 0, tall: 0 };
        let mut g = vec![vec![Glyph::default(); 128]; 4];
        let lines: Vec<&str> = include_str!("../../forge/assets/font.txt").lines().collect();
        for b in lines.chunks(10) {
            if b.len() < 10 {
                continue;
            }
            let names: Vec<char> = b[0].split(' ').filter_map(|c| c.chars().next()).collect();
            let rows: Vec<Vec<&str>> = b[1..].iter().map(|r| r.split(' ').collect()).collect();
            for (i, c) in names.iter().enumerate() {
                let w = rows[0].get(i).map(|r| r.len()).unwrap_or(0);
                if w == 0 {
                    continue;
                }
                let m: Vec<u8> = rows.iter().flat_map(|r| r.get(i).map(|r| r.bytes().map(|b| if b == b'#' { 255 } else { 0 }).collect::<Vec<_>>()).unwrap_or(vec![0; w])).collect();
                g[0][*c as usize & 127] = s.glyph(w, 9, &m, 1, w as f32 + 1.0);
            }
        }
        g[0][b' ' as usize].adv = 4.0;
        for (f, cap, weight, slant, ring) in [(1, 12.0, 0.80, 0.20, 1), (2, 22.0, 0.92, 0.22, 2), (3, 44.0, 1.05, 0.22, 3)] {
            let u: f32 = cap / 6.0;
            for c in 33u8..127 {
                let c = c as char;
                if c.is_ascii_lowercase() || letter::strokes(c).is_empty() || f == 3 && !c.is_ascii_digit() {
                    continue;
                }
                let segs = letter::segments(&c.to_string());
                let pad = weight * u + 1.0;
                let gw = letter::measure(&c.to_string());
                let (w, h) = (((gw + slant * 6.0) * u + pad * 2.0).ceil() as usize, (cap + pad * 2.0).ceil() as usize);
                let mut m = vec![0u8; w * h];
                for y in 0..h {
                    for x in 0..w {
                        let gy = (h as f32 - pad - y as f32 - 0.5) / u;
                        let gx = (x as f32 + 0.5 - pad) / u - gy * slant;
                        let mut d = f32::MAX;
                        for (a, b) in &segs {
                            let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
                            let t = (((gx - a[0]) * dx + (gy - a[1]) * dy) / (dx * dx + dy * dy).max(1e-9)).clamp(0.0, 1.0);
                            d = d.min(((a[0] + dx * t - gx).powi(2) + (a[1] + dy * t - gy).powi(2)).sqrt());
                        }
                        m[y * w + x] = if d < weight { 255 } else { 0 };
                    }
                }
                g[f][c as usize] = s.glyph(w, h, &m, ring, (gw + 1.7) * u);
            }
            g[f][b' ' as usize].adv = 3.2 * u;
        }
        let t = Tex::new(TW, TH, 0, false, false);
        t.put(0, 0, 0, TW, TH, &s.px);
        (Type { g }, t)
    }

    fn glyph(&self, f: Face, c: char) -> Glyph {
        let c = match c {
            '\u{2019}' | '\u{2018}' => '\'',
            '\u{201c}' | '\u{201d}' => '"',
            '\u{2026}' => '.',
            '\u{2013}' | '\u{2014}' => '-',
            c => c,
        };
        let c = if f == Small { c } else { c.to_ascii_uppercase() };
        self.g[f as usize].get(c as usize).copied().unwrap_or_default()
    }
    pub fn width(&self, f: Face, s: &str) -> f32 {
        s.chars().map(|c| self.glyph(f, c).adv).sum::<f32>()
    }
    /// Breaks text into lines no wider than `w`.
    pub fn wrap(&self, f: Face, s: &str, w: f32) -> Vec<String> {
        let mut out = vec![String::new()];
        for word in s.split(' ') {
            let l = out.last_mut().unwrap();
            let t = if l.is_empty() { word.to_string() } else { format!("{l} {word}") };
            if self.width(f, &t) > w && !l.is_empty() {
                out.push(word.into());
            } else {
                *l = t;
            }
        }
        out
    }
}

/// Collects a page of flat shapes and text.
pub struct Ui<'a> {
    pub ty: &'a Type,
    pub q: Vec<UiQuad>,
}
#[derive(Clone, Copy)]
pub struct Ink {
    pub top: Rgb,
    pub bot: Rgb,
    pub line: Option<Rgb>,
    pub a: f32,
}
pub const fn ink(c: Rgb) -> Ink {
    Ink { top: c, bot: c, line: Some([0.03, 0.03, 0.07]), a: 1.0 }
}
pub const fn duo(top: Rgb, bot: Rgb) -> Ink {
    Ink { top, bot, line: Some([0.03, 0.03, 0.07]), a: 1.0 }
}
impl Ink {
    pub fn alpha(self, a: f32) -> Ink {
        Ink { a, ..self }
    }
    pub fn bare(self) -> Ink {
        Ink { line: None, ..self }
    }
    pub fn edge(self, c: Rgb) -> Ink {
        Ink { line: Some(c), ..self }
    }
}
pub const WHITE: Ink = ink([0.97, 0.96, 0.92]);
pub const GOLD: Ink = duo([1.0, 0.93, 0.55], [1.0, 0.62, 0.16]);
pub const DIM: Ink = ink([0.60, 0.64, 0.78]);

impl<'a> Ui<'a> {
    pub fn new(ty: &'a Type) -> Ui<'a> {
        Ui { ty, q: vec![] }
    }
    pub fn rect(&mut self, x: f32, y: f32, w: f32, h: f32, c: Rgb, a: f32) {
        self.grad(x, y, w, h, c, c, a, 0.0);
    }
    #[allow(clippy::too_many_arguments)]
    pub fn grad(&mut self, x: f32, y: f32, w: f32, h: f32, top: Rgb, bot: Rgb, a: f32, slant: f32) {
        self.q.push(UiQuad { at: [x, y, w, h], uv: [0.0, 0.0, -1.0, 0.0], top: [top[0], top[1], top[2], a], bot, slant });
    }
    pub fn text(&mut self, f: Face, x: f32, y: f32, s: &str, al: Al, k: Ink) -> f32 {
        self.scaled(f, x, y, s, al, k, 1.0)
    }
    /// Text whose capitals stand on `y`. Returns the width.
    #[allow(clippy::too_many_arguments)]
    pub fn scaled(&mut self, f: Face, x: f32, y: f32, s: &str, al: Al, k: Ink, z: f32) -> f32 {
        let w = self.ty.width(f, s) * z;
        let x0 = match al {
            Al::L => x,
            Al::C => x - w / 2.0,
            Al::R => x - w,
        };
        let x0 = if z == 1.0 { x0.round() } else { x0 };
        let up = match f {
            Small => 7.0,
            _ => 0.0,
        };
        for pass in 0..2 {
            let mut cx = x0;
            for c in s.chars() {
                let g = self.ty.glyph(f, c);
                if g.uv[2] > 0.0 {
                    // Stroke faces carry their pen's padding above and below.
                    let base = if f == Small { up } else { g.uv[3] - 1.0 - (g.uv[3] - 1.0 - cap(f)) / 2.0 };
                    if pass == 0 {
                        if let Some(l) = k.line {
                            self.q.push(UiQuad { at: [cx - g.pad * z, y - (base + g.pad) * z, g.out[2] * z, g.out[3] * z], uv: g.out, top: [l[0], l[1], l[2], k.a], bot: l, slant: 0.0 });
                        }
                    } else {
                        self.q.push(UiQuad { at: [cx, y - base * z, g.uv[2] * z, g.uv[3] * z], uv: g.uv, top: [k.top[0], k.top[1], k.top[2], k.a], bot: k.bot, slant: 0.0 });
                    }
                }
                cx += g.adv * z;
            }
        }
        w
    }
    /// A dark slanted panel with a lit edge.
    pub fn panel(&mut self, x: f32, y: f32, w: f32, h: f32, edge: Rgb) {
        self.grad(x - 1.0, y - 1.0, w + 2.0, h + 2.0, edge, [edge[0] * 0.4, edge[1] * 0.4, edge[2] * 0.4], 1.0, 0.0);
        self.grad(x, y, w, h, [0.075, 0.08, 0.17], [0.035, 0.035, 0.09], 0.95, 0.0);
    }
}
fn cap(f: Face) -> f32 {
    match f {
        Small => 7.0,
        Head => 12.0,
        Big => 22.0,
        Huge => 44.0,
    }
}
