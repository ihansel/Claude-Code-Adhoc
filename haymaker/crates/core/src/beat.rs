//! Sixty ticks a second on a screen that shows as many frames as it likes.
//!
//! The world moves in ticks of a sixtieth of a second and the picture in
//! frames, and the picture may stand anywhere between the last two ticks. So
//! each frame has two questions: how many ticks are due, and how far between
//! the last two to draw.
//!
//! A tick is run as late as it can be: only when the picture needs it. At 60 Hz
//! that is one tick a frame, drawn as it is, with nothing held back; at 120 it
//! is half way there and then there. The clock a browser hands us shakes by up
//! to a millisecond, and a screen does not, so where the screen's own rate goes
//! evenly into sixty (or sixty into it) frames are counted instead of timed.

/// Milliseconds in a tick.
pub const TICK: f64 = 1000.0 / 60.0;
/// Frames the screen's rate is read off.
const SEEN: usize = 31;
/// A picture this much of a tick early is drawn as if it were on time.
const EARLY: f64 = 0.06;
/// The most ticks one frame may catch up. A machine too slow for that plays
/// slowly; it never falls further and further behind.
const MOST: f64 = 6.0;
/// A pause longer than this many milliseconds was no frame: a page brought back
/// or a stage being built. Nobody wants to have missed the part in between. Two
/// of them in a row are a machine that is that slow.
const PAUSE: f64 = 250.0;

#[derive(Clone, Debug, Default)]
pub struct Beat {
    /// Ticks the picture is ahead of the world: from -1, a tick just begun, to 0.
    owed: f64,
    seen: Vec<f64>,
    /// Ticks from one refresh of the screen to the next, where that is a whole
    /// number of them or a whole fraction of one.
    even: Option<f64>,
    skip: bool,
    /// The last frame was that long.
    long: bool,
}

impl Beat {
    /// Something took long that was not play: the next frame counts as one tick
    /// at most, however long it was in coming.
    pub fn forgive(&mut self) {
        self.skip = true;
    }
    /// A frame, `dt` milliseconds after the last. Says how many ticks to run
    /// before it is drawn, and how far to draw from the last but one to the last.
    pub fn frame(&mut self, dt: f64) -> (u32, f32) {
        let long = std::mem::replace(&mut self.long, dt > PAUSE);
        let on = if std::mem::take(&mut self.skip) || dt > PAUSE && !long {
            self.even.unwrap_or(1.0).min(1.0)
        } else {
            self.watch(dt);
            let raw = dt / TICK;
            // So many refreshes, if it is anywhere near a number of them.
            let whole = self.even.map(|e| (e, (raw / e).round().max(1.0))).filter(|(e, k)| (raw - e * k).abs() < e * 0.3);
            whole.map_or(raw, |(e, k)| {
                let grid = e.min(1.0);
                self.owed = (self.owed / grid).round() * grid;
                e * k
            })
        };
        self.owed += on.clamp(0.0, MOST);
        let mut n = 0;
        while self.owed > EARLY {
            self.owed -= 1.0;
            n += 1;
        }
        (n, (1.0 + self.owed).clamp(0.0, 1.0) as f32)
    }
    /// Reads the screen's rate off the shortest frames: the others are the same
    /// screen, missed once or twice.
    fn watch(&mut self, dt: f64) {
        if self.seen.len() == SEEN {
            self.seen.remove(0);
        }
        self.seen.push(dt);
        if self.seen.len() < 12 {
            return;
        }
        let mut v = self.seen.clone();
        v.sort_by(f64::total_cmp);
        let q = v[v.len() / 4];
        let near = v.iter().filter(|d| (q * 0.7..=q * 1.4).contains(*d));
        let (sum, n) = near.fold((0.0, 0.0), |(s, n), d| (s + d, n + 1.0));
        if q <= 0.0 {
            return;
        }
        let rate = sum / n / TICK;
        let whole = if rate < 1.0 { 1.0 / (1.0 / rate).round() } else { rate.round() };
        // Harder to leave than to enter, or it would dither at the edge.
        let far = if self.even == Some(whole) { 0.02 } else { 0.01 };
        self.even = ((rate / whole - 1.0).abs() < far && (1.0 / 6.0 - 1e-9..=MOST).contains(&whole)).then_some(whole);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What a screen shows: `hz` refreshes a second, a clock that is off by up
    /// to `shake` ms, and every `miss`-th refresh missed.
    struct Shown {
        /// Ticks a second.
        rate: f64,
        /// The most a step of the picture is off the time it stands for, in ms.
        judder: f64,
        /// From a key going down to the first frame moved by it, and to the one
        /// that shows it whole, in ms: the mean.
        late: [f64; 2],
    }
    fn screen(hz: f64, shake: f64, miss: usize) -> Shown {
        let (mut b, mut h) = (Beat::default(), 12345u64);
        let mut roll = || {
            h = h.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            (h >> 40) as f64 / (1u64 << 24) as f64
        };
        let p = 1000.0 / hz;
        let (mut at, mut clock, mut ticks, mut shown) = (0.0, 0.0, 0u64, 0.0);
        let (mut judder, mut late, mut keys) = (0.0f64, [0.0; 2], 0.0);
        let (mut waits, mut began): (Vec<(f64, u64, bool)>, _) = (vec![], None);
        for i in 0..(hz * 40.0) as usize {
            let k = if miss > 0 && i % miss == miss - 1 { 2.0 } else { 1.0 };
            let was = at;
            at += p * k;
            let now = at + (roll() - 0.5) * 2.0 * shake;
            // A key went down some time since the last frame.
            let key = was + roll() * p * k;
            let (n, part) = b.frame(now - clock);
            clock = now;
            if n > 0 {
                waits.iter_mut().filter(|w| w.1 == 0).for_each(|w| w.1 = ticks + 1);
                if i > 100 { waits.push((key, ticks + 1, false)); }
            } else if i > 100 {
                waits.push((key, 0, false));
            }
            ticks += n as u64;
            let s = ticks as f64 - 1.0 + part as f64;
            if i > 100 {
                began.get_or_insert((at, s));
                judder = judder.max(((s - shown) * TICK - p * k).abs());
            }
            shown = s;
            waits.retain_mut(|(key, tick, seen)| {
                if *tick == 0 { return true; }
                if !*seen && s > *tick as f64 - 1.0 + 1e-6 { *seen = true; late[0] += at - *key; keys += 1.0; }
                if s >= *tick as f64 - EARLY { late[1] += at - *key; return false; }
                true
            });
        }
        let (t0, s0) = began.unwrap();
        Shown { rate: (shown - s0) / (at - t0) * 1000.0, judder, late: [late[0] / keys, late[1] / keys] }
    }

    #[test]
    fn time_goes_by_at_the_same_rate_on_every_screen() {
        for hz in [24.0, 30.0, 50.0, 59.94, 60.0, 72.0, 75.0, 90.0, 100.0, 120.0, 144.0, 165.0, 240.0, 360.0] {
            for (shake, miss) in [(0.0, 0), (0.5, 0), (0.0, 7), (0.5, 40)] {
                let s = screen(hz, shake, miss);
                println!("{hz:>6} Hz, clock ±{shake} ms, a miss in {miss:>2}: {:.2} ticks/s, judder {:.2} ms, key {:.1} ms to first seen, {:.1} to all", s.rate, s.judder, s.late[0], s.late[1]);
                assert!((s.rate - 60.0).abs() < 0.13, "{hz} Hz: {} ticks a second", s.rate);
                // Counted screens do not shake at all, timed ones as much as the clock;
                // and nobody can count four milliseconds with half a one missing.
                let even = hz <= 120.0 && (hz / 60.0 % 1.0).min((60.0 / hz) % 1.0) < 0.002;
                let most = if even { 0.05 } else { shake * 2.0 + EARLY * TICK + 0.01 };
                assert!(s.judder <= most, "{hz} Hz ±{shake}, {miss}: {} ms of judder", s.judder);
            }
        }
    }
    #[test]
    fn sixty_is_drawn_as_it_is() {
        let mut b = Beat::default();
        for i in 0..600 {
            let dt = TICK + [0.4, -0.7, 0.3, 0.0][i % 4];
            let r = b.frame(dt);
            assert!(i < 12 || r == (1, 1.0), "frame {i}: {r:?}");
        }
        // One missed: two ticks at once, and the newest of them on the screen.
        assert_eq!(b.frame(TICK * 2.0), (2, 1.0));
        assert_eq!(b.frame(TICK), (1, 1.0));
    }
    #[test]
    fn a_slow_machine_plays_slowly_and_no_more() {
        let mut b = Beat::default();
        for _ in 0..200 {
            assert!(b.frame(190.0).0 <= 6);
        }
        assert!(b.frame(TICK).0 <= 2);
    }
    #[test]
    fn three_frames_a_second_are_no_pause() {
        let mut b = Beat::default();
        let n: u32 = (0..30).map(|_| b.frame(333.0).0).sum();
        assert!(n >= 29 * 6, "{n} ticks in ten seconds");
    }
    #[test]
    fn nobody_misses_what_happened_behind_a_loading_screen() {
        let mut b = Beat::default();
        (0..60).for_each(|_| { b.frame(TICK); });
        assert_eq!(b.frame(9_000.0), (1, 1.0));
        b.forgive();
        assert_eq!(b.frame(140.0), (1, 1.0));
    }
    #[test]
    fn a_window_dragged_to_another_screen_finds_its_feet() {
        let mut b = Beat::default();
        (0..100).for_each(|_| { b.frame(TICK); });
        let n: u32 = (0..1440).map(|_| b.frame(1000.0 / 144.0).0).sum();
        assert!((598..=602).contains(&n), "{n} ticks in ten seconds");
    }
}
