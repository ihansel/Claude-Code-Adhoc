//! The great lamp in a picture that is about it. Its light is cut out of the
//! page: inside there is paper and ink, outside the night goes on.
use crate::hud::ease;
use haymaker_forge::math::mix;
use std::f32::consts::{PI, TAU};

/// Where the light falls, in pixels of the page.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Ray {
    /// The lamp, which way it points (0 to the right, a quarter down) and half
    /// its spread.
    pub at: [f32; 4],
    /// How far it reaches; how much of a burst it is; 1 while the rest of the
    /// page has never seen it; 1 when it only crosses the sky.
    pub how: [f32; 4],
    /// Ticks into this turn, and how many turns went before. Below zero: dark.
    pub t: f32,
    pub turns: f32,
}

/// The parts of a turn: the light opens, stands full in our face, and closes.
const OPEN: f32 = 0.22;
const FULL: f32 = 0.42;
const SHUT: f32 = 0.62;

impl Ray {
    /// `t` ticks after it was lit. `turn` is ticks for one round and `half` half
    /// its spread. A `whole` one opens like a fan until it is all there is;
    /// others go over the picture like the hand of a clock.
    pub fn new(at: [f32; 2], t: f32, turn: f32, half: f32, whole: bool) -> Ray {
        let turn = turn.max(60.0);
        if t < 0.0 {
            // Nothing, and then for a blink the wick.
            let wick = if t > -26.0 && t < -20.0 || t > -12.0 { 0.0001 } else { 0.0 };
            return Ray { at: [at[0], at[1], 0.0, wick], how: [0.0, 0.0, 1.0, 0.0], t, turns: 0.0 };
        }
        let (turns, s) = ((t / turn).floor(), (t / turn).fract());
        let (a, h, mut far, mut burst);
        (far, burst) = (1500.0, 0.0);
        if s >= SHUT {
            // Behind its tower, on the clouds.
            let k = (s - SHUT) / (1.0 - SHUT);
            far = 640.0 * (k * PI).cos().abs().powf(0.8);
            a = if k < 0.5 { PI } else { 0.0 };
            h = half * (1.0 - 0.35 * (k * PI).sin());
        } else if whole {
            let k = if s < OPEN { (s / OPEN).powf(2.1) } else if s < FULL { 1.0 } else { 1.0 - ease((s - FULL) / (SHUT - FULL)) };
            a = if s < (OPEN + FULL) * 0.5 { 0.0 } else { PI };
            h = half + (PI + 0.1 - half) * k;
            burst = k;
        } else {
            let k = s / SHUT;
            a = PI * mix(k, ease(k), 0.6);
            h = half * (1.0 + 1.1 * (k * PI).sin());
        }
        let fresh = turns < 1.0 && s < (OPEN + FULL) * 0.5 && whole;
        Ray { at: [at[0], at[1], a.rem_euclid(TAU), h], how: [far, burst, fresh as i32 as f32, (s >= SHUT) as i32 as f32], t: s * turn, turns }
    }
    /// Ticks until it first stands full in our face.
    pub fn dawns(turn: f32) -> f32 {
        turn.max(60.0) * OPEN
    }
}
