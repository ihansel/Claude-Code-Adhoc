//! Effects: layers of tone and noise, each with its own sweep and envelope.

use crate::dsp::*;
use serde::{Deserialize, Serialize};

pub const RATE: f32 = 32000.0;

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Layer {
    /// sine, tri, saw, square, noise, metal
    pub wave: String,
    /// Pitch at the start and where it settles, in Hz.
    pub f: [f32; 2],
    /// How fast it gets there, in seconds.
    pub fk: f32,
    /// Start time.
    pub at: f32,
    pub a: f32,
    pub hold: f32,
    /// Decay time constant.
    pub d: f32,
    pub amp: f32,
    /// Phase modulation: ratio, index at the start, index at the end.
    pub fm: [f32; 3],
    /// Low-pass sweep in Hz; 0 for open.
    pub lp: [f32; 2],
    pub hp: f32,
    /// Band-pass instead, when set.
    pub bp: [f32; 2],
    pub q: f32,
    pub drive: f32,
    /// Vibrato: rate, depth in semitones.
    pub vib: [f32; 2],
    /// Tremolo: rate, depth.
    pub trem: [f32; 2],
    /// Random pitch per take, in semitones.
    pub rand: f32,
    /// Stereo spread of noise layers.
    pub wide: f32,
    /// Repeats: count, gap in seconds, gain per repeat.
    pub rep: [f32; 3],
}
impl Default for Layer {
    fn default() -> Self {
        Layer { wave: "sine".into(), f: [220.0, 220.0], fk: 0.05, at: 0.0, a: 0.001, hold: 0.0, d: 0.1, amp: 0.8, fm: [0.0; 3], lp: [0.0; 2], hp: 0.0, bp: [0.0; 2], q: 0.8, drive: 0.0, vib: [0.0; 2], trem: [0.0; 2], rand: 0.6, wide: 0.0, rep: [0.0; 3] }
    }
}
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Patch {
    pub gain: f32,
    /// One take, never varied: for menu sounds and stings.
    pub once: bool,
    pub layers: Vec<Layer>,
    /// Reverb amount and size.
    pub room: [f32; 2],
    /// Gated: cut the reverb after this many seconds.
    pub gate: f32,
    /// How far the music steps back to let it through, 0 to 1.
    pub duck: f32,
    /// Semitones it climbs with every blow of a combo, for the first eight.
    pub climb: f32,
    /// Not a noise but a voice: one entry for each take, each a few syllables.
    /// Rendered once for every throat in the cast.
    pub say: Vec<Vec<crate::vox::Syl>>,
}

/// What a voice is rendered at: nothing in it is higher than this can hold.
pub const VOICE_RATE: f32 = 16000.0;

/// One take of a cry, out of one throat.
pub fn render_cry(p: &Patch, who: crate::vox::Throat, take: usize, seed: u32) -> Vec<f32> {
    p.say.get(take % p.say.len().max(1)).map(|s| crate::vox::cry(s, who, seed, VOICE_RATE)).unwrap_or_default()
}

pub fn render(p: &Patch, seed: u32) -> (Vec<f32>, Vec<f32>) {
    let sine = Sine::default();
    let mut rnd = Noise(seed.wrapping_mul(2654435761) | 1);
    for _ in 0..8 {
        rnd.next();
    }
    let end = p.layers.iter().map(|l| l.at + l.a + l.hold + l.d * 6.0 + l.rep[0].max(0.0) * l.rep[1]).fold(0.02, f32::max).min(6.0);
    let tail = if p.room[0] > 0.0 { if p.gate > 0.0 { p.gate } else { 0.5 + p.room[1] * 0.6 } } else { 0.0 };
    let n = ((end + tail) * RATE) as usize;
    let mut l = vec![0.0f32; n];
    let mut r = vec![0.0f32; n];
    for y in &p.layers {
        let detune = 2f32.powf(rnd.next() * y.rand / 12.0 * (!p.once) as i32 as f32);
        for k in 0..1 + y.rep[0].max(0.0) as usize {
            let gain = y.amp * y.rep[2].powi(k as i32).max(if k == 0 { 1.0 } else { 0.0 });
            let start = ((y.at + k as f32 * y.rep[1]) * RATE) as usize;
            let len = ((y.a + y.hold + y.d * 6.0) * RATE) as usize;
            let (mut ph, mut mph) = (rnd.unit(), 0.0f32);
            if y.wave == "sine" {
                ph = 0.0;
            }
            let mut f1 = [Svf::default(); 2];
            let mut f2 = [Svf::default(); 2];
            let cut = Svf::tune(y.hp, 0.7, RATE);
            for i in 0..len {
                let Some(ol) = l.get_mut(start + i) else { break };
                let t = i as f32 / RATE;
                let env = if t < y.a { t / y.a } else if t < y.a + y.hold { 1.0 } else { (-(t - y.a - y.hold) / y.d.max(0.001)).exp() };
                let s = (-t / y.fk.max(0.001)).exp();
                let mut f = (y.f[1] + (y.f[0] - y.f[1]) * s) * detune;
                if y.vib[1] != 0.0 {
                    f *= 2f32.powf(sine.at(t * y.vib[0]) * y.vib[1] / 12.0);
                }
                ph = (ph + f / RATE).fract();
                let (mut a, mut b);
                match y.wave.as_str() {
                    "noise" => {
                        a = rnd.next();
                        b = a * (1.0 - y.wide) + rnd.next() * y.wide;
                    }
                    "metal" => {
                        // Six square waves that agree on nothing.
                        a = [1.0, 1.342, 1.505, 1.717, 1.998, 2.673].iter().map(|m| if (t * f * m).fract() < 0.5 { 1.0 } else { -1.0 }).sum::<f32>() / 6.0;
                        b = a;
                    }
                    w => {
                        let mut q = ph;
                        if y.fm[1] != 0.0 || y.fm[2] != 0.0 {
                            mph = (mph + f * y.fm[0] / RATE).fract();
                            q += sine.at(mph) * (y.fm[2] + (y.fm[1] - y.fm[2]) * s) / 6.283;
                        }
                        let q = q.rem_euclid(1.0);
                        a = match w {
                            "tri" => 1.0 - 4.0 * (q - 0.5).abs(),
                            "saw" => 2.0 * q - 1.0,
                            "square" => if q < 0.5 { 0.7 } else { -0.7 },
                            _ => sine.at(q),
                        };
                        b = a;
                    }
                }
                if y.lp[0] > 0.0 {
                    let c = y.lp[1] + (y.lp[0] - y.lp[1]) * s;
                    a = f1[0].step(a, c, y.q, RATE).0;
                    b = f1[1].step(b, c, y.q, RATE).0;
                }
                if y.bp[0] > 0.0 {
                    let c = y.bp[1] + (y.bp[0] - y.bp[1]) * s;
                    a = f1[0].step(a, c, y.q, RATE).1 * 1.6;
                    b = f1[1].step(b, c, y.q, RATE).1 * 1.6;
                }
                if y.hp > 0.0 {
                    a = f2[0].at(a, cut).2;
                    b = f2[1].at(b, cut).2;
                }
                if y.drive > 0.0 {
                    a = (a * (1.0 + y.drive * 3.0)).tanh();
                    b = (b * (1.0 + y.drive * 3.0)).tanh();
                }
                let g = env * gain * if y.trem[1] > 0.0 { 1.0 - y.trem[1] * (0.5 + 0.5 * sine.at(t * y.trem[0])) } else { 1.0 };
                *ol += a * g;
                r[start + i] += b * g;
            }
        }
    }
    if p.room[0] > 0.0 {
        let mut a = Room::new(RATE, 0.4 + p.room[1], 0.70 + 0.16 * p.room[1].min(1.0), 0.35, 0);
        let mut b = Room::new(RATE, 0.4 + p.room[1], 0.70 + 0.16 * p.room[1].min(1.0), 0.35, 7);
        for i in 0..n {
            let x = (l[i] + r[i]) * 0.5;
            let mut g = p.room[0];
            if p.gate > 0.0 {
                g *= (1.0 - ((i as f32 / RATE - p.gate) * 40.0).clamp(0.0, 1.0)) * 1.6;
            }
            l[i] += a.step(x) * g;
            r[i] += b.step(x) * g;
        }
    }
    // Loud but never clipped.
    for v in l.iter_mut().chain(r.iter_mut()) {
        *v = (*v * 1.15).tanh() * 0.9;
    }
    let last = (0..n).rev().find(|i| l[*i].abs() + r[*i].abs() > 0.0012).unwrap_or(0);
    let keep = (last + 200).min(n);
    for i in 0..200.min(keep) {
        let g = i as f32 / 200.0;
        l[keep - 1 - i] *= g;
        r[keep - 1 - i] *= g;
    }
    l.truncate(keep);
    r.truncate(keep);
    (l, r)
}
