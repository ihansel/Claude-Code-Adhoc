//! The frame: mirror, shadows, scene, bloom, grade, then the page on top.

use crate::art::*;
use crate::gl::*;
use haymaker_core::data::Mood;
use haymaker_forge::color::hex;
use haymaker_forge::math::*;

pub const W: f32 = 640.0;
pub const H: f32 = 360.0;
/// Screen row of the back edge of the walkable floor.
pub const FLOOR_Y: f32 = 218.0;
/// Screen row where the wall meets the ground.
pub const WALL_Y: f32 = 208.0;

#[derive(Clone, Copy, Debug)]
pub struct Light {
    pub at: [f32; 3],
    pub r: f32,
    pub c: [f32; 3],
}

/// One sprite on its way to the GPU.
#[derive(Clone, Copy, Debug)]
pub struct Quad {
    pub slot: Slot,
    pub pal: f32,
    pub x: f32,
    pub y: f32,
    pub flip: bool,
    pub scale: f32,
    pub z: f32,
    pub h: f32,
    pub flash: f32,
    pub alpha: f32,
    pub add: [f32; 3],
    pub glow: f32,
}
impl Quad {
    pub fn new(slot: Slot, pal: f32, x: f32, y: f32) -> Quad {
        Quad { slot, pal, x, y, flip: false, scale: 1.0, z: 0.0, h: 0.0, flash: 0.0, alpha: 1.0, add: [0.0; 3], glow: 0.0 }
    }
    fn push(&self, o: &mut Vec<f32>, y: f32, sy: f32, shear: [f32; 3]) {
        let s = &self.slot;
        if s.w < 1.0 {
            return;
        }
        let sx = if self.flip { -self.scale } else { self.scale };
        o.extend([self.x.round(), y.round(), sx, sy * self.scale, s.u, s.v, s.w, s.h, s.layer, self.pal, s.ox, s.oy]);
        o.extend([self.z, self.h, self.flash, self.alpha, self.add[0], self.add[1], self.add[2], 0.0, shear[0], shear[1], shear[2], self.glow]);
    }
}

/// Shapes the effects shader knows.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Sh {
    Halo = 0,
    Disc = 1,
    Ring = 2,
    Star = 3,
    Puff = 4,
    Streak = 5,
    Box = 6,
    Cone = 7,
    Burst = 8,
    Arc = 9,
    Zap = 10,
    Flame = 11,
    Diamond = 12,
}
#[derive(Clone, Copy, Debug)]
pub struct Prim {
    pub at: [f32; 2],
    pub half: [f32; 2],
    pub rot: f32,
    pub sh: Sh,
    pub seed: f32,
    pub add: f32,
    pub c: [f32; 4],
    pub p: f32,
    pub life: f32,
    pub glow: f32,
}
impl Prim {
    pub fn new(sh: Sh, x: f32, y: f32, w: f32, h: f32, c: [f32; 4]) -> Prim {
        Prim { at: [x, y], half: [w, h], rot: 0.0, sh, seed: 0.0, add: 0.0, c, p: 0.1, life: 0.0, glow: 0.0 }
    }
    pub fn push(&self, o: &mut Vec<f32>) {
        o.extend([self.at[0], self.at[1], self.half[0], self.half[1], self.rot, self.sh as i32 as f32, self.seed, self.add]);
        o.extend(self.c);
        o.extend([self.p, self.life, self.glow, 0.0]);
    }
}

/// A stage's mood in shader terms.
#[derive(Clone, Debug, Default)]
pub struct Tone {
    pub key: [f32; 3],
    pub key_dir: [f32; 3],
    pub amb: [f32; 3],
    pub rim: [f32; 3],
    pub rim_dir: [f32; 3],
    pub haze: [f32; 3],
    pub haze_amt: f32,
    pub sky: [[f32; 3]; 4],
    pub sat: f32,
    pub con: f32,
    pub wet: f32,
    pub rain: f32,
}
pub fn mul(c: [f32; 3], k: f32) -> [f32; 3] {
    [c[0] * k, c[1] * k, c[2] * k]
}
pub fn plus(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
impl Tone {
    pub fn of(m: &Mood) -> Tone {
        let h = |s: &str, d: &str| hex(if s.is_empty() { d } else { s });
        let dir = |d: [f32; 3], e: [f32; 3]| {
            let v = if d == [0.0; 3] { e } else { d };
            let v = v3(v[0], v[1], v[2]).norm();
            [v.x, v.y, v.z]
        };
        let sky = |i: usize| h(m.sky.get(i).map(|s| s.as_str()).unwrap_or(""), "#202848");
        let or1 = |v: f32| if v == 0.0 { 1.0 } else { v };
        Tone {
            key: h(&m.key, "#ffffff"),
            key_dir: dir(m.key_dir, [-0.4, 0.7, 0.6]),
            amb: h(&m.ambient, "#8088b0"),
            rim: h(&m.rim, "#80a0c0"),
            rim_dir: dir(m.rim_dir, [0.86, 0.34, -0.38]),
            haze: h(&m.haze, "#304060"),
            haze_amt: m.haze_amount,
            sky: [sky(0), sky(1), sky(2), sky(3)],
            sat: or1(m.saturation),
            con: or1(m.contrast),
            wet: m.wet,
            rain: m.rain,
        }
    }
}

/// Everything about a frame of the stage that is not UI.
#[derive(Default)]
pub struct View {
    pub cam: f32,
    pub shake: [f32; 2],
    pub t: f32,
    pub tone: Tone,
    pub lights: Vec<Light>,
    pub sprites: Vec<Quad>,
    /// Glows and beams between the wall and the cast.
    pub behind: Vec<Prim>,
    /// Marks on the floor.
    pub under: Vec<Prim>,
    pub over: Vec<Prim>,
    pub tris: Vec<f32>,
    pub fronts: Vec<Quad>,
    pub drift: f32,
    pub storm: bool,
    pub sky_kind: i32,
    pub sea: Option<[f32; 3]>,
    pub moon: f32,
    pub stars: f32,
    pub beam: [f32; 4],
    pub flash: f32,
    pub white: f32,
    pub danger: f32,
    pub kick: f32,
    pub grey: f32,
    pub tint: [f32; 3],
}

#[derive(Clone, Copy, Debug)]
pub struct UiQuad {
    pub at: [f32; 4],
    pub uv: [f32; 4],
    pub top: [f32; 4],
    pub bot: [f32; 3],
    pub slant: f32,
}
/// Layers of the page, drawn in order over the finished scene.
pub enum Page {
    Flat(Vec<UiQuad>),
    /// Forged sprites under the menu light rig.
    Art(Vec<Quad>, Vec<Light>),
    Fx(Vec<Prim>),
}

pub struct Gfx {
    p_sky: Program,
    p_flat: Program,
    p_sprite: Program,
    p_ground: Program,
    p_prim: Program,
    p_tri: Program,
    p_ui: Program,
    p_blur: Program,
    p_grade: Program,
    p_present: Program,
    full: Mesh,
    sprites: Mesh,
    prims: Mesh,
    tris: Mesh,
    ui: Mesh,
    scene: Target,
    mirror: Target,
    shade: Target,
    b1: Target,
    b2: Target,
    b3: Target,
    b4: Target,
    page: Target,
    pub font: Tex,
    pub out: [f32; 2],
    pub crt: f32,
    pub fade: ([f32; 3], f32),
}

impl Gfx {
    pub fn new() -> Gfx {
        let full = include_str!("glsl/full.vert");
        let (w, h) = (W as usize, H as usize);
        Gfx {
            p_sky: Program::new(full, include_str!("glsl/sky.frag")),
            p_flat: Program::new(full, include_str!("glsl/flat.frag")),
            p_sprite: Program::new(include_str!("glsl/sprite.vert"), include_str!("glsl/sprite.frag")),
            p_ground: Program::new(full, include_str!("glsl/ground.frag")),
            p_prim: Program::new(include_str!("glsl/prim.vert"), include_str!("glsl/prim.frag")),
            p_tri: Program::new(include_str!("glsl/tri.vert"), include_str!("glsl/tri.frag")),
            p_ui: Program::new(include_str!("glsl/ui.vert"), include_str!("glsl/ui.frag")),
            p_blur: Program::new(full, include_str!("glsl/blur.frag")),
            p_grade: Program::new(full, include_str!("glsl/grade.frag")),
            p_present: Program::new(full, include_str!("glsl/present.frag")),
            full: Mesh::new(&[4], true),
            sprites: Mesh::new(&[4, 4, 4, 4, 4, 4], true),
            prims: Mesh::new(&[4, 4, 4, 4], true),
            tris: Mesh::new(&[2, 4, 1], false),
            ui: Mesh::new(&[4, 4, 4, 4], true),
            scene: Target::new(w, h, 2, true),
            mirror: Target::new(w, h, 1, true),
            shade: Target::new(w, h, 1, true),
            b1: Target::new(w / 2, h / 2, 1, true),
            b2: Target::new(w / 2, h / 2, 1, true),
            b3: Target::new(w / 4, h / 4, 1, true),
            b4: Target::new(w / 4, h / 4, 1, true),
            page: Target::new(w, h, 1, true),
            font: Tex::default(),
            out: [W, H],
            crt: 0.0,
            fade: ([0.0; 3], 0.0),
        }
    }

    fn rect(&mut self, x0: f32, y0: f32, x1: f32, y1: f32) {
        self.full.data.extend([x0, y0, x1, y1]);
        self.full.draw();
    }

    fn lights(p: &Program, l: &[Light]) {
        let n = l.len().min(24);
        let a: Vec<[f32; 4]> = l[..n].iter().map(|l| [l.at[0], l.at[1], l.at[2], l.r]).collect();
        let c: Vec<[f32; 4]> = l[..n].iter().map(|l| [l.c[0], l.c[1], l.c[2], 0.0]).collect();
        p.i("uN", n as i32);
        p.v4("uL[0]", &a);
        p.v4("uC[0]", &c);
    }

    fn sprite_setup(&self, art: &Art, t: &Tone, cam: f32, flash: f32, lights: &[Light]) {
        let p = &self.p_sprite;
        p.on();
        art.atlas.bind(0);
        art.pals.bind(1);
        p.i("uAtlas", 0);
        p.i("uPal", 1);
        p.f2("uRes", [W, H]);
        p.f("uCam", cam);
        p.i("uMode", 0);
        p.f3("uKey", plus(t.key, [flash; 3]));
        p.f3("uKeyDir", t.key_dir);
        p.f3("uAmb", plus(t.amb, [flash * 0.5; 3]));
        p.f3("uRim", plus(t.rim, [flash * 0.8; 3]));
        p.f3("uRimDir", t.rim_dir);
        p.f3("uHaze", t.haze);
        p.f("uHazeAmt", 0.0);
        p.f("uLz", 0.0);
        p.f("uGain", 1.0);
        Self::lights(p, lights);
    }

    pub fn scene(&mut self, art: &Art, st: &StageArt, v: &View) {
        let cam = v.cam.round();
        let (sx, sy) = (v.shake[0].round(), v.shake[1].round());
        let t = &v.tone;
        let near = |x: f32, w: f32| x - cam < W + 40.0 && x + w - cam > -40.0;
        let walls: Vec<Quad> = st
            .walls
            .iter()
            .filter_map(|p| {
                let s = art.slot(p.set, 0);
                near(p.x - 20.0, s.w).then(|| Quad { z: -10.0, ..Quad::new(s, p.pal, p.x - cam + sx, WALL_Y + sy) })
            })
            .collect();
        let shift = |q: &Quad| Quad { x: q.x - cam + sx, y: q.y + sy, ..*q };

        // Mirror world.
        blend(Blend::Off);
        let base = mul(plus(t.sky[1], t.haze), 0.32);
        self.mirror.begin(Some([base[0] + v.flash * 0.2, base[1] + v.flash * 0.2, base[2] + v.flash * 0.25, 1.0]));
        self.sprite_setup(art, t, cam, v.flash, &v.lights);
        self.p_sprite.i("uMode", 1);
        self.p_sprite.f("uLz", 46.0);
        for q in &walls {
            q.push(&mut self.sprites.data, WALL_Y + sy, -1.0, [0.0; 3]);
        }
        self.sprites.draw();
        self.p_sprite.f("uLz", 0.0);
        for q in &v.sprites {
            let q = shift(q);
            q.push(&mut self.sprites.data, q.y + q.h, -1.0, [0.0; 3]);
        }
        self.sprites.draw();
        self.p_prim.on();
        self.p_prim.f2("uRes", [W, H]);
        self.p_prim.f("uT", v.t);
        blend(Blend::Over);
        for q in v.behind.iter().filter(|q| q.sh == Sh::Halo) {
            let y = WALL_Y + (WALL_Y - q.at[1]);
            Prim { at: [q.at[0] - cam + sx, y + sy], ..*q }.push(&mut self.prims.data);
        }
        for q in v.over.iter().filter(|q| q.add > 0.5) {
            let y = 2.0 * q.p.max(FLOOR_Y) - q.at[1];
            if q.life >= 0.0 && matches!(q.sh, Sh::Halo | Sh::Star | Sh::Burst) {
                Prim { at: [q.at[0] - cam + sx, y + sy], ..*q }.push(&mut self.prims.data);
            }
        }
        self.prims.draw();

        // Shadows.
        self.shade.begin(Some([0.0; 4]));
        blend(Blend::Max);
        self.sprite_setup(art, t, cam, 0.0, &[]);
        self.p_sprite.i("uMode", 2);
        let k = t.key_dir;
        let key = [-k[0] / k[1].max(0.3) * 0.7, -k[2] / k[1].max(0.3) * 0.24];
        for q in &v.sprites {
            if q.glow > 0.5 {
                continue;
            }
            let s = shift(q);
            let lift = (1.0 - q.h / 260.0).max(0.0) * q.alpha;
            s.push(&mut self.sprites.data, s.y, 1.0, [key[0], key[1], 0.50 * lift]);
            // The strongest lamp behind throws a second one forward.
            let mut best = (0.0, [0.0f32; 2]);
            for l in &v.lights {
                let (dx, dz) = (q.x - l.at[0], q.z - l.at[2]);
                let a = (1.0 - (dx * dx + dz * dz).sqrt() / (l.r * 1.35)).max(0.0) * l.c[0].max(l.c[1]).max(l.c[2]);
                if a > best.0 && l.at[1] > 40.0 {
                    best = (a, [clamp(dx / l.at[1], -1.5, 1.5) * 0.85, clamp(dz / l.at[1] * 0.62 + 0.08, -0.4, 0.66)]);
                }
            }
            if best.0 > 0.05 {
                s.push(&mut self.sprites.data, s.y, 1.0, [best.1[0], best.1[1], (best.0 * 1.5).min(0.85) * lift]);
            }
        }
        self.sprites.draw();
        self.p_prim.on();
        for q in &v.sprites {
            if q.glow > 0.5 {
                continue;
            }
            let k = (1.0 - q.h / 200.0).max(0.25);
            let w = (q.slot.w * 0.30 * q.scale).clamp(6.0, 40.0) * (0.6 + 0.4 * k);
            Prim::new(Sh::Halo, q.x - cam + sx, q.y + sy, w * 1.5, w * 0.42, [k * 1.6, 0.0, 0.0, 1.0]).push(&mut self.prims.data);
        }
        for q in self.prims.data.chunks_mut(16) {
            q[7] = 1.0;
        }
        self.prims.draw();

        // The scene proper.
        self.scene.begin(Some([0.0, 0.0, 0.0, 1.0]));
        blend(Blend::Off);
        let horizon = if v.sea.is_some() { 142.0 } else { 205.0 };
        let p = &self.p_sky;
        p.on();
        p.f2("uRes", [W, H]);
        for (n, c) in ["uS0", "uS1", "uS2", "uS3"].into_iter().zip(t.sky) {
            p.f3(n, c);
        }
        p.f("uT", v.t);
        p.f("uMoon", v.moon);
        p.f("uStars", v.stars);
        p.f("uCam", cam + v.drift * 0.2);
        p.f("uFlash", v.flash);
        p.f("uHorizon", horizon);
        p.i("uKind", v.sky_kind);
        p.i("uSea", v.sea.is_some() as i32);
        p.f3("uSeaCol", v.sea.unwrap_or_default());
        p.f3("uRimC", t.rim);
        p.f3("uBeamC", [1.0, 0.93, 0.70]);
        p.f4("uBeam", v.beam);
        self.rect(0.0, 0.0, W, WALL_Y + 12.0);
        for (texs, par, bottom, fade) in [(&st.far, 0.16, if st.water { 208.0 } else { 194.0 }, 0.62), (&st.mid, 0.38, 208.0, 0.34)] {
            for tex in texs {
                let p = &self.p_flat;
                p.on();
                p.f2("uRes", [W, H]);
                tex.bind(0);
                p.i("uTex", 0);
                p.f3("uHaze", t.haze);
                p.f("uScroll", (cam * par + v.drift * par * 1.8).round());
                p.f("uFade", fade * (0.6 + t.haze_amt * 0.8));
                p.f("uFlash", v.flash);
                let top = bottom - 220.0 + sy;
                p.f("uTop", top);
                self.rect(0.0, top.max(0.0), W, bottom + sy);
            }
        }
        self.sprite_setup(art, t, cam, v.flash, &v.lights);
        self.p_sprite.f("uLz", 46.0);
        self.p_sprite.f("uHazeAmt", 0.10 * t.haze_amt);
        self.p_sprite.f("uGain", 0.86);
        for q in &walls {
            q.push(&mut self.sprites.data, q.y, 1.0, [0.0; 3]);
        }
        self.sprites.draw();
        // Ground.
        let p = &self.p_ground;
        p.on();
        p.f2("uRes", [W, H]);
        st.albedo.bind(0);
        st.normal.bind(1);
        self.mirror.tex[0].bind(2);
        self.shade.tex[0].bind(3);
        for (i, n) in ["uGA", "uGN", "uMirror", "uShade"].into_iter().enumerate() {
            p.i(n, i as i32);
        }
        p.f3("uKey", t.key);
        p.f3("uAmb", t.amb);
        p.f3("uHaze", t.haze);
        p.f3("uRim", t.rim);
        p.f("uCam", cam - sx);
        p.f("uT", v.t);
        p.f("uRain", t.rain);
        p.f("uTop", WALL_Y + sy);
        p.f("uFlash", v.flash);
        p.f("uLen", st.len.max(1.0));
        p.f("uWet", st.water as i32 as f32);
        Self::lights(p, &v.lights);
        self.rect(0.0, WALL_Y + sy, W, H.min(WALL_Y + 152.0 + sy));

        blend(Blend::Over);
        self.p_prim.on();
        for q in v.behind.iter().chain(&v.under) {
            Prim { at: [q.at[0] - cam + sx, q.at[1] + sy], ..*q }.push(&mut self.prims.data);
        }
        self.prims.draw();
        blend(Blend::Off);
        self.sprite_setup(art, t, cam, v.flash, &v.lights);
        for q in &v.sprites {
            let s = shift(q);
            s.push(&mut self.sprites.data, s.y - s.h, 1.0, [0.0; 3]);
        }
        self.sprites.draw();
        blend(Blend::Over);
        self.p_tri.on();
        self.p_tri.f2("uRes", [W, H]);
        self.tris.data.extend(&v.tris);
        for q in self.tris.data.chunks_mut(7) {
            q[0] += sx - cam;
            q[1] += sy;
        }
        self.tris.draw();
        self.p_prim.on();
        for q in &v.over {
            Prim { at: [q.at[0] - cam + sx, q.at[1] + sy], ..*q }.push(&mut self.prims.data);
        }
        self.prims.draw();
        blend(Blend::Off);
        self.p_sprite.on();
        self.p_sprite.i("uMode", 3);
        for q in &v.fronts {
            q.push(&mut self.sprites.data, q.y, 1.0, [0.0; 3]);
        }
        self.sprites.draw();
        self.finish(v);
    }

    fn blur(&mut self, from: Tex, to: Target, res: [f32; 2], step: [f32; 2], knee: f32) {
        to.begin(None);
        let p = &self.p_blur;
        p.on();
        from.bind(0);
        p.i("uTex", 0);
        p.f2("uRes", res);
        p.f2("uStep", step);
        p.f("uKnee", knee);
        self.rect(0.0, 0.0, res[0], res[1]);
    }

    fn finish(&mut self, v: &View) {
        blend(Blend::Off);
        let (h, q) = ([W / 2.0, H / 2.0], [W / 4.0, H / 4.0]);
        self.blur(self.scene.tex[1], self.b1, h, [1.0 / h[0], 0.0], 0.0);
        self.blur(self.b1.tex[0], self.b2, h, [0.0, 1.0 / h[1]], 0.0);
        self.blur(self.b2.tex[0], self.b3, q, [1.6 / q[0], 0.0], 0.0);
        self.blur(self.b3.tex[0], self.b4, q, [0.0, 1.6 / q[1]], 0.0);
        self.blur(self.b4.tex[0], self.b3, q, [2.6 / q[0], 0.0], 0.0);
        self.blur(self.b3.tex[0], self.b4, q, [0.0, 2.6 / q[1]], 0.0);
        self.page.begin(None);
        let p = &self.p_grade;
        p.on();
        self.scene.tex[0].bind(0);
        self.b2.tex[0].bind(1);
        self.b4.tex[0].bind(2);
        p.i("uScene", 0);
        p.i("uBloomA", 1);
        p.i("uBloomB", 2);
        p.f2("uRes", [W, H]);
        p.f3("uHaze", v.tone.haze);
        p.f("uSat", v.tone.sat);
        p.f("uCon", v.tone.con);
        p.f("uFlash", v.white);
        p.f("uDanger", v.danger);
        p.f2("uKick", [v.kick, 0.0]);
        p.f("uGrey", v.grey);
        p.f3("uTint", if v.tint == [0.0; 3] { [1.0; 3] } else { v.tint });
        p.f3("uFade", self.fade.0);
        p.f("uFadeAmt", self.fade.1);
        self.rect(0.0, 0.0, W, H);
    }

    /// Starts a page with no stage behind it.
    pub fn blank(&mut self, c: [f32; 3]) {
        self.page.begin(Some([c[0], c[1], c[2], 1.0]));
    }

    pub fn page(&mut self, art: &Art, tone: &Tone, layers: &[Page], t: f32) {
        self.page.begin(None);
        for l in layers {
            match l {
                Page::Flat(q) => {
                    blend(Blend::Over);
                    self.p_ui.on();
                    self.p_ui.f2("uRes", [W, H]);
                    self.font.bind(0);
                    self.p_ui.i("uFont", 0);
                    for q in q {
                        self.ui.data.extend(q.at);
                        self.ui.data.extend(q.uv);
                        self.ui.data.extend(q.top);
                        self.ui.data.extend(q.bot);
                        self.ui.data.push(q.slant);
                    }
                    self.ui.draw();
                }
                Page::Art(q, lights) => {
                    blend(Blend::Off);
                    self.sprite_setup(art, tone, 0.0, 0.0, lights);
                    for q in q {
                        q.push(&mut self.sprites.data, q.y, 1.0, [0.0; 3]);
                    }
                    self.sprites.draw();
                }
                Page::Fx(q) => {
                    blend(Blend::Over);
                    self.p_prim.on();
                    self.p_prim.f2("uRes", [W, H]);
                    self.p_prim.f("uT", t);
                    for q in q {
                        q.push(&mut self.prims.data);
                    }
                    self.prims.draw();
                }
            }
        }
    }

    pub fn present(&mut self) {
        canvas();
        blend(Blend::Off);
        let p = &self.p_present;
        p.on();
        self.page.tex[0].bind(0);
        p.i("uTex", 0);
        p.f2("uRes", self.out);
        p.f2("uOut", self.out);
        p.f("uCrt", self.crt);
        // The vertex shader wants the canvas size, the fragment shader the page's.
        let o = self.out;
        self.full.data.extend([0.0, 0.0, o[0], o[1]]);
        p.f2("uRes", o);
        p.f2("uSrc", [W, H]);
        self.full.draw();
    }
}
