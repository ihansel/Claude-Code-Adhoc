//! Sine and cosine that come out the same everywhere. `f32::sin` is whatever
//! the platform brings along, and the C library's and WebAssembly's differ in
//! the last bit of one value in eighty: enough for the same fight, played from
//! the same buttons, to end differently in the browser and on the bench.
//! Anything a fight depends on uses these. They only add, multiply and round
//! 64-bit floats, which is exact business on every machine.
//!
//! The method and its numbers are those of Arm's optimized routines (MIT), as
//! the C library uses them, so nothing changed on the bench when they came in.

const HALF_PI: f64 = 1.570_796_326_794_896_6;
/// A quarter turn in 24 bits of fraction, the other way round.
const PER_QUARTER: f64 = 10_680_707.430_881_744;
const SINE: [f64; 3] = [f64::from_bits(0xBFC5_5554_5995_A603), f64::from_bits(0x3F81_1076_0523_0BC4), f64::from_bits(0xBF29_94EB_3774_CF24)];
const COSINE: [f64; 5] = [1.0, f64::from_bits(0xBFDF_FFFF_FD0C_621C), f64::from_bits(0x3FA5_5553_E106_8F19), f64::from_bits(0xBF56_C087_E89A_359D), f64::from_bits(0x3EF9_9343_027B_F8C3)];
/// Four over pi, the bits of it, a byte further on in each.
const FOUR_OVER_PI: [u32; 24] = [
    0xa2, 0xa2f9, 0xa2f983, 0xa2f9836e, 0xf9836e4e, 0x836e4e44, 0x6e4e4415, 0x4e441529, 0x441529fc, 0x1529fc27, 0x29fc2757, 0xfc2757d1, 0x2757d1f5, 0x57d1f534, 0xd1f534dd, 0xf534ddc0, 0x34ddc0db, 0xddc0db62, 0xc0db6295, 0xdb629599, 0x6295993c, 0x95993c43, 0x993c4390, 0x3c439041,
];

/// Quarter turns, and what is left over.
fn quarters(x: f32) -> (i32, f64) {
    if x.abs() < 120.0 {
        let n = ((x as f64 * PER_QUARTER) as i32 + 0x80_0000) >> 24;
        return (n, x as f64 - n as f64 * HALF_PI);
    }
    // Far out only the bits of 4/pi will do that the exponent has not passed.
    let bits = x.to_bits();
    let from = ((bits >> 26) & 15) as usize;
    let m = ((bits & 0xff_ffff) | 0x80_0000) << ((bits >> 23) & 7);
    let high = m.wrapping_mul(FOUR_OVER_PI[from]) as u64;
    let (mid, low) = (m as u64 * FOUR_OVER_PI[from + 4] as u64, m as u64 * FOUR_OVER_PI[from + 8] as u64);
    let all = ((low >> 32) | (high << 32)).wrapping_add(mid);
    let n = all.wrapping_add(1 << 61) >> 62;
    let left = all.wrapping_sub(n << 62) as i64 as f64 * (HALF_PI / (1u64 << 62) as f64);
    if x < 0.0 { (-(n as i32), -left) } else { (n as i32, left) }
}

fn wave(x: f32, ahead: i32) -> f32 {
    if !x.is_finite() {
        return f32::NAN;
    }
    let (n, r) = quarters(x);
    let (n, q) = (n + ahead, r * r);
    let v = if n & 1 == 0 {
        let c = r * q;
        r + c * SINE[0] + c * q * (SINE[1] + q * SINE[2])
    } else {
        let f = q * q;
        COSINE[0] + q * COSINE[1] + f * COSINE[2] + f * q * (COSINE[3] + q * COSINE[4])
    };
    (if n & 2 == 0 { v } else { -v }) as f32
}

/// Of an angle in radians.
pub fn sin(x: f32) -> f32 {
    if x.abs() < 1.0 / 4096.0 { x } else { wave(x, 0) }
}
pub fn cos(x: f32) -> f32 {
    wave(x, 1)
}
pub fn tan(x: f32) -> f32 {
    sin(x) / cos(x)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Against 64 bits, which is as good as the truth here, and against values
    /// that both a browser and a bench have been seen to give.
    #[test]
    fn a_wave_is_a_wave_everywhere() {
        let mut worst = 0.0f64;
        for i in -400_000..400_000 {
            let x = i as f32 * 0.0137;
            for (a, b) in [(sin(x), (x as f64).sin()), (cos(x), (x as f64).cos())] {
                worst = worst.max((a as f64 - b).abs());
            }
        }
        assert!(worst < 6e-8, "off by {worst:e}");
        let mut h = 0xcbf2_9ce4_8422_2325u64;
        for i in 0..200_000 {
            let x = i as f32 * 0.0731 - 3000.0;
            for v in [sin(x), cos(x), tan(x)] {
                h = (h ^ v.to_bits() as u64).wrapping_mul(0x100_0000_01b3);
            }
        }
        assert_eq!(h, 0x4ea_0668_687c_2e66, "{h:x}");
        assert!(sin(f32::NAN).is_nan() && cos(f32::INFINITY).is_nan());
    }
}
