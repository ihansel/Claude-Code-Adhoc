//! Keeps the picture smooth by giving up sharpness, and only when that helps.
//!
//! A long frame has many causes. A graphics card with too many pixels to fill
//! gets better with fewer of them; a 50 Hz screen, a phone saving its battery
//! or a busy processor does not. So every cut is a trial: if the frames did
//! not get shorter, the picture goes back to full size and is left alone.

/// Frames measured before a decision.
const WINDOW: usize = 40;
/// Frames ignored after the picture changes size.
const SETTLE: usize = 14;
const LEAST: f32 = 0.45;

#[derive(Clone, Debug)]
pub struct Pace {
    /// How much of the full picture is drawn, along each side.
    pub scale: f32,
    seen: Vec<f32>,
    skip: usize,
    /// Very long frames in a row.
    long: u32,
    /// Where the cutting began: the scale, the length of a frame, the cuts since.
    trial: Option<(f32, f32, u32)>,
    /// The shortest frame this screen has shown when pixels were not the matter.
    floor: f32,
    /// A scale that proved too much, and for how long that is remembered.
    top: (f32, f32),
    good: f32,
}

impl Default for Pace {
    fn default() -> Pace {
        Pace { scale: 1.0, seen: vec![], skip: 30, long: 0, trial: None, floor: 16.7, top: (9.0, 0.0), good: 0.0 }
    }
}

impl Pace {
    /// Takes the time since the last frame, in milliseconds. True if `scale` changed.
    pub fn watch(&mut self, dt: f32) -> bool {
        // Loading, or coming back to the page, is not slowness. One long frame
        // after another is.
        self.long = if dt > 140.0 { self.long + 1 } else { 0 };
        if dt > 140.0 && self.long < 4 {
            self.seen.clear();
            self.skip = SETTLE;
            return false;
        }
        if self.long >= 4 {
            self.skip = self.skip.min(2);
        }
        self.top.1 -= dt;
        if self.skip > 0 {
            self.skip -= 1;
            return false;
        }
        self.seen.push(dt);
        // Nobody should have to wait ten seconds for forty bad frames.
        let n = self.seen.len();
        if n < WINDOW && (n < 6 || self.seen.iter().sum::<f32>() < 1_200.0) {
            return false;
        }
        // Two hiccups are forgiven; a steady stumble counts.
        self.seen.sort_by(f32::total_cmp);
        let mid = &self.seen[..n - (n / 20).max(1)];
        let t = mid.iter().sum::<f32>() / mid.len() as f32;
        self.seen.clear();
        let slow = t > self.floor * 1.07;

        if let Some((from, was, cuts)) = self.trial {
            // Fewer pixels must buy at least part of what they would on a machine
            // that does nothing but fill them.
            let area = (self.scale / from).powi(2);
            if !slow || t < was * (1.0 - 0.4 * (1.0 - area)) {
                // It helped. Go on from here if there is further to go.
                self.trial = None;
                self.top = (from, 60_000.0);
                if !slow {
                    return false;
                }
            } else if cuts >= 3 || self.scale <= LEAST {
                // It did not. That is how fast this screen goes.
                self.trial = None;
                self.floor = was.max(self.floor);
                self.top = (9.0, 0.0);
                return self.set(from);
            } else {
                self.trial = Some((from, was, cuts + 1));
                return self.set(self.scale * 0.82);
            }
        }
        if slow {
            self.good = 0.0;
            if self.scale <= LEAST {
                return false;
            }
            self.trial = Some((self.scale, t, 1));
            let k = (self.floor / t).sqrt().clamp(0.74, 0.92);
            return self.set(self.scale * k);
        }
        // Good for a while: try a little more, but not what failed just now.
        self.good += t * n as f32;
        if self.good > 9_000.0 && self.scale < 1.0 {
            let up = (self.scale * 1.12).min(1.0);
            if self.top.1 <= 0.0 || up < self.top.0 * 0.985 {
                self.good = 0.0;
                return self.set(up);
            }
        }
        false
    }

    fn set(&mut self, s: f32) -> bool {
        let s = s.clamp(LEAST, 1.0);
        let changed = s != self.scale;
        self.scale = s;
        self.skip = SETTLE;
        changed
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A machine: how long the pixels take at full size, everything else, and
    /// how often the screen can show a frame.
    fn run(px: f32, rest: f32, screen: f32, secs: f32) -> (Pace, f32, u32) {
        let (mut p, mut t, mut n) = (Pace::default(), 0.0, 0);
        let (mut debt, mut sum, mut frames) = (0.0f32, 0.0, 0.0);
        while t < secs * 1000.0 {
            let work = px * p.scale * p.scale + rest;
            // Frames wait for the screen, and what is left over is carried on.
            debt += work;
            let beats = (debt / screen).ceil().max(1.0);
            let dt = beats * screen;
            debt = (debt - dt).max(-screen * 0.9);
            t += dt;
            n += p.watch(dt) as u32;
            if t > secs * 800.0 {
                sum += dt;
                frames += 1.0;
            }
        }
        (p, sum / frames, n)
    }

    #[test]
    fn a_fast_machine_is_left_alone() {
        for hz in [60.0, 75.0, 120.0, 144.0] {
            let (p, _, n) = run(5.0, 1.0, 1000.0 / hz, 120.0);
            assert_eq!((p.scale, n), (1.0, 0), "{hz} Hz");
        }
    }
    #[test]
    fn a_slow_card_gets_a_smaller_picture_and_smooth_motion() {
        for px in [19.0, 26.0, 40.0, 60.0] {
            let (p, t, n) = run(px, 1.5, 1000.0 / 60.0, 120.0);
            assert!(t < 18.8, "{px} ms of pixels: a frame takes {t:.1} ms at {:.2}", p.scale);
            assert!(px * p.scale * p.scale > 6.0, "{px} ms: cut too far, to {:.2}", p.scale);
            assert!(n < 24, "{px} ms: changed {n} times in two minutes");
        }
    }
    #[test]
    fn a_hopeless_machine_is_helped_as_far_as_it_goes() {
        let (p, _, _) = run(430.0, 5.0, 1000.0 / 60.0, 30.0);
        assert_eq!(p.scale, LEAST);
    }
    #[test]
    fn a_slow_screen_is_not_a_slow_card() {
        // 50 Hz, and phones that save their battery at 30.
        for hz in [50.0, 30.0] {
            let (p, _, n) = run(5.0, 1.0, 1000.0 / hz, 60.0);
            assert_eq!(p.scale, 1.0, "{hz} Hz");
            assert!(n <= 4, "{hz} Hz: {n} changes");
        }
    }
    #[test]
    fn a_busy_processor_does_not_blur_the_picture() {
        let (p, _, _) = run(4.0, 24.0, 1000.0 / 60.0, 60.0);
        assert_eq!(p.scale, 1.0);
    }
    #[test]
    fn half_and_half_still_gets_there() {
        let (p, t, _) = run(8.0, 14.0, 1000.0 / 60.0, 120.0);
        assert!(p.scale < 1.0 && t < 18.8, "{t:.1} ms at {:.2}", p.scale);
    }
    #[test]
    fn hiccups_are_forgiven() {
        let mut p = Pace::default();
        for i in 0..6000 {
            p.watch(if i % 37 == 0 { 50.0 } else if i % 900 == 0 { 700.0 } else { 16.7 });
        }
        assert_eq!(p.scale, 1.0);
    }
}
