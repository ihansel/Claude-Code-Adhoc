//! A thin hand-written binding to WebGL2. The browser side lives in
//! `web/glue.js`; objects are small integers handed out by it.

use crate::stats::{self, Pass};
use haymaker_forge::math::{v3, V3};
use haymaker_forge::mesh;
use std::cell::RefCell;

#[link(wasm_import_module = "gl")]
extern "C" {
    fn gl_program(v: *const u8, vl: usize, f: *const u8, fl: usize) -> u32;
    fn gl_program_free(p: u32);
    fn gl_use(p: u32);
    fn gl_loc(p: u32, n: *const u8, l: usize) -> i32;
    fn gl_f(loc: i32, n: i32, p: *const f32);
    fn gl_i(loc: i32, v: i32);
    fn gl_v4(loc: i32, p: *const f32, n: usize);
    fn gl_m4(loc: i32, p: *const f32);
    fn gl_tex(w: i32, h: i32, layers: i32, fmt: i32, linear: i32, wrap: i32, mips: i32) -> u32;
    fn gl_put(t: u32, x: i32, y: i32, layer: i32, w: i32, h: i32, p: *const u8);
    fn gl_free(t: u32);
    fn gl_bind(unit: u32, t: u32);
    fn gl_target(w: i32, h: i32, fmt: i32, samples: i32, depth: i32, linear: i32) -> u32;
    fn gl_target_free(t: u32);
    fn gl_target_tex(t: u32, i: i32) -> u32;
    fn gl_into(t: u32, what: i32, r: f32, g: f32, b: f32, a: f32);
    fn gl_view(x: i32, y: i32, w: i32, h: i32);
    fn gl_resolve(t: u32, depth: i32, h: i32);
    fn gl_snap(from: u32, to: u32, x: i32, y: i32, w: i32, h: i32, dx: i32, dy: i32, dw: i32, dh: i32);
    fn gl_state(blend: i32, depth: i32, write: i32, cull: i32, bias: i32);
    fn gl_geo(v: *const u8, vl: usize, i: *const u32, il: usize) -> u32;
    fn gl_geo_draw(g: u32, from: u32, n: u32);
    fn gl_geo_free(g: u32);
    fn gl_mesh(stride: i32, attrs: *const u8, n: usize, instanced: i32) -> u32;
    fn gl_mark(k: i32);
    fn gl_draw(mesh: u32, p: *const f32, len: usize, verts: i32, inst: i32);
}

/// What the card has been told already. Orders that would change nothing stop
/// here, on this side of the wall.
struct Card {
    program: u32,
    state: [i32; 5],
    bound: [u32; 16],
}
const FRESH: Card = Card { program: 0, state: [-1; 5], bound: [u32::MAX; 16] };
thread_local! {
    static CARD: RefCell<Card> = const { RefCell::new(FRESH) };
}
/// The card has been lost and there is a new one: it knows nothing, and every
/// number handed out by the old one is worth nothing.
pub fn forget() {
    CARD.set(FRESH);
}
fn state(s: [i32; 5]) {
    CARD.with_borrow_mut(|c| {
        if c.state != s {
            c.state = s;
            stats::add(|n| n.states += 1);
            unsafe { gl_state(s[0], s[1], s[2], s[3], s[4]) }
        }
    })
}
/// A freed texture leaves the units it was on.
fn unbind(t: u32) {
    CARD.with_borrow_mut(|c| c.bound.iter_mut().filter(|b| **b == t).for_each(|b| *b = u32::MAX))
}
fn into(id: u32, w: f32, h: f32, what: i32, c: [f32; 4]) {
    if what & 2 != 0 {
        // Depth can only be cleared where it may be written.
        CARD.with_borrow_mut(|c| c.state[2] = 1);
    }
    stats::add(|n| n.passes.push(Pass { w: w as u32, h: h as u32, ..Pass::default() }));
    unsafe { gl_into(id, what, c[0], c[1], c[2], c[3]) }
}
fn drew(tris: u32, quads: u32) {
    stats::add(|n| {
        n.draws += 1;
        n.tris += tris;
        n.quads += quads;
        if let Some(p) = n.passes.last_mut() {
            p.draws += 1;
            p.tris += tris + quads * 2;
        }
    })
}

#[derive(Clone, Copy, PartialEq)]
pub enum Blend {
    Off = 0,
    /// Premultiplied alpha; an alpha of zero adds.
    Over = 1,
    Max = 2,
    Mul = 3,
}
#[derive(Clone, Copy, PartialEq)]
pub enum Cull {
    None = 0,
    Back = 1,
    Front = 2,
}
/// Flat things: no depth, no culling.
pub fn blend(b: Blend) {
    state([b as i32, 0, 0, 0, 0])
}
/// Solid things.
pub fn solid(c: Cull, bias: f32) {
    state([0, 1, 1, c as i32, (bias * 2.0) as i32])
}

/// What lies behind everything: only where nothing has been drawn.
pub fn backdrop() {
    state([0, 1, 0, 0, 0])
}

#[derive(Clone, Copy, PartialEq)]
pub enum Fmt {
    Rgba8 = 0,
    Float = 1,
    Half = 2,
    Depth = 3,
    Grey = 4,
}

#[derive(Clone, Copy, Default, PartialEq)]
pub struct Tex(pub u32);
impl Tex {
    pub fn new(w: usize, h: usize, fmt: Fmt, linear: bool, wrap: bool) -> Tex {
        Tex(unsafe { gl_tex(w as i32, h as i32, 0, fmt as i32, linear as i32, wrap as i32, 0) })
    }
    pub fn mipped(w: usize, h: usize, fmt: Fmt) -> Tex {
        Tex(unsafe { gl_tex(w as i32, h as i32, 0, fmt as i32, 1, 0, 1) })
    }
    pub fn put(&self, x: usize, y: usize, w: usize, h: usize, px: &[[u8; 4]]) {
        assert!(px.len() >= w * h);
        stats::add(|n| n.texture += (w * h * 4) as u32);
        unsafe { gl_put(self.0, x as i32, y as i32, 0, w as i32, h as i32, px.as_ptr() as *const u8) }
    }
    pub fn put_grey(&self, w: usize, h: usize, px: &[u8]) {
        assert!(px.len() >= w * h);
        unsafe { gl_put(self.0, 0, 0, 0, w as i32, h as i32, px.as_ptr()) }
    }
    /// Fills whole rows, or the start of one, from row `y` on.
    pub fn put_f(&self, y: usize, w: usize, h: usize, px: &[[f32; 4]]) {
        assert!(px.len() >= w * h);
        stats::add(|n| n.texture += (w * h * 16) as u32);
        unsafe { gl_put(self.0, 0, y as i32, 0, w as i32, h as i32, px.as_ptr() as *const u8) }
    }
    pub fn bind(&self, unit: u32) {
        CARD.with_borrow_mut(|c| {
            if std::mem::replace(&mut c.bound[unit as usize], self.0) != self.0 {
                stats::add(|n| n.binds += 1);
                unsafe { gl_bind(unit, self.0) }
            }
        })
    }
    pub fn free(&self) {
        unbind(self.0);
        unsafe { gl_free(self.0) }
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum Depth {
    None = 0,
    Plain = 1,
    Compare = 2,
}
#[derive(Clone, Copy, Default)]
pub struct Target {
    id: u32,
    pub tex: Tex,
    pub depth: Tex,
    pub w: f32,
    pub h: f32,
}
impl Target {
    pub fn new(w: usize, h: usize, fmt: Option<Fmt>, samples: i32, depth: Depth, linear: bool) -> Target {
        unsafe {
            let id = gl_target(w as i32, h as i32, fmt.map(|f| f as i32).unwrap_or(-1), samples, depth as i32, linear as i32);
            Target { id, tex: Tex(gl_target_tex(id, 0)), depth: Tex(gl_target_tex(id, 1)), w: w as f32, h: h as f32 }
        }
    }
    pub fn begin(&self, clear: Option<[f32; 4]>, depth: bool) {
        into(self.id, self.w, self.h, clear.is_some() as i32 | (depth as i32) << 1, clear.unwrap_or([0.0; 4]))
    }
    /// Draw over the settled picture, leaving its depth free to be read.
    pub fn over(&self) {
        into(self.id, self.w, self.h, 4, [0.0; 4])
    }
    /// Every pixel of it is about to be painted over: what it held need not be
    /// fetched first.
    pub fn fresh(&self) {
        into(self.id, self.w, self.h, 8, [0.0; 4])
    }
    /// Settles the picture so that it can be read, and its depth too if that is
    /// wanted; otherwise the depth is let go.
    pub fn resolve(&self, depth: bool) {
        self.resolve_foot(depth, self.h as usize)
    }
    /// The same for the lowest `h` rows of it.
    pub fn resolve_foot(&self, depth: bool, h: usize) {
        unsafe { gl_resolve(self.id, depth as i32, (h as i32).min(self.h as i32)) }
    }
    /// Takes a copy of a window of the canvas: its left, foot, width and height
    /// there, and the window it goes into here.
    pub fn snap(&self, from: [usize; 4], to: [usize; 4]) {
        let ([x, y, w, h], [a, b, c, d]) = (from.map(|v| v as i32), to.map(|v| v as i32));
        unsafe { gl_snap(0, self.id, x, y, w, h, a, b, c, d) }
    }
    /// Copies another picture over this one, stretched to fit.
    pub fn copy(&self, from: &Target) {
        unsafe { gl_snap(from.id, self.id, 0, 0, from.w as i32, from.h as i32, 0, 0, self.w as i32, self.h as i32) }
    }
    pub fn free(&self) {
        if self.id != 0 {
            unbind(self.tex.0);
            unbind(self.depth.0);
            unsafe { gl_target_free(self.id) }
        }
    }
}
/// Draw to the canvas itself.
pub fn canvas(out: [f32; 2]) {
    into(0, out[0], out[1], 1, [0.0, 0.0, 0.0, 1.0])
}

/// Draw over what the canvas already shows.
pub fn canvas_over(out: [f32; 2]) {
    into(0, out[0], out[1], 0, [0.0; 4])
}
/// The parts of a frame, for the speed gauge. Their names are in `web/gauge.js`.
#[derive(Clone, Copy)]
pub enum Part {
    End = -1,
    Pose = 0,
    Faces = 1,
    Shadows = 2,
    Wet = 3,
    Street = 4,
    Ground = 5,
    People = 6,
    Lines = 7,
    Effects = 8,
    Glow = 9,
    Print = 10,
    Page = 11,
}
/// What follows belongs to this part of the frame. Costs nothing while nobody measures.
pub fn mark(k: Part) {
    match k {
        Part::Pose => stats::begin(),
        Part::End => stats::end(),
        _ => {}
    }
    unsafe { gl_mark(k as i32) }
}
/// Keeps to one window of the target.
pub fn view(x: usize, y: usize, w: usize, h: usize) {
    unsafe { gl_view(x as i32, y as i32, w as i32, h as i32) }
}

/// A uniform and what the card already holds in it.
struct Slot {
    name: &'static str,
    loc: i32,
    v: Vec<f32>,
}
#[derive(Default)]
struct Slots {
    all: Vec<Slot>,
    /// Uniforms are set in much the same order every time, so the next one
    /// wanted is nearly always the one after the last.
    next: usize,
}
pub struct Program {
    id: u32,
    slots: std::cell::RefCell<Slots>,
}
impl Program {
    /// `look` is a list of `#define` lines for every program, `defs` a list of
    /// names for this one; `inc` goes ahead of the fragment stage.
    pub fn new(look: &str, defs: &[&str], inc: &[&str], v: &str, f: &str) -> Program {
        let mut head = String::from("#version 300 es\nprecision highp float;\nprecision highp int;\nprecision highp sampler2DShadow;\n");
        head += look;
        for d in defs {
            head += &format!("#define {d}\n");
        }
        let v = format!("{head}{v}");
        head += include_str!("glsl/common.glsl");
        for i in inc {
            head += i;
        }
        let f = format!("{head}{f}");
        Program { id: unsafe { gl_program(v.as_ptr(), v.len(), f.as_ptr(), f.len()) }, slots: Default::default() }
    }
    /// A program in use takes its place in `Card` with it.
    pub fn free(&self) {
        CARD.with_borrow_mut(|c| if c.program == self.id { c.program = 0 });
        unsafe { gl_program_free(self.id) }
    }
    pub fn on(&self) {
        CARD.with_borrow_mut(|c| {
            if std::mem::replace(&mut c.program, self.id) != self.id {
                stats::add(|n| n.programs += 1);
                unsafe { gl_use(self.id) }
            }
        })
    }
    /// Where a uniform lives, if it needs to be told `v`.
    fn news(&self, name: &'static str, v: &[f32]) -> Option<i32> {
        let s = &mut *self.slots.borrow_mut();
        // The same words in the code are the same place in memory.
        let is = |q: &Slot| std::ptr::eq(q.name, name) || q.name == name;
        let i = match s.all.get(s.next) {
            Some(q) if is(q) => s.next,
            _ => s.all.iter().position(is).unwrap_or_else(|| {
                s.all.push(Slot { name, loc: unsafe { gl_loc(self.id, name.as_ptr(), name.len()) }, v: vec![] });
                s.all.len() - 1
            }),
        };
        s.next = i + 1;
        let q = &mut s.all[i];
        // A row may be told in part: the rest of it is as it was.
        let same = q.v.get(..v.len()) == Some(v);
        stats::add(|n| {
            n.asked += 1;
            if q.loc >= 0 && !same {
                n.uniforms += 1;
                n.words += v.len() as u32;
            }
        });
        if q.loc < 0 || same {
            return None;
        }
        if q.v.len() < v.len() {
            q.v.resize(v.len(), 0.0);
        }
        q.v[..v.len()].copy_from_slice(v);
        Some(q.loc)
    }
    fn put(&self, n: &'static str, v: &[f32]) {
        // By address: a number handed over by itself becomes an object to be
        // swept up later, and there are hundreds a frame.
        if let Some(l) = self.news(n, v) {
            unsafe { gl_f(l, v.len() as i32, v.as_ptr()) }
        }
    }
    pub fn f(&self, n: &'static str, v: f32) {
        self.put(n, &[v])
    }
    pub fn f2(&self, n: &'static str, v: [f32; 2]) {
        self.put(n, &v)
    }
    pub fn f3(&self, n: &'static str, v: [f32; 3]) {
        self.put(n, &v)
    }
    pub fn f4(&self, n: &'static str, v: [f32; 4]) {
        self.put(n, &v)
    }
    pub fn i(&self, n: &'static str, v: i32) {
        if let Some(l) = self.news(n, &[v as f32]) {
            unsafe { gl_i(l, v) }
        }
    }
    pub fn m(&self, n: &'static str, m: &[f32; 16]) {
        if let Some(l) = self.news(n, m) {
            unsafe { gl_m4(l, m.as_ptr()) }
        }
    }
    /// A row of values.
    pub fn v4(&self, n: &'static str, v: &[[f32; 4]]) {
        if v.is_empty() {
            return;
        }
        if let Some(l) = self.news(n, v.as_flattened()) {
            unsafe { gl_v4(l, v.as_ptr() as *const f32, v.len()) }
        }
    }
    /// Points a sampler at a unit and puts a texture there.
    pub fn tex(&self, n: &'static str, unit: u32, t: Tex) {
        t.bind(unit);
        self.i(n, unit as i32);
    }
}

/// A solid on the graphics card.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct Geo {
    id: u32,
    /// Where each level of detail starts, and where the last one ends.
    at: [u32; 4],
    levels: u32,
    /// The box it fills before anybody moves it.
    pub mid: V3,
    pub half: V3,
}
impl Geo {
    pub fn new(m: &mesh::Mesh) -> Geo {
        if m.i.is_empty() {
            return Geo::default();
        }
        let b = m.bytes();
        let (lo, hi) = m.v.iter().fold(([f32::MAX; 3], [f32::MIN; 3]), |(lo, hi), v| (std::array::from_fn(|i| lo[i].min(v.p[i])), std::array::from_fn(|i| hi[i].max(v.p[i]))));
        let (lo, hi) = (v3(lo[0], lo[1], lo[2]), v3(hi[0], hi[1], hi[2]));
        let mut at = [m.i.len() as u32; 4];
        at[0] = 0;
        for (a, c) in at[1..3].iter_mut().zip(&m.cuts) {
            *a = *c;
        }
        Geo { id: unsafe { gl_geo(b.as_ptr(), b.len(), m.i.as_ptr(), m.i.len()) }, at, levels: m.cuts.len().min(2) as u32, mid: (lo + hi) * 0.5, half: (hi - lo) * 0.5 }
    }
    /// The pieces of a mesh made by `Model::family`: what everybody shares,
    /// then what each has to himself. They live and are freed as one.
    pub fn pieces(m: &mesh::Mesh) -> (Geo, Vec<Geo>) {
        let all = Geo::new(m);
        if m.cuts.len() < 3 {
            return (all, vec![]);
        }
        let mut from = 0;
        let mut v = m.cuts.chunks_exact(3).map(|c| {
            let g = Geo { id: if c[2] > from { all.id } else { 0 }, at: [from, c[0].max(from), c[1].max(from), c[2]], levels: 2, ..all };
            from = c[2];
            g
        });
        (v.next().unwrap_or(all), v.collect())
    }
    pub fn draw(&self) {
        self.level(0);
    }
    /// Draws a coarser version: 0 is the finest, and past the last is the last.
    pub fn level(&self, k: u32) {
        let k = k.min(self.levels) as usize;
        if self.id != 0 {
            let n = self.at[k + 1] - self.at[k];
            if n > 0 {
                drew(n / 3, 0);
                unsafe { gl_geo_draw(self.id, self.at[k], n) }
            }
        }
    }
    pub fn free(&self) {
        if self.id != 0 {
            unsafe { gl_geo_free(self.id) }
        }
    }
}

/// A stream of vertices or instances. Attribute 0 of an instanced stream is
/// the unit quad.
pub struct Stream {
    id: u32,
    stride: usize,
    instanced: bool,
    pub data: Vec<f32>,
}
impl Stream {
    pub fn new(attrs: &[u8], instanced: bool) -> Stream {
        let stride = attrs.iter().map(|a| *a as usize).sum::<usize>();
        Stream { id: unsafe { gl_mesh(stride as i32, attrs.as_ptr(), attrs.len(), instanced as i32) }, stride, instanced, data: vec![] }
    }
    pub fn draw(&mut self) {
        let n = (self.data.len() / self.stride) as i32;
        if n > 0 {
            let (v, i) = if self.instanced { (4, n) } else { (n, 0) };
            drew(if i > 0 { 0 } else { n as u32 / 3 }, i as u32);
            stats::add(|s| s.buffer += self.data.len() as u32 * 4);
            unsafe { gl_draw(self.id, self.data.as_ptr(), self.data.len(), v, i) }
        }
        self.data.clear();
    }
}
