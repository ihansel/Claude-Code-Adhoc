//! Software version of the game's sprite shader, for contact sheets, portraits
//! and tests. Keep in step with `sprite.frag`.

use crate::bake::*;
use crate::color::*;
use crate::look::mat;
use crate::math::*;

pub struct Light {
    pub dir: V3,
    pub key: Rgb,
    pub amb: Rgb,
    pub rim_dir: V3,
    pub rim: Rgb,
}
impl Default for Light {
    fn default() -> Self {
        Light {
            dir: v3(-0.45, 0.68, 0.58).norm(),
            key: [1.06, 1.02, 0.96],
            amb: [0.86, 0.86, 1.0],
            rim_dir: v3(0.86, 0.35, -0.38).norm(),
            rim: [0.45, 0.55, 0.75],
        }
    }
}

pub fn shade(px: [u8; 4], pal: &Palette, l: &Light, flip: bool) -> Option<[u8; 3]> {
    if px[3] == 0 {
        return None;
    }
    let m = (px[0] & 31) as usize;
    let line = px[0] >> 5;
    let fx = if flip { -1.0 } else { 1.0 };
    let nx = (px[1] as f32 - 128.0) / 127.0 * fx;
    let ny = (px[2] as f32 - 128.0) / 127.0;
    let nz = (1.0 - nx * nx - ny * ny).max(0.0).sqrt();
    let n = v3(nx, ny, nz);
    let ao = px[3] as f32 / 255.0;
    let p = &pal.0[m.min(mat::COUNT - 1) * SHADES..];
    let (shine, glow) = (p[6][0] as f32 / 255.0, p[6][1] as f32 / 255.0);
    let d = n.dot(l.dir);
    let v = (d * 0.5 + 0.5) * mix(0.50, 1.0, smoothstep(0.0, 0.8, ao));
    let mut i = if v < 0.30 { 1 } else if v < 0.545 { 2 } else if v < 0.835 { 3 } else { 4 };
    let hv = (l.dir + v3(0.0, 0.0, 1.0)).norm();
    let sp = n.dot(hv).max(0.0).powf(26.0) * shine;
    if sp > 0.27 {
        i = 5;
    }
    match line {
        LINE_IN => i = if i > 3 { 1 } else { 0 },
        LINE_OUT => i = 0,
        LINE_SOFT => i = (i - 1).max(1),
        _ => {}
    }
    let c = p[i];
    let lit = if i >= 3 { l.key } else { lerp3(l.amb, l.key, i as f32 * 0.25) };
    let mut o = [0.0; 3];
    let face = matches!(m as u8, mat::EYE | mat::PUPIL | mat::LIP);
    let r = if line == LINE_OUT || line == LINE_IN || face { 0.0 } else { smoothstep(0.50, 0.62, n.dot(l.rim_dir) * (1.25 - nz * 0.6)) };
    for k in 0..3 {
        o[k] = c[k] as f32 / 255.0 * mix(lit[k], 1.25, glow) + l.rim[k] * r * if m as u8 == mat::SKIN { 0.30 } else { 0.5 };
    }
    let q = |x: f32| (clamp(x, 0.0, 1.0) * 255.0) as u8;
    Some([q(o[0]), q(o[1]), q(o[2])])
}

/// A plain RGB image for tools.
pub struct Image {
    pub w: usize,
    pub h: usize,
    pub px: Vec<[u8; 4]>,
}
impl Image {
    pub fn new(w: usize, h: usize, c: [u8; 4]) -> Image {
        Image { w, h, px: vec![c; w * h] }
    }
    pub fn sprite(&mut self, s: &Sprite, pal: &Palette, l: &Light, x: i32, y: i32, scale: i32, flip: bool) {
        for sy in 0..s.h as i32 {
            for sx in 0..s.w as i32 {
                let Some(c) = shade(s.px[(sy * s.w as i32 + sx) as usize], pal, l, flip) else { continue };
                let dx = if flip { s.ox - sx - 1 } else { sx - s.ox };
                for j in 0..scale {
                    for i in 0..scale {
                        let (px, py) = (x + dx * scale + i, y + (sy - s.oy) * scale + j);
                        if px >= 0 && py >= 0 && (px as usize) < self.w && (py as usize) < self.h {
                            self.px[py as usize * self.w + px as usize] = [c[0], c[1], c[2], 255];
                        }
                    }
                }
            }
        }
    }
}
