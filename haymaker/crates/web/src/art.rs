//! Sprites on the GPU: a texture-array atlas filled on demand, palettes, and
//! the painted scenery for the current stage.

use crate::gl::Tex;
use haymaker_core::art::{self, Batch};
use haymaker_core::data::{GameData, Stage};
use haymaker_forge::bake::Sprite;
use haymaker_forge::color::{Palette, SHADES};
use haymaker_forge::look::mat;
use haymaker_forge::pak::{Pak, Set};
use haymaker_forge::scene;
use std::collections::{HashMap, HashSet};

pub const PAGE: usize = 2048;
const LAYERS: usize = 5;
const ROWS: usize = 256;

#[derive(Clone, Copy, Debug, Default)]
pub struct Slot {
    pub layer: f32,
    pub u: f32,
    pub v: f32,
    pub w: f32,
    pub h: f32,
    pub ox: f32,
    pub oy: f32,
}

pub struct Art {
    pub pak: Pak,
    pub atlas: Tex,
    pub pals: Tex,
    pal_ix: HashMap<String, usize>,
    /// Rows given back by scenery that is gone, and rows whose colours were edited.
    pal_free: Vec<usize>,
    pal_old: HashSet<String>,
    pal_next: usize,
    sets: Vec<Vec<Slot>>,
    ix: HashMap<String, usize>,
    shelf: (usize, usize, usize, usize),
    pub full: bool,
    /// Sets the pak lacks or holds stale, for the workers to bake.
    pub missing: Vec<String>,
}

impl Art {
    pub fn new() -> Art {
        Art {
            pak: Pak::default(),
            atlas: Tex::new(PAGE, PAGE, LAYERS, false, false),
            pals: Tex::new(mat::COUNT * SHADES, ROWS, 0, false, false),
            pal_ix: HashMap::new(),
            pal_free: vec![],
            pal_old: HashSet::new(),
            pal_next: 0,
            sets: vec![],
            ix: HashMap::new(),
            shelf: (0, 0, 0, 0),
            full: false,
            missing: vec![],
        }
    }
    /// Empties the atlas; called between screens.
    pub fn reset(&mut self) {
        self.sets.clear();
        self.ix.clear();
        self.shelf = (0, 0, 0, 0);
        self.full = false;
        let free = &mut self.pal_free;
        self.pal_ix.retain(|k, i| {
            let keep = !k.starts_with("s/");
            if !keep {
                free.push(*i);
            }
            keep
        });
    }
    fn place(&mut self, s: &Sprite) -> Slot {
        let (w, h) = (s.w + 1, s.h + 1);
        let (l, x, y, tall) = &mut self.shelf;
        if *x + w > PAGE {
            *x = 0;
            *y += *tall;
            *tall = 0;
        }
        if *y + h > PAGE {
            *l += 1;
            *x = 0;
            *y = 0;
            *tall = 0;
        }
        if *l >= LAYERS || s.w >= PAGE {
            self.full = true;
            return Slot::default();
        }
        self.atlas.put(*x, *y, *l, s.w, s.h, &s.px);
        let r = Slot { layer: *l as f32, u: *x as f32, v: *y as f32, w: s.w as f32, h: s.h as f32, ox: s.ox as f32, oy: s.oy as f32 };
        *x += w;
        *tall = (*tall).max(h);
        r
    }
    fn upload(&mut self, key: &str, frames: Vec<Sprite>) -> usize {
        let mut order: Vec<usize> = (0..frames.len()).collect();
        order.sort_by_key(|i| std::cmp::Reverse(frames[*i].h));
        let mut slots = vec![Slot::default(); frames.len()];
        for i in order {
            slots[i] = self.place(&frames[i]);
        }
        if let Some(i) = self.ix.get(key) {
            self.sets[*i] = slots;
            return *i;
        }
        self.sets.push(slots);
        self.ix.insert(key.into(), self.sets.len() - 1);
        self.sets.len() - 1
    }
    /// Makes sure a set is on the GPU and returns its handle.
    pub fn need(&mut self, key: &str) -> usize {
        if let Some(i) = self.ix.get(key) {
            return *i;
        }
        let n = self.pak.count(key);
        if n == 0 && !self.missing.iter().any(|m| m == key) {
            self.missing.push(key.into());
        }
        let v = (0..n).filter_map(|i| self.pak.sprite(key, i)).collect();
        self.upload(key, v)
    }
    /// Loads a set, baking it here and now if the pak has nothing to offer.
    pub fn ensure(&mut self, b: &Batch) -> usize {
        if let Some(i) = self.ix.get(&b.key) {
            return *i;
        }
        if self.pak.count(&b.key) != b.jobs.len() {
            self.pak.fresh.insert(b.key.clone(), b.bake(1));
        }
        self.need(&b.key)
    }
    pub fn raw(&mut self, key: &str, make: impl FnOnce() -> Vec<Sprite>) -> usize {
        match self.ix.get(key) {
            Some(i) => *i,
            None => {
                let v = make();
                self.upload(key, v)
            }
        }
    }
    /// Swaps in freshly baked frames.
    pub fn replace(&mut self, s: Set) {
        let key = s.key.clone();
        let live = self.ix.contains_key(&key);
        let frames = s.frames.clone();
        self.pak.fresh.insert(key.clone(), s);
        if live {
            self.upload(&key, frames);
        }
    }
    pub fn slot(&self, set: usize, i: usize) -> Slot {
        self.sets.get(set).and_then(|s| s.get(i).or(s.last())).copied().unwrap_or_default()
    }
    pub fn len(&self, set: usize) -> usize {
        self.sets.get(set).map(|s| s.len()).unwrap_or(0)
    }
    pub fn pal(&mut self, key: &str, make: impl FnOnce() -> Palette) -> f32 {
        let i = match self.pal_ix.get(key) {
            Some(i) if !self.pal_old.remove(key) => return *i as f32,
            Some(i) => *i,
            None => self.pal_free.pop().unwrap_or_else(|| {
                self.pal_next += 1;
                (self.pal_next - 1).min(ROWS - 1)
            }),
        };
        self.pal_ix.insert(key.into(), i);
        self.pals.put(0, i, 0, mat::COUNT * SHADES, 1, &make().0);
        i as f32
    }
    /// Mixes the colours of people and things again when they are next drawn.
    /// Rows keep their place: scenery on screen remembers its row number.
    pub fn repaint(&mut self) {
        self.pal_old = self.pal_ix.keys().filter(|k| !k.starts_with("s/")).cloned().collect();
    }
    pub fn fighter_pal(&mut self, g: &GameData, id: &str, tint: &str) -> f32 {
        let key = format!("f/{id}:{tint}");
        self.pal(&key, || {
            let d = &g.fighters[id];
            let mut p = d.look.palette.clone();
            if let Some(t) = d.tints.get(tint) {
                p.extend(t.clone());
            }
            Palette::build(|n| p.get(n).cloned())
        })
    }
    pub fn item_pal(&mut self, g: &GameData, id: &str) -> f32 {
        let key = format!("i/{id}");
        self.pal(&key, || {
            let p = g.items.get(id).map(|d| d.palette.clone()).unwrap_or_default();
            Palette::build(|n| p.get(n).cloned())
        })
    }
}

pub struct Placed {
    pub set: usize,
    pub pal: f32,
    pub x: f32,
    /// Big enough to hide somebody.
    pub solid: bool,
}

/// A stage's painted parts.
#[derive(Default)]
pub struct StageArt {
    pub walls: Vec<Placed>,
    pub fronts: Vec<Placed>,
    pub far: Vec<Tex>,
    pub mid: Vec<Tex>,
    pub albedo: Tex,
    pub normal: Tex,
    pub len: f32,
    pub water: bool,
}

impl StageArt {
    pub fn load(a: &mut Art, s: &Stage) -> StageArt {
        let mut put = |p: &haymaker_forge::sets::Piece| {
            let b = art::piece(p);
            let set = a.ensure(&b);
            let key = format!("s/{}", serde_json::to_string(p).unwrap_or_default());
            Placed { set, pal: a.pal(&key, || Palette::set(p)), x: p.x, solid: matches!(p.kit.as_str(), "arch" | "post") }
        };
        let walls = s.wall.iter().map(&mut put).collect();
        let fronts = s.front.iter().map(&mut put).collect();
        let flat = |p: &haymaker_forge::sets::Piece| {
            let f = scene::flat(p);
            let t = Tex::new(scene::FLAT_W, scene::FLAT_H, 0, false, false);
            t.put(0, 0, 0, scene::FLAT_W, scene::FLAT_H, &f.px);
            t
        };
        let mut r = StageArt { walls, fronts, far: s.far.iter().filter(|p| p.kit != "sea").map(flat).collect(), mid: s.mid.iter().map(flat).collect(), len: s.length, water: s.floor.kit == "water", ..StageArt::default() };
        r.ground(s);
        r
    }
    pub fn ground(&mut self, s: &Stage) {
        let g = scene::ground(&s.floor, s.length, s.mood.wet);
        let n = g.w.div_ceil(1024);
        self.free_ground();
        self.albedo = Tex::new(1024, scene::GROUND_H, n, false, false);
        self.normal = Tex::new(1024, scene::GROUND_H, n, false, false);
        for i in 0..n {
            let w = (g.w - i * 1024).min(1024);
            let cut = |src: &[[u8; 4]]| -> Vec<[u8; 4]> { (0..scene::GROUND_H).flat_map(|y| src[y * g.w + i * 1024..y * g.w + i * 1024 + w].to_vec()).collect() };
            self.albedo.put(0, 0, i, w, scene::GROUND_H, &cut(&g.albedo));
            self.normal.put(0, 0, i, w, scene::GROUND_H, &cut(&g.normal));
        }
        self.len = g.w as f32;
    }
    fn free_ground(&mut self) {
        for t in [self.albedo, self.normal] {
            if t.0 != 0 {
                t.free();
            }
        }
    }
    pub fn free(&mut self) {
        self.free_ground();
        for t in self.far.iter().chain(&self.mid) {
            t.free();
        }
        *self = StageArt::default();
    }
}
