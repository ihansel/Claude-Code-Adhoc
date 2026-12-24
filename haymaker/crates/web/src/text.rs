//! The page: slanted plates, brushwork and lettering, all drawn as formulas so
//! edges stay sharp on any screen. Two typefaces of the house: one for reading,
//! one for shouting. Both are pen strokes turned into distance maps.

use crate::gl::{Fmt, Tex};
use crate::render::{Fin, UiQuad};
use crate::studio::Pic;
use haymaker_forge::letter;

pub type Rgb = [f32; 3];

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

/// The reading face, on a grid where capitals are 7 tall: `x,y` pairs, strokes
/// split by a bar. A pair after a bracket is where a curve would turn if it
/// were a corner.
const READ: &str = "\
a 4,5 4,0|4,2.5 (4,5 2,5 (0,5 0,2.5 (0,0 2,0 (4,0 4,2.5
b 0,7.4 0,0|0,2.5 (0,5 2,5 (4,5 4,2.5 (4,0 2,0 (0,0 0,2.5
c 3.7,4.1 (3.2,5 2,5 (0,5 0,2.5 (0,0 2,0 (3.2,0 3.7,0.9
d 4,7.4 4,0|4,2.5 (4,5 2,5 (0,5 0,2.5 (0,0 2,0 (4,0 4,2.5
e 0.1,2.5 4,2.5 (4,5 2,5 (0,5 0,2.5 (0,0 2.1,0 (3.2,0 3.8,0.8
f 3,7.3 (1.3,7.7 1.3,5.6 1.3,0|0,4.8 2.8,4.8
g 4,5 4,-0.4 (4,-2.1 2,-2.1 (0.9,-2.1 0.3,-1.5|4,2.5 (4,5 2,5 (0,5 0,2.5 (0,0 2,0 (4,0 4,2.5
h 0,7.4 0,0|0,3 (0,5 2,5 (3.9,5 3.9,3 3.9,0
i 0,5 0,0|0,7.1 0,7.1
j 1.2,5 1.2,-0.6 (1.2,-2.1 0,-2.1|1.2,7.1 1.2,7.1
k 0,7.4 0,0|3.6,5 0,1.9|1.3,3 3.8,0
l 0,7.4 0,1.2 (0,0 1.1,0
m 0,5 0,0|0,3.2 (0,5 1.7,5 (3.2,5 3.2,3.2 3.2,0|3.2,3.2 (3.2,5 4.8,5 (6.4,5 6.4,3.2 6.4,0
n 0,5 0,0|0,3 (0,5 2,5 (3.9,5 3.9,3 3.9,0
o 2.1,5 (4.2,5 4.2,2.5 (4.2,0 2.1,0 (0,0 0,2.5 (0,5 2.1,5
p 0,5 0,-2.2|0,2.5 (0,5 2,5 (4,5 4,2.5 (4,0 2,0 (0,0 0,2.5
q 4,5 4,-2.2|4,2.5 (4,5 2,5 (0,5 0,2.5 (0,0 2,0 (4,0 4,2.5
r 0,5 0,0|0,2.9 (0.1,4.9 2.4,4.8
s 3.4,4.3 (2.8,5 1.8,5 (0.2,5 0.2,3.8 (0.2,2.8 1.8,2.5 (3.6,2.2 3.6,1.2 (3.6,0 1.8,0 (0.5,0 0,0.8
t 1.2,6.6 1.2,1.5 (1.2,0 2.9,0.1|0,4.8 2.8,4.8
u 0,5 0,2 (0,0 1.9,0 (3.9,0 3.9,2|3.9,5 3.9,0
v 0,5 2,0 4,5
w 0,5 1.5,0 3,4.4 4.5,0 6,5
x 0,5 3.8,0|3.8,5 0,0
y 0,5 2.05,0|4.1,5 2.05,0 (1.3,-2.2 0,-2.1
z 0.1,5 3.7,5 0,0 3.9,0
A 0,0 2.6,7 5.2,0|0.9,2.3 4.3,2.3
B 0,0 0,7 2.4,7 (4.3,7 4.3,5.3 (4.3,3.7 2.4,3.7 0,3.7|2.4,3.7 (4.7,3.7 4.7,1.85 (4.7,0 2.4,0 0,0
C 4.8,5.7 (4.1,7 2.7,7 (0,7 0,3.5 (0,0 2.7,0 (4.1,0 4.8,1.3
D 0,0 0,7 2.2,7 (5,7 5,3.5 (5,0 2.2,0 0,0
E 4.1,7 0,7 0,0 4.2,0|0,3.6 3.6,3.6
F 4.1,7 0,7 0,0|0,3.5 3.5,3.5
G 4.8,5.8 (4.1,7 2.7,7 (0,7 0,3.5 (0,0 2.7,0 (5,0 5,2.4 5,3.2 2.9,3.2
H 0,0 0,7|4.7,0 4.7,7|0,3.6 4.7,3.6
I 0,0 0,7
J 3,7 3,2 (3,0 1.4,0 (0.2,0 0,1.2
K 0,0 0,7|4.4,7 0,2.7|1.6,4.3 4.7,0
L 0,7 0,0 3.9,0
M 0,0 0,7 2.9,2.2 5.8,7 5.8,0
N 0,0 0,7 4.8,0 4.8,7
O 2.7,7 (5.4,7 5.4,3.5 (5.4,0 2.7,0 (0,0 0,3.5 (0,7 2.7,7
P 0,0 0,7 2.4,7 (4.6,7 4.6,5 (4.6,3 2.4,3 0,3
Q 2.7,7 (5.4,7 5.4,3.5 (5.4,0 2.7,0 (0,0 0,3.5 (0,7 2.7,7|3.2,1.8 5.5,-0.5
R 0,0 0,7 2.4,7 (4.6,7 4.6,5 (4.6,3 2.4,3 0,3|2.3,3 4.7,0
S 4.2,5.9 (3.5,7 2.3,7 (0.2,7 0.2,5.3 (0.2,3.9 2.3,3.6 (4.5,3.3 4.5,1.8 (4.5,0 2.3,0 (0.8,0 0,1.2
T 0,7 5,7|2.5,7 2.5,0
U 0,7 0,2.4 (0,0 2.4,0 (4.8,0 4.8,2.4 4.8,7
V 0,7 2.6,0 5.2,7
W 0,7 1.8,0 3.7,6 5.6,0 7.4,7
X 0,0 4.8,7|0,7 4.8,0
Y 0,7 2.5,3.3 5,7|2.5,3.3 2.5,0
Z 0.2,7 4.6,7 0,0 4.8,0
0 2.1,7 (4.3,7 4.3,3.5 (4.3,0 2.1,0 (0,0 0,3.5 (0,7 2.1,7
1 0.7,5.6 2.4,7 2.4,0|1,0 3.8,0
2 0.2,5.4 (0.3,7 2.2,7 (4.2,7 4.2,5.2 (4.2,3.7 0,0 4.3,0
3 0.2,6 (0.8,7 2.1,7 (4,7 4,5.4 (4,3.8 2,3.8|2,3.8 (4.3,3.8 4.3,1.9 (4.3,0 2.1,0 (0.5,0 0,1.1
4 3.2,0 3.2,7 0,2 4.5,2
5 3.9,7 0.6,7 0.4,3.7 (1,4.4 2.1,4.4 (4.3,4.4 4.3,2.2 (4.3,0 2.1,0 (0.6,0 0,1
6 3.7,6.3 (3.1,7 2.3,7 (0,7 0,3 0,2.2 (0,0 2.1,0 (4.3,0 4.3,2.15 (4.3,4.3 2.2,4.3 (0.6,4.3 0,2.6
7 0,7 4.2,7 1.4,0
8 2.1,7 (3.9,7 3.9,5.4 (3.9,3.8 2.1,3.8 (0.3,3.8 0.3,5.4 (0.3,7 2.1,7|2.1,3.8 (4.3,3.8 4.3,1.9 (4.3,0 2.1,0 (0,0 0,1.9 (0,3.8 2.1,3.8
9 0.6,0.7 (1.2,0 2,0 (4.3,0 4.3,4 4.3,4.8 (4.3,7 2.2,7 (0,7 0,4.85 (0,2.7 2.1,2.7 (3.7,2.7 4.3,4.4
. 0,0 0,0
, 0.5,0.1 0,-1.4
: 0,0.2 0,0.2|0,4.2 0,4.2
; 0.5,0.1 0,-1.4|0.5,4.2 0.5,4.2
! 0,7 0,2.3|0,0 0,0
? 0,5.7 (0.3,7 1.9,7 (3.7,7 3.7,5.3 (3.7,4 1.9,3.4 1.9,2.3|1.9,0 1.9,0
' 0,7.2 0,5.4
\" 0,7.2 0,5.4|1.7,7.2 1.7,5.4
- 0,2.7 2.3,2.7
+ 0,3 4,3|2,5 2,1
/ 0,-0.6 3.2,7.4
( 1.6,7.8 (0,6 0,3.2 (0,0.2 1.6,-1.5
) 0,7.8 (1.6,6 1.6,3.2 (1.6,0.2 0,-1.5
& 5,0 1.1,4.6 (0.4,5.5 0.6,6 (0.9,7 2,7 (3.3,7 3.3,5.6 (3.3,4.6 1.6,3.8 (0,3 0,1.7 (0,0 1.9,0 (4,0 4.7,2.8
% 0,0 5,7|1,7 (2,7 2,5.8 (2,4.6 1,4.6 (0,4.6 0,5.8 (0,7 1,7|4,2.4 (5,2.4 5,1.2 (5,0 4,0 (3,0 3,1.2 (3,2.4 4,2.4
= 0,4 3.8,4|0,2 3.8,2
> 0,5.4 3.6,3 0,0.6
< 3.6,5.4 0,3 3.6,0.6
# 0,2.2 4.6,2.2|0.4,4.8 5,4.8|1.2,0 2,7|3.2,0 4,7
* 1.6,7 1.6,4|0.2,6.3 3,4.7|3,6.3 0.2,4.7";

type Seg = ([f32; 2], [f32; 2]);

fn path(s: &str) -> Vec<Seg> {
    let mut out = vec![];
    for line in s.split('|') {
        let mut at: Option<[f32; 2]> = None;
        let mut turn: Option<[f32; 2]> = None;
        for t in line.split(' ').filter(|t| !t.is_empty()) {
            let (bend, t) = (t.starts_with('('), t.trim_start_matches('('));
            let Some((x, y)) = t.split_once(',').and_then(|(x, y)| Some((x.parse().ok()?, y.parse().ok()?))) else { continue };
            let p = [x, y];
            if bend {
                turn = Some(p);
                continue;
            }
            if let Some(a) = at {
                match turn.take() {
                    Some(c) => {
                        let mut q = a;
                        for i in 1..=7 {
                            let k = i as f32 / 7.0;
                            let f = |i: usize| (1.0 - k) * (1.0 - k) * a[i] + 2.0 * k * (1.0 - k) * c[i] + k * k * p[i];
                            let n = [f(0), f(1)];
                            out.push((q, n));
                            q = n;
                        }
                    }
                    None => out.push((a, p)),
                }
            }
            at = Some(p);
        }
    }
    out
}

#[derive(Clone, Copy, Default)]
struct Glyph {
    /// Where it lies in the sheet, texels.
    uv: [f32; 4],
    /// Its box around the pen, in capitals: left, top, width, height.
    at: [f32; 4],
    adv: f32,
}

pub struct Type {
    g: [Vec<Glyph>; 2],
}
const SHEET: usize = 1024;
/// How far the map reaches past an edge, in capitals.
const REACH: f32 = 0.30;

struct Sheet {
    px: Vec<u8>,
    x: usize,
    y: usize,
    tall: usize,
}
impl Sheet {
    /// `cap` texels to a capital; `unit` grid units to a capital.
    fn glyph(&mut self, segs: &[Seg], cap: f32, unit: f32, weight: f32, slant: f32, square: bool) -> Glyph {
        let pen = square.then(|| letter::Pen::new(segs, weight));
        let u = cap / unit;
        let pad = weight + REACH * unit;
        let (mut lo, mut hi) = ([f32::MAX; 2], [f32::MIN; 2]);
        for (a, b) in segs {
            for p in [a, b] {
                for i in 0..2 {
                    let v = if i == 0 { p[0] + p[1] * slant } else { p[1] };
                    lo[i] = lo[i].min(v);
                    hi[i] = hi[i].max(v);
                }
            }
        }
        let (lo, hi) = ([lo[0] - pad, lo[1] - pad], [hi[0] + pad, hi[1] + pad]);
        let (w, h) = (((hi[0] - lo[0]) * u).ceil() as usize, ((hi[1] - lo[1]) * u).ceil() as usize);
        if self.x + w + 1 > SHEET {
            self.x = 0;
            self.y += self.tall + 1;
            self.tall = 0;
        }
        for y in 0..h {
            for x in 0..w {
                let gy = hi[1] - (y as f32 + 0.5) / u;
                let gx = lo[0] + (x as f32 + 0.5) / u - gy * slant;
                let d = match &pen {
                    Some(p) => p.dist(gx, gy),
                    None => segs
                        .iter()
                        .map(|(a, b)| {
                            let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
                            let k = (((gx - a[0]) * dx + (gy - a[1]) * dy) / (dx * dx + dy * dy).max(1e-9)).clamp(0.0, 1.0);
                            ((a[0] + dx * k - gx).powi(2) + (a[1] + dy * k - gy).powi(2)).sqrt() - weight
                        })
                        .fold(f32::MAX, f32::min),
                };
                let i = (self.y + y) * SHEET + self.x + x;
                if i < self.px.len() {
                    self.px[i] = (128.0 - d / unit / REACH * 127.0).clamp(0.0, 255.0) as u8;
                }
            }
        }
        let r = [self.x as f32, self.y as f32, w as f32, h as f32];
        self.x += w + 1;
        self.tall = self.tall.max(h);
        Glyph { uv: r, at: [lo[0] / unit, hi[1] / unit, w as f32 / cap, h as f32 / cap], adv: 0.0 }
    }
}

impl Type {
    pub fn new() -> (Type, Tex) {
        let mut s = Sheet { px: vec![0; SHEET * SHEET], x: 0, y: 0, tall: 0 };
        let mut g = [vec![Glyph::default(); 128], vec![Glyph::default(); 128]];
        for l in READ.lines() {
            let (c, p) = l.split_at(1);
            let segs = path(p);
            let wide = segs.iter().flat_map(|q| [q.0[0], q.1[0]]).fold(0.0, f32::max);
            let mut q = s.glyph(&segs, 40.0, 7.0, 0.53, 0.0, false);
            q.at[0] += 0.10;
            q.adv = (wide + 2.05) / 7.0;
            g[0][c.as_bytes()[0] as usize & 127] = q;
        }
        g[0][b' ' as usize].adv = 0.42;
        for c in 33u8..127 {
            let c = c as char;
            if c.is_ascii_lowercase() || letter::strokes(c).is_empty() {
                continue;
            }
            let one = c.to_string();
            let mut q = s.glyph(&letter::segments(&one), 56.0, 6.0, 0.92, 0.22, true);
            q.at[0] += 0.12;
            q.adv = (letter::measure(&one) + 2.15) / 6.0;
            g[1][c as usize] = q;
        }
        g[1][b' ' as usize].adv = 0.50;
        let t = Tex::new(SHEET, SHEET, Fmt::Grey, true, false);
        t.put_grey(SHEET, SHEET, &s.px);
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
        self.g[(f != Small) as usize].get(c as usize).copied().unwrap_or_default()
    }
    pub fn width(&self, f: Face, s: &str) -> f32 {
        s.chars().map(|c| self.glyph(f, c).adv).sum::<f32>() * cap(f)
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
const EDGE: Rgb = [0.03, 0.03, 0.07];
pub const fn ink(c: Rgb) -> Ink {
    Ink { top: c, bot: c, line: Some(EDGE), a: 1.0 }
}
pub const fn duo(top: Rgb, bot: Rgb) -> Ink {
    Ink { top, bot, line: Some(EDGE), a: 1.0 }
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
pub const GOLD: Ink = ink([1.0, 0.77, 0.19]);
pub const DIM: Ink = ink([0.80, 0.76, 0.68]);
/// The three colours every page of the book shares.
pub const INK: Rgb = [0.045, 0.038, 0.060];
pub const PAPER: Rgb = [0.945, 0.905, 0.805];
pub const BLOOD: Rgb = [0.80, 0.09, 0.10];

impl<'a> Ui<'a> {
    pub fn new(ty: &'a Type) -> Ui<'a> {
        Ui { ty, q: vec![] }
    }
    pub fn rect(&mut self, x: f32, y: f32, w: f32, h: f32, c: Rgb, a: f32) {
        self.grad(x, y, w, h, c, c, a, 0.0);
    }
    #[allow(clippy::too_many_arguments)]
    pub fn grad(&mut self, x: f32, y: f32, w: f32, h: f32, top: Rgb, bot: Rgb, a: f32, slant: f32) {
        self.fill(Fin::Plain, x, y, w, h, [top[0], top[1], top[2], a], [bot[0], bot[1], bot[2], a], slant, 0.0);
    }
    /// Any of the shader's finishes. Colours carry their own opacity.
    #[allow(clippy::too_many_arguments)]
    pub fn fill(&mut self, fin: Fin, x: f32, y: f32, w: f32, h: f32, top: [f32; 4], bot: [f32; 4], slant: f32, p: f32) {
        self.q.push(UiQuad { at: [x, y, w, h], uv: [0.0; 4], top, bot, fin, slant, p, seed: (x * 0.137 + y * 0.311).fract().abs() });
    }
    /// A picture from the studio: tinted, faded, or washed with a colour.
    #[allow(clippy::too_many_arguments)]
    pub fn pic(&mut self, p: &Pic, x: f32, y: f32, w: f32, h: f32, tint: Rgb, a: f32, wash: [f32; 4]) {
        self.q.push(UiQuad { at: [x, y, w, h], uv: p.uv, top: [tint[0], tint[1], tint[2], a], bot: wash, fin: Fin::Pic, slant: 0.0, p: 0.0, seed: 0.0 });
    }
    /// The same, seen through a slanted frame. The film is `h * slant` wider
    /// than the frame, so that nothing in it leans.
    #[allow(clippy::too_many_arguments)]
    pub fn pic_in(&mut self, p: &Pic, x: f32, y: f32, w: f32, h: f32, slant: f32, tint: Rgb, a: f32, wash: [f32; 4]) {
        self.q.push(UiQuad { at: [x, y, w, h], uv: p.uv, top: [tint[0], tint[1], tint[2], a], bot: wash, fin: Fin::Pic, slant, p: 0.0, seed: 0.0 });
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
        let cap = cap(f) * z;
        // Pen width of the outline, in capitals.
        let ring = match f {
            Small => 0.155,
            Head => 0.155,
            Big => 0.125,
            Huge => 0.10,
        };
        for pass in 0..2 {
            if pass == 0 && k.line.is_none() {
                continue;
            }
            let mut cx = x0;
            for c in s.chars() {
                let g = self.ty.glyph(f, c);
                if g.uv[2] > 0.0 {
                    let (top, bot, p) = if pass == 0 {
                        let l = k.line.unwrap();
                        ([l[0], l[1], l[2], k.a], [l[0], l[1], l[2], k.a], ring)
                    } else {
                        ([k.top[0], k.top[1], k.top[2], k.a], [k.bot[0], k.bot[1], k.bot[2], k.a], 0.0)
                    };
                    // Colour runs from the top of a capital to its foot, so the
                    // quad is told where those fall.
                    let drop = if pass == 0 && f != Small { cap * 0.045 } else { 0.0 };
                    let at = [cx + g.at[0] * cap, y - g.at[1] * cap + drop, g.at[2] * cap, g.at[3] * cap];
                    self.q.push(UiQuad { at, uv: g.uv, top, bot, fin: Fin::Glyph, slant: 0.0, p: p / REACH, seed: 0.0 });
                }
                cx += g.adv * cap;
            }
        }
        w
    }
    /// A dark plate with a lit edge.
    pub fn panel(&mut self, x: f32, y: f32, w: f32, h: f32, edge: Rgb) {
        self.fill(Fin::Soft, x - 10.0, y - 6.0, w + 20.0, h + 20.0, [0.0, 0.0, 0.0, 0.6], [0.0, 0.0, 0.0, 0.6], 0.0, 0.0);
        self.grad(x - 1.2, y - 1.2, w + 2.4, h + 2.4, edge, [edge[0] * 0.35, edge[1] * 0.35, edge[2] * 0.35], 1.0, 0.0);
        self.grad(x, y, w, h, [0.075, 0.085, 0.18], [0.03, 0.03, 0.085], 0.97, 0.0);
        self.fill(Fin::Dots, x, y, w, h, [edge[0], edge[1], edge[2], 0.20], [edge[0], edge[1], edge[2], 0.0], 0.0, 5.0);
    }
}
pub fn cap(f: Face) -> f32 {
    match f {
        Small => 7.4,
        Head => 12.0,
        Big => 22.0,
        Huge => 44.0,
    }
}
