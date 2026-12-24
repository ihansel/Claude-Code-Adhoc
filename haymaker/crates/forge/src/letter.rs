//! The house display face: chunky stroke letters on a 4 x 6 grid. One set of
//! strokes serves neon tubes, painted signs, the logo and the arcade captions.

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

/// Strokes with the ends of a broad pen: square where a line stops or turns a
/// right angle, round where it meets a slope.
pub struct Pen {
    segs: Vec<([f32; 2], [f32; 2], [bool; 2])>,
    pub weight: f32,
}
impl Pen {
    pub fn new(segs: &[([f32; 2], [f32; 2])], weight: f32) -> Pen {
        let flat = |s: &([f32; 2], [f32; 2])| (s.0[0] - s.1[0]).abs() < 0.01 || (s.0[1] - s.1[1]).abs() < 0.01;
        let near = |a: [f32; 2], b: [f32; 2]| (a[0] - b[0]).abs() + (a[1] - b[1]).abs() < 0.02;
        let mut out = vec![];
        for (i, s) in segs.iter().enumerate() {
            let me = flat(s);
            let end = |p: [f32; 2]| {
                let mut others = segs.iter().enumerate().filter(|(j, o)| *j != i && (near(o.0, p) || near(o.1, p))).peekable();
                if others.peek().is_none() { true } else { me && others.all(|(_, o)| flat(o)) }
            };
            out.push((s.0, s.1, [end(s.0), end(s.1)]));
        }
        Pen { segs: out, weight }
    }
    /// Distance to the edge of the ink, negative inside.
    pub fn dist(&self, x: f32, y: f32) -> f32 {
        let w = self.weight;
        let mut best = f32::MAX;
        for (a, b, sq) in &self.segs {
            let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
            let l = (dx * dx + dy * dy).sqrt();
            let (ux, uy) = if l > 1e-4 { (dx / l, dy / l) } else { (1.0, 0.0) };
            let (px, py) = (x - a[0], y - a[1]);
            let (t, n) = (px * ux + py * uy, (py * ux - px * uy).abs());
            let round = ((t - t.clamp(0.0, l)).powi(2) + n * n).sqrt() - w;
            let (lo, hi) = (if sq[0] { -w } else { 0.0 }, if sq[1] { l + w } else { l });
            let (qx, qy) = ((lo - t).max(t - hi), n - w);
            let boxed = (qx.max(0.0).powi(2) + qy.max(0.0).powi(2)).sqrt() + qx.max(qy).min(0.0);
            best = best.min(round.min(boxed));
        }
        best
    }
}

/// A word as solid type: capitals one metre tall, standing on zero, centred.
/// The face is cut like a chisel's, with a ridge down the middle of every
/// stroke, and stands on a dark block. `weight` is half a stroke, in metres.
pub fn solid(s: &str, weight: f32, slant: f32) -> crate::mesh::Mesh {
    use crate::look::mat;
    use crate::math::*;
    use crate::mesh::*;
    let u = 1.0 / 6.0;
    let w = measure(s) * u;
    let mut out = Mesh::default();
    let mut x = 0.0;
    for c in s.chars() {
        let one = c.to_string();
        let segs: Vec<_> = segments(&one).into_iter().map(|(a, b)| ([a[0] * u, a[1] * u], [b[0] * u, b[1] * u])).collect();
        let x0 = x * u - w * 0.5;
        x += width(c) + GAP;
        if segs.is_empty() {
            continue;
        }
        let pen = Pen::new(&segs, weight);
        let (mut lo, mut hi) = ([f32::MAX; 2], [f32::MIN; 2]);
        for (a, b) in &segs {
            for p in [a, b] {
                for i in 0..2 {
                    lo[i] = lo[i].min(p[i]);
                    hi[i] = hi[i].max(p[i]);
                }
            }
        }
        // Ink, block, face: each a little smaller and further forward.
        for (grow, back, front, m, ridge) in [(0.052, -0.34, -0.05, mat::INK, false), (0.0, -0.10, 0.04, mat::TOP, true)] {
            let cell = if ridge { 0.021 } else { 0.034 };
            let pad = weight + grow + cell * 1.5;
            let (nx, ny) = (((hi[0] - lo[0] + pad * 2.0) / cell) as usize + 1, ((hi[1] - lo[1] + pad * 2.0) / cell) as usize + 1);
            let at = |i: usize, j: usize| [lo[0] - pad + i as f32 * cell, lo[1] - pad + j as f32 * cell];
            let f = |p: [f32; 2]| pen.dist(p[0], p[1]) - grow;
            let grad = |p: [f32; 2]| {
                let e = 0.004;
                let g = [f([p[0] + e, p[1]]) - f([p[0] - e, p[1]]), f([p[0], p[1] + e]) - f([p[0], p[1] - e])];
                let l = (g[0] * g[0] + g[1] * g[1]).sqrt().max(1e-6);
                [g[0] / l, g[1] / l]
            };
            let d: Vec<f32> = (0..=ny).flat_map(|j| (0..=nx).map(move |i| (i, j))).map(|(i, j)| f(at(i, j))).collect();
            let ix = |i: usize, j: usize| j * (nx + 1) + i;
            let used = |i: usize, j: usize| [ix(i, j), ix(i + 1, j), ix(i, j + 1), ix(i + 1, j + 1)].iter().any(|k| d[*k] < 0.0);
            // Leaning is the last thing done, so the pen stays upright.
            let put = |p: [f32; 2], z: f32| [x0 + p[0] + (p[1] - 0.5) * slant, p[1], z];
            let mut id = vec![u32::MAX; d.len()];
            let mut rim: Vec<([f32; 2], [f32; 2])> = vec![];
            let mut vert = |out: &mut Mesh, i: usize, j: usize| -> u32 {
                let k = ix(i, j);
                if id[k] != u32::MAX {
                    return id[k];
                }
                let mut p = at(i, j);
                let mut e = d[k];
                // Points outside, or a hair inside, are pulled onto the outline.
                if e > -cell * 0.35 {
                    for _ in 0..3 {
                        let (g, v) = (grad(p), f(p));
                        p = [p[0] - g[0] * v, p[1] - g[1] * v];
                    }
                    e = 0.0;
                }
                let g = grad(p);
                let e = -e;
                let bevel = 0.036;
                let (z, slope) = if !ridge {
                    (front, 0.0)
                } else if e < bevel {
                    (front + e * 0.9, 0.95)
                } else {
                    (front + bevel * 0.9 + (e - bevel) * 0.34, 0.36)
                };
                let n = pack_n(v3(g[0] * slope - g[1] * slope * slant * 0.0, g[1] * slope, 1.0).norm());
                let q = put(p, z);
                out.v.push(Vtx { p: q, n: [n[0], n[1], n[2], 0], f: [n[0], n[1], n[2], 127], m: [m, 255, 0, 0], w: [255, 0, 0, 0], q: [(q[0] * 16383.0 / 4.0) as i16, (q[1] * 16383.0) as i16, 0, 9000], ..Vtx::default() });
                id[k] = out.v.len() as u32 - 1;
                id[k]
            };
            for j in 0..ny {
                for i in 0..nx {
                    if !used(i, j) {
                        continue;
                    }
                    let v = [vert(&mut out, i, j), vert(&mut out, i + 1, j), vert(&mut out, i + 1, j + 1), vert(&mut out, i, j + 1)];
                    // Cut along the diagonal that follows the ridge.
                    let (a, b) = ((d[ix(i, j)] + d[ix(i + 1, j + 1)]).abs(), (d[ix(i + 1, j)] + d[ix(i, j + 1)]).abs());
                    if a > b { out.quad(v[0], v[1], v[2], v[3]) } else { out.quad(v[1], v[2], v[3], v[0]) }
                    let edge = [(i > 0 && used(i - 1, j), 3usize, 0usize), (i + 1 < nx && used(i + 1, j), 1, 2), (j > 0 && used(i, j - 1), 0, 1), (j + 1 < ny && used(i, j + 1), 2, 3)];
                    for (open, a, b) in edge {
                        if !open {
                            let q = |k: usize| [out.v[v[k] as usize].p[0], out.v[v[k] as usize].p[1]];
                            rim.push((q(a), q(b)));
                        }
                    }
                }
            }
            // Walls round the outside.
            for (a, b) in rim {
                let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
                let l = (dx * dx + dy * dy).sqrt();
                if l < 1e-5 {
                    continue;
                }
                let n = pack_n(v3(dy / l, -dx / l, 0.0));
                let base = out.v.len() as u32;
                for (p, z) in [(a, front), (b, front), (b, back), (a, back)] {
                    out.v.push(Vtx { p: [p[0], p[1], z], n: [n[0], n[1], n[2], 0], f: [n[0], n[1], n[2], 127], m: [m, 255, 0, 0], w: [255, 0, 0, 0], q: [0, 0, 0, 9000], ..Vtx::default() });
                }
                out.quad(base, base + 3, base + 2, base + 1);
            }
        }
    }
    out
}
