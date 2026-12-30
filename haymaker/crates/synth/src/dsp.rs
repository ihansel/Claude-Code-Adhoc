//! The usual small parts.

use std::f32::consts::TAU;

pub struct Noise(pub u32);
impl Noise {
    #[inline]
    pub fn next(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        self.0 as i32 as f32 / 2147483648.0
    }
    pub fn unit(&mut self) -> f32 {
        self.next() * 0.5 + 0.5
    }
}

pub const TAB: usize = 4096;
pub struct Sine(Vec<f32>);
impl Default for Sine {
    fn default() -> Self {
        Sine((0..TAB).map(|i| (i as f32 / TAB as f32 * TAU).sin()).collect())
    }
}
impl Sine {
    /// Sine of a phase in turns.
    #[inline]
    pub fn at(&self, p: f32) -> f32 {
        self.0[((p * TAB as f32) as i32 & (TAB as i32 - 1)) as usize]
    }
}

/// State-variable filter: one step gives low, band and high.
#[derive(Default, Clone, Copy)]
pub struct Svf {
    a: f32,
    b: f32,
}
impl Svf {
    #[inline]
    pub fn step(&mut self, x: f32, hz: f32, q: f32, rate: f32) -> (f32, f32, f32) {
        self.at(x, Svf::tune(hz, q, rate))
    }
    /// A tangent and a division: worth doing once where the cutoff stands still.
    #[inline]
    pub fn tune(hz: f32, q: f32, rate: f32) -> [f32; 2] {
        [(std::f32::consts::PI * (hz / rate).min(0.47)).tan(), 1.0 / q.max(0.3)]
    }
    #[inline]
    pub fn at(&mut self, x: f32, [g, k]: [f32; 2]) -> (f32, f32, f32) {
        let h = (x - (g + k) * self.a - self.b) / (1.0 + g * (g + k));
        let v = g * h + self.a;
        let l = g * v + self.b;
        self.a = 2.0 * v - self.a;
        self.b = 2.0 * l - self.b;
        (l, v, h)
    }
}

/// A small plate: four damped combs into two allpasses, per side.
pub struct Room {
    c: Vec<(Vec<f32>, usize, f32)>,
    a: Vec<(Vec<f32>, usize)>,
    fb: f32,
    damp: f32,
}
impl Room {
    pub fn new(rate: f32, size: f32, fb: f32, damp: f32, side: usize) -> Room {
        let n = |ms: f32| ((ms + side as f32 * 0.53) * size * rate / 1000.0) as usize + 1;
        Room {
            c: [29.7, 37.1, 41.1, 43.7].iter().map(|m| (vec![0.0; n(*m)], 0, 0.0)).collect(),
            a: [5.0, 1.7].iter().map(|m| (vec![0.0; n(*m)], 0)).collect(),
            fb,
            damp,
        }
    }
    #[inline]
    pub fn step(&mut self, x: f32) -> f32 {
        let mut o = 0.0;
        for (b, i, z) in &mut self.c {
            let y = b[*i];
            *z = y * (1.0 - self.damp) + *z * self.damp;
            b[*i] = x + *z * self.fb;
            *i = if *i + 1 == b.len() { 0 } else { *i + 1 };
            o += y;
        }
        o *= 0.25;
        for (b, i) in &mut self.a {
            let y = b[*i];
            let v = o + y * 0.6;
            b[*i] = v;
            o = y - v * 0.6;
            *i = if *i + 1 == b.len() { 0 } else { *i + 1 };
        }
        o
    }
}
