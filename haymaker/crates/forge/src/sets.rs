//! Scenery kits. A street is a row of [`Piece`]s; each kit turns one into a
//! sculpt, which the same baker that draws the fighters inks into the same kind
//! of sprite. So neon lights the brickwork the way it lights a jaw.

use crate::letter;
use crate::math::*;
use crate::sdf::*;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;

mod cannery;
mod castle;
mod club;
mod tower;

/// World units per metre of scenery as authored. The cast stands at 80, so
/// streets come out a tenth under life size and heroes loom in doorways the
/// way they did in the arcades.
pub const SET_PPM: f32 = 72.0;
/// Authored metres to world metres.
pub const SET_SCALE: f32 = SET_PPM / crate::clip::PPM;

/// A piece of scenery: a kit name plus its parameters.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Piece {
    pub kit: String,
    pub x: f32,
    pub w: f32,
    #[serde(flatten)]
    pub args: BTreeMap<String, Value>,
}
impl Piece {
    pub fn str<'a>(&'a self, k: &str, d: &'a str) -> &'a str {
        self.args.get(k).and_then(|v| v.as_str()).unwrap_or(d)
    }
    pub fn num(&self, k: &str, d: f32) -> f32 {
        self.args.get(k).and_then(|v| v.as_f64()).map(|v| v as f32).unwrap_or(d)
    }
    pub fn flag(&self, k: &str) -> bool {
        self.args.get(k).and_then(|v| v.as_bool()).unwrap_or(false)
    }
}

/// Material slots for scenery.
pub mod sm {
    pub const WALL: u8 = 1;
    pub const VOID: u8 = 2;
    pub const TRIM: u8 = 3;
    pub const PANE: u8 = 4;
    pub const DARK: u8 = 5;
    pub const AWN: u8 = 6;
    pub const AWN2: u8 = 7;
    pub const WOOD: u8 = 8;
    pub const WOOD2: u8 = 9;
    pub const METAL: u8 = 10;
    pub const IRON: u8 = 11;
    pub const RUST: u8 = 12;
    pub const CLOTH: u8 = 13;
    pub const PAPER: u8 = 14;
    pub const TAR: u8 = 15;
    pub const STEEL: u8 = 16;
    pub const RED: u8 = 17;
    pub const LEAF: u8 = 18;
    pub const STONE: u8 = 19;
    pub const NEON: u8 = 20;
    pub const LAMP: u8 = 21;
    pub const INK: u8 = 22;
    pub const FISH: u8 = 23;
    pub const FISH2: u8 = 24;
    pub const ICE: u8 = 25;
    pub const FRUIT: u8 = 26;
    pub const NEON2: u8 = 27;
    pub const ROPE: u8 = 28;
    pub const CLOTH2: u8 = 29;
    pub const SIGN: u8 = 30;
    pub const GLASS: u8 = 31;
    pub const NAMES: [&str; 32] = [
        "none", "wall", "void", "trim", "pane", "dark", "awn", "awn2", "wood", "wood2", "metal", "iron", "rust", "cloth", "paper", "tar", "steel",
        "red", "leaf", "stone", "neon", "lamp", "ink", "fish", "fish2", "ice", "fruit", "neon2", "rope", "cloth2", "sign", "glass",
    ];
    pub fn default(n: &str) -> &'static str {
        match n {
            "wall" => "#7a4a40",
            "void" => "#171a2a",
            "trim" => "#454257",
            "pane" => "#d9924a .1 .62",
            "dark" => "#20222f",
            "awn" => "#c03a30",
            "awn2" => "#e8dcc0",
            "wood" => "#8a5a38",
            "wood2" => "#5c3c2c",
            "metal" => "#7f8796 .5",
            "iron" => "#3c4152 .5",
            "rust" => "#8a5236 .2",
            "cloth" => "#3d5f86",
            "paper" => "#ded3b6",
            "tar" => "#2a2c38 .7",
            "steel" => "#aeb6c4 .9",
            "red" => "#b4382c .3",
            "leaf" => "#4d7048",
            "stone" => "#6c7080",
            "neon" => "#ff5a4a 0 1",
            "lamp" => "#ffe2a0 0 1",
            "ink" => "#1a1a26",
            "fish" => "#8fa3b8 .8",
            "fish2" => "#d0604a .7",
            "ice" => "#c4e4ee .8 .12",
            "fruit" => "#e08a34 .4",
            "neon2" => "#6fe0ff 0 1",
            "rope" => "#a8895a",
            "cloth2" => "#c9b68c",
            "sign" => "#2c3148 .2",
            "glass" => "#6f8aa0 .9 .08",
            _ => "#808080",
        }
    }
}
use sm::*;

/// Palette entries a piece sets for itself.
pub fn piece_paint(p: &Piece, name: &str) -> Option<String> {
    let s = |k: &str| p.args.get(k).and_then(|v| v.as_str()).map(String::from);
    if let Some(v) = p.args.get("paint").and_then(|v| v.get(name)).and_then(|v| v.as_str()) {
        return Some(v.into());
    }
    match name {
        "wall" => s("color"),
        "neon" => s("neon").map(|c| format!("{} 0 1", c.split(' ').next().unwrap_or("#ffffff"))),
        "awn" => p.args.get("awning").and_then(|v| v.get(0)).and_then(|v| v.as_str()).map(String::from),
        "awn2" => p.args.get("awning").and_then(|v| v.get(1)).and_then(|v| v.as_str()).map(String::from),
        _ => None,
    }
}

/// Fingerprint of a string.
pub fn stamp(s: &str) -> u32 {
    s.bytes().fold(0x811c_9dc5, |h, b| (h ^ b as u32).wrapping_mul(0x0100_0193))
}
fn v(x: f32, y: f32, z: f32) -> V3 {
    v3(x, y, z)
}
const DEG: f32 = std::f32::consts::PI / 180.0;

struct B {
    parts: Vec<Part>,
    g: u8,
    r: Rng,
    w: f32,
}

impl B {
    fn push(&mut self, mut p: Part) -> &mut Part {
        self.g = self.g % 250 + 1;
        p.line_group = self.g;
        self.parts.push(p);
        self.parts.last_mut().unwrap()
    }
    /// A block between two corners.
    fn bx(&mut self, m: u8, a: [f32; 3], b: [f32; 3]) -> &mut Part {
        let h = v((b[0] - a[0]) * 0.5, (b[1] - a[1]) * 0.5, (b[2] - a[2]) * 0.5);
        let c = v((b[0] + a[0]) * 0.5, (b[1] + a[1]) * 0.5, (b[2] + a[2]) * 0.5);
        let r = h.x.min(h.y).min(h.z).min(0.012);
        self.push(Part::new(m).add(Prim::new(Shape::Box(h, r), M3::ID, c, 0.0)))
    }
    fn tilt(&mut self, m: u8, c: V3, h: V3, rot: M3) -> &mut Part {
        self.push(Part::new(m).add(Prim::new(Shape::Box(h, 0.01), rot, c, 0.0)))
    }
    fn cy(&mut self, m: u8, c: V3, hh: f32, r: f32) -> &mut Part {
        self.push(Part::new(m).add(Prim::new(Shape::Cyl(hh, r, 0.012), M3::ID, c, 0.0)))
    }
    fn rod(&mut self, m: u8, a: V3, b: V3, r: f32) -> &mut Part {
        self.push(Part::new(m).add(Prim::bone(a, b, r, r, 0.0)))
    }
    fn ball(&mut self, m: u8, c: V3, r: V3) -> &mut Part {
        self.push(Part::new(m).add(Prim::new(Shape::Ellipsoid(r), M3::ID, c, 0.0)))
    }
    /// A drooping cable or line.
    fn cable(&mut self, m: u8, a: V3, b: V3, sag: f32, r: f32) {
        let n = 8;
        let at = |i: usize| {
            let t = i as f32 / n as f32;
            a.lerp(b, t) - v(0.0, sag * 4.0 * t * (1.0 - t), 0.0)
        };
        let ps: Vec<Prim> = (0..n).map(|i| Prim::bone(at(i), at(i + 1), r, r, 0.0)).collect();
        self.push(Part::new(m).all(&ps));
    }
    /// Glass-tube lettering, centred on x.
    fn neon(&mut self, m: u8, s: &str, x: f32, y: f32, z: f32, cap: f32, r: f32) {
        let u = cap / 6.0;
        let x0 = x - letter::measure(s) * u * 0.5;
        for (a, b) in letter::segments(s) {
            self.push(Part::new(m).add(Prim::bone(v(x0 + a[0] * u, y + a[1] * u, z), v(x0 + b[0] * u, y + b[1] * u, z), r, r, 0.0))).line_group = 251;
        }
    }
    /// Painted lettering on a flat board.
    fn sign(&mut self, board: u8, ink: u8, s: &str, x: f32, y: f32, z: f32, cap: f32, pad: f32) {
        let u = cap / 6.0;
        let w = letter::measure(s) * u;
        let x0 = x - w * 0.5;
        let p = self.bx(board, [x0 - pad, y - pad * 0.7, z - 0.05], [x0 + w + pad, y + cap + pad * 0.7, z]);
        for (a, b) in letter::segments(s) {
            p.decals.push(Decal { vol: Prim::bone(v(x0 + a[0] * u, y + a[1] * u, z), v(x0 + b[0] * u, y + b[1] * u, z), 0.62 * u, 0.62 * u, 0.0), mat: ink });
        }
    }
    fn paint_text(p: &mut Part, ink: u8, s: &str, x: f32, y: f32, z: f32, cap: f32, wt: f32) {
        let u = cap / 6.0;
        let x0 = x - letter::measure(s) * u * 0.5;
        for (a, b) in letter::segments(s) {
            p.decals.push(Decal { vol: Prim::bone(v(x0 + a[0] * u, y + a[1] * u, z), v(x0 + b[0] * u, y + b[1] * u, z), wt * u, wt * u, 0.0), mat: ink });
        }
    }
    fn wall(&mut self, m: u8, x0: f32, y0: f32, x1: f32, y1: f32, z: f32, b: Bump) {
        self.bx(m, [x0, y0, z - 0.3], [x1, y1, z]).bump = b;
    }
    /// Hooded lamp on a swan neck.
    fn gooseneck(&mut self, x: f32, y: f32, z: f32) {
        self.rod(IRON, v(x, y + 0.10, z), v(x, y + 0.22, z + 0.12), 0.022);
        self.rod(IRON, v(x, y + 0.22, z + 0.12), v(x, y + 0.16, z + 0.34), 0.022);
        self.push(Part::new(IRON).add(Prim::bone(v(x, y - 0.02, z + 0.36), v(x, y + 0.13, z + 0.35), 0.17, 0.04, 0.0)).cut(Cut::Plane(v(0.0, -1.0, 0.0), -(y - 0.02))));
        self.ball(LAMP, v(x, y - 0.03, z + 0.36), v(0.085, 0.07, 0.085));
    }
    fn pipe(&mut self, m: u8, x: f32, y0: f32, y1: f32, z: f32, r: f32) {
        self.rod(m, v(x, y0, z), v(x, y1, z), r);
        let mut y = y0 + 0.4;
        while y < y1 {
            self.cy(m, v(x, y, z), 0.035, r * 1.45);
            y += 1.15;
        }
    }
    fn poster(&mut self, x: f32, y: f32, z: f32, hue: u8) {
        let (w, h) = (self.r.range(0.17, 0.24), self.r.range(0.26, 0.34));
        let a = self.r.range(-0.06, 0.06);
        let p = self.tilt(PAPER, v(x, y, z + 0.008), v(w, h, 0.012), M3::rot_z(a));
        p.decals.push(Decal { vol: Prim::new(Shape::Box(v(w * 0.8, h * 0.42, 0.1), 0.0), M3::rot_z(a), v(x, y + h * 0.40, z), 0.0), mat: hue });
        p.decals.push(Decal { vol: Prim::new(Shape::Ellipsoid(v(w * 0.42, h * 0.32, 0.2)), M3::rot_z(a), v(x, y + h * 0.35, z), 0.0), mat: PAPER });
        for i in 0..3 {
            p.decals.push(Decal { vol: Prim::new(Shape::Box(v(w * (0.7 - 0.15 * i as f32), 0.013, 0.1), 0.0), M3::rot_z(a), v(x, y - h * (0.28 + 0.22 * i as f32), z), 0.0), mat: INK });
        }
    }
    /// A fish with its nose to the local +X.
    fn fish(&mut self, c: V3, len: f32, rot: M3, m: u8) {
        let at = |x: f32, y: f32| c + rot.x * (len * x) + rot.y * (len * y);
        let l = |x: f32, y: f32, z: f32| Shape::Ellipsoid(v(len * x, len * y, len * z));
        let body = Prim::new(l(0.42, 0.150, 0.10), rot, at(0.06, 0.0), 0.0);
        let stem = Prim { k: len * 0.07, ..Prim::bone(at(-0.28, 0.0), at(-0.47, 0.0), len * 0.055, len * 0.030, 0.0) };
        let belly = Prim::new(Shape::Box(v(len * 0.6, len * 0.10, len), 0.0), rot, at(0.0, -0.14), 0.0);
        let gill = Prim::new(Shape::Torus(len * 0.105, len * 0.010), rot.mul(&M3::rot_x(90.0 * DEG)), at(0.17, 0.0), 0.0);
        self.push(Part::new(m).add(body).add(stem).decal(belly, if m == FISH { ICE } else { PAPER }).decal(Prim { rot: gill.rot, ..gill }, INK));
        let mut fins = Part::new(m);
        for s in [-1.0f32, 1.0] {
            fins = fins.add(Prim::new(l(0.135, 0.042, 0.018), rot.mul(&M3::rot_z(-0.75 * s)), at(-0.555, 0.085 * s), 0.0));
        }
        fins = fins.add(Prim::new(l(0.15, 0.075, 0.015), rot.mul(&M3::rot_z(0.18)), at(-0.02, 0.135), 0.0)).add(Prim::new(l(0.09, 0.055, 0.015), rot.mul(&M3::rot_z(-0.3)), at(-0.10, -0.125), 0.0));
        self.push(fins);
        for (r, z, k) in [(0.046, 0.070, PAPER), (0.024, 0.085, INK)] {
            self.push(Part::new(k).add(Prim::new(l(r, r, 0.02), rot, at(0.33, 0.032) + rot.z * (len * z), 0.0)));
        }
    }
    fn crate_at(&mut self, x: f32, y: f32, z: f32, s: f32) {
        let h = s * 0.42;
        self.bx(WOOD, [x - s * 0.5, y, z - s * 0.45], [x + s * 0.5, y + h * 2.0, z]).bump = Bump::Slat(0.11, 0.2);
        for sx in [-1.0f32, 1.0] {
            self.bx(WOOD2, [x + sx * (s * 0.5 - 0.03) - 0.035, y, z - 0.02], [x + sx * (s * 0.5 - 0.03) + 0.035, y + h * 2.0, z + 0.025]);
        }
    }
    fn barrel_at(&mut self, x: f32, z: f32) {
        let b = Prim::new(Shape::Ellipsoid(v(0.27, 0.62, 0.27)), M3::ID, v(x, 0.40, z), 0.0);
        let up = v(0.0, 1.0, 0.0);
        self.push(Part::new(WOOD).add(b).slab(v(0.0, 0.40, 0.0), up, -0.40, 0.38)).bump = Bump::Board(0.085);
        for y in [0.12, 0.30, 0.52, 0.70] {
            self.push(Part::new(IRON).shell(&[b], 0.012).slab(v(0.0, y, 0.0), up, -0.028, 0.028));
        }
    }
    /// Weed and slime climbing out of the wet, painted onto whatever is there.
    fn moss(&mut self, x0: f32, x1: f32, tall: f32) {
        let n = ((x1 - x0) * 7.0) as i32;
        let blobs: Vec<Prim> = (0..n)
            .map(|_| {
                let x = self.r.range(x0, x1);
                let l = tall * self.r.range(0.3, 1.0).powi(2) + 0.03;
                Prim::new(Shape::Ellipsoid(v(self.r.range(0.05, 0.16), l, 1.2)), M3::ID, v(x, 0.0, 0.0), 0.0)
            })
            .collect();
        for p in &mut self.parts {
            if matches!(p.mat, WALL | STONE) {
                p.decals.extend(blobs.iter().map(|q| Decal { vol: *q, mat: LEAF }));
            }
        }
    }
    fn plant(&mut self, x: f32, z: f32) {
        self.push(Part::new(RUST).add(Prim::bone(v(x, 0.05, z), v(x, 0.30, z), 0.12, 0.17, 0.0)).slab(V3::ZERO, v(0.0, 1.0, 0.0), 0.0, 0.32));
        for i in 0..9 {
            let a = i as f32 * 0.7 - 2.8;
            let l = self.r.range(0.22, 0.42);
            self.rod(LEAF, v(x, 0.32, z), v(x + a.sin() * l, 0.36 + l * 0.8 * (1.0 - a.abs() * 0.12), z + a.cos() * 0.1), 0.026);
        }
    }
    fn ac_unit(&mut self, x: f32, y: f32) {
        self.bx(METAL, [x - 0.36, y, 0.0], [x + 0.36, y + 0.46, 0.34]);
        self.push(Part::new(DARK).add(Prim::new(Shape::Cyl(0.02, 0.17, 0.004), M3::rot_x(90.0 * DEG), v(x - 0.10, y + 0.23, 0.345), 0.0)));
        for i in 0..3 {
            self.tilt(METAL, v(x - 0.10, y + 0.23, 0.37), v(0.155, 0.022, 0.006), M3::rot_z(i as f32 * 60.0 * DEG));
        }
        self.bx(DARK, [x + 0.14, y + 0.08, 0.33], [x + 0.30, y + 0.38, 0.352]).bump = Bump::Slat(0.05, 0.6);
        self.rod(RUST, v(x - 0.3, y - 0.12, 0.0), v(x - 0.3, y, 0.25), 0.02);
        self.rod(RUST, v(x + 0.3, y - 0.12, 0.0), v(x + 0.3, y, 0.25), 0.02);
    }
    fn lantern(&mut self, x: f32, y: f32, z: f32, m: u8) {
        self.rod(INK, v(x, y + 0.18, z), v(x, y + 0.42, z), 0.012);
        let p = self.ball(m, v(x, y, z), v(0.15, 0.17, 0.15));
        p.bump = Bump::Slat(0.06, 0.8);
        self.cy(INK, v(x, y + 0.165, z), 0.02, 0.07);
        self.cy(INK, v(x, y - 0.165, z), 0.02, 0.07);
    }
    /// Someone minding the shop: just enough shape to feel watched.
    fn keeper(&mut self, x: f32, y: f32, z: f32, hat: bool) {
        self.push(Part::new(PAPER).add(Prim::new(Shape::Ellipsoid(v(0.24, 0.34, 0.17)), M3::ID, v(x, y + 0.20, z), 0.0)).add(Prim::bone(v(x - 0.2, y + 0.36, z), v(x - 0.27, y + 0.02, z + 0.12), 0.08, 0.06, 0.05)).add(Prim::bone(v(x + 0.2, y + 0.36, z), v(x + 0.26, y + 0.04, z + 0.14), 0.08, 0.06, 0.05)));
        self.ball(FRUIT, v(x, y + 0.66, z + 0.02), v(0.115, 0.145, 0.12));
        if hat {
            self.cy(PAPER, v(x, y + 0.80, z), 0.055, 0.125);
        } else {
            self.ball(INK, v(x, y + 0.72, z - 0.01), v(0.13, 0.11, 0.125));
        }
    }
}

/// Builds the sculpt for a piece. Origin: where the wall meets the floor, at
/// the piece's left edge.
pub fn sculpt(p: &Piece) -> Vec<Part> {
    // The same piece looks the same wherever it stands, so it can be moved
    // without being drawn again.
    let mut q = p.clone();
    q.x = 0.0;
    for k in COLOURS {
        q.args.remove(k);
    }
    let seed = stamp(&serde_json::to_string(&q).unwrap_or_default()) & 0xffff;
    let mut b = B { parts: vec![], g: 0, r: Rng::new(seed), w: p.w / SET_PPM };
    match p.kit.as_str() {
        "shop" => shop(&mut b, p),
        "alley" => alley(&mut b, p),
        "warehouse" => warehouse(&mut b, p),
        "icehouse" => icehouse(&mut b, p),
        "tramcab" => tramcab(&mut b, p),
        "boxcar" => boxcar(&mut b, p),
        "rail" => rail(&mut b),
        "tunnel" => tunnel(&mut b, p),
        "parapet" => parapet(&mut b, p),
        "breach" => breach(&mut b),
        "hut" => hut(&mut b, p),
        "lighthouse" => lighthouse(&mut b, p),
        "post" => post(&mut b),
        "nets" => nets(&mut b),
        "bollards" => bollards(&mut b),
        "arch" => arch(&mut b),
        "beacon" => beacon(&mut b, p.flag("out")),
        "ferry" => ferry(&mut b, p),
        "reef" => reef(&mut b),
        "lifeboat" => lifeboat(&mut b),
        "drape" => club::drape(&mut b, p),
        "bandstand" => club::bandstand(&mut b, p),
        "bar" => club::bar(&mut b, p),
        "booth" => club::booth(&mut b, p),
        "foyer" => club::foyer(&mut b, p),
        "palm" => club::palm(&mut b),
        "ropes" => club::ropes(&mut b),
        "cannery" => cannery::cannery(&mut b, p),
        "chains" => cannery::chains(&mut b),
        "shaft" => tower::shaft(&mut b, p),
        "hoist" => tower::hoist(&mut b, p),
        "lamproom" => tower::lamproom(&mut b, p),
        "lens" => tower::lens(&mut b, p),
        // Written out in the stage, on a wall of dressed stone if it gives a `tall`.
        "made" => {
            if p.num("tall", 0.0) > 0.0 {
                b.wall(WALL, 0.0, 0.0, p.w / SET_PPM, p.num("tall", 0.0), 0.0, Bump::Brick(p.num("stone", 0.62), p.num("stone", 0.62) * 0.5));
            }
            for s in p.args.get("parts").and_then(|v| v.as_array()).into_iter().flatten().filter_map(|v| v.as_str()) {
                b.parts.extend(crate::props::written(s, &sm::NAMES, v(0.0, 0.0, 0.0), 1.0));
            }
        }
        "rampart" => castle::rampart(&mut b, p),
        "gatehouse" => castle::gatehouse(&mut b, p),
        "tower" => castle::tower(&mut b, p),
        "hall" => castle::hall(&mut b, p),
        "palisade" => castle::palisade(&mut b, p),
        "cottage" => castle::cottage(&mut b, p),
        "tree" => castle::tree(&mut b, p),
        "brazier" => castle::brazier(&mut b),
        "torch" => {
            let x = b.w * 0.5;
            castle::torch(&mut b, x, 1.6, 0.0)
        }
        "banner" => castle::banner(&mut b, p),
        "stakes" => castle::stakes(&mut b),
        _ => b.wall(WALL, 0.0, 0.0, p.w.max(60.0) / SET_PPM, 3.9, 0.0, Bump::Brick(0.30, 0.13)),
    }
    for q in &mut b.parts {
        q.finish();
    }
    b.parts
}
/// Kits the Workshop can offer.
/// Arguments that only touch the palette.
pub const COLOURS: [&str; 3] = ["color", "neon", "paint"];
pub const KITS: [&str; 45] = ["made", "rampart", "gatehouse", "tower", "hall", "palisade", "cottage", "tree", "brazier", "torch", "banner", "stakes", "lifeboat", "cannery", "chains", "drape", "bandstand", "bar", "booth", "foyer", "palm", "ropes", "beacon", "ferry", "reef", "shop", "alley", "warehouse", "icehouse", "tramcab", "boxcar", "rail", "tunnel", "parapet", "breach", "hut", "lighthouse", "post", "nets", "bollards", "arch", "shaft", "hoist", "lamproom", "lens"];

fn shop(b: &mut B, p: &Piece) {
    let w = b.w;
    let brick = Bump::Brick(0.30, 0.13);
    let door = w > 3.3;
    let dw = if door { 1.12 } else { 0.0 };
    let (x0, x1) = (0.34, w - 0.34 - dw);
    let mid = (x0 + x1) * 0.5;
    let top = 2.42;
    // Shell: pilasters, lintel, riser.
    b.wall(WALL, 0.0, top, w, 3.95, 0.0, brick);
    b.wall(WALL, 0.0, 0.0, x0, top, 0.0, brick);
    b.wall(WALL, x1, 0.0, if door { x1 + 0.16 } else { w }, top, 0.0, brick);
    if door {
        b.wall(WALL, w - 0.34, 0.0, w, top, 0.0, brick);
    }
    for x in [0.0, w - 0.17] {
        b.bx(TRIM, [x, 0.0, 0.0], [x + 0.17, 3.95, 0.09]);
        b.bx(STONE, [x - 0.02, 0.0, 0.0], [x + 0.19, 0.34, 0.13]);
    }
    b.bx(TRIM, [0.0, top + 0.02, 0.0], [w, top + 0.14, 0.12]);
    let goods = p.str("goods", "");
    let shut = p.flag("shutter");
    if shut {
        let s = b.bx(METAL, [x0, 0.06, -0.12], [x1, top, -0.08]);
        s.bump = Bump::Slat(0.105, 1.1);
        // Somebody has been here with a spray can.
        B::paint_text(s, RED, "UNDERTOW", mid, 0.95, -0.08, 0.42, 0.75);
        for (i, x) in [(0, -0.9f32), (1, 0.2), (2, 0.8)] {
            s.decals.push(Decal { vol: Prim::new(Shape::Ellipsoid(v(0.05, 0.22 + 0.05 * i as f32, 0.2)), M3::ID, v(mid + x, 0.80, -0.08), 0.0), mat: RED });
        }
        b.bx(IRON, [x0, 0.0, -0.14], [x1, 0.09, -0.04]);
        b.bx(STEEL, [mid - 0.06, 0.04, -0.06], [mid + 0.06, 0.17, 0.0]);
        b.poster(x0 + 0.36, 1.85, -0.07, CLOTH);
        b.poster(x1 - 0.34, 1.80, -0.07, FRUIT);
    } else {
        // The lit room behind.
        b.bx(PANE, [x0 - 0.05, 0.2, -0.95], [x1 + 0.05, top, -0.90]).bump = Bump::Tile(0.24, 0.16);
        b.bx(WOOD2, [x0 - 0.06, 0.0, -0.9], [x0, top, -0.02]);
        b.bx(WOOD2, [x1, 0.0, -0.9], [x1 + 0.06, top, -0.02]);
        b.bx(DARK, [x0, top - 0.02, -0.9], [x1, top + 0.03, -0.02]);
        b.bx(TRIM, [x0, 0.0, -0.9], [x1, 0.10, 0.02]);
        match goods {
            "noodle" => {
                b.bx(WOOD, [x0, 0.10, -0.30], [x1, 0.92, -0.06]).bump = Bump::Board(0.16);
                b.bx(WOOD2, [x0 - 0.02, 0.92, -0.40], [x1 + 0.02, 1.00, 0.10]);
                for i in 0..3 {
                    let x = x0 + 0.42 + i as f32 * (x1 - x0 - 0.8) * 0.5;
                    if i != 1 {
                        b.cy(STEEL, v(x, 1.15, -0.45), 0.17, 0.21);
                        b.cy(METAL, v(x, 1.33, -0.45), 0.02, 0.22);
                        b.ball(INK, v(x, 1.375, -0.45), v(0.03, 0.03, 0.03));
                    }
                    b.push(Part::new(RED).add(Prim::bone(v(x + 0.22, 1.02, -0.02), v(x + 0.22, 1.10, -0.02), 0.05, 0.10, 0.0)).slab(v(0.0, 1.0, 0.0), v(0.0, 1.0, 0.0), 0.0, 0.10));
                    // Stools out front.
                    let sx = x0 + 0.30 + i as f32 * (x1 - x0 - 0.6) * 0.5;
                    b.cy(RED, v(sx, 0.58, 0.28), 0.045, 0.17);
                    b.rod(STEEL, v(sx, 0.05, 0.28), v(sx, 0.54, 0.28), 0.03);
                    b.cy(IRON, v(sx, 0.03, 0.28), 0.025, 0.13);
                }
                b.keeper(mid + 0.1, 0.70, -0.60, true);
                b.bx(WOOD2, [x0, 1.78, -0.88], [x1, 1.83, -0.66]);
                for i in 0..8 {
                    let x = x0 + 0.16 + i as f32 * (x1 - x0 - 0.3) / 7.0;
                    let m = [RED, LEAF, PAPER, FRUIT][i % 4];
                    b.cy(m, v(x, 1.92, -0.76), 0.09, 0.055);
                }
                // Door curtain.
                let n = 5;
                for i in 0..n {
                    let cw = (x1 - x0) / n as f32;
                    let x = x0 + cw * i as f32;
                    let l = 0.40 + 0.03 * (i as f32 * 2.0).sin();
                    let q = b.bx(CLOTH, [x + 0.015, top - l, -0.02], [x + cw - 0.015, top, 0.02]);
                    q.bump = Bump::Corr(0.24);
                    if i % 2 == 0 {
                        q.decals.push(Decal { vol: Prim::new(Shape::Ellipsoid(v(0.11, 0.11, 0.2)), M3::ID, v(x + cw * 0.5, top - 0.22, 0.02), 0.0), mat: PAPER });
                    }
                }
                for i in 0..3 {
                    b.lantern(x0 + 0.35 + i as f32 * (x1 - x0 - 0.7) * 0.5, 1.96, 0.46, NEON);
                }
            }
            "fish" => {
                // Two raked beds of ice.
                for (row, (y, z)) in [(0, (0.62f32, 0.20f32)), (1, (1.02, -0.24))] {
                    b.bx(if row == 0 { WOOD } else { METAL }, [x0 - 0.02, 0.0, z - 0.34], [x1 + 0.02, y - 0.02, z + 0.20]).bump = if row == 0 { Bump::Slat(0.14, 0.2) } else { Bump::None };
                    let rot = M3::rot_x(26.0 * DEG);
                    b.tilt(ICE, v(mid, y, z), v((x1 - x0) * 0.5, 0.05, 0.30), rot).bump = Bump::Rough(1.5, 26.0);
                    b.tilt(METAL, v(mid, y - 0.10, z + 0.29), v((x1 - x0) * 0.5 + 0.03, 0.07, 0.02), M3::ID);
                    let n = ((x1 - x0) / 0.34) as i32;
                    for i in 0..n {
                        let x = x0 + 0.20 + i as f32 * (x1 - x0 - 0.36) / (n - 1).max(1) as f32;
                        let m = match (i + row * 2) / 3 % 3 { 0 => FISH, 1 => FISH2, _ => FISH };
                        let a = 62.0 + b.r.range(-9.0, 9.0);
                        let len = b.r.range(0.40, 0.50);
                        b.fish(v(x, y + 0.085, z + 0.02), len, rot.mul(&M3::rot_z(a * DEG)), m);
                    }
                    for i in 0..3 {
                        let x = x0 + 0.38 + i as f32 * (x1 - x0 - 0.7) * 0.5;
                        let q = b.tilt(PAPER, v(x, y + 0.13, z + 0.25), v(0.12, 0.08, 0.008), M3::rot_x(-8.0 * DEG));
                        q.decals.push(Decal { vol: Prim::new(Shape::Box(v(0.07, 0.022, 0.1), 0.0), M3::ID, v(x, y + 0.13, z + 0.25), 0.0), mat: RED });
                    }
                }
                b.keeper(mid - 0.5, 0.88, -0.62, false);
                b.rod(STEEL, v(x0, 2.14, -0.30), v(x1, 2.14, -0.30), 0.02);
                let n = ((x1 - x0) / 0.42) as i32;
                for i in 0..n {
                    let x = x0 + 0.24 + i as f32 * (x1 - x0 - 0.4) / (n - 1).max(1) as f32;
                    b.fish(v(x, 1.84, -0.30), 0.44, M3::rot_z(-90.0 * DEG), if i % 3 == 1 { FISH2 } else { FISH });
                }
                b.lantern(x0 + 0.5, 1.92, 0.5, LAMP);
                b.lantern(x1 - 0.5, 1.92, 0.5, LAMP);
            }
            "arcade" => {
                let n = ((x1 - x0) / 0.80) as i32;
                for i in 0..n {
                    let x = x0 + 0.42 + i as f32 * (x1 - x0 - 0.84) / (n - 1).max(1) as f32;
                    let m = [CLOTH, WOOD, CLOTH2][i as usize % 3];
                    b.bx(m, [x - 0.33, 0.1, -0.75], [x + 0.33, 1.00, -0.18]);
                    b.bx(m, [x - 0.33, 1.0, -0.78], [x + 0.33, 1.92, -0.40]);
                    b.tilt(INK, v(x, 1.03, -0.20), v(0.32, 0.03, 0.17), M3::rot_x(12.0 * DEG));
                    b.rod(STEEL, v(x - 0.14, 1.05, -0.16), v(x - 0.14, 1.15, -0.16), 0.014);
                    b.ball(RED, v(x - 0.14, 1.17, -0.16), v(0.034, 0.034, 0.034));
                    for k in 0..3 {
                        b.ball([NEON2, LAMP, NEON][k], v(x + 0.02 + 0.085 * k as f32, 1.07, -0.14), v(0.027, 0.02, 0.027));
                    }
                    let s = b.tilt(NEON2, v(x, 1.40, -0.395), v(0.25, 0.20, 0.02), M3::rot_x(-10.0 * DEG));
                    s.decals.push(Decal { vol: Prim::new(Shape::Box(v(0.3, 0.05, 0.3), 0.0), M3::ID, v(x, 1.25, -0.39), 0.0), mat: LEAF });
                    s.decals.push(Decal { vol: Prim::new(Shape::Ellipsoid(v(0.05, 0.08, 0.3)), M3::ID, v(x - 0.10, 1.36, -0.39), 0.0), mat: RED });
                    s.decals.push(Decal { vol: Prim::new(Shape::Ellipsoid(v(0.05, 0.08, 0.3)), M3::ID, v(x + 0.09, 1.36, -0.39), 0.0), mat: INK });
                    s.decals.push(Decal { vol: Prim::new(Shape::Box(v(0.2, 0.014, 0.3), 0.0), M3::ID, v(x, 1.54, -0.39), 0.0), mat: LAMP });
                    b.bx(NEON, [x - 0.29, 1.70, -0.40], [x + 0.29, 1.87, -0.37]);
                }
                b.bx(NEON, [x0, top - 0.05, 0.0], [x1, top - 0.01, 0.04]);
                b.bx(NEON2, [x0, 0.12, 0.02], [x1, 0.15, 0.05]);
            }
            "flash" => {
                for i in 0..((x1 - x0) / 0.42) as i32 {
                    for j in 0..2 {
                        let (x, y) = (x0 + 0.24 + i as f32 * 0.42, 1.36 + j as f32 * 0.52);
                        b.bx(WOOD2, [x - 0.17, y - 0.21, -0.90], [x + 0.17, y + 0.21, -0.86]);
                        let m = [RED, CLOTH, LEAF, INK][(i + j) as usize % 4];
                        b.bx(PAPER, [x - 0.14, y - 0.18, -0.86], [x + 0.14, y + 0.18, -0.84]).decals.push(Decal { vol: Prim::new(Shape::Ellipsoid(v(0.09, 0.12, 0.2)), M3::rot_z(i as f32), v(x, y, -0.84), 0.0), mat: m });
                    }
                }
                b.bx(RED, [mid - 0.55, 0.50, -0.60], [mid + 0.25, 0.66, -0.25]);
                b.tilt(RED, v(mid - 0.62, 0.95, -0.42), v(0.07, 0.36, 0.18), M3::rot_z(18.0 * DEG));
                b.rod(STEEL, v(mid - 0.15, 0.1, -0.42), v(mid - 0.15, 0.5, -0.42), 0.06);
                b.keeper(mid + 0.55, 0.62, -0.45, false);
                b.wall(WALL, x0, 0.0, x1, 0.52, 0.0, brick);
                b.bx(TRIM, [x0, 0.52, -0.05], [x1, 0.60, 0.08]);
                b.rod(NEON2, v(x0 + 0.1, 2.28, 0.0), v(x1 - 0.1, 2.28, 0.0), 0.018);
            }
            _ => {
                b.wall(WALL, x0, 0.0, x1, 0.7, 0.0, brick);
                b.keeper(mid, 0.75, -0.5, false);
            }
        }
    }
    if door {
        let dx = x1 + 0.16;
        b.bx(DARK, [dx - 0.02, 0.0, -0.3], [dx + dw - 0.12, 2.36, -0.24]);
        let d = b.bx(WOOD, [dx + 0.05, 0.05, -0.24], [dx + dw - 0.20, 2.28, -0.16]);
        d.bump = Bump::Board(0.17);
        b.bx(PANE, [dx + 0.20, 1.22, -0.17], [dx + dw - 0.36, 1.98, -0.145]);
        b.bx(WOOD2, [dx + 0.43, 1.22, -0.16], [dx + 0.47, 1.98, -0.13]);
        b.bx(WOOD2, [dx + 0.18, 1.56, -0.16], [dx + dw - 0.34, 1.60, -0.13]);
        b.ball(STEEL, v(dx + 0.16, 1.02, -0.13), v(0.035, 0.035, 0.035));
        b.bx(STONE, [dx - 0.06, 0.0, -0.2], [dx + dw - 0.08, 0.09, 0.16]);
        b.bx(TRIM, [dx - 0.04, 0.09, -0.02], [dx + 0.03, 2.38, 0.06]);
        b.bx(TRIM, [dx + dw - 0.19, 0.09, -0.02], [dx + dw - 0.12, 2.38, 0.06]);
    }
    if p.args.contains_key("awning") && !shut {
        let n = ((x1 - x0 + 0.3) / 0.27).round().max(3.0) as i32;
        let sw = (x1 - x0 + 0.3) / n as f32;
        let rot = M3::rot_x(34.0 * DEG);
        for i in 0..n {
            let x = x0 - 0.15 + sw * (i as f32 + 0.5);
            let m = if i % 2 == 0 { AWN } else { AWN2 };
            b.tilt(m, v(x, 2.42, 0.38), v(sw * 0.5, 0.018, 0.42), rot).line_group = 252;
            let q = b.push(Part::new(m).add(Prim::new(Shape::Box(v(sw * 0.5, 0.05, 0.012), 0.004), M3::ID, v(x, 2.145, 0.735), 0.0)).add(Prim::new(Shape::Ellipsoid(v(sw * 0.48, 0.075, 0.014)), M3::ID, v(x, 2.10, 0.735), 0.0)));
            q.line_group = 253;
        }
        for x in [x0 - 0.13, x1 + 0.13] {
            b.rod(IRON, v(x, 2.02, 0.02), v(x, 2.20, 0.70), 0.016);
        }
    }
    let s = p.str("sign", "");
    if !s.is_empty() {
        let cap = ((w - 0.9) / letter::measure(s) * 6.0).min(0.44);
        let sw = letter::measure(s) * cap / 6.0;
        let c = w * 0.5 - if p.args.contains_key("vert") { 0.25 } else { 0.0 };
        b.bx(SIGN, [c - sw * 0.5 - 0.22, 2.74, 0.0], [c + sw * 0.5 + 0.22, 2.74 + cap + 0.30, 0.14]);
        for y in [2.76, 2.72 + cap + 0.30] {
            b.rod(NEON2, v(c - sw * 0.5 - 0.17, y, 0.16), v(c + sw * 0.5 + 0.17, y, 0.16), 0.014);
        }
        b.neon(NEON, s, c, 2.89, 0.19, cap, 0.034);
    }
    let t = p.str("vert", "");
    if !t.is_empty() {
        let n = t.chars().count() as f32;
        let x = w - 0.42;
        let y1 = 3.55;
        let y0 = y1 - n * 0.44 - 0.12;
        b.bx(SIGN, [x - 0.25, y0, 0.42], [x + 0.25, y1, 0.58]);
        b.rod(NEON, v(x - 0.22, y0 + 0.04, 0.60), v(x - 0.22, y1 - 0.04, 0.60), 0.013);
        b.rod(NEON, v(x + 0.22, y0 + 0.04, 0.60), v(x + 0.22, y1 - 0.04, 0.60), 0.013);
        b.rod(IRON, v(x, y1 - 0.2, 0.0), v(x, y1 - 0.2, 0.45), 0.025);
        b.rod(IRON, v(x, y0 + 0.2, 0.0), v(x, y0 + 0.2, 0.45), 0.025);
        for (i, c) in t.chars().enumerate() {
            b.neon(NEON2, &c.to_string(), x, y1 - 0.42 - 0.44 * i as f32, 0.62, 0.31, 0.030);
        }
    }
    b.pipe(RUST, 0.26, 0.0, 3.9, 0.10, 0.045);
    if b.r.chance(0.6) && !shut {
        b.ac_unit(w * 0.5 + 0.7, 3.42);
    }
    if door && b.r.chance(0.7) {
        b.plant(w - 0.22, 0.24);
    }
    b.cable(INK, v(-0.1, 3.62, 0.2), v(w + 0.1, 3.55, 0.2), 0.22, 0.014);
}

fn alley(b: &mut B, p: &Piece) {
    let w = b.w;
    b.bx(STONE, [0.0, -0.2, -2.4], [w, 0.0, 0.0]).bump = Bump::Tile(0.5, 0.5);
    b.wall(WALL, 0.0, 0.0, w, 3.95, -2.2, Bump::Brick(0.30, 0.13));
    b.bx(TRIM, [-0.05, 0.0, -2.2], [0.10, 3.95, 0.0]).bump = Bump::Brick(0.30, 0.13);
    b.bx(TRIM, [w - 0.10, 0.0, -2.2], [w + 0.05, 3.95, 0.0]).bump = Bump::Brick(0.30, 0.13);
    let c = w * 0.5;
    // A window with the light still on, and the ladder nobody should use.
    b.bx(TRIM, [c - 0.06, 2.10, -2.2], [c + 0.70, 2.98, -2.12]);
    b.bx(PANE, [c, 2.16, -2.14], [c + 0.64, 2.92, -2.10]);
    b.bx(TRIM, [c + 0.30, 2.16, -2.12], [c + 0.34, 2.92, -2.08]);
    b.bx(TRIM, [c, 2.52, -2.12], [c + 0.64, 2.56, -2.08]);
    for x in [0.30, 0.62] {
        b.rod(IRON, v(x, 0.9, -1.95), v(x, 3.9, -1.95), 0.022);
    }
    for i in 0..10 {
        let y = 1.0 + i as f32 * 0.3;
        b.rod(IRON, v(0.30, y, -1.95), v(0.62, y, -1.95), 0.018);
    }
    // Skip, bags, a box.
    let x = c + 0.18;
    b.bx(LEAF, [x - 0.58, 0.10, -1.35], [x + 0.58, 0.86, -0.62]).bump = Bump::Corr(0.30);
    b.tilt(LEAF, v(x, 0.93, -1.0), v(0.62, 0.035, 0.40), M3::rot_x(8.0 * DEG));
    b.bx(PAPER, [x - 0.30, 0.42, -0.62], [x + 0.05, 0.62, -0.60]).decals.push(Decal { vol: Prim::new(Shape::Box(v(0.13, 0.02, 0.1), 0.0), M3::ID, v(x - 0.12, 0.52, -0.6), 0.0), mat: RED });
    for (dx, z, s) in [(-0.74f32, -0.45f32, 0.21f32), (-0.52, -0.32, 0.17)] {
        b.push(Part::new(TAR).add(Prim::new(Shape::Ellipsoid(v(s, s * 0.95, s)), M3::ID, v(x + dx, s * 0.85, z), 0.0)).add(Prim::bone(v(x + dx, s * 1.6, z), v(x + dx + 0.03, s * 2.05, z), 0.05, 0.03, 0.08))).bump = Bump::Folds(0.02, 18.0);
    }
    b.pipe(RUST, w - 0.24, 0.0, 3.9, -1.6, 0.06);
    b.gooseneck(c - 0.02, 2.62, -0.55);
    b.rod(IRON, v(0.0, 2.80, -0.45), v(w, 2.80, -0.45), 0.025);
    // Washing.
    b.cable(ROPE, v(0.05, 3.55, -0.8), v(w - 0.05, 3.48, -0.8), 0.10, 0.010);
    for i in 0..3 {
        let x = 0.35 + i as f32 * (w - 0.7) * 0.5;
        let m = [CLOTH2, RED, CLOTH][i];
        let l = 0.40 + 0.12 * (i as f32 * 1.7).sin();
        b.bx(m, [x - 0.17, 3.44 - l, -0.82], [x + 0.17, 3.46, -0.79]).bump = Bump::Corr(0.20);
    }
    if p.flag("steam") {
        b.bx(IRON, [c - 0.40, 0.0, -0.42], [c + 0.10, 0.035, -0.12]).bump = Bump::Slat(0.07, 0.9);
    }
}

fn warehouse(b: &mut B, p: &Piece) {
    let w = b.w;
    b.wall(WALL, 0.0, 0.42, w, 3.95, 0.0, Bump::Corr(0.17));
    b.wall(STONE, 0.0, 0.0, w, 0.44, 0.05, Bump::Tile(0.62, 0.44));
    b.bx(TRIM, [0.0, 2.62, 0.0], [w, 2.74, 0.10]);
    for x in [0.0, w - 0.18] {
        b.bx(TRIM, [x, 0.0, 0.0], [x + 0.18, 3.95, 0.11]);
    }
    // The big sliding door on its rail.
    let (dw, dx) = ((w * 0.42).min(2.5), w * 0.29 + 0.2);
    b.bx(IRON, [dx - dw * 0.55, 2.52, 0.0], [dx + dw * 0.62, 2.60, 0.18]);
    let d = b.bx(WOOD, [dx - dw * 0.5, 0.05, 0.02], [dx + dw * 0.5, 2.46, 0.12]);
    d.bump = Bump::Board(0.19);
    B::paint_text(d, PAPER, p.str("number", "3"), dx, 0.95, 0.12, 0.85, 0.72);
    for y in [0.14, 1.26 + 0.62, 2.36] {
        b.bx(WOOD2, [dx - dw * 0.5, y - 0.07, 0.11], [dx + dw * 0.5, y + 0.07, 0.16]);
    }
    for sx in [-1.0f32, 1.0] {
        b.bx(WOOD2, [dx + sx * (dw * 0.5 - 0.07) - 0.07, 0.05, 0.11], [dx + sx * (dw * 0.5 - 0.07) + 0.07, 2.46, 0.155]);
        b.bx(IRON, [dx + sx * dw * 0.32 - 0.05, 2.40, 0.12], [dx + sx * dw * 0.32 + 0.05, 2.60, 0.21]);
        b.cy(FRUIT, v(dx + sx * (dw * 0.5 + 0.20), 0.36, 0.34), 0.36, 0.085);
        let z = v(dx + sx * (dw * 0.5 + 0.20), 0.0, 0.34);
        for y in [0.18, 0.44, 0.68] {
            b.cy(INK, v(z.x, y, z.z), 0.055, 0.088);
        }
    }
    b.bx(STEEL, [dx + dw * 0.32, 1.02, 0.15], [dx + dw * 0.36, 1.42, 0.21]);
    // Lit window row, then stock waiting for a boat.
    let wx = dx + dw * 0.5 + 0.55;
    let n = ((w - wx - 0.3) / 0.62) as i32;
    for i in 0..n {
        let x = wx + i as f32 * 0.62;
        b.bx(IRON, [x, 1.62, -0.02], [x + 0.54, 2.42, 0.05]);
        let lit = b.r.chance(0.6);
        for j in 0..4 {
            let (a, c) = (x + 0.04 + (j % 2) as f32 * 0.24, 1.66 + (j / 2) as f32 * 0.37);
            let m = if lit { PANE } else { GLASS };
            b.bx(m, [a, c, 0.03], [a + 0.22, c + 0.34, 0.06]);
        }
    }
    if n > 0 {
        b.crate_at(wx + 0.30, 0.0, 0.34, 0.78);
        b.crate_at(wx + 1.10, 0.0, 0.38, 0.62);
        b.crate_at(wx + 0.52, 0.66, 0.30, 0.60);
        // Net over the lot.
        b.push(Part::new(ROPE).add(Prim::new(Shape::Ellipsoid(v(0.30, 0.16, 0.22)), M3::ID, v(wx + 1.12, 0.58, 0.20), 0.0))).bump = Bump::Ribs(0.05, 60.0);
        for i in 0..3 {
            b.ball(RED, v(wx + 0.95 + 0.17 * i as f32, 0.66, 0.36), v(0.065, 0.055, 0.055));
        }
    }
    let s = p.str("sign", "");
    let cap = ((w - 0.9) / letter::measure(s).max(1.0) * 6.0).min(0.42);
    b.sign(SIGN, PAPER, s, w * 0.5, 2.98, 0.10, cap, 0.18);
    b.gooseneck(w * 0.27, 3.55, 0.08);
    b.gooseneck(w * 0.73, 3.55, 0.08);
    b.pipe(RUST, w - 0.32, 0.4, 3.9, 0.10, 0.05);
}

fn icehouse(b: &mut B, p: &Piece) {
    let w = b.w;
    b.wall(WALL, 0.0, 0.0, w, 3.95, 0.0, Bump::Tile(0.26, 0.20));
    b.bx(STONE, [0.0, 0.0, 0.0], [w, 0.30, 0.10]);
    b.bx(CLOTH, [0.0, 0.62, 0.0], [w, 0.74, 0.03]);
    b.bx(TRIM, [0.0, 2.56, 0.0], [w, 2.70, 0.14]);
    let bays = (w / 3.1).round().max(1.0) as i32;
    let bw = w / bays as f32;
    for i in 0..=bays {
        let x = (i as f32 * bw).min(w - 0.22);
        b.bx(TRIM, [x - 0.02, 0.0, 0.0], [x + 0.22, 3.95, 0.16]);
    }
    for i in 0..bays {
        let c = (i as f32 + 0.5) * bw + 0.1;
        match i % 4 {
            0 | 2 => {
                // Cold-room mouth with a plastic strip curtain.
                b.bx(VOID, [c - 0.98, 0.0, -0.02], [c + 0.98, 2.40, 0.02]);
                b.bx(STEEL, [c - 1.08, 0.0, 0.0], [c - 0.96, 2.46, 0.12]);
                b.bx(STEEL, [c + 0.96, 0.0, 0.0], [c + 1.08, 2.46, 0.12]);
                b.bx(STEEL, [c - 1.08, 2.34, 0.0], [c + 1.08, 2.48, 0.14]);
                for k in 0..11 {
                    let x = c - 0.90 + k as f32 * 0.18;
                    let l = b.r.range(0.0, 0.10);
                    b.bx(ICE, [x - 0.085, 0.05 + l, 0.02 + 0.02 * (k % 2) as f32], [x + 0.085, 2.34, 0.04 + 0.02 * (k % 2) as f32]).bump = Bump::Corr(0.36);
                }
                // Blocks of ice on a pallet.
                b.bx(WOOD2, [c + 1.12, 0.0, 0.10], [c + 1.62, 0.09, 0.50]);
                b.bx(ICE, [c + 1.14, 0.09, 0.14], [c + 1.60, 0.50, 0.46]);
                b.bx(ICE, [c + 1.20, 0.50, 0.16], [c + 1.54, 0.84, 0.42]);
            }
            1 => {
                // The day's catch, hung by the tail.
                b.bx(DARK, [c - 1.15, 0.80, -0.01], [c + 1.15, 2.34, 0.03]);
                b.rod(STEEL, v(c - 1.18, 2.26, 0.26), v(c + 1.18, 2.26, 0.26), 0.028);
                for k in 0..5 {
                    let x = c - 0.92 + k as f32 * 0.46;
                    b.rod(STEEL, v(x, 2.24, 0.26), v(x, 2.08, 0.26), 0.012);
                    let l = b.r.range(0.95, 1.22);
                    b.fish(v(x, 2.06 - l * 0.55, 0.26), l, M3::rot_z(-90.0 * DEG), if k == 2 { FISH2 } else { FISH });
                }
                b.bx(STEEL, [c - 1.05, 0.0, 0.10], [c + 1.05, 0.50, 0.52]);
                b.bx(ICE, [c - 1.0, 0.48, 0.14], [c + 1.0, 0.57, 0.48]).bump = Bump::Rough(1.6, 24.0);
            }
            _ => {
                // The scale, and the board that is never updated.
                b.bx(INK, [c - 0.75, 1.08, 0.0], [c + 0.75, 2.30, 0.05]);
                b.bx(WOOD, [c - 0.80, 1.02, 0.0], [c + 0.80, 1.08, 0.08]);
                for (k, t) in ["COD 9", "EEL 14", "MOE 0"].iter().enumerate() {
                    let q = b.parts.len() - 2;
                    B::paint_text(&mut b.parts[q], PAPER, t, c, 1.95 - k as f32 * 0.36, 0.05, 0.21, 0.6);
                }
                b.bx(STEEL, [c - 0.45, 0.0, 0.16], [c + 0.45, 0.14, 0.60]);
                b.rod(STEEL, v(c + 0.38, 0.1, 0.24), v(c + 0.38, 0.94, 0.24), 0.04);
                b.push(Part::new(PAPER).add(Prim::new(Shape::Cyl(0.05, 0.19, 0.01), M3::rot_x(90.0 * DEG), v(c + 0.38, 1.02, 0.28), 0.0)));
                b.rod(RED, v(c + 0.38, 1.02, 0.34), v(c + 0.48, 1.12, 0.34), 0.012);
            }
        }
    }
    // One very large neon fish.
    let c = w * 0.5;
    let s = p.str("sign", "");
    let cap = ((w - 3.6) / letter::measure(s).max(1.0) * 6.0).min(0.46);
    let sw = letter::measure(s) * cap / 6.0;
    b.bx(SIGN, [c - sw * 0.5 - 1.5, 2.84, 0.05], [c + sw * 0.5 + 0.3, 3.62, 0.20]);
    b.neon(NEON, s, c + 0.05, 3.0, 0.24, cap, 0.036);
    let fx = c - sw * 0.5 - 0.80;
    let ring: Vec<V3> = (0..=14).map(|i| { let a = i as f32 / 14.0 * 5.3 - 2.65; v(fx + a.cos() * 0.42, 3.23 + a.sin() * 0.22, 0.24) }).collect();
    for q in ring.windows(2) {
        b.rod(FRUIT, q[0], q[1], 0.020).mat = NEON2;
    }
    for (a, d) in [((-0.37f32, 0.10f32), (-0.60f32, 0.24f32)), ((-0.60, 0.24), (-0.60, -0.24)), ((-0.60, -0.24), (-0.37, -0.10))] {
        b.rod(NEON2, v(fx + a.0, 3.23 + a.1, 0.24), v(fx + d.0, 3.23 + d.1, 0.24), 0.020);
    }
    b.ball(NEON2, v(fx + 0.24, 3.28, 0.24), v(0.035, 0.035, 0.03));
    for x in [w * 0.12, w * 0.88] {
        b.gooseneck(x, 2.95, 0.10);
    }
}

fn tramcab(b: &mut B, p: &Piece) {
    let w = b.w;
    let r = 0.20;
    b.bx(IRON, [0.0, -0.1, -0.6], [w + 0.05, 0.22, 0.05]).bump = Bump::Slat(0.12, 0.3);
    b.push(Part::new(WALL).add(Prim::new(Shape::Box(v(w * 0.5, 1.45, 0.8), r), M3::ID, v(w * 0.5 - 0.12, 1.66, -0.80), 0.0)));
    b.bx(PAPER, [0.0, 1.10, -0.02], [w - 0.20, 1.22, 0.015]);
    b.bx(PAPER, [0.0, 2.72, -0.02], [w - 0.20, 2.80, 0.015]);
    for i in 0..3 {
        let x = 0.22 + i as f32 * 1.12;
        b.bx(STEEL, [x, 1.36, -0.04], [x + 0.98, 2.58, 0.03]);
        b.bx(PANE, [x + 0.07, 1.43, -0.02], [x + 0.91, 2.51, 0.045]);
        b.bx(STEEL, [x + 0.07, 2.16, 0.0], [x + 0.91, 2.21, 0.06]);
        if i != 1 {
            // A dozing guard.
            b.ball(INK, v(x + 0.44, 1.78, 0.02), v(0.15, 0.17, 0.035));
            b.ball(INK, v(x + 0.44, 1.46, 0.02), v(0.27, 0.20, 0.035));
            b.bx(INK, [x + 0.24, 1.90, 0.0], [x + 0.66, 1.95, 0.055]);
        }
    }
    let q = b.bx(PAPER, [w * 0.5 - 0.40, 0.42, -0.02], [w * 0.5 + 0.32, 0.96, 0.02]);
    B::paint_text(q, RED, p.str("sign", "47"), w * 0.5 - 0.04, 0.50, 0.02, 0.38, 0.8);
    b.ball(LAMP, v(w - 0.32, 0.72, 0.03), v(0.13, 0.13, 0.06));
    b.push(Part::new(STEEL).add(Prim::new(Shape::Torus(0.14, 0.03), M3::rot_x(90.0 * DEG), v(w - 0.32, 0.72, 0.03), 0.0)));
    b.rod(STEEL, v(w - 0.10, 0.5, 0.02), v(w - 0.10, 2.4, 0.02), 0.025);
    b.rod(IRON, v(w * 0.4, 3.1, -0.8), v(w * 0.7, 3.9, -0.8), 0.03);
}

fn rail(b: &mut B) {
    let w = b.w;
    b.bx(WALL, [0.0, -0.1, -0.12], [w, 0.24, 0.04]).bump = Bump::Slat(0.17, 0.3);
    b.bx(FRUIT, [0.0, 0.16, 0.03], [w, 0.21, 0.055]);
    let n = (w / 1.05).round() as i32;
    let dx = w / n as f32;
    for i in 0..n {
        let x = (i as f32 + 0.5) * dx;
        b.bx(IRON, [x - 0.055, 0.0, -0.06], [x + 0.055, 0.92, 0.07]);
        b.bx(FRUIT, [x - 0.065, 0.84, -0.07], [x + 0.065, 0.95, 0.08]);
        for (y, s) in [(0.78, 0.10), (0.46, 0.08)] {
            let a = v(x, y, 0.02);
            let e = v(x + dx, y, 0.02);
            if i < n - 1 {
                b.cable(STEEL, a, e, s, 0.018);
            }
        }
    }
    // Lashed cargo at one end.
    let x = w * 0.5 + b.r.range(-0.6, 0.6);
    if b.r.chance(0.5) {
        b.push(Part::new(CLOTH).add(Prim::new(Shape::Box(v(0.70, 0.42, 0.25), 0.14), M3::ID, v(x, 0.42, -0.45), 0.0)).add(Prim::new(Shape::Ellipsoid(v(0.62, 0.30, 0.24)), M3::ID, v(x + 0.05, 0.80, -0.45), 0.30))).bump = Bump::Folds(0.05, 8.0);
    } else {
        b.crate_at(x - 0.36, 0.0, -0.22, 0.80);
        b.crate_at(x + 0.44, 0.0, -0.26, 0.70);
        b.crate_at(x - 0.10, 0.68, -0.26, 0.62);
    }
}

fn boxcar(b: &mut B, p: &Piece) {
    let w = b.w;
    b.bx(IRON, [0.0, -0.1, -0.6], [w, 0.20, 0.04]).bump = Bump::Slat(0.12, 0.3);
    b.wall(WALL, 0.02, 0.18, w - 0.02, 2.92, 0.0, Bump::Slat(0.17, 0.35));
    b.bx(IRON, [-0.04, 2.88, -0.5], [w + 0.04, 3.02, 0.10]);
    let n = (w / 0.85).round() as i32;
    for i in 0..=n {
        let x = (i as f32 / n as f32 * w).clamp(0.05, w - 0.05);
        b.bx(TRIM, [x - 0.05, 0.18, 0.0], [x + 0.05, 2.90, 0.07]);
    }
    let c = w * 0.5;
    b.bx(IRON, [c - 0.95, 2.66, 0.0], [c + 0.95, 2.74, 0.17]);
    let d = b.bx(WALL, [c - 0.72, 0.22, 0.05], [c + 0.72, 2.64, 0.13]);
    d.bump = Bump::Board(0.18);
    for sx in [-1.0f32, 1.0] {
        b.tilt(TRIM, v(c, 1.42, 0.14), v(1.30, 0.045, 0.02), M3::rot_z(sx * 58.0 * DEG));
        b.bx(TRIM, [c + sx * 0.68 - 0.05, 0.22, 0.12], [c + sx * 0.68 + 0.05, 2.64, 0.165]);
    }
    b.bx(STEEL, [c + 0.46, 1.1, 0.16], [c + 0.52, 1.6, 0.22]);
    let s = p.str("sign", "");
    if !s.is_empty() {
        let half: Vec<&str> = s.split(' ').collect();
        let span = c - 1.36;
        for (i, t) in half.iter().enumerate().take(2) {
            let x = if i == 0 { (c - 0.70) * 0.5 } else { w - (c - 0.70) * 0.5 };
            let cap = (span / letter::measure(t) * 6.0).min(0.40);
            b.sign(PAPER, INK, t, x, 1.75, 0.09, cap, 0.10);
        }
    }
    for x in [0.30, w - 0.30] {
        b.ball(NEON, v(x, 2.52, 0.10), v(0.075, 0.075, 0.06));
        b.push(Part::new(IRON).add(Prim::new(Shape::Torus(0.09, 0.022), M3::rot_x(90.0 * DEG), v(x, 2.52, 0.08), 0.0)));
    }
    for i in 0..4 {
        let y = 0.40 + i as f32 * 0.30;
        b.rod(STEEL, v(w - 0.62, y, 0.10), v(w - 0.28, y, 0.10), 0.018);
    }
}

fn tunnel(b: &mut B, p: &Piece) {
    let w = b.w;
    let brick = Bump::Brick(0.34, 0.15);
    let c = w * 0.5;
    // Vaulted niches cut from the wall.
    let mut wall = Part::new(WALL).add(Prim::new(Shape::Box(v(w * 0.5, 2.1, 0.3), 0.0), M3::ID, v(c, 1.95, -0.3), 0.0));
    wall.bump = brick;
    let n = 2;
    let nw = w / n as f32;
    for i in 0..n {
        let x = (i as f32 + 0.5) * nw;
        wall = wall
            .cut(Cut::Outside(Prim::new(Shape::Cyl(1.0, nw * 0.33, 0.0), M3::rot_x(90.0 * DEG), v(x, 1.55, 0.0), 0.0)))
            .cut(Cut::Outside(Prim::new(Shape::Box(v(nw * 0.33, 0.80, 1.0), 0.0), M3::ID, v(x, 0.75, 0.0), 0.0)));
        b.bx(TRIM, [x - nw * 0.36, 0.0, -0.95], [x + nw * 0.36, 2.9, -0.62]).bump = brick;
        // Ring of voussoirs.
        for k in 0..13 {
            let a = (k as f32 / 12.0) * std::f32::consts::PI;
            let r = nw * 0.33 + 0.10;
            b.tilt(STONE, v(x + a.cos() * r, 1.55 + a.sin() * r, 0.0), v(0.10, nw * 0.040, 0.05), M3::rot_z(a));
        }
    }
    b.push(wall);
    for i in 0..=n {
        let x = (i as f32 * nw).clamp(0.16, w - 0.16);
        b.bx(STONE, [x - 0.17, 0.0, 0.0], [x + 0.17, 3.95, 0.16]).bump = Bump::Tile(0.34, 0.30);
        b.bx(STONE, [x - 0.23, 0.0, 0.0], [x + 0.23, 0.22, 0.24]);
        b.bx(STONE, [x - 0.23, 1.44, 0.0], [x + 0.23, 1.58, 0.22]);
    }
    b.rod(RUST, v(0.0, 3.05, 0.26), v(w, 3.05, 0.26), 0.085);
    b.rod(IRON, v(0.0, 2.84, 0.24), v(w, 2.84, 0.24), 0.04);
    for i in 0..4 {
        let x = (i as f32 + 0.5) * w / 4.0;
        b.push(Part::new(RUST).add(Prim::new(Shape::Cyl(0.05, 0.125, 0.01), M3::rot_z(90.0 * DEG), v(x, 3.05, 0.26), 0.0)));
    }
    // Torch.
    let tx = nw + if w > 3.0 { 0.0 } else { 0.3 };
    b.rod(IRON, v(tx, 1.62, 0.16), v(tx, 1.80, 0.34), 0.03);
    b.push(Part::new(IRON).add(Prim::bone(v(tx, 1.72, 0.36), v(tx, 1.90, 0.36), 0.05, 0.10, 0.0)));
    let x0 = nw * 0.5;
    let x1 = nw * 1.5;
    if p.flag("grate") {
        for i in 0..7 {
            let x = x1 - 0.72 + i as f32 * 0.24;
            b.rod(IRON, v(x, 0.0, -0.18), v(x, 2.6, -0.18), 0.032);
        }
        for y in [0.6, 1.5] {
            b.bx(IRON, [x1 - 1.1, y - 0.03, -0.20], [x1 + 1.1, y + 0.03, -0.14]);
        }
        b.push(Part::new(STONE).add(Prim::new(Shape::Torus(0.32, 0.07), M3::rot_x(90.0 * DEG), v(x0, 1.35, -0.55), 0.0)));
        b.push(Part::new(VOID).add(Prim::new(Shape::Cyl(0.03, 0.30, 0.0), M3::rot_x(90.0 * DEG), v(x0, 1.35, -0.58), 0.0)));
        // The water itself is drawn live, from the mouth of the pipe.
    } else if p.flag("stash") {
        b.crate_at(x0 - 0.42, 0.0, -0.10, 0.74);
        b.crate_at(x0 + 0.38, 0.0, -0.14, 0.66);
        b.crate_at(x0 - 0.05, 0.62, -0.20, 0.62);
        b.barrel_at(x1 - 0.35, -0.30);
        b.barrel_at(x1 + 0.28, -0.34);
        b.lantern(x0 + 0.02, 1.36, -0.40, LAMP);
        for i in 0..4 {
            b.push(Part::new(LEAF).add(Prim::bone(v(x0 + 0.22 + 0.10 * i as f32, 0.56, -0.24), v(x0 + 0.22 + 0.10 * i as f32, 0.74, -0.24), 0.036, 0.018, 0.0)));
        }
    } else {
        b.bx(WOOD, [x0 - 0.55, 0.0, -0.60], [x0 + 0.55, 2.15, -0.52]).bump = Bump::Board(0.18);
        for y in [0.4, 1.7] {
            b.bx(IRON, [x0 - 0.55, y, -0.53], [x0 + 0.4, y + 0.09, -0.49]);
        }
        b.barrel_at(x1 + 0.4, -0.30);
        b.cable(ROPE, v(x1 - 0.8, 2.0, -0.55), v(x1 + 0.6, 2.05, -0.55), 0.3, 0.03);
    }
    b.moss(0.0, w, 0.30);
}

fn lamp_post(b: &mut B, x: f32, z: f32) {
    b.cy(IRON, v(x, 0.14, z), 0.14, 0.12);
    // In two lengths: one with both its ends inside something else counts as buried.
    b.rod(IRON, v(x, 0.2, z), v(x, 1.7, z), 0.048);
    b.rod(IRON, v(x, 1.7, z), v(x, 2.42, z), 0.048);
    b.cy(IRON, v(x, 1.0, z), 0.03, 0.085);
    b.cy(IRON, v(x, 2.44, z), 0.03, 0.12);
    b.push(Part::new(LAMP).add(Prim::bone(v(x, 2.52, z), v(x, 2.80, z), 0.10, 0.15, 0.0)).slab(v(0.0, 2.65, 0.0), v(0.0, 1.0, 0.0), -0.17, 0.17));
    for d in [-1.0f32, 1.0] {
        b.rod(IRON, v(x + 0.10 * d, 2.46, z + 0.08), v(x + 0.16 * d, 2.84, z + 0.10), 0.016);
    }
    b.push(Part::new(IRON).add(Prim::bone(v(x, 2.86, z), v(x, 3.02, z), 0.19, 0.03, 0.0)).cut(Cut::Plane(v(0.0, -1.0, 0.0), -2.84)));
}

fn lifebuoy(b: &mut B, x: f32, y: f32, z: f32) {
    let mut q = Part::new(PAPER).add(Prim::new(Shape::Torus(0.21, 0.065), M3::rot_x(90.0 * DEG), v(x, y, z), 0.0));
    for i in 0..4 {
        let a = (45.0 + 90.0 * i as f32) * DEG;
        q = q.decal(Prim::new(Shape::Box(v(0.10, 0.075, 0.3), 0.0), M3::rot_z(a), v(x + a.cos() * 0.21, y + a.sin() * 0.21, z), 0.0), RED);
    }
    b.push(q);
}

/// Sea wall. `first` says which of the three things that stand along it is the
/// first: 0 a lamp, 1 a lifebuoy, 2 a bollard.
fn parapet(b: &mut B, p: &Piece) {
    let w = b.w;
    b.bx(WALL, [0.0, -0.05, -0.36], [w, 0.80, 0.0]).bump = Bump::Brick(0.62, 0.27);
    b.bx(STONE, [-0.02, 0.78, -0.44], [w + 0.02, 0.94, 0.07]).bump = Bump::Tile(0.80, 0.4);
    let mut x = 0.9;
    let mut i = p.num("first", 0.0) as i32;
    while x < w - 0.4 {
        match i % 3 {
            0 => lamp_post(b, x, -0.12),
            1 => {
                lifebuoy(b, x, 0.46, 0.05);
                b.cable(ROPE, v(x - 0.6, 0.80, 0.09), v(x + 0.6, 0.80, 0.09), 0.16, 0.018);
            }
            _ => {
                b.cy(IRON, v(x, 0.22, 0.22), 0.22, 0.13);
                b.push(Part::new(IRON).add(Prim::new(Shape::Ellipsoid(v(0.20, 0.09, 0.20)), M3::ID, v(x, 0.45, 0.22), 0.0)));
                for k in 0..3 {
                    b.push(Part::new(ROPE).add(Prim::new(Shape::Torus(0.15, 0.035), M3::ID, v(x, 0.12 + 0.07 * k as f32, 0.22), 0.0)));
                }
            }
        }
        x += 1.65;
        i += 1;
    }
    b.moss(0.0, w, 0.22);
}

/// The same wall, once a ship has been through it.
fn breach(b: &mut B) {
    let w = b.w;
    // What still stands, broken off in steps.
    for (s, x0) in [(1.0f32, 0.0f32), (-1.0, w)] {
        for (i, (len, h)) in [(0.30f32, 0.80f32), (0.52, 0.54), (0.80, 0.27)].into_iter().enumerate() {
            let len = len + b.r.range(-0.05, 0.05);
            let (a, c) = (x0.min(x0 + s * len), x0.max(x0 + s * len));
            b.bx(WALL, [a, -0.05, -0.36], [c, h, 0.003 * i as f32]).bump = Bump::Brick(0.62, 0.27);
        }
        b.tilt(STONE, v(x0 + s * 0.20, 0.86, -0.18), v(0.27, 0.08, 0.26), M3::rot_z(s * -0.16));
    }
    // What does not.
    for i in 0..13 {
        let t = i as f32 / 12.0;
        let (x, z) = (0.24 + t * (w - 0.48) + b.r.range(-0.08, 0.08), b.r.range(-0.30, 0.42));
        let h = b.r.range(0.07, 0.15);
        let r = M3::rot_y(b.r.range(0.0, 3.0)).mul(&M3::rot_z(b.r.range(-0.5, 0.5)));
        b.tilt(if i % 3 == 0 { STONE } else { WALL }, v(x, h * 0.7, z), v(h * 1.5, h, h), r);
    }
    // And what she left behind.
    for (x, z, a, t) in [(0.30f32, 0.10f32, 1.05f32, 0.30f32), (0.52, 0.0, 0.62, -0.5), (0.74, 0.14, 1.95, 0.4)] {
        let d = v(a.cos(), a.sin(), t).norm();
        b.rod(WOOD, v(x * w, 0.0, z), v(x * w, 0.0, z) + d * 0.92, 0.045);
    }
}

fn hut(b: &mut B, p: &Piece) {
    let w = b.w;
    b.wall(WALL, 0.1, 0.0, w - 0.1, 2.72, 0.0, Bump::Slat(0.20, 0.45));
    b.bx(STONE, [0.05, 0.0, 0.0], [w - 0.05, 0.22, 0.08]);
    for x in [0.08, w - 0.22] {
        b.bx(PAPER, [x, 0.0, 0.0], [x + 0.14, 2.74, 0.07]);
    }
    b.tilt(TRIM, v(w * 0.5, 2.98, -0.10), v(w * 0.5 + 0.12, 0.05, 0.62), M3::rot_x(38.0 * DEG)).bump = Bump::Tile(0.30, 0.18);
    b.bx(PAPER, [-0.05, 2.58, 0.36], [w + 0.05, 2.68, 0.44]);
    b.bx(WOOD, [0.45, 0.05, 0.0], [1.45, 2.30, 0.06]).bump = Bump::Board(0.17);
    b.bx(PAPER, [0.38, 0.0, 0.0], [0.47, 2.38, 0.09]);
    b.bx(PAPER, [1.43, 0.0, 0.0], [1.52, 2.38, 0.09]);
    b.bx(PAPER, [0.38, 2.28, 0.0], [1.52, 2.38, 0.09]);
    b.ball(STEEL, v(1.32, 1.05, 0.09), v(0.035, 0.035, 0.03));
    let x = w - 1.72;
    b.bx(PAPER, [x, 1.02, 0.0], [x + 1.30, 2.10, 0.07]);
    for j in 0..4 {
        let (a, c) = (x + 0.08 + (j % 2) as f32 * 0.59, 1.10 + (j / 2) as f32 * 0.48);
        b.bx(PANE, [a, c, 0.05], [a + 0.54, c + 0.44, 0.08]);
    }
    b.ball(INK, v(x + 0.45, 1.24, 0.09), v(0.11, 0.17, 0.02));
    b.bx(PAPER, [x - 0.06, 0.94, 0.0], [x + 1.36, 1.03, 0.16]);
    lifebuoy(b, x - 0.38, 1.72, 0.06);
    b.rod(WOOD, v(w - 0.30, 0.05, 0.22), v(w - 0.42, 2.25, 0.08), 0.03);
    b.push(Part::new(WOOD).add(Prim::new(Shape::Ellipsoid(v(0.09, 0.30, 0.025)), M3::rot_z(3.0 * DEG), v(w - 0.42, 2.20, 0.09), 0.0)));
    b.barrel_at(x + 0.95, 0.34);
    b.sign(PAPER, INK, p.str("sign", ""), w * 0.5, 2.36, 0.50, 0.20, 0.10);
    b.gooseneck(0.96, 2.52, 0.06);
}

fn lighthouse(b: &mut B, p: &Piece) {
    let w = b.w;
    let c = w * 0.5;
    // Garden walls either side, sea beyond. `bare`: none on the left, where
    // something else of the stage's stands.
    let bare = p.flag("bare");
    for (x0, x1) in [(0.0, c - 2.7), (c + 2.7, w)].into_iter().skip(bare as usize) {
        b.bx(STONE, [x0, -0.05, -0.36], [x1, 0.80, 0.0]).bump = Bump::Brick(0.62, 0.27);
        b.bx(STONE, [x0, 0.78, -0.44], [x1, 0.94, 0.07]).bump = Bump::Tile(0.80, 0.4);
    }
    if !bare {
        lamp_post(b, 1.55, -0.12);
        lifebuoy(b, 2.9, 0.46, 0.05);
    }
    lamp_post(b, w - 1.55, -0.12);
    // The tower.
    let base = v(c, 0.0, -2.95);
    let tower = Prim::bone(base, v(c, 14.0, -2.95), 3.12, 1.6, 0.0);
    b.push(Part::new(WALL).add(tower).cut(Cut::Plane(v(0.0, -1.0, 0.0), 0.1)).cut(Cut::Plane(v(0.0, 1.0, 0.0), 4.2))).bump = Bump::Brick(0.70, 0.30);
    b.push(Part::new(RED).shell(&[tower], 0.012).slab(v(0.0, 3.15, 0.0), v(0.0, 1.0, 0.0), -0.42, 1.0)).bump = Bump::Brick(0.70, 0.30);
    b.push(Part::new(STONE).shell(&[tower], 0.14).slab(v(0.0, 0.18, 0.0), v(0.0, 1.0, 0.0), -0.3, 0.18)).bump = Bump::Tile(0.55, 0.4);
    b.push(Part::new(STONE).shell(&[tower], 0.10).slab(v(0.0, 2.62, 0.0), v(0.0, 1.0, 0.0), -0.07, 0.07));
    // Door, steps, brass plate.
    let z = 0.16;
    for i in 0..3 {
        let s = i as f32 * 0.16;
        b.bx(STONE, [c - 0.98 + s, i as f32 * 0.12, -0.3], [c + 0.98 - s, (i + 1) as f32 * 0.12, z + 0.56 - s * 1.0]);
    }
    let frame = |g: f32| [Prim::new(Shape::Box(v(0.56 + g, 0.85, 0.12), 0.0), M3::ID, v(c, 1.15, z - 0.05), 0.0), Prim::new(Shape::Cyl(0.12, 0.56 + g, 0.0), M3::rot_x(90.0 * DEG), v(c, 2.0, z - 0.05), 0.0)];
    b.push(Part::new(STONE).all(&frame(0.14)));
    let mut d = Part::new(WOOD).all(&frame(0.0).map(|q| Prim { pos: q.pos + v(0.0, 0.0, 0.03), ..q }));
    d.bump = Bump::Board(0.16);
    b.push(d);
    for y in [0.72, 1.86] {
        b.bx(IRON, [c - 0.55, y, z + 0.06], [c + 0.30, y + 0.09, z + 0.12]);
    }
    b.push(Part::new(IRON).add(Prim::new(Shape::Torus(0.075, 0.018), M3::rot_x(90.0 * DEG), v(c + 0.38, 1.25, z + 0.13), 0.0)));
    for sx in [-1.0f32, 1.0] {
        let x = c + sx * 1.55;
        b.push(Part::new(STONE).add(Prim::new(Shape::Box(v(0.30, 0.46, 0.10), 0.02), M3::rot_y(sx * -30.0 * DEG), v(x, 1.72, -0.24), 0.0)));
        b.push(Part::new(PANE).add(Prim::new(Shape::Box(v(0.20, 0.36, 0.13), 0.01), M3::rot_y(sx * -30.0 * DEG), v(x, 1.72, -0.22), 0.0)));
        b.push(Part::new(STONE).add(Prim::new(Shape::Box(v(0.02, 0.36, 0.15), 0.01), M3::rot_y(sx * -30.0 * DEG), v(x, 1.72, -0.22), 0.0)));
        b.push(Part::new(STONE).add(Prim::new(Shape::Box(v(0.20, 0.02, 0.15), 0.01), M3::rot_y(sx * -30.0 * DEG), v(x, 1.72, -0.22), 0.0)));
        b.rod(IRON, v(c + sx * 0.92, 1.92, 0.0), v(c + sx * 0.92, 2.02, 0.26), 0.022);
        b.lantern(c + sx * 0.92, 1.72, 0.28, LAMP);
    }
    b.sign(FRUIT, INK, "CALDER LIGHT", c, 2.78, 0.26, 0.17, 0.09);
    // The anchor chain nobody has moved since 1891.
    for i in 0..9 {
        let x = 3.3 + i as f32 * 0.17;
        b.push(Part::new(RUST).add(Prim::new(Shape::Torus(0.075, 0.028), if i % 2 == 0 { M3::ID } else { M3::rot_x(80.0 * DEG) }, v(x, 0.05, 0.32 + 0.05 * (i as f32).sin()), 0.0)));
    }
    b.barrel_at(w - 2.9, 0.28);
    b.crate_at(w - 3.5, 0.0, 0.42, 0.62);
    b.moss(0.0, w, 0.22);
}

// ---- small worlds for the story pictures ---------------------------------------

/// The Calder Light seen from the water: rock, stair, tower, lamp room. It can
/// be `out`.
fn beacon(b: &mut B, out: bool) {
    let c = b.w * 0.5;
    for i in 0..15 {
        let t = i as f32 / 14.0 * 2.0 - 1.0;
        let h = 0.62 * (1.0 - t * t).max(0.05) + b.r.range(0.0, 0.16);
        let (rx, dz) = (b.r.range(0.24, 0.44), b.r.range(-0.5, 0.25));
        let q = b.ball(STONE, v(c + t * (b.w * 0.46), h * 0.24, dz), v(rx, h, 0.42));
        q.bump = Bump::Rough(0.10, 7.0);
    }
    b.push(Part::new(TRIM).add(Prim::bone(v(c, 0.3, -0.1), v(c, 0.62, -0.1), 0.62, 0.56, 0.0)).slab(v(0.0, 0.62, 0.0), v(0.0, 1.0, 0.0), -0.4, 0.04)).bump = Bump::Brick(0.2, 0.09);
    let up = v(0.0, 1.0, 0.0);
    let tower = Prim::bone(v(c, 0.4, -0.1), v(c, 2.82, -0.1), 0.40, 0.255, 0.0);
    b.push(Part::new(WALL).add(tower).slab(v(0.0, 0.6, 0.0), up, 0.0, 2.14)).bump = Bump::Brick(0.22, 0.10);
    for y in [0.98, 1.78, 2.44] {
        b.push(Part::new(RED).shell(&[tower], 0.008).slab(v(0.0, y, 0.0), up, -0.15, 0.17)).bump = Bump::Brick(0.22, 0.10);
    }
    for (y, x) in [(1.32, 0.04), (2.10, -0.05)] {
        b.bx(PANE, [c + x - 0.045, y, 0.05], [c + x + 0.045, y + 0.15, 0.245]);
    }
    b.bx(WOOD2, [c - 0.10, 0.62, 0.1], [c + 0.10, 0.92, 0.32]);
    b.cy(IRON, v(c, 2.76, -0.1), 0.035, 0.40);
    for i in 0..9 {
        let a = i as f32 / 8.0 * std::f32::consts::PI;
        b.rod(IRON, v(c + a.cos() * 0.38, 2.78, -0.1 + a.sin() * 0.38), v(c + a.cos() * 0.38, 2.96, -0.1 + a.sin() * 0.38), 0.010);
    }
    b.push(Part::new(IRON).add(Prim::new(Shape::Torus(0.38, 0.012), M3::ID, v(c, 2.96, -0.1), 0.0)));
    b.cy(if out { INK } else { LAMP }, v(c, 2.99, -0.1), 0.20, 0.185);
    for i in 0..5 {
        let a = i as f32 / 4.0 * std::f32::consts::PI;
        b.rod(INK, v(c + a.cos() * 0.195, 2.80, -0.1 + a.sin() * 0.195), v(c + a.cos() * 0.195, 3.18, -0.1 + a.sin() * 0.195), 0.012);
    }
    b.push(Part::new(RED).add(Prim::bone(v(c, 3.21, -0.1), v(c, 3.44, -0.1), 0.25, 0.03, 0.0)).slab(v(0.0, 3.21, 0.0), up, -0.01, 0.4));
    b.rod(IRON, v(c, 3.4, -0.1), v(c, 3.62, -0.1), 0.012);
    // The keeper's cottage and its one lit window.
    b.bx(PAPER, [c + 0.52, 0.42, -0.35], [c + 1.16, 0.86, 0.16]).bump = Bump::Board(0.07);
    for sx in [-1.0f32, 1.0] {
        b.tilt(CLOTH, v(c + 0.84 + sx * 0.18, 0.95, -0.1), v(0.25, 0.022, 0.32), M3::rot_z(-sx * 32.0 * DEG)).bump = Bump::Slat(0.07, 0.4);
    }
    b.bx(PANE, [c + 0.64, 0.56, 0.10], [c + 0.78, 0.72, 0.18]);
    b.bx(WOOD2, [c + 0.92, 0.44, 0.10], [c + 1.05, 0.74, 0.18]);
}

/// The night boat Marigold, all lit up.
fn ferry(b: &mut B, p: &Piece) {
    let w = b.w;
    let (x0, x1) = (0.15, w - 0.15);
    let up = v(0.0, 1.0, 0.0);
    // Hull with a raked bow to the right.
    let hull = Prim::bone(v(x0 + 0.42, 0.18, 0.0), v(x1 - 0.75, 0.18, 0.0), 0.42, 0.42, 0.0);
    let bow = Prim::bone(v(x1 - 1.0, 0.30, 0.0), v(x1 + 0.02, 0.66, 0.0), 0.42, 0.05, 0.12);
    b.push(Part::new(WALL).add(hull).add(bow).slab(v(0.0, 0.0, 0.0), up, -0.12, 0.56));
    b.push(Part::new(RED).shell(&[hull, bow], 0.012).slab(v(0.0, 0.0, 0.0), up, -0.12, 0.09));
    b.push(Part::new(PAPER).shell(&[hull, bow], 0.014).slab(v(0.0, 0.50, 0.0), up, -0.035, 0.045));
    let n = ((x1 - x0 - 1.65 - letter::measure(p.str("sign", "MARIGOLD")) * 0.13 / 6.0) / 0.24) as i32;
    for i in 0..n {
        let x = x0 + 0.5 + i as f32 * 0.24;
        b.push(Part::new(PANE).add(Prim::new(Shape::Cyl(0.05, 0.042, 0.0), M3::rot_x(90.0 * DEG), v(x, 0.32, 0.40), 0.0)));
    }
    // Decks, each a little shorter than the last.
    for (i, (a, z)) in [(0.35f32, 1.35f32), (0.62, 1.85), (0.95, 2.5)].iter().enumerate() {
        let y = 0.56 + i as f32 * 0.38;
        let (l, r) = (x0 + a, x1 - z);
        if r - l < 0.6 {
            continue;
        }
        b.bx(PAPER, [l, y, -0.34], [r, y + 0.34, 0.24]);
        b.bx(TRIM, [l - 0.10, y + 0.34, -0.40], [r + 0.12, y + 0.385, 0.36]);
        let k = ((r - l - 0.2) / 0.21) as i32;
        for j in 0..k {
            let x = l + 0.14 + j as f32 * 0.21;
            if b.r.chance(0.84) {
                b.bx(PANE, [x, y + 0.11, 0.2], [x + 0.13, y + 0.25, 0.262]);
            } else {
                b.bx(DARK, [x, y + 0.11, 0.2], [x + 0.13, y + 0.25, 0.262]);
            }
        }
        let mut x = l;
        while x < r {
            b.rod(IRON, v(x, y + 0.02, 0.33), v(x, y + 0.36, 0.33), 0.008);
            x += 0.42;
        }
        b.rod(IRON, v(l, y + 0.13, 0.33), v(r, y + 0.13, 0.33), 0.007);
    }
    // Bridge, funnel, mast, boats.
    let br = x1 - 2.55;
    b.bx(PAPER, [br - 0.55, 1.70, -0.22], [br, 2.0, 0.2]);
    b.bx(GLASS, [br - 0.40, 1.80, 0.1], [br + 0.02, 1.93, 0.22]);
    b.bx(TRIM, [br - 0.62, 2.0, -0.26], [br + 0.08, 2.04, 0.26]);
    let fx = x0 + w * 0.34;
    let f = Prim::bone(v(fx, 1.6, -0.05), v(fx - 0.10, 2.36, -0.05), 0.22, 0.20, 0.0);
    b.push(Part::new(FRUIT).add(f).slab(v(0.0, 1.7, 0.0), up, -0.1, 0.62));
    b.push(Part::new(INK).shell(&[f], 0.01).slab(v(0.0, 2.27, 0.0), up, -0.09, 0.07));
    b.push(Part::new(PAPER).shell(&[f], 0.012).slab(v(0.0, 1.98, 0.0), up, -0.05, 0.05));
    b.rod(IRON, v(br - 0.8, 1.9, 0.0), v(br - 0.82, 2.75, 0.0), 0.016);
    b.ball(LAMP, v(br - 0.82, 2.76, 0.0), v(0.045, 0.045, 0.045));
    b.ball(NEON, v(br + 0.02, 1.66, 0.30), v(0.04, 0.04, 0.04));
    for i in 0..3 {
        let x = x0 + 1.05 + i as f32 * 0.62;
        if x < br - 1.0 {
            b.push(Part::new(RED).add(Prim::new(Shape::Ellipsoid(v(0.22, 0.10, 0.10)), M3::ID, v(x, 1.44, 0.36), 0.0)));
        }
    }
    b.cable(INK, v(x0 + 0.3, 1.2, 0.0), v(br - 0.82, 2.72, 0.0), 0.05, 0.007);
    b.cable(INK, v(br - 0.82, 2.72, 0.0), v(x1 - 0.1, 0.72, 0.0), 0.05, 0.007);
    let u = 0.13 / 6.0;
    let s = p.str("sign", "MARIGOLD");
    let lx = x1 - 1.05 - letter::measure(s) * u;
    for (a, c) in letter::segments(s) {
        b.push(Part::new(PAPER).add(Prim::bone(v(lx + a[0] * u, 0.335 + a[1] * u - 0.02, 0.425), v(lx + c[0] * u, 0.335 + c[1] * u - 0.02, 0.425), 0.011, 0.011, 0.0))).line_group = 251;
    }
}

/// Teeth.
fn reef(b: &mut B) {
    let w = b.w;
    let n = (w / 0.34) as i32;
    for i in 0..n {
        let x = 0.2 + i as f32 * 0.34;
        let h = b.r.range(0.10, 0.52) * if i % 4 == 0 { 1.5 } else { 1.0 };
        let l = b.r.range(-0.3, 0.3);
        let r = 0.10 + h * 0.28;
        b.push(Part::new(STONE).add(Prim::bone(v(x, -0.1, 0.0), v(x + l * h, h, 0.0), r, 0.03, 0.0))).bump = Bump::Rough(0.08, 8.0);
    }
}

/// Six people in blankets, one lamp, and no light to row for.
fn lifeboat(b: &mut B) {
    let (c, up) = (b.w * 0.5, v(0.0, 1.0, 0.0));
    let half = (b.w * 0.5 - 0.2).clamp(0.9, 1.7);
    let hull = Prim::new(Shape::Ellipsoid(v(half, 0.52, 0.46)), M3::ID, v(c, 0.46, 0.0), 0.0);
    // Both ends stand up out of the water.
    let ends = [-1.0f32, 1.0].map(|s| Prim::bone(v(c + s * half * 0.62, 0.30, 0.0), v(c + s * half * 1.02, 0.80, 0.0), 0.24, 0.05, 0.10));
    b.push(Part::new(PAPER).add(hull).add(ends[0]).add(ends[1]).slab(v(0.0, 0.0, 0.0), up, -0.3, 0.47)).bump = Bump::Slat(0.09, 0.5);
    for e in ends {
        b.push(Part::new(PAPER).add(e)).bump = Bump::Slat(0.09, 0.5);
    }
    b.push(Part::new(RED).shell(&[hull], 0.03).slab(v(0.0, 0.0, 0.0), up, 0.40, 0.49));
    b.push(Part::new(INK).add(hull).slab(v(0.0, 0.0, 0.0), up, 0.44, 0.475));
    // A rope to hold on to.
    let mut x = -half * 0.7;
    while x < half * 0.65 {
        b.cable(ROPE, v(c + x, 0.40, 0.44), v(c + x + 0.34, 0.40, 0.44), 0.09, 0.014);
        x += 0.34;
    }
    // Everybody leans on somebody. The small one leans most.
    for (i, (x, h, lean)) in [(-0.62f32, 0.98f32, 0.10f32), (-0.36, 1.05, 0.04), (-0.14, 0.82, -0.06), (0.12, 1.08, 0.03), (0.40, 0.96, -0.08)].into_iter().enumerate() {
        let (x, z) = (c + x * half, if i % 2 == 0 { 0.08 } else { -0.10 });
        let top = v(x + lean, h, z);
        b.push(Part::new([CLOTH, CLOTH2, RED, CLOTH, CLOTH2][i]).add(Prim::bone(v(x, 0.42, z), top, 0.21, 0.13, 0.0)).add(Prim::new(Shape::Ellipsoid(v(0.15, 0.13, 0.13)), M3::ID, top, 0.08)));
        let m = [INK, CLOTH, WOOD2, INK, RUST][i];
        b.ball(CLOTH2, v(top.x + lean * 0.5 + 0.02, h + 0.17, z + 0.02), v(0.085, 0.10, 0.09));
        b.ball(m, v(top.x + lean * 0.5 - 0.01, h + 0.21, z - 0.01), v(0.10, 0.085, 0.10));
    }
    // One on their feet at the stern, holding the lamp up.
    let x = c - half * 0.86;
    b.push(Part::new(INK).add(Prim::bone(v(x, 0.62, -0.04), v(x + 0.05, 1.28, -0.04), 0.13, 0.15, 0.0)));
    b.push(Part::new(INK).add(Prim::bone(v(x + 0.12, 1.30, 0.0), v(x + 0.34, 1.62, 0.05), 0.055, 0.045, 0.0)));
    b.ball(CLOTH2, v(x + 0.09, 1.52, -0.02), v(0.085, 0.10, 0.09));
    b.ball(FRUIT, v(x + 0.07, 1.575, -0.03), v(0.125, 0.06, 0.125));
    b.rod(IRON, v(x + 0.34, 1.64, 0.05), v(x + 0.34, 1.52, 0.05), 0.012);
    b.lantern(x + 0.34, 1.44, 0.05, LAMP);
    // Oars, shipped.
    b.rod(WOOD, v(c + half * 0.1, 0.52, 0.30), v(c + half * 1.05, 0.98, 0.38), 0.022);
    b.rod(WOOD, v(c - half * 0.25, 0.50, 0.42), v(c - half * 0.72, 0.02, 0.86), 0.022);
}

// ---- things that pass in front of the camera ----------------------------------

fn post(b: &mut B) {
    b.rod(WOOD2, v(0.0, -1.5, 0.0), v(0.0, 6.0, 0.0), 0.11).bump = Bump::Hair(0.03, 40.0);
    b.bx(IRON, [-0.15, 2.2, -0.15], [0.15, 2.30, 0.15]);
    b.bx(PAPER, [-0.13, 0.9, 0.1], [0.13, 1.3, 0.19]);
}
fn nets(b: &mut B) {
    for i in 0..9 {
        let x = -1.5 + i as f32 * 0.38;
        b.cable(ROPE, v(x, 4.4, 0.0), v(x + 1.0, 4.4, 0.0), 0.55 + 0.1 * (i as f32).sin(), 0.016);
        b.cable(ROPE, v(x, 4.4, 0.0), v(x - 1.0, 4.4, 0.0), 0.75 + 0.1 * (i as f32 * 2.0).sin(), 0.016);
        if i % 2 == 0 {
            b.ball(FRUIT, v(x, 3.72 + 0.08 * (i as f32).cos(), 0.05), v(0.10, 0.09, 0.09));
        }
    }
}
fn bollards(b: &mut B) {
    for i in 0..3 {
        let x = i as f32 * 1.5;
        b.rod(IRON, v(x, -1.5, 0.0), v(x, 0.92, 0.0), 0.17);
        b.ball(IRON, v(x, 0.96, 0.0), v(0.26, 0.13, 0.26));
        if i < 2 {
            b.cable(IRON, v(x + 0.15, 0.72, 0.0), v(x + 1.35, 0.72, 0.0), 0.34, 0.045);
        }
    }
}
fn arch(b: &mut B) {
    b.bx(STONE, [-0.36, -1.5, -0.3], [0.36, 6.0, 0.3]).bump = Bump::Brick(0.55, 0.28);
    b.bx(STONE, [-0.48, 0.0, -0.36], [0.48, 0.30, 0.36]);
}
