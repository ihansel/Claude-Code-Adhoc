//! The painted parts of a stage: ground underfoot, skylines behind.

use crate::color::*;
use crate::math::*;
use crate::sets::Piece;

/// Rows of ground, from the foot of the wall to the bottom of the screen.
pub const GROUND_H: usize = 152;
/// Width of a repeating backdrop.
pub const FLAT_W: usize = 1024;
pub const FLAT_H: usize = 220;

/// `albedo` carries wetness in alpha; `normal` carries gloss in blue.
pub struct Ground {
    pub w: usize,
    pub albedo: Vec<[u8; 4]>,
    pub normal: Vec<[u8; 4]>,
}

/// A backdrop strip: alpha 0 empty, 255 solid, 200 solid and lit from within.
pub struct Flat {
    pub px: Vec<[u8; 4]>,
}

struct Ink<'a> {
    g: &'a mut Ground,
    ramps: Vec<[Rgb; 6]>,
}
#[derive(Clone, Copy)]
struct Tex {
    ramp: usize,
    /// 0 line .. 5 glint
    i: i32,
    n: [f32; 2],
    wet: f32,
    gloss: f32,
}

impl Ink<'_> {
    fn put(&mut self, x: usize, y: usize, t: Tex) {
        let c = self.ramps[t.ramp][t.i.clamp(0, 5) as usize];
        let q = |v: f32| (clamp(v, 0.0, 1.0) * 255.0) as u8;
        let e = |v: f32| (clamp(v, -1.0, 1.0) * 127.0 + 128.0) as u8;
        let k = y * self.g.w + x;
        self.g.albedo[k] = [q(c[0]), q(c[1]), q(c[2]), q(t.wet)];
        self.g.normal[k] = [e(t.n[0]), e(t.n[1]), q(t.gloss), 255];
    }
}

/// A gentler ramp: ground is a stage, not a performer.
fn soft(c: Rgb) -> [Rgb; 6] {
    let mut r = ramp(c);
    for (i, q) in r.iter_mut().enumerate() {
        *q = lerp3(c, *q, [0.80, 0.50, 0.46, 0.0, 0.50, 0.7][i]);
    }
    r
}

/// Paints the ground. `wet` is the mood's wetness.
pub fn ground(p: &Piece, length: f32, wet: f32) -> Ground {
    let w = (length as usize).max(64);
    let h = GROUND_H;
    let mut g = Ground { w, albedo: vec![[0; 4]; w * h], normal: vec![[128, 128, 0, 255]; w * h] };
    let seed = p.num("seed", 1.0) as u32;
    let base = hex(p.str("color", "#50546a"));
    let kerb = shift(base, 1.22, [0.01, 0.01], 0.4, 0.8);
    let paint = hex(p.str("paint", "#d8b04a"));
    let moss = hex(p.str("moss", "#4b6a48"));
    let iron = hex("#4a4e5e");
    let mut k = Ink { g: &mut g, ramps: [base, kerb, paint, moss, iron, shift(base, 0.82, [0.0, -0.02], 0.4, 1.0)].iter().map(|c| soft(*c)).collect() };
    let kit = p.kit.as_str();
    let walk = if kit == "asphalt" { 27 } else { 0 };
    for y in 0..h {
        for x in 0..w {
            let (fx, fy) = (x as f32, y as f32);
            // Floor space: a pixel down is about five along.
            let v = fy * 4.8;
            let pud = fbm2(fx * 0.0085, v * 0.011, 4, seed + 5);
            let grit = hash2(x as i32, y as i32, seed);
            let broad = fbm2(fx * 0.02, v * 0.03, 3, seed + 9);
            let mut t = Tex { ramp: 0, i: 3, n: [0.0, 0.0], wet: wet * 0.42, gloss: 0.35 };
            match kit {
                "deck" => {
                    let row = y / 8;
                    let fr = y % 8;
                    let off = hash2(row as i32, 1, seed) * 180.0;
                    let col = ((fx + off) / 168.0).floor();
                    let cx = fx + off - col * 168.0;
                    let r = hash2(col as i32, row as i32, seed + 2);
                    let grain = noise2(fx * 0.05 + r * 50.0, fy * 1.3, seed);
                    t.i = 2 + (r > 0.35) as i32 + (grain > 0.72) as i32 - (grain < 0.22) as i32;
                    t.n = [0.0, (grain - 0.5) * 0.35];
                    if fr == 7 {
                        t.i = 0;
                    } else if fr == 0 {
                        t.i += 1;
                    }
                    if cx < 1.0 {
                        t.i = 0;
                    } else if (3.0..5.0).contains(&cx) && (fr == 2 || fr == 5) {
                        t = Tex { ramp: 4, i: 4, ..t };
                    }
                    // Tread plate over the couplings, chevrons on the edge.
                    let plate = (fx + 90.0) % 640.0;
                    if plate < 86.0 {
                        let (a, b) = ((x + y * 2) % 10, (x + 200 - y * 2) % 10);
                        t = Tex { ramp: 4, i: if a == 0 && (y / 3) % 2 == 0 || b == 0 && (y / 3) % 2 == 1 { 4 } else { 2 }, n: [0.0, 0.05], wet: wet * 0.5, gloss: 0.7 };
                        if plate < 2.0 || plate > 84.0 {
                            t.i = 0;
                        }
                    }
                    if (138..148).contains(&y) {
                        let s = (x + (148 - y)) / 14 % 2 == 0;
                        t = Tex { ramp: if s { 2 } else { 4 }, i: if s { 3 - (grit > 0.86) as i32 } else { 1 }, n: [0.0, 0.1], wet: wet * 0.4, gloss: 0.4 };
                    } else if y >= 148 {
                        t = Tex { ramp: 4, i: if y == 148 { 4 } else { 1 }, n: [0.0, 0.0], wet: 0.0, gloss: 0.3 };
                    }
                }
                "flags" => {
                    let edges = [0usize, 9, 21, 35, 52, 71, 93, 118, 146, 180];
                    let row = edges.iter().rposition(|e| y >= *e).unwrap_or(0);
                    let fr = y - edges[row];
                    let rh = edges[row + 1] - edges[row];
                    let sw = 54.0 + 26.0 * hash2(row as i32, 3, seed) + row as f32 * 5.0;
                    let off = hash2(row as i32, 7, seed) * 90.0;
                    let col = ((fx + off) / sw).floor();
                    let cx = fx + off - col * sw;
                    let r = hash2(col as i32, row as i32, seed + 4);
                    let m = fbm2(fx * 0.05, v * 0.05, 3, seed + 21);
                    let tone = r * 1.6 + broad * 1.6 - 0.9;
                    t.i = 2 + (tone > 0.35) as i32 + (tone > 1.15) as i32 - (grit > 0.965) as i32;
                    t.n = [(hash2(col as i32, row as i32, 8) - 0.5) * 0.2, (r - 0.5) * 0.25 + (m - 0.5) * 0.4];
                    if fr == 0 || cx < 1.2 {
                        t.i = 0;
                        t.wet = wet * 0.7;
                    } else if fr == 1 {
                        t.i += 1;
                    } else if fr == rh - 1 {
                        t.i -= 1;
                    }
                    if m > 0.60 && (fr < 3 || cx < 6.0 || m > 0.72) {
                        t = Tex { ramp: 3, i: 2 + (grit > 0.6) as i32, n: [0.0, (grit - 0.5) * 0.5], wet: wet * 0.2, gloss: 0.1 };
                    }
                }
                _ => {
                    if y < walk {
                        // Pavement slabs and the kerb stone.
                        let sw = 46.0;
                        let row = if y < 13 { 0 } else { 1 };
                        let cx = (fx + row as f32 * 23.0) % sw;
                        let r = hash2(((fx + row as f32 * 23.0) / sw) as i32, row, seed + 4);
                        t = Tex { ramp: 1, i: 2 + (r * 0.9 + broad > 0.72) as i32, n: [0.0, (r - 0.5) * 0.2], wet: wet * 0.36, gloss: 0.3 };
                        if cx < 1.0 || y == 12 {
                            t.i = 1;
                        }
                        if grit > 0.975 {
                            t.i -= 1;
                        }
                        if y == walk - 6 {
                            t.i = 4;
                            t.n = [0.0, 0.5];
                        } else if y > walk - 6 {
                            t.i = 1 + ((x / 64) % 2 == 0) as i32;
                            t.n = [0.0, -0.4];
                            if x % 64 == 0 {
                                t.i = 0;
                            }
                        }
                    } else {
                        let a = noise2(fx * 0.7, fy * 1.1, seed + 3);
                        let crack = (fbm2(fx * 0.018, v * 0.022, 3, seed + 31) - 0.5).abs();
                        t.i = 2 + (broad > 0.52) as i32 - (grit > 0.93) as i32 + (grit < 0.035) as i32;
                        t.n = [(a - 0.5) * 0.45, (grit - 0.5) * 0.5];
                        if crack < 0.0042 {
                            t.i = 0;
                        }
                        // Old road repairs.
                        let cell = (fx / 410.0).floor();
                        let rx = hash2(cell as i32, 5, seed) * 250.0 + 20.0;
                        let cx = fx - cell * 410.0 - rx;
                        if hash2(cell as i32, 6, seed) > 0.35 && (0.0..120.0).contains(&cx) && (58..104).contains(&y) {
                            t.ramp = 5;
                            if cx < 1.0 || cx >= 119.0 || y == 58 || y == 103 {
                                t.i = 1;
                            }
                        }
                        // What is left of the markings.
                        let worn = noise2(fx * 0.3, fy * 0.5, seed + 12) > 0.30;
                        if (90..95).contains(&y) && (fx % 150.0) < 78.0 && worn && grit < 0.9 {
                            t = Tex { ramp: 2, i: 3 - (broad < 0.5) as i32, n: [0.0, 0.05], wet: wet * 0.4, gloss: 0.4 };
                        }
                        let zx = fx % 1460.0;
                        if (900.0..1080.0).contains(&zx) && ((zx - 900.0 + fy * 0.0) % 36.0) < 20.0 && y > walk + 6 && worn && grit < 0.9 {
                            t = Tex { ramp: 1, i: 4 - (broad < 0.5) as i32, n: [0.0, 0.05], wet: wet * 0.4, gloss: 0.4 };
                        }
                        if y == walk {
                            t.i = 0;
                        } else if y < walk + 4 {
                            t.i = 1;
                            t.wet = wet;
                        }
                        // Manhole covers.
                        let mc = (fx / 730.0).floor();
                        let mx = mc * 730.0 + 160.0 + hash2(mc as i32, 9, seed) * 300.0;
                        let my = 66.0 + hash2(mc as i32, 10, seed) * 40.0;
                        let d = (((fx - mx) / 25.0).powi(2) + ((fy - my) / 6.6).powi(2)).sqrt();
                        if d < 1.0 {
                            let ring = d > 0.86 || (0.60..0.68).contains(&d);
                            t = Tex { ramp: 4, i: if ring { 1 } else if (x / 3 + y) % 2 == 0 { 3 } else { 2 }, n: [0.0, 0.1], wet: wet * 0.5, gloss: 0.8 };
                        } else if d < 1.12 {
                            t.i = 0;
                        }
                        // Gutter grate.
                        let gx = (fx + 200.0) % 620.0;
                        if gx < 42.0 && (walk + 1..walk + 8).contains(&y) {
                            t = Tex { ramp: 4, i: if x % 5 < 2 { 0 } else { 3 }, n: [0.0, 0.1], wet: wet * 0.3, gloss: 0.7 };
                        }
                    }
                }
            }
            if kit == "water" {
                let q = noise2(fx * 0.03, fy * 0.8, seed);
                k.put(x, y, Tex { ramp: 0, i: 2 + (q > 0.70) as i32 - (q < 0.3) as i32, n: [0.0, 0.0], wet: 1.0, gloss: 1.0 });
                continue;
            }
            // Standing water: flat, dark, and a perfect mirror.
            let deep = (pud + if y > 8 { 0.0 } else { -0.2 }) * mix(0.72, 1.12, wet) + hash2(x as i32 / 2, y as i32, 77) * 0.006;
            let dry = kit == "deck" || (kit == "asphalt" && y < walk);
            if deep > 0.585 && !dry && wet > 0.3 {
                t.i -= 1;
                t.wet = 1.0;
                t.gloss = 1.0;
                t.n = [0.0, 0.0];
            } else if deep > 0.565 && !dry && wet > 0.3 {
                t.i += 1;
                t.wet = wet * 0.75;
            }
            k.put(x, y, t);
        }
    }
    g
}

struct Canvas {
    px: Vec<[u8; 4]>,
}
impl Canvas {
    fn set(&mut self, x: i32, y: i32, c: Rgb, lit: bool) {
        if y < 0 || y >= FLAT_H as i32 {
            return;
        }
        let x = x.rem_euclid(FLAT_W as i32) as usize;
        let q = |v: f32| (clamp(v, 0.0, 1.0) * 255.0) as u8;
        self.px[y as usize * FLAT_W + x] = [q(c[0]), q(c[1]), q(c[2]), if lit { 200 } else { 255 }];
    }
    fn rect(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, c: Rgb) {
        for y in y0..y1 {
            for x in x0..x1 {
                self.set(x, y, c, false);
            }
        }
    }
    fn line(&mut self, a: (i32, i32), b: (i32, i32), c: Rgb) {
        let n = (b.0 - a.0).abs().max((b.1 - a.1).abs()).max(1);
        for i in 0..=n {
            self.set(a.0 + (b.0 - a.0) * i / n, a.1 + (b.1 - a.1) * i / n, c, false);
        }
    }
}

/// Paints a repeating skyline. The bottom row sits on the horizon.
pub fn flat(p: &Piece) -> Flat {
    let mut c = Canvas { px: vec![[0; 4]; FLAT_W * FLAT_H] };
    let mut r = Rng::new(p.num("seed", 1.0) as u32);
    let base = hex(p.str("color", "#26305c"));
    let light = hex(p.str("light", "#ffcf7a"));
    let tall = p.num("height", 120.0);
    let h = FLAT_H as i32;
    let tone = |k: f32| shift(base, k, [0.0, -0.01], 0.4, 1.0);
    match p.kit.as_str() {
        "skyline" | "rooftops" => {
            let near = p.kit == "rooftops";
            for layer in 0..if near { 2 } else { 3 } {
                let k = if near { 1.35 - 0.35 * layer as f32 } else { 1.5 - 0.27 * layer as f32 };
                let body = tone(k);
                let edge = tone(k * 1.22);
                let dark = tone(k * 0.82);
                let mut x = -20;
                while x < FLAT_W as i32 - 10 {
                    let w = r.range(26.0, if near { 96.0 } else { 62.0 }) as i32;
                    let mut t = r.range(0.35, 1.0) * tall * (1.0 - 0.24 * layer as f32);
                    if near {
                        t *= 0.62;
                    }
                    let y0 = h - t as i32;
                    c.rect(x, y0, x + w, h, body);
                    c.rect(x, y0, x + w, y0 + 1, edge);
                    c.rect(x + w - 1, y0, x + w, h, edge);
                    c.rect(x, y0, x + 1, h, dark);
                    // Crowns.
                    match r.int(6) {
                        0 => {
                            let s = w / 4;
                            c.rect(x + s, y0 - 12, x + w - s, y0, body);
                            c.rect(x + s, y0 - 12, x + w - s, y0 - 11, edge);
                            c.rect(x + w / 2, y0 - 30, x + w / 2 + 1, y0 - 12, body);
                            c.set(x + w / 2, y0 - 31, hex("#ff5a4a"), true);
                        }
                        1 => {
                            // Water tower.
                            let m = x + w / 3;
                            c.rect(m, y0 - 17, m + 13, y0 - 6, dark);
                            for i in 0..5 {
                                c.rect(m + 1 + i, y0 - 18 - i / 2, m + 12 - i, y0 - 17, dark);
                            }
                            for l in [1, 6, 11] {
                                c.rect(m + l, y0 - 6, m + l + 1, y0, dark);
                            }
                        }
                        2 => {
                            for i in 0..3 {
                                let m = x + 4 + i * 9;
                                c.rect(m, y0 - 5, m + 6, y0, dark);
                            }
                        }
                        3 if near => {
                            // A chimney, still working nights.
                            c.rect(x + w / 2, y0 - 26, x + w / 2 + 8, y0, dark);
                            c.rect(x + w / 2 - 1, y0 - 28, x + w / 2 + 9, y0 - 25, edge);
                        }
                        4 if near => {
                            // Rooftop sign.
                            let m = x + 6;
                            c.rect(m, y0 - 24, m + 40, y0 - 8, dark);
                            let neon = [hex("#ff5a78"), hex("#5fe0d0"), light][r.int(3) as usize];
                            let s = ["EAT", "BAIT", "TAXI", "INN"][r.int(4) as usize];
                            for (a, b) in crate::letter::segments(s) {
                                let f = |q: [f32; 2]| (m + 6 + (q[0] * 1.4) as i32, y0 - 11 - (q[1] * 1.6) as i32);
                                let (a, b) = (f(a), f(b));
                                let n = (b.0 - a.0).abs().max((b.1 - a.1).abs()).max(1);
                                for i in 0..=n {
                                    c.set(a.0 + (b.0 - a.0) * i / n, a.1 + (b.1 - a.1) * i / n, neon, true);
                                }
                            }
                            for l in [4, 34] {
                                c.rect(m + l, y0 - 8, m + l + 1, y0, dark);
                            }
                        }
                        _ => {}
                    }
                    // Windows.
                    let (sx, sy) = if near { (8, 11) } else { (4 + r.int(2) as i32, 6) };
                    let on = r.range(0.10, 0.42);
                    let cool = r.chance(0.25);
                    let mut wy = y0 + 5;
                    while wy < h - 3 {
                        let mut wx = x + 3;
                        while wx < x + w - 3 {
                            let lit = r.chance(on);
                            let q = if lit { lerp3(light, if cool { hex("#9fd8ff") } else { hex("#ffffff") }, r.range(0.0, 0.35)) } else { dark };
                            let q = if lit { lerp3(body, q, if near { 0.9 } else { 0.42 + 0.2 * layer as f32 }) } else { q };
                            for i in 0..if near { 4 } else { 2 } {
                                for j in 0..if near { 5 } else { 3 } {
                                    c.set(wx + i, wy + j, q, lit);
                                }
                            }
                            wx += sx;
                        }
                        wy += sy;
                    }
                    x += w + r.int(if near { 26 } else { 9 }) as i32 - if near { 4 } else { 6 };
                }
            }
        }
        "harbor" => {
            let body = tone(1.0);
            let edge = tone(1.35);
            let red = hex("#ff5a4a");
            // Sheds along the quay.
            let mut x = 0;
            while x < FLAT_W as i32 {
                let w = 60 + r.int(70) as i32;
                let t = 26 + r.int(22) as i32;
                c.rect(x, h - t, x + w, h, body);
                for i in 0..w {
                    let ph = (i % 20) as i32;
                    c.rect(x + i, h - t - ph / 3, x + i + 1, h - t, body);
                    c.set(x + i, h - t - ph / 3, edge, false);
                }
                for i in 0..w / 14 {
                    if r.chance(0.5) {
                        for a in 0..6 {
                            for b in 0..4 {
                                c.set(x + 5 + i * 14 + a, h - t + 9 + b, light, true);
                            }
                        }
                    }
                }
                x += w + r.int(40) as i32;
            }
            // Cranes.
            for i in 0..4 {
                let x = 110 + i * 250 + r.int(60) as i32;
                let t = (tall * r.range(0.75, 1.0)) as i32;
                let top = h - t;
                for leg in [0, 16] {
                    c.rect(x + leg, top, x + leg + 2, h, body);
                }
                let mut y = top;
                while y < h {
                    c.line((x, y), (x + 17, y + 16), body);
                    c.line((x + 17, y), (x, y + 16), body);
                    y += 16;
                }
                let jib = if i % 2 == 0 { 96 } else { -96 };
                c.line((x + 8, top - 16), (x + 8 + jib, top + 3), edge);
                c.line((x + 8, top + 2), (x + 8 + jib, top + 3), body);
                c.line((x + 8, top + 3), (x + 8 + jib, top + 4), body);
                c.line((x + 8, top - 16), (x + 8 - jib / 3, top + 2), body);
                c.rect(x + 8 - jib / 3 - 6, top, x + 8 - jib / 3 + 6, top + 9, body);
                c.rect(x + 2, top - 2, x + 15, top + 9, body);
                for k in 0..4 {
                    c.set(x + 8 + k, top + 2, light, true);
                    c.set(x + 8 + k, top + 3, light, true);
                }
                c.set(x + 8, top - 18, red, true);
                c.set(x + 8, top - 17, red, true);
                c.set(x + 8 + jib, top + 2, red, true);
                c.rect(x + 8 + jib * 3 / 4, top + 4, x + 9 + jib * 3 / 4, top + 46, body);
                c.rect(x + 1 + jib * 3 / 4, top + 46, x + 17 + jib * 3 / 4, top + 56, body);
            }
            // Masts.
            for _ in 0..14 {
                let x = r.int(FLAT_W as u32) as i32;
                let t = 50 + r.int(34) as i32;
                c.rect(x, h - t, x + 1, h, edge);
                c.line((x, h - t + 4), (x - 22, h - 18), body);
                c.line((x, h - t + 4), (x + 22, h - 18), body);
                c.rect(x - 9, h - t + 14, x + 10, h - t + 15, body);
                if r.chance(0.6) {
                    c.set(x, h - t - 1, light, true);
                }
            }
        }
        _ => {}
    }
    Flat { px: c.px }
}
