//! A thin hand-written binding to WebGL2. The browser side lives in
//! `web/glue.js`; objects are small integers handed out by it.

use haymaker_forge::mesh;

#[link(wasm_import_module = "gl")]
extern "C" {
    fn gl_program(v: *const u8, vl: usize, f: *const u8, fl: usize) -> u32;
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
    fn gl_resolve(t: u32, depth: i32);
    fn gl_snap(from: u32, to: u32, x: i32, y: i32, w: i32, h: i32, dx: i32, dy: i32, dw: i32, dh: i32);
    fn gl_state(blend: i32, depth: i32, write: i32, cull: i32, bias: i32);
    fn gl_geo(v: *const u8, vl: usize, i: *const u32, il: usize) -> u32;
    fn gl_geo_draw(g: u32, from: u32, n: u32);
    fn gl_geo_free(g: u32);
    fn gl_mesh(stride: i32, attrs: *const u8, n: usize, instanced: i32) -> u32;
    fn gl_mark(k: i32);
    fn gl_draw(mesh: u32, p: *const f32, len: usize, verts: i32, inst: i32);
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
    unsafe { gl_state(b as i32, 0, 0, 0, 0) }
}
/// Solid things.
pub fn solid(c: Cull, bias: f32) {
    unsafe { gl_state(0, 1, 1, c as i32, (bias * 2.0) as i32) }
}

/// What lies behind everything: only where nothing has been drawn.
pub fn backdrop() {
    unsafe { gl_state(0, 1, 0, 0, 0) }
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
        unsafe { gl_put(self.0, x as i32, y as i32, 0, w as i32, h as i32, px.as_ptr() as *const u8) }
    }
    pub fn put_grey(&self, w: usize, h: usize, px: &[u8]) {
        assert!(px.len() >= w * h);
        unsafe { gl_put(self.0, 0, 0, 0, w as i32, h as i32, px.as_ptr()) }
    }
    pub fn put_f(&self, w: usize, h: usize, px: &[[f32; 4]]) {
        assert!(px.len() >= w * h);
        unsafe { gl_put(self.0, 0, 0, 0, w as i32, h as i32, px.as_ptr() as *const u8) }
    }
    pub fn bind(&self, unit: u32) {
        unsafe { gl_bind(unit, self.0) }
    }
    pub fn free(&self) {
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
        let c = clear.unwrap_or([0.0; 4]);
        unsafe { gl_into(self.id, clear.is_some() as i32 | (depth as i32) << 1, c[0], c[1], c[2], c[3]) }
    }
    /// Draw over the settled picture, leaving its depth free to be read.
    pub fn over(&self) {
        unsafe { gl_into(self.id, 4, 0.0, 0.0, 0.0, 0.0) }
    }
    pub fn resolve(&self, depth: bool) {
        unsafe { gl_resolve(self.id, depth as i32) }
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
            unsafe { gl_target_free(self.id) }
        }
    }
}
/// Draw to the canvas itself.
pub fn canvas() {
    unsafe { gl_into(0, 1, 0.0, 0.0, 0.0, 1.0) }
}

/// Draw over what the canvas already shows.
pub fn canvas_over() {
    unsafe { gl_into(0, 0, 0.0, 0.0, 0.0, 1.0) }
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
    set: bool,
    v: [f32; 16],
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
    /// `defs` is a list of `#define` names; `inc` goes ahead of both stages.
    pub fn new(defs: &[&str], inc: &[&str], v: &str, f: &str) -> Program {
        let mut head = String::from("#version 300 es\nprecision highp float;\nprecision highp int;\nprecision highp sampler2DShadow;\n");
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
    pub fn on(&self) {
        unsafe { gl_use(self.id) }
    }
    /// Where a uniform lives, if it needs to be told `v`.
    fn news(&self, name: &'static str, v: &[f32]) -> Option<i32> {
        let s = &mut *self.slots.borrow_mut();
        let i = match s.all.get(s.next) {
            Some(q) if q.name == name => s.next,
            _ => s.all.iter().position(|q| q.name == name).unwrap_or_else(|| {
                s.all.push(Slot { name, loc: unsafe { gl_loc(self.id, name.as_ptr(), name.len()) }, set: false, v: [0.0; 16] });
                s.all.len() - 1
            }),
        };
        s.next = i + 1;
        let q = &mut s.all[i];
        if q.loc < 0 || (q.set && q.v[..v.len()] == *v) {
            return None;
        }
        q.set = true;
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
    /// A row of values. Only short rows are worth remembering.
    pub fn v4(&self, n: &'static str, v: &[[f32; 4]]) {
        if v.is_empty() {
            return;
        }
        if v.len() <= 4 {
            if let Some(l) = self.news(n, v.as_flattened()) {
                unsafe { gl_v4(l, v.as_ptr() as *const f32, v.len()) }
            }
            return;
        }
        // A NaN is equal to nothing, so a long row is always told anew.
        if let Some(l) = self.news(n, &[f32::NAN]) {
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
}
impl Geo {
    pub fn new(m: &mesh::Mesh) -> Geo {
        if m.i.is_empty() {
            return Geo::default();
        }
        let b = m.bytes();
        let mut at = [m.i.len() as u32; 4];
        at[0] = 0;
        for (a, c) in at[1..3].iter_mut().zip(&m.cuts) {
            *a = *c;
        }
        Geo { id: unsafe { gl_geo(b.as_ptr(), b.len(), m.i.as_ptr(), m.i.len()) }, at, levels: m.cuts.len().min(2) as u32 }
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
            let g = Geo { id: if c[2] > from { all.id } else { 0 }, at: [from, c[0].max(from), c[1].max(from), c[2]], levels: 2 };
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
            unsafe { gl_geo_draw(self.id, self.at[k], self.at[k + 1] - self.at[k]) }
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
            unsafe { gl_draw(self.id, self.data.as_ptr(), self.data.len(), v, i) }
        }
        self.data.clear();
    }
}
