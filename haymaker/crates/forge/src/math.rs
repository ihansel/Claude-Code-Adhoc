//! Small vector maths, shared by the sculptor and the painters.

use std::ops::{Add, AddAssign, Mul, Neg, Sub};

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct V3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

pub const fn v3(x: f32, y: f32, z: f32) -> V3 {
    V3 { x, y, z }
}

impl V3 {
    pub const ZERO: V3 = v3(0.0, 0.0, 0.0);
    #[inline]
    pub fn dot(self, o: V3) -> f32 {
        self.x * o.x + self.y * o.y + self.z * o.z
    }
    #[inline]
    pub fn cross(self, o: V3) -> V3 {
        v3(self.y * o.z - self.z * o.y, self.z * o.x - self.x * o.z, self.x * o.y - self.y * o.x)
    }
    #[inline]
    pub fn len(self) -> f32 {
        self.dot(self).sqrt()
    }
    pub fn norm(self) -> V3 {
        let l = self.len();
        if l < 1e-9 {
            v3(0.0, 1.0, 0.0)
        } else {
            self * (1.0 / l)
        }
    }
    pub fn lerp(self, o: V3, t: f32) -> V3 {
        self + (o - self) * t
    }
    pub fn mul_el(self, o: V3) -> V3 {
        v3(self.x * o.x, self.y * o.y, self.z * o.z)
    }
}
impl Add for V3 {
    type Output = V3;
    #[inline]
    fn add(self, o: V3) -> V3 {
        v3(self.x + o.x, self.y + o.y, self.z + o.z)
    }
}
impl AddAssign for V3 {
    fn add_assign(&mut self, o: V3) {
        *self = *self + o
    }
}
impl Sub for V3 {
    type Output = V3;
    #[inline]
    fn sub(self, o: V3) -> V3 {
        v3(self.x - o.x, self.y - o.y, self.z - o.z)
    }
}
impl Mul<f32> for V3 {
    type Output = V3;
    #[inline]
    fn mul(self, s: f32) -> V3 {
        v3(self.x * s, self.y * s, self.z * s)
    }
}
impl Neg for V3 {
    type Output = V3;
    fn neg(self) -> V3 {
        v3(-self.x, -self.y, -self.z)
    }
}

/// Column-major 3x3 matrix; columns are the images of the axes.
#[derive(Clone, Copy, Debug)]
pub struct M3 {
    pub x: V3,
    pub y: V3,
    pub z: V3,
}

impl M3 {
    pub const ID: M3 = M3 { x: v3(1.0, 0.0, 0.0), y: v3(0.0, 1.0, 0.0), z: v3(0.0, 0.0, 1.0) };
    #[inline]
    pub fn apply(&self, v: V3) -> V3 {
        self.x * v.x + self.y * v.y + self.z * v.z
    }
    /// Applies the inverse (transpose) of a rotation.
    #[inline]
    pub fn unapply(&self, v: V3) -> V3 {
        v3(self.x.dot(v), self.y.dot(v), self.z.dot(v))
    }
    pub fn mul(&self, o: &M3) -> M3 {
        M3 { x: self.apply(o.x), y: self.apply(o.y), z: self.apply(o.z) }
    }
    pub fn rot_x(a: f32) -> M3 {
        let (s, c) = a.sin_cos();
        M3 { x: v3(1.0, 0.0, 0.0), y: v3(0.0, c, s), z: v3(0.0, -s, c) }
    }
    pub fn rot_y(a: f32) -> M3 {
        let (s, c) = a.sin_cos();
        M3 { x: v3(c, 0.0, -s), y: v3(0.0, 1.0, 0.0), z: v3(s, 0.0, c) }
    }
    pub fn rot_z(a: f32) -> M3 {
        let (s, c) = a.sin_cos();
        M3 { x: v3(c, s, 0.0), y: v3(-s, c, 0.0), z: v3(0.0, 0.0, 1.0) }
    }
    /// Body frame: `yaw` turns towards the viewer, `pitch` leans forward,
    /// `roll` leans towards the viewer side. Degrees.
    pub fn body(yaw: f32, pitch: f32, roll: f32) -> M3 {
        let d = std::f32::consts::PI / 180.0;
        M3::rot_y(-yaw * d).mul(&M3::rot_z(-pitch * d)).mul(&M3::rot_x(roll * d))
    }
    /// Frame whose Y axis is `y`, with X as close as possible to `fwd`.
    pub fn along(y: V3, fwd: V3) -> M3 {
        let y = y.norm();
        let mut x = fwd - y * fwd.dot(y);
        if x.len() < 1e-4 {
            x = v3(0.0, 0.0, 1.0) - y * y.z;
            if x.len() < 1e-4 {
                x = v3(1.0, 0.0, 0.0);
            }
        }
        let x = x.norm();
        M3 { x, y, z: x.cross(y) }
    }
}

#[inline]
pub fn mix(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}
#[inline]
pub fn clamp(x: f32, a: f32, b: f32) -> f32 {
    x.max(a).min(b)
}
#[inline]
pub fn smoothstep(a: f32, b: f32, x: f32) -> f32 {
    let t = clamp((x - a) / (b - a), 0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// xorshift generator: deterministic everywhere, good enough for art and AI.
#[derive(Clone, Copy, Debug)]
pub struct Rng(pub u32);
impl Rng {
    pub fn new(seed: u32) -> Rng {
        Rng(seed.wrapping_mul(0x9E37_79B9) ^ 0x5bd1_e995 | 1)
    }
    pub fn next(&mut self) -> u32 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.0 = x;
        x.wrapping_mul(0x2545_F491)
    }
    pub fn f(&mut self) -> f32 {
        (self.next() >> 8) as f32 / 16_777_216.0
    }
    pub fn range(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.f()
    }
    pub fn int(&mut self, n: u32) -> u32 {
        if n == 0 {
            0
        } else {
            self.next() % n
        }
    }
    pub fn chance(&mut self, p: f32) -> bool {
        self.f() < p
    }
}

pub fn hash2(x: i32, y: i32, seed: u32) -> f32 {
    let mut h = (x as u32).wrapping_mul(0x27d4_eb2d) ^ (y as u32).wrapping_mul(0x1656_67b1) ^ seed.wrapping_mul(0x9E37_79B9);
    h ^= h >> 15;
    h = h.wrapping_mul(0x85eb_ca6b);
    h ^= h >> 13;
    h = h.wrapping_mul(0xc2b2_ae35);
    h ^= h >> 16;
    (h >> 8) as f32 / 16_777_216.0
}

/// Value noise in 2D, 0..1.
pub fn noise2(x: f32, y: f32, seed: u32) -> f32 {
    let (xf, yf) = (x.floor(), y.floor());
    let (xi, yi) = (xf as i32, yf as i32);
    let (fx, fy) = (x - xf, y - yf);
    let (u, v) = (fx * fx * (3.0 - 2.0 * fx), fy * fy * (3.0 - 2.0 * fy));
    mix(
        mix(hash2(xi, yi, seed), hash2(xi + 1, yi, seed), u),
        mix(hash2(xi, yi + 1, seed), hash2(xi + 1, yi + 1, seed), u),
        v,
    )
}

pub fn fbm2(x: f32, y: f32, oct: u32, seed: u32) -> f32 {
    let (mut a, mut s, mut f, mut n) = (0.5, 0.0, 1.0, 0.0);
    for i in 0..oct {
        s += a * noise2(x * f, y * f, seed.wrapping_add(i * 71));
        n += a;
        a *= 0.5;
        f *= 2.03;
    }
    s / n
}

pub fn noise3(p: V3, seed: u32) -> f32 {
    let zf = p.z.floor();
    let fz = p.z - zf;
    let w = fz * fz * (3.0 - 2.0 * fz);
    let s = seed.wrapping_add((zf as i32 as u32).wrapping_mul(1013));
    mix(noise2(p.x, p.y, s), noise2(p.x, p.y, s.wrapping_add(1013)), w)
}

/// Unit quaternion, for blending rotations.
#[derive(Clone, Copy, Debug)]
pub struct Quat(pub [f32; 4]);
impl Quat {
    pub fn of(m: &M3) -> Quat {
        let t = m.x.x + m.y.y + m.z.z;
        let q = if t > 0.0 {
            let s = (t + 1.0).sqrt() * 2.0;
            [(m.y.z - m.z.y) / s, (m.z.x - m.x.z) / s, (m.x.y - m.y.x) / s, 0.25 * s]
        } else if m.x.x > m.y.y && m.x.x > m.z.z {
            let s = (1.0 + m.x.x - m.y.y - m.z.z).max(1e-9).sqrt() * 2.0;
            [0.25 * s, (m.y.x + m.x.y) / s, (m.z.x + m.x.z) / s, (m.y.z - m.z.y) / s]
        } else if m.y.y > m.z.z {
            let s = (1.0 + m.y.y - m.x.x - m.z.z).max(1e-9).sqrt() * 2.0;
            [(m.y.x + m.x.y) / s, 0.25 * s, (m.z.y + m.y.z) / s, (m.z.x - m.x.z) / s]
        } else {
            let s = (1.0 + m.z.z - m.x.x - m.y.y).max(1e-9).sqrt() * 2.0;
            [(m.z.x + m.x.z) / s, (m.z.y + m.y.z) / s, 0.25 * s, (m.x.y - m.y.x) / s]
        };
        Quat(q)
    }
    pub fn mat(&self) -> M3 {
        let [x, y, z, w] = self.0;
        M3 {
            x: v3(1.0 - 2.0 * (y * y + z * z), 2.0 * (x * y + z * w), 2.0 * (x * z - y * w)),
            y: v3(2.0 * (x * y - z * w), 1.0 - 2.0 * (x * x + z * z), 2.0 * (y * z + x * w)),
            z: v3(2.0 * (x * z + y * w), 2.0 * (y * z - x * w), 1.0 - 2.0 * (x * x + y * y)),
        }
    }
    /// Shortest-way blend.
    pub fn mix(&self, o: &Quat, t: f32) -> Quat {
        let d: f32 = (0..4).map(|i| self.0[i] * o.0[i]).sum();
        let k = if d < 0.0 { -t } else { t };
        let mut q = [0.0; 4];
        for i in 0..4 {
            q[i] = self.0[i] * (1.0 - t) + o.0[i] * k;
        }
        let l = q.iter().map(|x| x * x).sum::<f32>().sqrt().max(1e-9);
        Quat(q.map(|x| x / l))
    }
}
impl M3 {
    /// Transpose; the inverse of a rotation.
    pub fn t(&self) -> M3 {
        M3 { x: v3(self.x.x, self.y.x, self.z.x), y: v3(self.x.y, self.y.y, self.z.y), z: v3(self.x.z, self.y.z, self.z.z) }
    }
    pub fn blend(&self, o: &M3, t: f32) -> M3 {
        Quat::of(self).mix(&Quat::of(o), t).mat()
    }
}
