//! A throat: cords that open and shut, breath through them, and five
//! resonances above. It does not talk. It says what people say in a fight:
//! "hup", "ugh", and whatever one shouts on the way out through a window.

use crate::dsp::{Noise, Svf};
use serde::{Deserialize, Serialize};
use std::f32::consts::{PI, TAU};

/// One go of breath: a vowel on its way to another.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Syl {
    /// Vowels it starts and ends on: a (father), o (thought), u (book),
    /// v (strut), e (dress), i (kit), w (oo), r (nurse).
    pub say: String,
    /// Pitch at the start, at the peak and at the end, as shares of the voice.
    pub f: [f32; 3],
    /// Where in it the peak is, 0 to 1.
    pub top: f32,
    /// Seconds of breath before it, of the sound itself, and of silence after.
    pub h: f32,
    pub d: f32,
    pub gap: f32,
    /// Seconds to full voice.
    pub a: f32,
    /// How much of it is left at the end, 0 to 1.
    pub keep: f32,
    pub amp: f32,
    /// Breath in the voice, and gravel, 0 to 1.
    pub air: f32,
    pub rough: f32,
}
impl Default for Syl {
    fn default() -> Self {
        Syl { say: "va".into(), f: [1.1, 1.2, 0.8], top: 0.25, h: 0.0, d: 0.16, gap: 0.0, a: 0.012, keep: 0.2, amp: 1.0, air: 0.25, rough: 0.3 }
    }
}

/// Whose throat it is.
#[derive(Clone, Copy, Debug)]
pub struct Throat {
    /// Pitch of a shout, in Hz.
    pub f0: f32,
    /// Resonances up or down: a big man has a long throat and a small number.
    pub size: f32,
    /// Something over the face: nothing above this gets out. 0 for nothing.
    pub mask: f32,
}
impl Throat {
    /// From the one number a fighter has for it, 1 for anybody, less for deeper.
    pub fn of(voice: f32, mask: f32) -> Throat {
        let v = if voice > 0.0 { voice } else { 1.0 };
        Throat { f0: 172.0 * v.powf(1.45), size: v.powf(0.5), mask }
    }
}

/// The first three resonances of a vowel, in Hz.
fn vowel(c: char) -> [f32; 3] {
    match c {
        'a' => [750.0, 1150.0, 2440.0],
        'o' => [590.0, 880.0, 2410.0],
        'u' => [450.0, 1030.0, 2240.0],
        'e' => [560.0, 1780.0, 2480.0],
        'i' => [400.0, 1950.0, 2550.0],
        'w' => [320.0, 870.0, 2240.0],
        'r' => [490.0, 1350.0, 1700.0],
        _ => [650.0, 1190.0, 2390.0],
    }
}

/// A resonance: rings at `f`, for as long as `bw` is narrow.
#[derive(Default, Clone, Copy)]
struct Ring {
    a: f32,
    b: f32,
}
impl Ring {
    #[inline]
    fn step(&mut self, x: f32, f: f32, bw: f32, rate: f32) -> f32 {
        let r = (-PI * bw / rate).exp();
        let (c1, c2) = (2.0 * r * (TAU * f / rate).cos(), -r * r);
        let y = (1.0 - c1 - c2) * x + c1 * self.a + c2 * self.b;
        self.b = self.a;
        self.a = y;
        y
    }
}

/// Renders a cry. Every take is a little different, as it is with people.
pub fn cry(say: &[Syl], who: Throat, seed: u32, rate: f32) -> Vec<f32> {
    let mut rnd = Noise(seed.wrapping_mul(2654435761) | 1);
    for _ in 0..8 {
        rnd.next();
    }
    let (key, span) = (1.0 + rnd.next() * 0.09, 1.0 + rnd.next() * 0.14);
    let total: f32 = say.iter().map(|s| (s.h + s.d + s.gap) * span).sum::<f32>() + 0.05;
    let mut out = vec![0.0f32; (total * rate) as usize + 1];
    let mut rings = [Ring::default(); 5];
    let (mut hiss, mut low) = (Svf::default(), Svf::default());
    let (airy, shut) = (Svf::tune(2100.0, 0.6, rate), Svf::tune(who.mask, 1.6, rate));
    let (mut ph, mut sub, mut slow, mut last) = (0.0f32, 0.0f32, 0.0f32, 0.0f32);
    let mut at = 0usize;
    for s in say {
        let ch: Vec<char> = s.say.chars().collect();
        let (from, to) = (vowel(*ch.first().unwrap_or(&'v')), vowel(*ch.last().unwrap_or(&'v')));
        let (h, d) = (s.h * span, s.d * span);
        let n = ((h + d) * rate) as usize;
        for i in 0..n {
            let t = i as f32 / rate;
            // How far into the voiced part, below nought while it is only breath.
            let u = ((t - h) / d).min(1.0);
            let on = if u < 0.0 { 0.0 } else { ((t - h) / s.a.max(0.002)).min(1.0) * (1.0 - (1.0 - s.keep) * ((u - s.top) / (1.0 - s.top)).max(0.0)) * ((1.0 - u) * d / 0.022).min(1.0) };
            let f = {
                let u = u.max(0.0);
                let ease = |k: f32| k * k * (3.0 - 2.0 * k);
                let m = if u < s.top { s.f[0] + (s.f[1] - s.f[0]) * ease(u / s.top.max(0.01)) } else { s.f[1] + (s.f[2] - s.f[1]) * ease((u - s.top) / (1.0 - s.top).max(0.01)) };
                // Cords are not a machine: they wander, and never twice alike.
                slow += (rnd.next() - slow) * 0.004;
                who.f0 * key * m * (1.0 + slow * 0.55)
            };
            let was = ph;
            ph = (ph + f / rate).fract();
            if ph < was {
                sub = 1.0 - sub;
            }
            // Open for six tenths of each turn, and shut with a snap.
            let flow = if ph < 0.42 { 0.5 * (1.0 - (PI * ph / 0.42).cos()) } else if ph < 0.60 { (PI * 0.5 * (ph - 0.42) / 0.18).cos() } else { 0.0 };
            let edge = (flow - last) * rate / (f * 6.0);
            last = flow;
            // Gravel: every other turn comes out weaker.
            let hurt = 1.0 - s.rough * 0.75 * sub;
            let breath = hiss.at(rnd.next(), airy).1;
            let puff = if u < 0.0 { (t / h.max(0.001)).min(1.0) * 0.9 } else { (s.air + s.rough * 0.25) * (0.35 + flow) * on };
            let mut y = edge * hurt * on + breath * puff * 0.8;
            let k = u.max(0.0).powf(0.8);
            for (j, r) in rings.iter_mut().enumerate() {
                // A shout opens the mouth, and that lifts the first of them.
                let (hz, bw) = match j {
                    0 => ((from[0] + (to[0] - from[0]) * k) * (1.0 + 0.10 * s.amp).max(f / (who.size * (from[0] + (to[0] - from[0]) * k)) * 1.02), 95.0),
                    1 => (from[1] + (to[1] - from[1]) * k, 110.0),
                    2 => (from[2] + (to[2] - from[2]) * k, 170.0),
                    3 => (3400.0, 260.0),
                    _ => (4500.0, 380.0),
                };
                let hz = hz * who.size;
                if hz < rate * 0.46 {
                    y = r.step(y, hz, bw, rate);
                }
            }
            if who.mask > 0.0 {
                y = low.at(y, shut).0 * 1.3;
            }
            if let Some(o) = out.get_mut(at + i) {
                *o += y * s.amp;
            }
        }
        at += n + (s.gap * span * rate) as usize;
    }
    // As loud as a voice gets, whoever it is, and a little torn at the top.
    let (mut hp, cut) = (Svf::default(), Svf::tune(110.0, 0.7, rate));
    for v in out.iter_mut() {
        *v = hp.at(*v, cut).2;
    }
    let peak = out.iter().fold(1e-6f32, |m, v| m.max(v.abs()));
    for v in out.iter_mut() {
        *v = (*v / peak * 1.7).tanh() * 0.9;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The strongest pitch between 60 and 600 Hz, by how well a stretch of
    /// sound fits over itself.
    fn pitch(x: &[f32], rate: f32) -> f32 {
        let score = |lag: usize| x.iter().zip(&x[lag..]).map(|(a, b)| a * b).sum::<f32>() / (x.len() - lag) as f32;
        let lags = (rate / 600.0) as usize..(rate / 60.0) as usize;
        let best = lags.clone().map(score).fold(f32::MIN, f32::max);
        // The first lag that is nearly as good: the others are its multiples.
        let l = lags.clone().find(|l| score(*l) > best * 0.86).unwrap();
        let l = (l..l + 12).max_by(|a, b| score(*a).total_cmp(&score(*b))).unwrap();
        rate / l as f32
    }

    #[test]
    fn a_throat_sings_the_note_it_is_given() {
        for v in [0.62, 0.8, 1.0, 1.35] {
            let who = Throat::of(v, 0.0);
            let s = Syl { say: "aa".into(), f: [1.0; 3], d: 0.6, keep: 1.0, rough: 0.0, air: 0.05, ..Syl::default() };
            let x = cry(&[s], who, 3, 16000.0);
            let p = pitch(&x[2000..6000], 16000.0);
            assert!((p / who.f0 - 1.0).abs() < 0.16, "voice {v}: wanted {} Hz, got {p}", who.f0);
        }
    }

    #[test]
    fn takes_differ_and_none_is_silent_or_broken() {
        let s = Syl::default();
        let (a, b) = (cry(&[s.clone()], Throat::of(1.0, 0.0), 1, 16000.0), cry(&[s], Throat::of(1.0, 0.0), 2, 16000.0));
        assert_ne!(a.len(), b.len());
        for x in [a, b] {
            assert!(x.iter().all(|v| v.is_finite() && v.abs() < 1.0));
            assert!(x.iter().map(|v| v * v).sum::<f32>() / x.len() as f32 > 0.004);
        }
    }
}
