//! A thin hand-written binding to WebGL2. The browser side lives in
//! `web/glue.js`; objects are small integers handed out by it.

#[link(wasm_import_module = "gl")]
extern "C" {
    fn gl_program(v: *const u8, vl: usize, f: *const u8, fl: usize) -> u32;
    fn gl_use(p: u32);
    fn gl_loc(p: u32, n: *const u8, l: usize) -> i32;
    fn gl_f(loc: i32, n: i32, a: f32, b: f32, c: f32, d: f32);
    fn gl_i(loc: i32, v: i32);
    fn gl_v4(loc: i32, p: *const f32, n: usize);
    fn gl_tex(w: i32, h: i32, layers: i32, linear: i32, wrap: i32) -> u32;
    fn gl_put(t: u32, x: i32, y: i32, layer: i32, w: i32, h: i32, p: *const u8);
    fn gl_free(t: u32);
    fn gl_bind(unit: u32, t: u32);
    fn gl_target(w: i32, h: i32, n: i32, linear: i32) -> u32;
    fn gl_target_tex(t: u32, i: i32) -> u32;
    fn gl_into(t: u32, clear: i32, r: f32, g: f32, b: f32, a: f32);
    fn gl_mesh(stride: i32, attrs: *const u8, n: usize, instanced: i32) -> u32;
    fn gl_draw(mesh: u32, p: *const f32, len: usize, verts: i32, inst: i32);
    fn gl_blend(m: i32);
}

#[derive(Clone, Copy, PartialEq)]
pub enum Blend {
    Off = 0,
    /// Premultiplied alpha; an alpha of zero adds.
    Over = 1,
    Max = 2,
    Mul = 3,
}
pub fn blend(b: Blend) {
    unsafe { gl_blend(b as i32) }
}

#[derive(Clone, Copy, Default)]
pub struct Tex(pub u32);
impl Tex {
    pub fn new(w: usize, h: usize, layers: usize, linear: bool, wrap: bool) -> Tex {
        Tex(unsafe { gl_tex(w as i32, h as i32, layers as i32, linear as i32, wrap as i32) })
    }
    pub fn put(&self, x: usize, y: usize, layer: usize, w: usize, h: usize, px: &[[u8; 4]]) {
        assert!(px.len() >= w * h);
        unsafe { gl_put(self.0, x as i32, y as i32, layer as i32, w as i32, h as i32, px.as_ptr() as *const u8) }
    }
    pub fn bind(&self, unit: u32) {
        unsafe { gl_bind(unit, self.0) }
    }
    pub fn free(&self) {
        unsafe { gl_free(self.0) }
    }
}

#[derive(Clone, Copy, Default)]
pub struct Target {
    id: u32,
    pub tex: [Tex; 2],
}
impl Target {
    pub fn new(w: usize, h: usize, n: usize, linear: bool) -> Target {
        unsafe {
            let id = gl_target(w as i32, h as i32, n as i32, linear as i32);
            Target { id, tex: [Tex(gl_target_tex(id, 0)), Tex(if n > 1 { gl_target_tex(id, 1) } else { 0 })] }
        }
    }
    pub fn begin(&self, clear: Option<[f32; 4]>) {
        let c = clear.unwrap_or([0.0; 4]);
        unsafe { gl_into(self.id, clear.is_some() as i32, c[0], c[1], c[2], c[3]) }
    }
}
/// Draw to the canvas itself.
pub fn canvas() {
    unsafe { gl_into(0, 1, 0.0, 0.0, 0.0, 1.0) }
}

pub struct Program {
    id: u32,
    locs: std::cell::RefCell<std::collections::HashMap<&'static str, i32>>,
}
impl Program {
    pub fn new(v: &str, f: &str) -> Program {
        let head = "#version 300 es\nprecision highp float;\nprecision highp int;\nprecision highp sampler2DArray;\n";
        let common = include_str!("glsl/common.glsl");
        let v = format!("{head}{v}");
        let f = format!("{head}{common}{f}");
        Program { id: unsafe { gl_program(v.as_ptr(), v.len(), f.as_ptr(), f.len()) }, locs: Default::default() }
    }
    pub fn on(&self) {
        unsafe { gl_use(self.id) }
    }
    fn loc(&self, n: &'static str) -> i32 {
        *self.locs.borrow_mut().entry(n).or_insert_with(|| unsafe { gl_loc(self.id, n.as_ptr(), n.len()) })
    }
    pub fn f(&self, n: &'static str, v: f32) {
        unsafe { gl_f(self.loc(n), 1, v, 0.0, 0.0, 0.0) }
    }
    pub fn f2(&self, n: &'static str, v: [f32; 2]) {
        unsafe { gl_f(self.loc(n), 2, v[0], v[1], 0.0, 0.0) }
    }
    pub fn f3(&self, n: &'static str, v: [f32; 3]) {
        unsafe { gl_f(self.loc(n), 3, v[0], v[1], v[2], 0.0) }
    }
    pub fn f4(&self, n: &'static str, v: [f32; 4]) {
        unsafe { gl_f(self.loc(n), 4, v[0], v[1], v[2], v[3]) }
    }
    pub fn i(&self, n: &'static str, v: i32) {
        unsafe { gl_i(self.loc(n), v) }
    }
    pub fn v4(&self, n: &'static str, v: &[[f32; 4]]) {
        if !v.is_empty() {
            unsafe { gl_v4(self.loc(n), v.as_ptr() as *const f32, v.len()) }
        }
    }
}

/// A stream of vertices or instances. Attribute 0 of an instanced mesh is the
/// unit quad.
pub struct Mesh {
    id: u32,
    stride: usize,
    instanced: bool,
    pub data: Vec<f32>,
}
impl Mesh {
    pub fn new(attrs: &[u8], instanced: bool) -> Mesh {
        let stride = attrs.iter().map(|a| *a as usize).sum::<usize>();
        Mesh { id: unsafe { gl_mesh(stride as i32, attrs.as_ptr(), attrs.len(), instanced as i32) }, stride, instanced, data: vec![] }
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
