//! What a frame asks for: counted on this side of the wall, where every order
//! to the graphics card passes anyway. Always on, since adding to a number
//! costs less than asking whether to; `HM.cmd({do:'frame'})` and the speed
//! gauge read it.

use serde_json::{json, Value};
use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::RefCell;
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};

/// The usual allocator, with a tally.
struct Tally;
static TAKEN: AtomicU32 = AtomicU32::new(0);
static BYTES: AtomicU32 = AtomicU32::new(0);
fn count(n: usize) {
    TAKEN.fetch_add(1, Relaxed);
    BYTES.fetch_add(n as u32, Relaxed);
}
unsafe impl GlobalAlloc for Tally {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        count(l.size());
        System.alloc(l)
    }
    unsafe fn alloc_zeroed(&self, l: Layout) -> *mut u8 {
        count(l.size());
        System.alloc_zeroed(l)
    }
    unsafe fn realloc(&self, p: *mut u8, l: Layout, n: usize) -> *mut u8 {
        count(n);
        System.realloc(p, l, n)
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        System.dealloc(p, l)
    }
}
#[global_allocator]
static HEAP: Tally = Tally;

/// One target drawn into, from being entered to the next one.
#[derive(Clone, Default)]
pub struct Pass {
    pub w: u32,
    pub h: u32,
    pub draws: u32,
    pub tris: u32,
}
#[derive(Clone, Default)]
pub struct Frame {
    pub draws: u32,
    pub tris: u32,
    /// Flat shapes: glyphs, sparks, whole pages.
    pub quads: u32,
    pub programs: u32,
    pub binds: u32,
    pub states: u32,
    /// Uniforms told to the card, and how many were asked for: the difference
    /// was already there.
    pub uniforms: u32,
    pub asked: u32,
    /// Four bytes each.
    pub words: u32,
    pub buffer: u32,
    pub texture: u32,
    pub allocs: u32,
    pub alloc_bytes: u32,
    pub passes: Vec<Pass>,
}
thread_local! {
    static NOW: RefCell<Frame> = RefCell::default();
    static LAST: RefCell<Frame> = RefCell::default();
}
pub fn add(f: impl FnOnce(&mut Frame)) {
    NOW.with_borrow_mut(f)
}
/// A frame begins: whatever was done since the last one belonged to nobody.
pub fn begin() {
    add(|n| {
        n.passes.clear();
        *n = Frame { allocs: TAKEN.load(Relaxed), alloc_bytes: BYTES.load(Relaxed), passes: std::mem::take(&mut n.passes), ..Frame::default() };
    })
}
pub fn end() {
    add(|n| {
        n.allocs = TAKEN.load(Relaxed).wrapping_sub(n.allocs);
        n.alloc_bytes = BYTES.load(Relaxed).wrapping_sub(n.alloc_bytes);
        LAST.with_borrow_mut(|l| std::mem::swap(l, n));
    })
}
/// The last whole frame.
pub fn last() -> Value {
    LAST.with_borrow(|n| {
        let passes: Vec<Value> = n.passes.iter().filter(|p| p.draws > 0).map(|p| json!([p.w, p.h, p.draws, p.tris])).collect();
        json!({
            "draws": n.draws, "tris": n.tris, "quads": n.quads, "programs": n.programs, "binds": n.binds, "states": n.states,
            "uniforms": n.uniforms, "asked": n.asked, "uniform_bytes": n.words * 4, "buffer_bytes": n.buffer, "texture_bytes": n.texture,
            "allocs": n.allocs, "alloc_bytes": n.alloc_bytes, "passes": passes,
        })
    })
}
