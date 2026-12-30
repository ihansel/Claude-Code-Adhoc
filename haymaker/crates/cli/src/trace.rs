//! Two questions about the simulation that every change to it has to answer:
//! is it still the same fight, and what does a tick of it cost?
//!
//! `trace` boils whole fights down to one number each, over everything a
//! tick can be told by: every field of everybody, everything thrown and every
//! event. A rewrite that is only a rewrite leaves all of them as they were.

use haymaker_core::bot::Bot;
use haymaker_core::kit::Kit;
use haymaker_core::stage::{Entry, Phase};
use haymaker_core::*;
use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use std::fmt::Write;
use std::rc::Rc;
use std::time::Instant;

/// Counts what a thread asks the heap for. The count is per thread, so benches
/// on several cores do not see each other.
pub struct Counting;
thread_local! {
    static ASKED: Cell<(u64, u64)> = const { Cell::new((0, 0)) };
}
fn note(n: usize) {
    let _ = ASKED.try_with(|c| c.set((c.get().0 + 1, c.get().1 + n as u64)));
}
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        note(l.size());
        System.alloc(l)
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        System.dealloc(p, l)
    }
    unsafe fn realloc(&self, p: *mut u8, l: Layout, n: usize) -> *mut u8 {
        note(n);
        System.realloc(p, l, n)
    }
}
pub fn asked() -> (u64, u64) {
    ASKED.with(|c| c.get())
}

/// FNV-1a, fed by `write!`: no string is ever built.
struct Fnv(u64);
impl Write for Fnv {
    fn write_str(&mut self, s: &str) -> std::fmt::Result {
        for b in s.bytes() {
            self.0 = (self.0 ^ b as u64).wrapping_mul(0x100_0000_01b3);
        }
        Ok(())
    }
}

fn who(two: &[&str]) -> Vec<Entry> {
    two.iter().map(|h| Entry { fighter: h.to_string(), lives: 5, meter: 100.0, ..Entry::default() }).collect()
}

/// One stage from door to door, and what it boils down to.
pub fn trace(g: &Rc<GameData>, kits: &Rc<Vec<Kit>>, st: &str, two: &[&str], seed: u32, most: u64) -> (u64, u64, u64) {
    let mut w = World::new(g.clone(), kits.clone(), st, &who(two), seed);
    let mut b: Vec<Bot> = two.iter().enumerate().map(|(n, _)| Bot::new(0.8 - n as f32 * 0.2)).collect();
    // One that knows only what a player could, and one that knows every field: a
    // rewrite that moves fields about changes the second and never the first.
    let (mut seen, mut h) = (Fnv(0xcbf2_9ce4_8422_2325), Fnv(0xcbf2_9ce4_8422_2325));
    while w.run.phase != Phase::Done && !w.run.over && w.tick < most {
        let i: Vec<Input> = b.iter_mut().enumerate().map(|(n, b)| b.play(&w, n)).collect();
        w.step(&i);
        w.paused = false;
        for e in w.events.drain(..) {
            let _ = write!(seen, "{e:?}");
        }
        let _ = write!(seen, "{:x}", w.hash());
        // All of it now and then: Debug prints a float so that it reads back exactly.
        if w.tick % 16 == 0 {
            let _ = write!(h, "{:?}{:?}{:?}{:?}{:?}", w.actors, w.things, w.props, w.fires, w.rng);
        }
    }
    (seen.0, h.0, w.tick)
}

/// What a tick costs: time, and what it asks the heap for. The bot is timed
/// apart, because nobody has to have one.
#[derive(Default, Clone, Copy)]
pub struct Cost {
    pub ticks: u64,
    pub step: f64,
    pub bot: f64,
    pub worst: f64,
    pub asks: u64,
    pub bytes: u64,
    /// Ticks that asked for nothing at all.
    pub quiet: u64,
    pub crowd: u64,
}
pub fn cost(g: &Rc<GameData>, kits: &Rc<Vec<Kit>>, st: &str, two: &[&str], seed: u32) -> Cost {
    let mut w = World::new(g.clone(), kits.clone(), st, &who(two), seed);
    let mut b: Vec<Bot> = two.iter().enumerate().map(|(n, _)| Bot::new(0.8 - n as f32 * 0.2)).collect();
    let mut c = Cost::default();
    let mut i: Vec<Input> = vec![];
    while w.run.phase != Phase::Done && !w.run.over && w.tick < 60 * 60 * 8 {
        let t = Instant::now();
        i.clear();
        i.extend(b.iter_mut().enumerate().map(|(n, b)| b.play(&w, n)));
        c.bot += t.elapsed().as_secs_f64();
        let (n0, b0) = asked();
        let t = Instant::now();
        w.step(&i);
        let t = t.elapsed().as_secs_f64();
        let (n1, b1) = asked();
        w.paused = false;
        w.events.clear();
        c.ticks += 1;
        c.step += t;
        c.worst = c.worst.max(t);
        c.asks += n1 - n0;
        c.bytes += b1 - b0;
        c.quiet += (n1 == n0) as u64;
        c.crowd += w.foes().count() as u64;
    }
    c
}
