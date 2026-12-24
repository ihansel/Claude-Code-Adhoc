//! Palette ramps in OKLab, so shadows cool down and lights warm up the way a
//! pixel artist would push them.

use crate::look::{mat, Look};
use crate::math::*;

pub type Rgb = [f32; 3];

pub fn hex(s: &str) -> Rgb {
    let s = s.trim().trim_start_matches('#');
    let v = u32::from_str_radix(s.get(0..6).unwrap_or("ff00ff"), 16).unwrap_or(0xff00ff);
    [((v >> 16) & 255) as f32 / 255.0, ((v >> 8) & 255) as f32 / 255.0, (v & 255) as f32 / 255.0]
}
fn lin(c: f32) -> f32 {
    if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) }
}
fn gam(c: f32) -> f32 {
    let c = clamp(c, 0.0, 1.0);
    if c <= 0.0031308 { c * 12.92 } else { 1.055 * c.powf(1.0 / 2.4) - 0.055 }
}
pub fn to_lab(c: Rgb) -> [f32; 3] {
    let (r, g, b) = (lin(c[0]), lin(c[1]), lin(c[2]));
    let l = (0.41222147 * r + 0.53633254 * g + 0.051445995 * b).cbrt();
    let m = (0.2119035 * r + 0.6806995 * g + 0.10739696 * b).cbrt();
    let s = (0.08830246 * r + 0.28171884 * g + 0.6299787 * b).cbrt();
    [
        0.21045426 * l + 0.7936178 * m - 0.004072047 * s,
        1.9779985 * l - 2.4285922 * m + 0.4505937 * s,
        0.025904037 * l + 0.78277177 * m - 0.80867577 * s,
    ]
}
pub fn from_lab(c: [f32; 3]) -> Rgb {
    let l = (c[0] + 0.39633778 * c[1] + 0.21580376 * c[2]).powi(3);
    let m = (c[0] - 0.105561346 * c[1] - 0.06385417 * c[2]).powi(3);
    let s = (c[0] - 0.08948418 * c[1] - 1.2914855 * c[2]).powi(3);
    [
        gam(4.0767417 * l - 3.3077116 * m + 0.23096994 * s),
        gam(-1.268438 * l + 2.6097574 * m - 0.34131938 * s),
        gam(-0.0041960863 * l - 0.7034186 * m + 1.7076147 * s),
    ]
}
/// Scales lightness and pulls the hue towards a tint.
pub fn shift(c: Rgb, light: f32, tint: [f32; 2], amt: f32, chroma: f32) -> Rgb {
    let l = to_lab(c);
    from_lab([clamp(l[0] * light, 0.0, 1.0), l[1] * chroma + tint[0] * amt, l[2] * chroma + tint[1] * amt])
}
pub fn lerp3(a: Rgb, b: Rgb, t: f32) -> Rgb {
    [mix(a[0], b[0], t), mix(a[1], b[1], t), mix(a[2], b[2], t)]
}

pub const SHADES: usize = 8;
/// One palette: for every material, line, deep, shade, base, light, glint,
/// then two parameter texels (shine, glow).
#[derive(Clone, Debug)]
pub struct Palette(pub Vec<[u8; 4]>);

pub fn defaults(name: &str) -> &'static str {
    match name {
        "skin" => "#d0905f .35",
        "lip" => "#8a4438",
        "hair" => "#3a2620 .3",
        "eye" => "#f4efe2",
        "pupil" => "#1c1418",
        "top" => "#e8e2d4",
        "top2" => "#b03a34",
        "over" => "#34466b .15",
        "over2" => "#22304c",
        "legs" => "#3e5a86",
        "legs2" => "#2b3f63",
        "shoe" => "#4a3226 .4",
        "sole" => "#4a4448",
        "glove" => "#e4dac4",
        "belt" => "#3a2a22 .4",
        "metal" => "#b8bec8 .9",
        "accent" => "#d8442e",
        "beard" => "#3a2620",
        "hat" => "#a03030",
        "glow" => "#ffd36a .5 1",
        "leather" => "#5b3d2a .4",
        "ink" => "#24222e .3",
        "wood" => "#8a5f3a",
        _ => "#808080",
    }
}

pub fn ramp(c: Rgb) -> [Rgb; 6] {
    // Dark colours need a lift in the lights, pale ones a deeper shadow.
    let l = to_lab(c)[0];
    let cool = [0.012, -0.045];
    let warm = [0.006, 0.030];
    [
        shift(c, 0.30, cool, 0.55, 0.75),
        shift(c, mix(0.56, 0.50, l), cool, 0.70, 1.02),
        shift(c, mix(0.78, 0.74, l), cool, 0.42, 1.05),
        c,
        shift(c, mix(1.26, 1.10, l), warm, 0.55, 1.0),
        shift(c, mix(1.62, 1.18, l), warm, 0.8, 0.78),
    ]
}

impl Palette {
    pub fn build(get: impl Fn(&str) -> Option<String>) -> Palette {
        Palette::named(&mat::NAMES, |n| get(n).unwrap_or_else(|| defaults(n).to_string()))
    }
    /// A palette for scenery.
    pub fn set(p: &crate::sets::Piece) -> Palette {
        use crate::sets::*;
        Palette::named(&sm::NAMES, |n| piece_paint(p, n).unwrap_or_else(|| sm::default(n).to_string()))
    }
    pub fn named(names: &[&str], get: impl Fn(&str) -> String) -> Palette {
        let mut v = vec![[0u8; 4]; mat::COUNT * SHADES];
        for (i, name) in names.iter().enumerate().skip(1) {
            let spec = get(name);
            let mut it = spec.split_whitespace();
            let c = hex(it.next().unwrap_or("#ff00ff"));
            let shine: f32 = it.next().and_then(|x| x.parse().ok()).unwrap_or(0.0);
            let glow: f32 = it.next().and_then(|x| x.parse().ok()).unwrap_or(0.0);
            for (j, r) in ramp(c).iter().enumerate() {
                let q = |x: f32| (clamp(x, 0.0, 1.0) * 255.0 + 0.5) as u8;
                v[i * SHADES + j] = [q(r[0]), q(r[1]), q(r[2]), 255];
            }
            v[i * SHADES + 6] = [(shine * 255.0) as u8, (glow * 255.0) as u8, 0, 255];
        }
        for j in 0..SHADES {
            v[mat::FACE as usize * SHADES + j] = v[mat::SKIN as usize * SHADES + j];
        }
        Palette(v)
    }
    pub fn of(l: &Look) -> Palette {
        Palette::build(|n| l.palette.get(n).cloned())
    }
}
