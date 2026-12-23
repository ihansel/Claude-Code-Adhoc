//! The house display face: chunky stroke letters on a 4 x 6 grid. One set of
//! strokes serves neon tubes, painted signs, the logo and the arcade captions.

use crate::bake::Sprite;
use crate::math::*;

/// Polylines for one character: `x,y` pairs on a 0..4 by 0..6 grid (y up),
/// strokes split by a space. Lower case uses the capitals.
pub fn strokes(c: char) -> &'static str {
    match c.to_ascii_uppercase() {
        'A' => "00 04 26 44 40|02 42",
        'B' => "00 06 36 45 44 33 03|33 42 41 30 00",
        'C' => "45 36 16 05 01 10 30 41",
        'D' => "00 06 26 44 42 20 00",
        'E' => "46 06 00 40|03 33",
        'F' => "46 06 00|03 33",
        'G' => "45 36 16 05 01 10 30 41 43 23",
        'H' => "06 00|46 40|03 43",
        'I' => "26 20",
        'J' => "36 31 20 10 01 02",
        'K' => "06 00|46 02|13 40",
        'L' => "06 00 40",
        'M' => "00 06 23 46 40",
        'N' => "00 06 40 46",
        'O' => "16 05 01 10 30 41 45 36 16",
        'P' => "00 06 36 45 43 32 02",
        'Q' => "16 05 01 10 30 41 45 36 16|22 40",
        'R' => "00 06 36 45 44 33 03|23 40",
        'S' => "45 36 16 05 04 13 33 42 41 30 10 01",
        'T' => "06 46|26 20",
        'U' => "06 01 10 30 41 46",
        'V' => "06 20 46",
        'W' => "06 10 23 30 46",
        'X' => "06 40|46 00",
        'Y' => "06 23 46|23 20",
        'Z' => "06 46 00 40",
        '0' => "16 05 01 10 30 41 45 36 16",
        '1' => "05 26 20",
        '2' => "05 16 36 45 44 00 40",
        '3' => "05 16 36 45 44 33 13|33 42 41 30 10 01",
        '4' => "30 36 02 42",
        '5' => "46 06 03 33 42 41 30 10 01",
        '6' => "45 36 16 05 01 10 30 41 42 33 03",
        '7' => "06 46 20",
        '8' => "13 04 05 16 36 45 44 33 13 02 01 10 30 41 42 33",
        '9' => "01 10 30 41 45 36 16 05 04 13 43",
        '!' => "26 22|20 20",
        '?' => "05 16 36 45 44 22|20 20",
        '.' => "00 00",
        ',' => "11 00",
        ':' => "04 04|01 01",
        '-' => "03 33",
        '+' => "03 43|25 21",
        '&' => "40 05 16 25 24 02 01 10 20 43",
        '\'' => "06 05",
        '/' => "00 46",
        '%' => "00 46|06 06|40 40",
        '*' => "25 21|04 42|44 02",
        _ => "",
    }
}

/// Width of a character on the grid, before spacing.
pub fn width(c: char) -> f32 {
    match c.to_ascii_uppercase() {
        ' ' => 2.4,
        'I' | '!' | '.' | ',' | ':' | '\'' => 1.0,
        '1' => 2.0,
        'M' | 'W' => 4.8,
        'J' | '-' => 3.0,
        _ => 4.0,
    }
}
const GAP: f32 = 1.7;

pub fn measure(s: &str) -> f32 {
    let n = s.chars().count();
    s.chars().map(width).sum::<f32>() + GAP * n.saturating_sub(1) as f32
}

/// Every line segment of a string in grid units, origin bottom left.
pub fn segments(s: &str) -> Vec<([f32; 2], [f32; 2])> {
    let mut out = vec![];
    let mut x = 0.0;
    for c in s.chars() {
        let w = width(c);
        let sx = if matches!(c.to_ascii_uppercase(), 'M' | 'W') { 1.2 } else { 1.0 };
        let off = if w == 1.0 && !matches!(c, '.' | ',' | ':' | '\'') { -1.5 } else if w == 1.0 { 0.5 } else { 0.0 };
        for line in strokes(c).split('|') {
            let p: Vec<[f32; 2]> = line.split(' ').filter(|t| t.len() == 2).map(|t| {
                let b = t.as_bytes();
                [x + off + (b[0] - b'0') as f32 * sx, (b[1] - b'0') as f32]
            }).collect();
            for w in p.windows(2) {
                out.push((w[0], w[1]));
            }
        }
        x += w + GAP;
    }
    out
}

fn seg_dist(p: [f32; 2], a: [f32; 2], b: [f32; 2]) -> f32 {
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
    let t = clamp(((p[0] - a[0]) * dx + (p[1] - a[1]) * dy) / (dx * dx + dy * dy).max(1e-9), 0.0, 1.0);
    ((a[0] + dx * t - p[0]).powi(2) + (a[1] + dy * t - p[1]).powi(2)).sqrt()
}

/// Sets a line of text as an embossed sprite the game can light: `cap` is the
/// letter height in pixels, `m` the face material, `edge` the bevel material.
pub fn emboss(text: &str, cap: f32, weight: f32, slant: f32, m: u8, edge: u8, line: u8) -> Sprite {
    let u = cap / 6.0;
    let segs = segments(text);
    let pad = weight * u + 5.0;
    let w = ((measure(text) + slant * 6.0) * u + pad * 2.0).ceil() as usize;
    let h = (cap + pad * 2.0).ceil() as usize;
    // Square-ish pens read better than round ones at this weight.
    let dist = |x: f32, y: f32| {
        let gy = (h as f32 - pad - y) / u;
        let gx = (x - pad) / u - gy * slant;
        let mut d = f32::MAX;
        for (a, b) in &segs {
            if gx < a[0].min(b[0]) - 2.5 || gx > a[0].max(b[0]) + 2.5 {
                continue;
            }
            d = d.min(seg_dist([gx, gy], *a, *b));
        }
        (d - weight) * u
    };
    let mut px = vec![[0u8; 4]; w * h];
    let enc = |v: f32| (clamp(v, -1.0, 1.0) * 127.0 + 128.0) as u8;
    let bev = (cap * 0.10).max(1.6);
    for y in 0..h {
        for x in 0..w {
            let (fx, fy) = (x as f32 + 0.5, y as f32 + 0.5);
            let d = dist(fx, fy);
            if d < 0.0 {
                let e = 0.6;
                let g = [dist(fx + e, fy) - dist(fx - e, fy), dist(fx, fy + e) - dist(fx, fy - e)];
                let l = (g[0] * g[0] + g[1] * g[1]).sqrt().max(1e-5);
                let (gx, gy) = (g[0] / l, -g[1] / l);
                let depth = -d;
                let (k, mm) = if depth < bev { (0.78, edge) } else { (0.06, m) };
                px[y * w + x] = [mm, enc(gx * k), enc(gy * k + if depth >= bev { 0.12 } else { 0.0 }), 255];
            } else if d < 1.5 || dist(fx - 1.0, fy - 2.0) < 1.2 {
                px[y * w + x] = [line | 2 << 5, 128, 128, 255];
            }
        }
    }
    Sprite { w, h, ox: pad as i32, oy: (h as f32 - pad) as i32, px }
}
