//! The frame: shadows, the mirror world, the scene in many samples, effects
//! that know how deep things are, bloom and grade.
//!
//! The world is in metres: X along the street, Y up, Z towards the viewer, and
//! the walkable floor starts at Z = 0. The lens is shifted rather than tilted,
//! so walls stay upright however high the camera hangs.

use crate::gl::*;
use crate::leaf::{Pane, CELL, FAR, SLOTS};
use haymaker_core::data::{Mood, Style};
use haymaker_forge::color::hex;
use haymaker_forge::math::*;
use haymaker_forge::skin::Mat;

/// The page is laid out on this grid whatever the real resolution.
pub const W: f32 = 640.0;
pub const H: f32 = 360.0;
/// World units (simulation "pixels") to metres.
pub const M: f32 = 1.0 / haymaker_forge::clip::PPM;
/// Floor depth is stretched a little so lanes read clearly.
pub const DEPTH: f32 = 0.030;
/// Where the walls stand.
pub const WALL_Z: f32 = -0.32;
/// Bones to a row of the bone texture, three texels each, and how many rows.
/// The shader finds a bone with a shift and a mask: see `body.vert`.
const BONES: usize = 128;
const ROWS: usize = 128;
pub const PALS: usize = 256;
pub const LAMPS: usize = 24;

pub fn world(x: f32, y: f32, z: f32) -> V3 {
    v3(x * M, y * M, z * DEPTH)
}
pub fn linear(c: [f32; 3]) -> [f32; 3] {
    c.map(|c| c * (c * (c * 0.305306011 + 0.682171111) + 0.012522878))
}
pub fn mul(c: [f32; 3], k: f32) -> [f32; 3] {
    [c[0] * k, c[1] * k, c[2] * k]
}
pub fn plus(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cam {
    /// What the middle of the picture rests on.
    pub at: V3,
    pub dist: f32,
    /// Swing round the target, radians.
    pub yaw: f32,
    /// Up and over it, radians. The street is always looked at level.
    pub pitch: f32,
    pub roll: f32,
    /// Lens: 1 for the street, more to bring things closer without moving.
    pub zoom: f32,
    /// How far the lens hangs above what it looks at, per metre away.
    pub slope: f32,
    /// Nothing nearer than this is seen, in metres.
    pub near: f32,
}
/// Focal length in half-heights, and the lens shift as a slope.
pub const FOCAL: f32 = 6.55;
const SLOPE: f32 = 0.335;
impl Cam {
    pub fn new(at: V3, dist: f32) -> Cam {
        Cam { at, dist, yaw: 0.0, pitch: 0.0, roll: 0.0, zoom: 1.0, slope: SLOPE, near: 1.5 }
    }
    /// Which way the lens is turned: right, up and back.
    pub fn turn(&self) -> M3 {
        M3::rot_y(self.yaw).mul(&M3::rot_x(-self.pitch))
    }
    pub fn eye(&self) -> V3 {
        self.at + self.turn().apply(v3(0.0, self.slope * self.dist, self.dist))
    }
    /// Column-major view-projection.
    pub fn matrix(&self, aspect: f32) -> [f32; 16] {
        let (near, far) = (self.near, 90.0f32);
        let (sr, cr) = self.roll.sin_cos();
        let r = self.turn();
        let (x, y, z) = (r.x * cr + r.y * sr, r.y * cr - r.x * sr, r.z);
        let e = self.eye();
        let t = v3(-x.dot(e), -y.dot(e), -z.dot(e));
        let f = FOCAL * self.zoom;
        let (a, b) = (f / aspect, f);
        let (p, q) = ((far + near) / (near - far), 2.0 * far * near / (near - far));
        let sh = f * self.slope;
        // The lens is shifted along the street's own up, however it is held.
        let (sx, sy) = (sh * sr / aspect, sh * cr);
        // Rows: x, y + shift * -z, depth, -z.
        let row = |v: V3, w: f32| [v.x, v.y, v.z, w];
        let rx = row(x * a - z * sx, t.x * a - t.z * sx);
        let ry = row(y * b - z * sy, t.y * b - t.z * sy);
        let rz = row(z * p, t.z * p + q);
        let rw = row(-z, -t.z);
        let mut m = [0.0; 16];
        for c in 0..4 {
            m[c * 4] = rx[c];
            m[c * 4 + 1] = ry[c];
            m[c * 4 + 2] = rz[c];
            m[c * 4 + 3] = rw[c];
        }
        m
    }
    /// The point `d` metres from the eye that lands at x, y on the page: -1 to 1,
    /// up and to the right.
    pub fn pane(&self, x: f32, y: f32, d: f32) -> V3 {
        let f = FOCAL * self.zoom;
        self.eye() + self.turn().apply(v3(x * W / H * d / f, (y / f - self.slope) * d, -d))
    }
    /// What the depth buffer says at this distance from the street.
    pub fn deep(&self, z: f32) -> f32 {
        let m = self.matrix(W / H);
        let e = self.at + v3(0.0, 1.0, 0.0);
        let f = |i: usize| m[i] * e.x + m[4 + i] * e.y + m[8 + i] * z + m[12 + i];
        f(2) / f(3) * 0.5 + 0.5
    }
    /// Where a point lands on the page, and page pixels per metre there.
    pub fn project(&self, p: V3) -> [f32; 3] {
        let m = self.matrix(W / H);
        let f = |i: usize| m[i] * p.x + m[4 + i] * p.y + m[8 + i] * p.z + m[12 + i];
        let w = f(3).max(0.1);
        [(f(0) / w * 0.5 + 0.5) * W, (0.5 - f(1) / w * 0.5) * H, FOCAL * self.zoom / w * H * 0.5]
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Light {
    pub at: V3,
    pub r: f32,
    /// Linear, may exceed one.
    pub c: [f32; 3],
    /// 1 shines only downwards.
    pub cone: f32,
}

/// A person or a thing.
#[derive(Clone, Copy, Debug)]
pub struct Body {
    pub geo: Geo,
    /// What only this one of a gang has on.
    pub wear: Geo,
    pub pal: f32,
    /// First bone row: now at 2r, a moment ago at 2r+1.
    pub row: usize,
    pub at: V3,
    pub scale: f32,
    pub side: f32,
    pub head: [f32; 4],
    pub mood: [f32; 4],
    pub gaze: [f32; 4],
    /// How far they stand in the dark, 0 to 1.
    pub dusk: f32,
    /// How far they belong to the crowd: ink and one colour, 0 to 1.
    pub frieze: f32,
    pub cast: [f32; 4],
    /// What a beating has left on them, one bit for each of `look::MARKS`.
    pub hurt: u32,
    /// Metres of flesh more than the sculpt has, below the chin.
    pub bulk: f32,
    pub tint: [f32; 4],
    pub glow: [f32; 4],
    pub fade: f32,
    pub smear: [f32; 2],
    /// How much bare paper is left around them, 0 to 1: what an inker does for
    /// whoever stands in front of a crowd.
    pub halo: f32,
    /// Outline weight; 0 for none.
    pub ink: f32,
    pub shadow: bool,
    /// Metres nearer to the eye than they stand, along the line of sight: the
    /// picture stays the same and they are in front of whoever is beside them.
    pub lead: f32,
    /// One of the heroes, or in the hand of one: the great lamp leaves them
    /// their colours.
    pub ours: bool,
}
impl Body {
    fn level(&self, k: u32) {
        self.geo.level(k);
        self.wear.level(k);
    }
    pub fn new(geo: Geo, pal: f32, row: usize, at: V3) -> Body {
        Body { geo, wear: Geo::default(), hurt: 0, bulk: 0.0, pal, row, at, scale: 1.0, side: 1.0, head: [0.0; 4], mood: [0.0; 4], gaze: [0.0; 4], dusk: 0.0, frieze: 0.0, halo: 0.0, cast: [1.0, 0.0, 1.0, 1.0], tint: [0.0; 4], glow: [0.0; 4], fade: 1.0, smear: [0.0; 2], ink: 1.0, shadow: true, lead: 0.0, ours: false }
    }
}
/// Everybody's bones for one frame, end to end: a crate has one, a person
/// sixty, and what is not there is not sent.
#[derive(Default)]
pub struct Bones {
    all: Vec<Mat>,
    /// For each pose, where its bones begin now, and as they were a tick ago.
    rows: Vec<[usize; 2]>,
    /// How many poses there are.
    pub n: usize,
}
impl Bones {
    pub fn clear(&mut self) {
        self.all.clear();
        self.rows.clear();
        self.n = 0;
    }
    pub fn push(&mut self, now: &[Mat], was: &[Mat]) -> usize {
        // Whoever has not moved is told once.
        let still = now == was;
        if self.all.len() + now.len() + if still { 0 } else { was.len() } > BONES * ROWS {
            return self.n.saturating_sub(1);
        }
        let at = self.all.len();
        self.all.extend_from_slice(now);
        let old = if still { at } else { self.all.len() };
        if !still {
            self.all.extend_from_slice(was);
        }
        self.rows.push([at, old]);
        self.n += 1;
        self.n - 1
    }
    fn pose(&self, row: usize) -> [&[Mat]; 2] {
        let Some([now, was]) = self.rows.get(row).copied() else { return [&[]; 2] };
        if now == was {
            let end = self.rows.get(row + 1).map_or(self.all.len(), |r| r[0]);
            return [&self.all[now..end]; 2];
        }
        [&self.all[now..was], &self.all[was..was * 2 - now]]
    }
    /// Where one bone of a pose is now.
    pub fn mat(&self, row: usize, bone: usize) -> Mat {
        self.pose(row)[0].get(bone).copied().unwrap_or_default()
    }
    /// The same pose, for another camera.
    pub fn copy(&mut self, from: &Bones, row: usize) -> usize {
        let [now, was] = from.pose(row);
        self.push(now, was)
    }
    /// A rigid thing: one bone.
    pub fn rigid(&mut self, r: &M3, at: V3, k: f32) -> usize {
        let m = [[r.x.x * k, r.y.x * k, r.z.x * k, at.x], [r.x.y * k, r.y.y * k, r.z.y * k, at.y], [r.x.z * k, r.y.z * k, r.z.z * k, at.z]];
        self.push(&[m], &[m])
    }
    /// How far at most any part of a body can have come since a tick ago, for
    /// one that fills this box before it is posed, in metres.
    fn moved(&self, row: usize, mid: V3, half: V3) -> f32 {
        let [now, was] = self.pose(row);
        if std::ptr::eq(now, was) {
            return 0.0;
        }
        let r2 = half.dot(half);
        let far = |(a, b): (&Mat, &Mat)| {
            let (mut turn, mut go) = (0.0, 0.0);
            for (a, b) in a.iter().zip(b) {
                let d: [f32; 4] = std::array::from_fn(|i| a[i] - b[i]);
                turn += d[0] * d[0] + d[1] * d[1] + d[2] * d[2];
                go += (d[0] * mid.x + d[1] * mid.y + d[2] * mid.z + d[3]).powi(2);
            }
            go.sqrt() + (turn * r2).sqrt()
        };
        now.iter().zip(was).map(far).fold(0.0, f32::max)
    }
    /// Sends them all, in whole rows.
    fn send(&self, to: Tex) {
        let whole = self.all.len() / BONES * BONES;
        if whole > 0 {
            to.put_f(0, BONES * 3, whole / BONES, self.all[..whole].as_flattened());
        }
        if whole < self.all.len() {
            to.put_f(whole / BONES, (self.all.len() - whole) * 3, 1, self.all[whole..].as_flattened());
        }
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
    /// A crown of water.
    Splash = 13,
    /// Shock wave lying on the ground.
    Wave = 14,
    Slash = 15,
    /// Speed lines closing on a point.
    Rays = 16,
    /// Falling water.
    Fall = 17,
    /// A wave breaking against something.
    Crest = 18,
    /// Steam from a vent.
    Jet = 19,
    /// A flake on the wind, with a little ink along one side so that a white
    /// one shows on paper.
    Flake = 20,
}
/// A flat shape that faces the lens. In the scene, places and sizes are metres;
/// on the page they are page pixels and depth is ignored.
#[derive(Clone, Copy, Debug)]
pub struct Prim {
    pub at: [f32; 3],
    pub half: [f32; 2],
    pub rot: f32,
    pub sh: Sh,
    pub seed: f32,
    /// 1 adds light, 0 covers.
    pub add: f32,
    pub c: [f32; 4],
    pub p: f32,
    pub life: f32,
    pub glow: f32,
    /// Lies on the floor instead of facing the lens.
    pub flat: bool,
}
impl Prim {
    pub fn new(sh: Sh, x: f32, y: f32, w: f32, h: f32, c: [f32; 4]) -> Prim {
        Prim { at: [x, y, 0.0], half: [w, h], rot: 0.0, sh, seed: 0.0, add: 0.0, c, p: 0.1, life: 0.0, glow: 0.0, flat: false }
    }
    pub fn on(sh: Sh, at: V3, w: f32, h: f32, c: [f32; 4]) -> Prim {
        Prim { at: [at.x, at.y, at.z], ..Prim::new(sh, 0.0, 0.0, w, h, c) }
    }
    pub fn push(&self, o: &mut Vec<f32>) {
        o.extend([self.at[0], self.at[1], self.at[2], self.flat as i32 as f32, self.half[0], self.half[1], self.rot, self.sh as i32 as f32]);
        o.extend(self.c);
        o.extend([self.p, self.life, self.glow, self.add + self.seed.fract().abs().min(0.999) * 0.5]);
    }
}

/// Finishes for flat shapes on the page.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Fin {
    Plain = 0,
    Glyph = 1,
    /// Halftone that thins towards the foot; `p` is its pitch.
    Dots = 2,
    /// One pass of a loaded brush.
    Brush = 3,
    /// A window onto the studio.
    Pic = 4,
    /// Soft at every edge.
    Soft = 5,
    /// Streaks; `p` rows of them.
    Speed = 6,
    /// A glossy bar; `p` lights its leading edge.
    Bar = 7,
}
#[derive(Clone, Copy, Debug)]
pub struct UiQuad {
    pub at: [f32; 4],
    pub uv: [f32; 4],
    pub top: [f32; 4],
    pub bot: [f32; 4],
    pub fin: Fin,
    pub slant: f32,
    pub p: f32,
    pub seed: f32,
}
/// Layers of the page, back to front.
pub enum Page {
    Flat(Vec<UiQuad>),
    Fx(Vec<Prim>),
    /// The panels printed so far.
    Leaf,
    /// Keeps the middle of what is on the page in a slot of the album.
    Keep(usize),
    /// Pictures from the album: the cut, the slot, how much too large it still
    /// is as it lands, how large it is printed and what is in its middle.
    Cuts(Vec<(Pane, usize, f32, f32, [f32; 2])>),
    /// The sheet that [`Gfx::lift`] took, this far through being turned.
    Sheet(f32),
}
/// One panel of a page being printed.
#[derive(Clone, Copy, Debug)]
pub struct Print {
    pub pane: Pane,
    /// How much of it the pen has reached.
    pub drawn: f32,
    /// How far people may step out of it, in pixels of a page 1080 high.
    pub burst: f32,
}

/// A stage's mood in shader terms, all linear.
#[derive(Clone, Debug, Default)]
pub struct Tone {
    pub key: [f32; 3],
    pub key_dir: [f32; 3],
    pub sky_light: [f32; 3],
    pub ground_light: [f32; 3],
    pub rim: [f32; 3],
    pub rim_dir: [f32; 3],
    pub haze: [f32; 3],
    pub haze_amt: f32,
    pub sky: [[f32; 3]; 4],
    pub sat: f32,
    pub con: f32,
    pub wet: f32,
    pub rain: f32,
    pub wind: f32,
    pub exposure: f32,
    pub page: [[f32; 3]; 5],
    /// Strength of the flat light people are printed under; 0 lights them as lit.
    pub flat: f32,
}
fn lerp3(a: [f32; 3], b: [f32; 3], k: f32) -> [f32; 3] {
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * k)
}
impl Tone {
    pub fn of(m: &Mood) -> Tone {
        let h = |s: &str, d: &str| linear(hex(if s.is_empty() { d } else { s }));
        let dir = |d: [f32; 3], e: [f32; 3]| {
            let v = if d == [0.0; 3] { e } else { d };
            let v = v3(v[0], v[1], v[2]).norm();
            [v.x, v.y, v.z]
        };
        let sky = |i: usize| h(m.sky.get(i).map(|s| s.as_str()).unwrap_or(""), "#202848");
        let or1 = |v: f32| if v == 0.0 { 1.0 } else { v };
        let amb = h(&m.ambient, "#8088b0");
        let haze = h(&m.haze, "#304060");
        Tone {
            key: mul(h(&m.key, "#ffffff"), 1.05),
            key_dir: dir([m.key_dir[0] * 1.5, m.key_dir[1], m.key_dir[2] * 0.62], [-0.4, 0.7, 0.6]),
            sky_light: plus(mul(amb, 1.15), mul(sky(2), 0.30)),
            ground_light: plus(mul(amb, 0.62), mul(haze, 0.30)),
            rim: mul(h(&m.rim, "#80a0c0"), 1.35),
            rim_dir: dir(m.rim_dir, [0.86, 0.34, -0.38]),
            haze,
            haze_amt: m.haze_amount,
            sky: [sky(0), sky(1), sky(2), sky(3)],
            sat: or1(m.saturation),
            con: or1(m.contrast),
            wet: m.wet,
            // Only water makes rings in a puddle and runs down a coat.
            rain: if m.fall.is_empty() || m.fall == "rain" { m.rain } else { 0.0 },
            wind: m.wind,
            exposure: 1.0,
            flat: 1.0,
            page: std::array::from_fn(|i| match m.page.get(i) {
                Some(c) => hex(c),
                None => {
                    let (amb, key, rim) = (hex(&m.ambient), hex(&m.key), hex(&m.rim));
                    match i {
                        0 => lerp3([0.05, 0.04, 0.07], amb, 0.06),
                        1 => lerp3(amb, [0.42, 0.50, 0.58], 0.35),
                        2 => lerp3(key, [0.76, 0.48, 0.24], 0.65),
                        3 => lerp3([0.94, 0.90, 0.80], key, 0.18),
                        _ => rim,
                    }
                }
            }),
        }
    }
}

/// A piece of scenery at its place.
#[derive(Clone, Copy, Debug)]
pub struct Placed {
    pub geo: Geo,
    pub at: V3,
    pub scale: f32,
    /// Extent along the street, metres.
    pub x: [f32; 2],
    /// Stands between the fight and the lens.
    pub front: bool,
    /// How far it goes down out of the picture while people fight behind it.
    pub sinks: f32,
    /// Turned about its own upright: cosine and sine.
    pub spin: [f32; 2],
    /// Turned in the picture, so that it stands still while the deck leans:
    /// cosine and sine, and the place it turns about.
    pub hang: [f32; 4],
    /// Goes by behind the deck, and lays no shadow on it.
    pub passes: bool,
}
impl Placed {
    /// Whether any of it can be on the page. `mirror` asks for the page of wet
    /// ground, where up is down.
    fn seen(&self, vp: &[f32; 16], mirror: bool) -> bool {
        // As `set.vert` puts it there, and how far the wind may carry it.
        let ([c, s], [hc, hs, x0, y0]) = (self.spin, self.hang);
        let half = self.geo.half + v3(1.0, 1.0, 1.0) * (0.25 / self.scale);
        let mut out = [true; 4];
        for i in 0..8 {
            let on = |bit: i32, h: f32| if i & bit != 0 { h } else { -h };
            let p = self.geo.mid + v3(on(1, half.x), on(2, half.y), on(4, half.z));
            let p = v3(p.x * c + p.z * s, p.y, p.z * c - p.x * s) * self.scale + self.at;
            let (x, y) = (p.x - x0, p.y - y0);
            let (x, y) = (x * hc - y * hs + x0, x * hs + y * hc + y0);
            let y = if mirror { -y } else { y };
            let f = |r: usize| vp[r] * x + vp[4 + r] * y + vp[8 + r] * p.z + vp[12 + r];
            let (x, y, w) = (f(0), f(1), f(3));
            for (o, past) in out.iter_mut().zip([x < -w, x > w, y < -w, y > w]) {
                *o &= past;
            }
        }
        !out.contains(&true)
    }
}
pub const UPRIGHT: [f32; 4] = [1.0, 0.0, 0.0, 0.0];
/// A distant layer: slides by `par` of the camera's travel, its foot on
/// `foot` (page pixels).
#[derive(Clone, Copy, Debug)]
pub struct Far {
    pub geo: Geo,
    pub par: f32,
    pub foot: f32,
    pub fade: f32,
    pub span: f32,
}

#[derive(Clone, Debug, Default)]
pub struct Floor {
    pub kind: i32,
    pub tone: [[f32; 3]; 6],
    pub seed: f32,
    pub kerb: f32,
    /// What lays its shadow over all of it: 0 nothing, 1 window, 2 crane, 3 rigging, 4 pillars.
    pub cast: i32,
    pub depth: f32,
    pub mark: [f32; 4],
    pub drift: f32,
    /// Where it ends, left and right, metres.
    pub brink: [f32; 2],
    /// Moving floors: from, to, back and front, metres; how far each has gone,
    /// and which way.
    pub belts: [[f32; 4]; 4],
    pub run: [f32; 4],
    pub way: [f32; 4],
    pub on: bool,
}

/// Everything about a frame that is not the page.
pub struct View {
    pub cam: Cam,
    pub shake: [f32; 2],
    pub t: f32,
    pub tone: Tone,
    pub lights: Vec<Light>,
    pub bones: Bones,
    pub bodies: Vec<Body>,
    pub sets: Vec<Placed>,
    pub far: Vec<Far>,
    pub floor: Floor,
    /// Water that has come in over the floor, and how high it stands, metres.
    pub flood: Option<(Floor, f32)>,
    pub fx: Vec<Prim>,
    /// Ribbon triangles: place, colour (premultiplied), across/along.
    pub ribbons: Vec<f32>,
    pub lamp: [[f32; 4]; 4],
    pub sky_kind: i32,
    pub sea: Option<[f32; 3]>,
    pub drift: f32,
    /// Where the moon or the sun stands on the page, and how big.
    pub moon: [f32; 3],
    pub stars: f32,
    pub beam: [f32; 4],
    pub flash: f32,
    pub white: f32,
    pub danger: f32,
    pub kick: f32,
    /// Ink and paper alone: on, sky as paper, hot colours kept.
    pub stark: [f32; 3],
    /// One colour more that such a page does not lose.
    pub hot: [f32; 3],
    /// A follow-spot on the page: middle and radii, for when the lights are out.
    pub spot: [f32; 4],
    /// The light a fight stands against: middle, foot, half its width, how strong.
    pub slab: [f32; 4],
    /// Which shape that light has: a place in `data::LIGHTS`.
    pub shape: f32,
    /// Where its shaft comes from, and whether they are.
    pub gloom: [f32; 2],
    /// An audience in front of it all: how high up the page their heads are, how
    /// far along the page is, and how cross they are.
    pub pit: [f32; 3],
    /// The great lamp going by: the left and right of its light on the page, 0
    /// to 1, and how much of it.
    pub sweep: [f32; 3],
    /// Where a lamp in somebody's hand is on the page, and how high up it the
    /// ground is that `sweep` is measured on; all 0 for the great lamp.
    pub wedge: [f32; 3],
    /// The great lamp in a picture about it.
    pub ray: crate::ray::Ray,
    /// The inks that are being painted over, and how far that has got.
    pub were: [[f32; 3]; 5],
    pub turn: f32,
    /// One panel of a page, in place of the whole of it.
    pub print: Option<Print>,
    pub grey: f32,
    pub tint: [f32; 3],
    pub punch: [f32; 4],
    /// The whole panel goes to one flat colour behind the figures.
    pub plate: Option<[f32; 3]>,
    /// Where scenery in front must open: page place and radius.
    pub cut: [f32; 3],
}
impl View {
    /// How high the water stands on a body, where it is drawn: whoever is drawn
    /// in front of the others is in front of the water as well, and has to be
    /// told where it is.
    fn pool(&self, b: &Body, eye: V3) -> f32 {
        let Some((g, h)) = &self.flood else { return -1e3 };
        if b.at.x < g.brink[0] || b.at.x > g.brink[1] {
            return -1e3;
        }
        let k = 1.0 - b.lead / (eye - b.at).len().max(1.0);
        eye.y + (h - eye.y) * k
    }
    /// How far forward the bodies about here are drawn that this belongs in front
    /// of, in metres: a spark has to come as far.
    fn ahead(&self, at: V3) -> f32 {
        self.bodies.iter().filter(|b| b.lead > 0.0 && (b.at.x - at.x).abs() < 0.9 && b.at.z < at.z + 0.35).map(|b| b.lead).fold(0.0, f32::max)
    }
}
impl Default for View {
    fn default() -> Self {
        View {
            cam: Cam::new(v3(4.0, 1.1, 1.77), 16.0),
            shake: [0.0; 2],
            t: 0.0,
            tone: Tone::default(),
            lights: vec![],
            bones: Bones::default(),
            bodies: vec![],
            sets: vec![],
            far: vec![],
            floor: Floor::default(),
            flood: None,
            fx: vec![],
            ribbons: vec![],
            plate: None,
            lamp: [[1.0; 4]; 4],
            sky_kind: 0,
            sea: None,
            drift: 0.0,
            moon: [0.0; 3],
            stars: 0.0,
            beam: [0.0; 4],
            flash: 0.0,
            white: 0.0,
            danger: 0.0,
            kick: 0.0,
            stark: [0.0; 3],
            hot: [0.0; 3],
            spot: [0.0, -9.0, 0.0, 0.0],
            slab: [0.0; 4],
            shape: 0.0,
            gloom: [0.5, 0.0],
            pit: [0.0; 3],
            sweep: [0.0; 3],
            wedge: [0.0; 3],
            ray: Default::default(),
            were: [[0.0; 3]; 5],
            turn: 1.0,
            print: None,
            grey: 0.0,
            tint: [1.0; 3],
            punch: [0.0; 4],
            cut: [0.0; 3],
        }
    }
}

struct Lit {
    shadow: [f32; 16],
    vp: [f32; 16],
    eye: V3,
    aspect: f32,
    /// Metres to a pixel, a metre away.
    px: f32,
    /// Metres to a unit of the page, a metre away: how small a thing is drawn.
    unit: f32,
}
impl Lit {
    /// How finely somebody needs to be drawn: full detail only when a
    /// millimetre of them is a third of a pixel or more.
    fn level(&self, b: &Body) -> u32 {
        let mm = self.px * (self.eye - b.at).len() / b.scale;
        (mm > 0.0030) as u32 + (mm > 0.0115) as u32
    }
}

/// Every program there is. They are built from the same text with the numbers
/// of a `Style` written into it.
struct Programs {
    p_sky: Program,
    p_body: Program,
    p_body_d: Program,
    p_body_i: Program,
    p_set: Program,
    p_set_d: Program,
    p_set_i: Program,
    p_floor: Program,
    p_prim: Program,
    p_ribbon: Program,
    p_down: Program,
    p_up: Program,
    /// The plain page, and the one with every trick in it.
    p_grade: [Program; 2],
    p_ui: Program,
    /// A sheet of paper, and a picture cut from the album.
    p_leaf: [Program; 2],
}
pub struct Gfx {
    look: Style,
    p: Programs,
    ui: Stream,
    pub font: Tex,
    film: Target,
    /// The page panels are printed on, the sheet being turned, the album.
    leaf: Target,
    sheet: Target,
    /// The page without the panel that is moving.
    under: Target,
    /// The light and the inks of the last picture, for what is drawn over it.
    shone: (crate::ray::Ray, [[f32; 3]; 5]),
    album: Target,
    full: Stream,
    floor: Stream,
    prims: Stream,
    ribbons: Stream,
    shadow: Target,
    mirror: Target,
    scene: Target,
    bloom: Vec<Target>,
    size: [usize; 2],
    bones: Tex,
    pub pals: Tex,
    /// Canvas size.
    pub out: [f32; 2],
    /// Render scale, 1 for every canvas pixel.
    pub scale: f32,
    pub fade: ([f32; 3], f32),
}

fn ortho(dir: V3, at: V3, ex: f32, ey: f32, ez: f32, px: f32) -> [f32; 16] {
    let z = dir.norm();
    let x = v3(0.0, 1.0, 0.0).cross(z).norm();
    let y = z.cross(x);
    // Whole texels only, or edges crawl as the street scrolls by.
    let snap = |v: f32, e: f32| {
        let s = 2.0 * e / px;
        (v / s).round() * s
    };
    let c = v3(snap(x.dot(at), ex), snap(y.dot(at), ey), z.dot(at));
    let mut m = [0.0; 16];
    for (i, (r, e, o)) in [(x, 1.0 / ex, c.x), (y, 1.0 / ey, c.y), (z, -1.0 / ez, c.z)].into_iter().enumerate() {
        m[i] = r.x * e;
        m[4 + i] = r.y * e;
        m[8 + i] = r.z * e;
        m[12 + i] = -o * e;
    }
    m[15] = 1.0;
    m
}

const SHADOW: usize = 2048;

impl Programs {
    fn new(look: &Style) -> Programs {
        let l = &defines(look);
        let full = include_str!("glsl/full.vert");
        let who = include_str!("glsl/who.glsl");
        let body = concat!(include_str!("glsl/who.glsl"), include_str!("glsl/body.vert"));
        let set = include_str!("glsl/set.vert");
        let depth = include_str!("glsl/depth.frag");
        let light = include_str!("glsl/light.glsl");
        let pat = include_str!("glsl/pattern.glsl");
        Programs {
            p_sky: Program::new(l, &["BACKDROP"], &[], full, include_str!("glsl/sky.frag")),
            p_body: Program::new(l, &["FACES"], &[who, light, pat], body, include_str!("glsl/body.frag")),
            p_body_d: Program::new(l, &["DEPTH"], &[], body, depth),
            p_body_i: Program::new(l, &[], &[who, light], body, include_str!("glsl/ink.frag")),
            p_set: Program::new(l, &[], &[light, pat], set, include_str!("glsl/set.frag")),
            p_set_d: Program::new(l, &["DEPTH"], &[], set, depth),
            p_set_i: Program::new(l, &[], &[light], set, include_str!("glsl/setink.frag")),
            p_floor: Program::new(l, &[], &[light], include_str!("glsl/floor.vert"), include_str!("glsl/floor.frag")),
            p_prim: Program::new(l, &[], &[], include_str!("glsl/prim.vert"), include_str!("glsl/prim.frag")),
            p_ribbon: Program::new(l, &[], &[], include_str!("glsl/ribbon.vert"), include_str!("glsl/ribbon.frag")),
            p_down: Program::new(l, &[], &[], full, include_str!("glsl/down.frag")),
            p_up: Program::new(l, &[], &[], full, include_str!("glsl/up.frag")),
            p_grade: [Program::new(l, &[], &[], full, include_str!("glsl/grade.frag")), Program::new(l, &["CUE"], &[], full, include_str!("glsl/grade.frag"))],
            p_leaf: [Program::new(l, &[], &[], full, include_str!("glsl/leaf.frag")), Program::new(l, &["CUT"], &[], full, include_str!("glsl/leaf.frag"))],
            p_ui: Program::new(l, &[], &[], include_str!("glsl/ui.vert"), include_str!("glsl/ui.frag")),
        }
    }
    fn all(&self) -> impl Iterator<Item = &Program> {
        let one = [&self.p_sky, &self.p_body, &self.p_body_d, &self.p_body_i, &self.p_set, &self.p_set_d, &self.p_set_i, &self.p_floor, &self.p_prim, &self.p_ribbon, &self.p_down, &self.p_up, &self.p_ui];
        one.into_iter().chain(&self.p_grade).chain(&self.p_leaf)
    }
}
/// The numbers of a look, as the shaders are told them.
fn defines(s: &Style) -> String {
    let row = |v: &[f32]| v.iter().map(|v| format!("{v:?}")).collect::<Vec<_>>().join(", ");
    let mut d = format!("#define INK vec3({})\n#define FLATS vec2({})\n#define VALUES {}\n", row(&s.ink), row(&s.flats), row(&s.values));
    for (k, v) in [("BLACK", s.black), ("GATHER", s.gather), ("MOTTLE", s.mottle), ("TOOTH", s.tooth), ("QUIET", s.quiet), ("GLOW_FROM", s.glow[0]), ("GLOW", s.glow[1])] {
        d += &format!("#define {k} float({v:?})\n");
    }
    if s.frame[1] > 0.0 {
        d += &format!("#define FRAME vec2({})\n", row(&s.frame));
    }
    if !s.comic {
        d += "#define PLAIN\n";
    }
    d
}

impl Gfx {
    pub fn new(look: &Style) -> Gfx {
        Gfx {
            look: look.clone(),
            p: Programs::new(look),
            ui: Stream::new(&[4, 4, 4, 4, 4], true),
            font: Tex::default(),
            leaf: Target::default(),
            sheet: Target::default(),
            under: Target::default(),
            shone: Default::default(),
            album: Target::default(),
            film: Target::default(),
            full: Stream::new(&[4], true),
            floor: Stream::new(&[4], true),
            prims: Stream::new(&[4, 4, 4, 4], true),
            ribbons: Stream::new(&[3, 4, 2], false),
            shadow: Target::new(SHADOW, SHADOW, None, 0, Depth::Compare, true),
            mirror: Target::default(),
            scene: Target::default(),
            bloom: vec![],
            size: [0; 2],
            bones: Tex::new(BONES * 3, ROWS, Fmt::Float, false, false),
            pals: Tex::new(256, PALS, Fmt::Rgba8, false, false),
            out: [W, H],
            scale: 1.0,
            fade: ([0.0; 3], 0.0),
        }
    }

    /// Waits for every program to be ready. While the curtain is still down
    /// nobody minds; in the middle of a fight it is a stumble.
    pub fn ready(&self) {
        self.p.all().for_each(|p| p.on());
    }

    /// Another look, from the next frame on.
    pub fn restyle(&mut self, look: &Style) {
        if self.look != *look {
            self.p.all().for_each(|p| p.free());
            self.p = Programs::new(look);
            self.look = look.clone();
            // Another number of samples wants other targets.
            self.size = [0; 2];
        }
    }

    fn fit(&mut self) {
        let k = clamp(self.scale, 0.3, 1.0);
        let s = [((self.out[0] * k) as usize).max(320), ((self.out[1] * k) as usize).max(180)];
        if s == self.size {
            return;
        }
        for t in self.bloom.iter().chain([&self.scene, &self.mirror]) {
            t.free();
        }
        self.size = s;
        // The sheets for panels as well: a super is no moment to go and fetch paper.
        let (w, h) = (self.out[0] as usize, self.out[1] as usize);
        Gfx::sized(&mut self.leaf, w, h);
        Gfx::sized(&mut self.sheet, w, h);
        let c = self.cell();
        Gfx::sized(&mut self.album, c[0] * 2, c[1] * SLOTS.div_ceil(2));
        let k = crate::studio::share(self.out[0] / W);
        self.stock((crate::studio::STRIP * k).ceil() as usize, 512);
        self.scene = Target::new(s[0], s[1], Some(Fmt::Half), self.look.samples, Depth::Plain, true);
        self.mirror = Target::new(s[0] / 2, s[1] / 2, Some(Fmt::Half), 0, Depth::Plain, true);
        self.bloom = (2..=5).map(|i| Target::new((s[0] >> i).max(2), (s[1] >> i).max(2), Some(Fmt::Half), 0, Depth::None, true)).collect();
    }

    fn quad(&mut self) {
        self.full.data.extend([0.0, 0.0, 1.0, 1.0]);
        self.full.draw();
    }

    fn light(&self, p: &Program, v: &View, l: &Lit) {
        let t = &v.tone;
        p.on();
        p.m("uVP", &l.vp);
        p.m("uShadowM", &l.shadow);
        p.tex("uPal", 0, self.pals);
        p.tex("uShadow", 2, self.shadow.depth);
        p.f3("uEye", [l.eye.x, l.eye.y, l.eye.z]);
        p.f("uPx", l.px);
        p.f("uUnit", l.unit);
        p.f3("uKey", t.key);
        p.f3("uKeyDir", t.key_dir);
        p.f3("uSky", t.sky_light);
        p.f3("uGround", t.ground_light);
        p.f3("uRim", mul(linear(t.page[3]), 0.85));
        p.f3("uWash", linear(t.page[1]));
        p.f3("uRimDir", t.rim_dir);
        p.f3("uHaze", t.haze);
        p.f4("uFog", [0.6, 9.0, 0.62 * t.haze_amt, 0.16 * t.haze_amt]);
        p.f("uT", v.t);
        p.f("uFlash", v.flash);
        p.f("uFlip", 1.0);
        p.f("uFlat", t.flat);
        p.f3("uSpot", linear(t.page[4]));
    }
    /// The lamps that matter most at a point.
    fn lamps(p: &Program, all: &[Light], at: V3, span: f32, most: usize) {
        // The strongest few, kept in order as they are found.
        let most = most.min(16);
        let (mut a, mut rank, mut n) = ([[[0.0f32; 4]; 2]; 16], [0.0f32; 16], 0);
        for l in all {
            let d = l.at - at;
            let d = v3((d.x.abs() - span).max(0.0), d.y, d.z).len();
            if d >= l.r * 1.25 {
                continue;
            }
            let k = (1.0 - d / l.r) * l.c[0].max(l.c[1]).max(l.c[2]);
            let mut i = n;
            while i > 0 && rank[i - 1] < k {
                i -= 1;
            }
            if i >= most {
                continue;
            }
            n = (n + 1).min(most);
            rank[i..n].rotate_right(1);
            a[i..n].rotate_right(1);
            rank[i] = k;
            a[i] = [[l.at.x, l.at.y, l.at.z, l.r], [l.c[0], l.c[1], l.c[2], l.cone]];
        }
        p.i("uN", n as i32);
        p.v4("uLamps[0]", a[..n].as_flattened());
    }

    /// All there is to say about one body, in one order. `lead` draws it nearer
    /// and smaller by the same share, so that only what is in front of what
    /// changes; its shade still falls where it stands, for which this gives the
    /// way into the light from there.
    fn who(p: &Program, bones: &Bones, b: &Body, pool: f32, lead: Option<&Lit>) -> Option<[f32; 16]> {
        let mut at = [b.at.x, b.at.y, b.at.z, b.scale];
        let mut shade = None;
        if let Some(l) = lead.filter(|_| b.lead > 0.0) {
            let k = 1.0 - b.lead / (l.eye - b.at).len().max(1.0);
            let to = l.eye + (b.at - l.eye) * k;
            at = [to.x, to.y, to.z, b.scale * k];
            // From there back to the real place, then into the light.
            let (s, o) = (1.0 / k, b.at - to * (1.0 / k));
            let mut m = l.shadow;
            for r in 0..4 {
                m[12 + r] += l.shadow[r] * o.x + l.shadow[4 + r] * o.y + l.shadow[8 + r] * o.z;
                for c in 0..3 {
                    m[c * 4 + r] *= s;
                }
            }
            shade = Some(m);
        }
        let [now, was] = bones.rows.get(b.row).copied().unwrap_or_default();
        // Nothing is dragged out behind a limb that is slower than this: see
        // `body.vert`, which then need not pose them a second time.
        let smear = if b.smear[0] > 0.0 && bones.moved(b.row, b.geo.mid, b.geo.half) > 0.044 { b.smear[0] } else { 0.0 };
        p.v4("uB[0]", &[
            at,
            b.head,
            b.mood,
            b.gaze,
            b.cast,
            b.tint,
            b.glow,
            [b.side, b.side, b.fade, b.bulk],
            [smear, b.smear[1], pool, b.pal],
            [b.dusk, b.frieze, b.ours as u32 as f32, b.hurt as f32],
            [now as f32, was as f32, 0.0, 0.0],
        ]);
        shade
    }
    fn piece(p: &Program, s: &Placed, ink: f32) {
        p.v4("uP[0]", &[[s.at.x, s.at.y, s.at.z, s.scale], s.hang, [s.spin[0], s.spin[1], ink, 0.0]]);
    }

    pub fn scene(&mut self, v: &View) {
        self.fit();
        let (w, h) = (self.size[0] as f32, self.size[1] as f32);
        let aspect = w / h;
        let mut vp = v.cam.matrix(aspect);
        // Shake moves the picture, not the world.
        for c in 0..4 {
            vp[c * 4] += v.shake[0] / W * 2.0 * vp[c * 4 + 3];
            vp[c * 4 + 1] -= v.shake[1] / H * 2.0 * vp[c * 4 + 3];
        }
        let t = &v.tone;
        let kd = v3(t.key_dir[0], t.key_dir[1], t.key_dir[2]);
        let half = 4.6 * v.cam.dist / 16.0 / v.cam.zoom.min(1.0) * 1.15;
        let mid = v3(v.cam.at.x, 1.4, 1.2);
        let shadow = ortho(kd, mid, half + 1.4, 4.4, 14.0, SHADOW as f32);
        let l = Lit { shadow, vp, eye: v.cam.eye(), aspect, px: 2.0 / (h * FOCAL * v.cam.zoom), unit: 2.0 / (H * FOCAL * v.cam.zoom) };
        v.bones.send(self.bones);
        let reach = half + 1.0;
        let mut sets: Vec<&Placed> = v.sets.iter().filter(|s| s.x[1] > v.cam.at.x - reach && s.x[0] < v.cam.at.x + reach).collect();
        sets.sort_by(|a, b| b.at.z.total_cmp(&a.at.z));

        mark(Part::Shadows);
        // Shadows.
        self.shadow.begin(None, true);
        solid(Cull::Back, 1.5);
        let p = &self.p.p_body_d;
        p.on();
        p.m("uVP", &shadow);
        p.tex("uBones", 1, self.bones);
        p.f("uFlip", 1.0);
        p.f4("uPen", [0.0; 4]);
        for b in v.bodies.iter().filter(|b| b.shadow && b.fade > 0.4) {
            solid(if b.side < 0.0 { Cull::Front } else { Cull::Back }, 1.5);
            Gfx::who(p, &v.bones, b, -1e3, None);
            b.level(2);
        }
        solid(Cull::Back, 1.5);
        let p = &self.p.p_set_d;
        p.on();
        p.m("uVP", &shadow);
        p.f("uFlip", 1.0);
        p.f("uT", v.t);
        p.f("uWind", t.wind);
        for s in sets.iter().filter(|s| !s.front && !s.passes) {
            Gfx::piece(p, s, 0.0);
            s.geo.level(1);
        }

        mark(Part::Wet);
        // The world upside down, for wet ground.
        let shiny = v.plate.is_none() && v.floor.on && (t.wet > 0.05 || v.floor.kind == 3);
        if shiny {
            self.mirror.begin(Some([0.05, 0.05, 0.05, 0.0]), true);
            self.sets(v, &l, &sets, true);
            self.bodies(v, &v.bones, &l, true);
            self.mirror.resolve(false);
        }

        // The world.
        let c = v.plate.unwrap_or_default();
        self.scene.begin(Some([c[0], c[1], c[2], 1.0]), true);
        blend(Blend::Off);
        // From the front of the stage to the back, so that nothing is painted
        // that somebody then stands in front of.
        self.bodies(v, &v.bones, &l, false);
        if v.plate.is_none() {
            mark(Part::Ground);
            if let Some((g, level)) = &v.flood {
                // Over their feet, and over the floor.
                self.ground(v, &l, g, *level);
            }
            self.ground(v, &l, &v.floor, 0.0);
            mark(Part::Street);
            self.sets(v, &l, &sets, false);
            self.sky(v, &l);
        }
        self.scene.resolve(true);

        mark(Part::Effects);
        // Light and smoke.
        self.scene.over();
        blend(Blend::Over);
        if !v.ribbons.is_empty() {
            let p = &self.p.p_ribbon;
            p.on();
            p.m("uVP", &l.vp);
            p.f("uT", v.t);
            p.f2("uRes", [w, h]);
            p.tex("uDepth", 4, self.scene.depth);
            for q in v.ribbons.chunks_exact(9) {
                // Forward with whoever swings it, along the line of sight.
                let at = v3(q[0], q[1], q[2]);
                let k = v.ahead(at) / (l.eye - at).len().max(1.0);
                let at = at + (l.eye - at) * k;
                self.ribbons.data.extend([at.x, at.y, at.z]);
                self.ribbons.data.extend_from_slice(&q[3..]);
            }
            self.ribbons.draw();
        }
        for q in &v.fx {
            let i = self.prims.data.len();
            q.push(&mut self.prims.data);
            if !q.flat {
                self.prims.data[i + 3] = -v.ahead(v3(q.at[0], q.at[1], q.at[2]));
            }
        }
        if !self.prims.data.is_empty() {
            let p = &self.p.p_prim;
            p.on();
            p.m("uVP", &l.vp);
            p.f2("uRes", [w, h]);
            p.f3("uLens", [FOCAL * v.cam.zoom / l.aspect, FOCAL * v.cam.zoom, 0.0]);
            p.f("uT", v.t);
            p.f3("uAmb", plus(t.sky_light, mul(t.key, 0.5)));
            p.f3("uWash", linear(lerp3(t.page[1], t.page[3], 0.35)));
            p.f3("uSheet", linear(t.page[3]));
            p.tex("uDepth", 4, self.scene.depth);
            self.prims.draw();
        }
        self.finish(v);
    }

    fn sky(&mut self, v: &View, l: &Lit) {
        let t = &v.tone;
        // Distant layers have a horizon of their own.
        for f in &v.far {
            let p = &self.p.p_set;
            self.light(p, v, l);
            let k = 2.0 / 14.0;
            let x = -(v.cam.at.x * f.par + v.drift * f.par * 1.8);
            let x = x.rem_euclid(f.span) - f.span;
            let foot = 1.0 - f.foot / H * 2.0;
            solid(Cull::Back, 0.0);
            p.f("uCheap", 1.0);
            p.f("uWind", 0.0);
            p.f("uWet", 0.0);
            p.i("uN", 0);
            p.f3("uCut", [0.0; 3]);
            p.v4("uLamp[0]", &[[1.0; 4]; 4]);
            p.f4("uFog", [1.0, 0.01, f.fade, 0.0]);
            for i in 0..3 {
                let m = [k / l.aspect, 0.0, 0.0, 0.0, 0.0, k, 0.0, 0.0, 0.0, 0.0, -0.004, 0.0, 0.0, foot, 0.98, 1.0];
                p.m("uVP", &m);
                p.v4("uP[0]", &[[x + f.span * i as f32 - 7.0 * l.aspect + 7.0, 0.0, 0.0, 1.0], UPRIGHT, [1.0, 0.0, 0.0, 0.0]]);
                f.geo.draw();
            }
        }
        // The sky fills what is left.
        let p = &self.p.p_sky;
        p.on();
        for (n, c) in ["uS0", "uS1", "uS2", "uS3"].into_iter().zip(t.sky) {
            p.f3(n, c);
        }
        p.f("uT", v.t);
        p.f("uAspect", l.aspect);
        p.f3("uMoon", v.moon);
        p.f("uStars", v.stars);
        p.f("uCam", v.cam.at.x + v.drift);
        p.f("uFlash", v.flash);
        p.i("uKind", v.sky_kind);
        p.i("uSea", v.sea.is_some() as i32);
        p.f3("uSeaCol", v.sea.unwrap_or_default());
        p.f3("uRimC", t.rim);
        p.f3("uHaze", t.haze);
        p.f4("uBeam", v.beam);
        backdrop();
        self.quad();
    }

    fn sets(&self, v: &View, l: &Lit, sets: &[&Placed], mirror: bool) {
        let p = &self.p.p_set;
        self.light(p, v, l);
        p.f("uFlip", if mirror { -1.0 } else { 1.0 });
        p.f("uCheap", mirror as i32 as f32);
        p.f3("uBars", [self.size[0] as f32 * 0.43, self.size[1] as f32 * 0.815, if mirror { 0.0 } else { v.slab[3] }]);
        p.f("uWet", v.tone.wet);
        p.f("uWind", v.tone.wind);
        p.v4("uLamp[0]", &v.lamp);
        p.f3("uCut", [0.0; 3]);
        solid(if mirror { Cull::Front } else { Cull::Back }, 0.0);
        for s in sets {
            if mirror && s.front || !s.seen(&l.vp, mirror) {
                continue;
            }
            if !mirror {
                let k = self.size[0] as f32 / W;
                p.f3("uCut", if s.front { [v.cut[0] * k, self.size[1] as f32 - v.cut[1] * k, v.cut[2] * k] } else { [0.0; 3] });
            }
            Gfx::piece(p, s, 0.0);
            Gfx::lamps(p, &v.lights, v3((s.x[0] + s.x[1]) * 0.5, 1.5, s.at.z), (s.x[1] - s.x[0]) * 0.5, if mirror { 6 } else { 12 });
            s.geo.level(mirror as u32);
        }
        if mirror || !self.look.comic || self.look.wall_line <= 0.0 {
            return;
        }
        solid(Cull::Front, 0.0);
        let p = &self.p.p_set_i;
        self.light(p, v, l);
        p.f("uWind", v.tone.wind);
        for s in sets.iter().filter(|s| !s.front && s.seen(&l.vp, false)) {
            Gfx::piece(p, s, 0.0105 * self.look.wall_line * (l.eye.z - s.at.z) / 16.0);
            s.geo.level(1);
        }
    }

    fn ground(&mut self, v: &View, l: &Lit, g: &Floor, level: f32) {
        if !g.on {
            return;
        }
        solid(Cull::None, 0.0);
        let p = &self.p.p_floor;
        self.light(p, v, l);
        p.tex("uMirror", 3, self.mirror.tex);
        p.f2("uRes", [self.size[0] as f32, self.size[1] as f32]);
        let t = g.tone;
        for (i, n) in ["uTone[0]", "uTone[1]", "uTone[2]", "uTone[3]", "uTone[4]", "uTone[5]"].into_iter().enumerate() {
            p.f3(n, t[i]);
        }
        p.i("uKind", g.kind);
        p.f("uLevel", level);
        p.i("uCast", g.cast);
        p.f2("uBrink", g.brink);
        for (i, n) in ["uBelt[0]", "uBelt[1]", "uBelt[2]", "uBelt[3]"].into_iter().enumerate() {
            p.f4(n, g.belts[i]);
        }
        p.f4("uRun", g.run);
        p.f4("uWay", g.way);
        p.f("uSeed", g.seed);
        p.f("uWet", v.tone.wet);
        p.f("uRain", v.tone.rain);
        p.f("uKerb", g.kerb);
        p.f("uDepthZ", g.depth);
        p.f("uDrift", g.drift);
        p.f4("uMark", g.mark);
        Gfx::lamps(p, &v.lights, v3(v.cam.at.x, 1.0, 1.0), 5.0, 16);
        let sea = g.kind == 3 && level == 0.0;
        let r = 8.0 * v.cam.dist / 16.0 + if sea { 9.0 } else { 3.0 };
        // Over a sea wall there is sea, not more street.
        let back = if sea { -30.0 } else if v.sea.is_some() { WALL_Z - 0.46 } else { WALL_Z - 1.2 };
        self.floor.data.extend([v.cam.at.x - r, back, v.cam.at.x + r, 9.0]);
        self.floor.draw();
    }

    fn bodies(&self, v: &View, bones: &Bones, l: &Lit, mirror: bool) {
        if !mirror {
            mark(Part::People);
        }
        let p = &self.p.p_body;
        self.light(p, v, l);
        p.tex("uBones", 1, self.bones);
        p.f("uFlip", if mirror { -1.0 } else { 1.0 });
        p.f4("uPen", [0.0; 4]);
        p.f("uWet", v.tone.wet * v.tone.rain.min(1.0));
        let flip = |b: &Body| (b.side < 0.0) != mirror;
        for b in &v.bodies {
            solid(if flip(b) { Cull::Front } else { Cull::Back }, 0.0);
            let (pool, lead) = if mirror { (-1e3, None) } else { (v.pool(b, l.eye), Some(l)) };
            let shade = Gfx::who(p, bones, b, pool, lead);
            p.m("uShadowM", shade.as_ref().unwrap_or(&l.shadow));
            Gfx::lamps(p, &v.lights, b.at + v3(0.0, 1.0, 0.0), 0.3, if mirror { 3 } else { 8 });
            b.level(if mirror { 2 } else { l.level(b) });
        }
        if mirror || !self.look.comic || self.look.line <= 0.0 {
            return;
        }
        mark(Part::Lines);
        let [inner, light, outer] = self.look.strokes;
        let p = &self.p.p_body_i;
        self.light(p, v, l);
        p.tex("uBones", 1, self.bones);
        for b in v.bodies.iter().filter(|b| b.ink > 0.0) {
            solid(if flip(b) { Cull::Back } else { Cull::Front }, 0.0);
            Gfx::who(p, bones, b, v.pool(b, l.eye), Some(l));
            let w = 0.0105 * self.look.line * b.ink * (l.eye - b.at).len().max(1.0) * 0.945 / 16.0 / b.scale / v.cam.zoom;
            // Thin inside the figure, heavy around it. Then the light behind
            // them, a line between two lines.
            for (k, (wide, behind)) in [(inner, 0.0), (light + 1.15 * b.halo, 0.40), (outer + 1.45 * b.halo, 0.46)].into_iter().enumerate() {
                p.f4("uPen", [w * wide, behind, k as f32, b.halo]);
                b.level(l.level(b) + (k > 0) as u32);
            }
        }
    }

    fn finish(&mut self, v: &View) {
        mark(Part::Glow);
        blend(Blend::Off);
        let mut from = self.scene;
        for i in 0..self.bloom.len() {
            let to = self.bloom[i];
            to.fresh();
            self.p.p_down.on();
            self.p.p_down.tex("uTex", 0, from.tex);
            self.p.p_down.f2("uStep", [1.0 / from.w, 1.0 / from.h]);
            self.p.p_down.i("uKnee", (i == 0) as i32);
            self.quad();
            from = to;
        }
        blend(Blend::Over);
        for i in (1..self.bloom.len()).rev() {
            let (from, to) = (self.bloom[i], self.bloom[i - 1]);
            to.begin(None, false);
            self.p.p_up.on();
            self.p.p_up.tex("uTex", 0, from.tex);
            self.p.p_up.f2("uStep", [1.0 / from.w, 1.0 / from.h]);
            self.p.p_up.f("uGain", 0.7);
            self.quad();
        }
        blend(Blend::Off);
        mark(Part::Print);
        let paper = v.print.is_some();
        if paper {
            self.leaf.begin(None, false);
        } else {
            canvas(self.out);
        }
        let p = &self.p.p_grade[(v.stark[0] > 0.0 || v.gloom[1] > 0.0 || v.turn < 1.0 || v.sweep[2] > 0.0 || v.ray.how != [0.0; 4] || paper) as usize];
        p.on();
        let (at, skew) = v.print.map(|q| q.pane.cut()).unwrap_or_default();
        p.f4("uPane", at);
        p.f4("uSkew", skew);
        p.f2("uDraw", v.print.map(|q| [q.drawn, q.burst]).unwrap_or([1.0, 0.0]));
        p.tex("uScene", 0, self.scene.tex);
        p.tex("uBloom", 3, self.bloom[0].tex);
        p.tex("uDepth", 4, self.scene.depth);
        p.f2("uPx", [1.0 / self.scene.w, 1.0 / self.scene.h]);
        for (i, n) in ["uPage[0]", "uPage[1]", "uPage[2]", "uPage[3]", "uPage[4]"].into_iter().enumerate() {
            p.f3(n, v.tone.page[i]);
        }
        for (i, n) in ["uWere[0]", "uWere[1]", "uWere[2]", "uWere[3]", "uWere[4]"].into_iter().enumerate() {
            p.f3(n, v.were[i]);
        }
        p.f("uTurn", v.turn);
        p.f("uSat", v.tone.sat);
        p.f("uCon", (v.tone.con - 1.0) * 1.5 + 0.12);
        p.f("uExposure", v.tone.exposure);
        p.f("uWhite", v.white);
        p.f("uDanger", v.danger);
        p.f("uKick", v.kick);
        p.f3("uStark", v.stark);
        p.f3("uHot", v.hot);
        p.f4("uBeam", v.spot);
        p.f4("uSlab", v.slab);
        p.f("uLamp", v.shape);
        p.f2("uGloom", v.gloom);
        p.f3("uPit", v.pit);
        p.f3("uWedge", v.wedge);
        p.f4("uSweep", [v.sweep[0], v.sweep[1], v.sweep[2], v.cam.deep(WALL_Z - 0.6)]);
        p.f4("uRay", v.ray.at);
        p.f4("uCone", v.ray.how);
        self.shone = (v.ray, v.tone.page);
        p.f("uGrey", v.grey);
        p.f("uT", v.t);
        p.f3("uTint", v.tint);
        p.f3("uShadowTint", v.tone.haze);
        p.f4("uLens", v.punch);
        p.f3("uFade", self.fade.0);
        p.f("uFadeAmt", self.fade.1);
        self.quad();
    }

    /// A target as large as the canvas. If the window has changed, what was on
    /// it is stretched to fit.
    fn sized(t: &mut Target, w: usize, h: usize) {
        if t.w as usize == w && t.h as usize == h {
            return;
        }
        let new = Target::new(w, h, Some(Fmt::Rgba8), 0, Depth::None, true);
        if t.w > 0.0 {
            new.copy(t);
            t.free();
        }
        *t = new;
    }
    /// The panel to come is printed over and over as it moves; `first` puts by
    /// what it is printed on, so that no picture of it stays under the next.
    pub fn under(&mut self, first: bool) {
        let (w, h) = (self.leaf.w as usize, self.leaf.h as usize);
        if first || (self.under.w as usize, self.under.h as usize) != (w, h) {
            Gfx::sized(&mut self.under, w, h);
            self.under.copy(&self.leaf);
        } else {
            self.leaf.copy(&self.under);
        }
    }
    /// A sheet to print panels on: `fresh` takes a blank one.
    /// Says whether what was on it has been lost, because the screen changed size.
    pub fn paper(&mut self, fresh: bool, c: [f32; 3]) -> bool {
        let (w, h) = (self.out[0] as usize, self.out[1] as usize);
        let lost = !fresh && (self.leaf.w as usize, self.leaf.h as usize) != (w, h);
        Gfx::sized(&mut self.leaf, w, h);
        if fresh || lost {
            self.leaf.begin(Some([c[0], c[1], c[2], 1.0]), false);
        }
        lost
    }
    /// Takes the page as it stands on the canvas, to be turned over what comes next.
    pub fn lift(&mut self) {
        let (w, h) = (self.out[0] as usize, self.out[1] as usize);
        Gfx::sized(&mut self.sheet, w, h);
        self.sheet.snap([0, 0, w, h], [0, 0, w, h]);
    }
    fn cell(&self) -> [usize; 2] {
        [(CELL[0] * FAR / W * self.out[0]) as usize, (CELL[1] * FAR / H * self.out[1]) as usize]
    }
    /// Room on the film for takes this wide and this high.
    fn stock(&mut self, w: usize, h: usize) {
        if self.film.w as usize != w || (self.film.h as usize) < h {
            self.film.free();
            self.film = Target::new(w, h.div_ceil(128) * 128, Some(Fmt::Half), self.look.samples, Depth::Plain, true);
        }
    }
    /// Films the studio's takes, each in its own window.
    pub fn film(&mut self, s: &crate::studio::Studio) {
        if s.takes.is_empty() {
            return;
        }
        self.stock(s.wide() as usize, s.high.max(0) as usize);
        s.bones.send(self.bones);
        // Few takes get a bigger share of the shadow sheet each.
        let g = if s.takes.len() < 2 { 1 } else if s.takes.len() < 5 { 2 } else { 4usize };
        let (tile, gk) = (SHADOW / g, 1.0 / g as f32);
        let mut lit: Vec<Lit> = vec![];
        self.shadow.begin(None, true);
        for (i, t) in s.takes.iter().enumerate() {
            let c = &t.v.cam;
            let e = c.dist / (FOCAL * c.zoom) * 1.7 * (t.win[2] as f32 / t.win[3] as f32).max(1.0);
            let d = t.v.tone.key_dir;
            let m = ortho(v3(d[0], d[1], d[2]), c.at, e, e, 6.0, tile as f32);
            let aspect = t.win[2] as f32 / t.win[3] as f32;
            let (tx, ty) = (i % g, i / g % g);
            solid(Cull::Back, 1.5);
            view(tx * tile, ty * tile, tile, tile);
            let p = &self.p.p_body_d;
            p.on();
            p.m("uVP", &m);
            p.tex("uBones", 1, self.bones);
            p.f("uFlip", 1.0);
            p.f4("uPen", [0.0; 4]);
            for b in &t.v.bodies {
                solid(if b.side < 0.0 { Cull::Front } else { Cull::Back }, 1.5);
                Gfx::who(p, &s.bones, b, -1e3, None);
                b.level(1);
            }
            // The same, seen from the whole sheet.
            let mut q = m;
            for k in 0..4 {
                q[k * 4] = m[k * 4] * gk + m[k * 4 + 3] * ((tx as f32 * 2.0 + 1.0) * gk - 1.0);
                q[k * 4 + 1] = m[k * 4 + 1] * gk + m[k * 4 + 3] * ((ty as f32 * 2.0 + 1.0) * gk - 1.0);
            }
            lit.push(Lit { shadow: q, vp: c.matrix(aspect), eye: c.eye(), aspect, px: 2.0 / (t.win[3] as f32 * FOCAL * c.zoom), unit: 0.0 });
        }
        self.film.begin(Some([0.0; 4]), true);
        for (t, l) in s.takes.iter().zip(&lit) {
            view(t.win[0] as usize, t.win[1] as usize, t.win[2] as usize, t.win[3] as usize);
            self.bodies(&t.v, &s.bones, l, false);
        }
        self.film.resolve_foot(false, s.high.max(0) as usize);
    }

    /// The page, over everything, on the canvas itself.
    pub fn page(&mut self, pages: &[Page], t: f32) {
        mark(Part::Page);
        canvas_over(self.out);
        blend(Blend::Over);
        for g in pages {
            match g {
                Page::Flat(q) if !q.is_empty() => {
                    let p = &self.p.p_ui;
                    p.on();
                    p.f2("uRes", [W, H]);
                    p.f2("uOut", self.out);
                    p.f("uT", t);
                    let (ray, inks) = self.shone;
                    p.f4("uRay", ray.at);
                    p.f4("uCone", ray.how);
                    p.f3("uPage[0]", inks[0]);
                    p.f3("uPage[3]", inks[3]);
                    p.tex("uFont", 0, self.font);
                    p.tex("uCards", 1, self.film.tex);
                    for q in q {
                        let d = &mut self.ui.data;
                        d.extend(q.at);
                        d.extend(q.uv);
                        d.extend(q.top);
                        d.extend(q.bot);
                        d.extend([q.fin as i32 as f32, q.slant, q.p, q.seed]);
                    }
                    self.ui.draw();
                }
                Page::Fx(q) if !q.is_empty() => {
                    let p = &self.p.p_prim;
                    p.on();
                    p.f3("uLens", [W, H, 1.0]);
                    p.f("uT", t);
                    p.f2("uRes", self.out);
                    p.f3("uAmb", [1.0; 3]);
                    p.f3("uWash", [0.5; 3]);
                    p.f3("uSheet", [0.9; 3]);
                    for q in q {
                        q.push(&mut self.prims.data);
                    }
                    self.prims.draw();
                }
                Page::Leaf => self.paper_over(self.leaf, -1.0),
                Page::Sheet(k) => self.paper_over(self.sheet, *k),
                Page::Keep(slot) => {
                    let c = self.cell();
                    Gfx::sized(&mut self.album, c[0] * 2, c[1] * SLOTS.div_ceil(2));
                    let (w, h) = ((CELL[0] / W * self.out[0]) as usize, (CELL[1] / H * self.out[1]) as usize);
                    let (x, y) = ((self.out[0] as usize - w) / 2, (self.out[1] as usize - h) / 2);
                    self.album.snap([x, y, w, h], [slot % 2 * c[0], slot / 2 * c[1], c[0], c[1]]);
                    canvas_over(self.out);
                }
                Page::Cuts(all) => {
                    let [w, h] = self.cell().map(|v| v as f32);
                    let (aw, ah) = (self.album.w.max(1.0), self.album.h.max(1.0));
                    for (pane, slot, big, k, mid) in all {
                        let fit = big * k;
                        let (at, skew) = pane.grown(*big).cut();
                        let p = &self.p.p_leaf[1];
                        p.on();
                        p.tex("uLeaf", 0, self.album.tex);
                        p.f2("uPx", [1.0 / self.out[0], 1.0 / self.out[1]]);
                        p.f3("uPage[0]", crate::text::INK);
                        p.f4("uPane", at);
                        p.f4("uSkew", skew);
                        let off = [mid[0] * w / CELL[0], -mid[1] * h / CELL[1]];
                        p.f4("uFrom", [(((slot % 2) as f32 + 0.5) * w + off[0]) / aw, (((slot / 2) as f32 + 0.5) * h + off[1]) / ah, self.out[0] * FAR / aw / fit, self.out[1] * FAR / ah / fit]);
                        let (ex, ey) = (at[2] + skew[0].abs().max(skew[1].abs()), at[3] + skew[2].abs().max(skew[3].abs()));
                        self.full.data.extend([at[0] - ex, at[1] - ey, at[0] + ex, at[1] + ey]);
                        self.full.draw();
                    }
                }
                _ => {}
            }
        }
    }
    fn paper_over(&mut self, t: Target, fold: f32) {
        if t.w < 1.0 {
            return;
        }
        let p = &self.p.p_leaf[0];
        p.on();
        p.tex("uLeaf", 0, t.tex);
        p.f2("uPx", [1.0 / self.out[0], 1.0 / self.out[1]]);
        p.f3("uPage[0]", crate::text::INK);
        p.f3("uPage[3]", crate::text::PAPER);
        p.f("uFold", fold);
        self.quad();
    }
}
