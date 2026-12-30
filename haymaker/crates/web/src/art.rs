//! What lives on the graphics card: people, things, scenery and their colours.

use crate::gl::{Geo, Tex};
use crate::render::*;
use crate::view::rigid;
use haymaker_core::data::{Fighter, GameData, Stage};
use haymaker_forge::body::chains;
use haymaker_forge::color::{hex, ramp, Palette};
use haymaker_forge::look::{Kin, Look, Stature};
use haymaker_forge::math::*;
use haymaker_forge::mesh::Mesh;
use haymaker_forge::model::Model;
use haymaker_forge::scenery::{self, Way};
use crate::lift::Trick;
use haymaker_forge::sets::{self, stamp, Piece, SET_SCALE};
use haymaker_forge::skin::{stature, Bind, Mat};
use haymaker_forge::{letter, props};
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

/// Somebody's body, and those of the rest of the gang.
pub struct Who {
    pub bind: Bind,
    pub head: [f32; 4],
    pub geo: Geo,
    pub key: u32,
    /// Eyes, slant, brows, mouth.
    cast: [f32; 4],
    /// The look itself, then each of its kin, then as they are when beaten.
    guise: Vec<Guise>,
}
struct Guise {
    wear: Geo,
    gaze: [f32; 4],
    size: f32,
    bulk: f32,
    build: Stature,
}
impl Who {
    /// Lends a pose the build of this one of the gang; tells how much it lifts
    /// whatever they hold.
    pub fn build(&self, guise: usize, poses: [&mut Vec<Mat>; 2]) -> f32 {
        let q = &self.guise[guise.min(self.guise.len() - 1)].build;
        if *q == Stature::PLAIN {
            return 0.0;
        }
        poses.map(|m| stature(&self.bind, q, m))[0]
    }
    /// One of them, ready to be filmed.
    pub fn body(&self, guise: usize, pal: f32, row: usize, at: V3) -> Body {
        let g = &self.guise[guise.min(self.guise.len() - 1)];
        let mut b = Body::new(self.geo, pal, row, at);
        (b.wear, b.gaze, b.scale, b.bulk) = (g.wear, g.gaze, g.size, g.bulk);
        (b.head, b.cast) = (self.head, self.cast);
        b
    }
}
/// How somebody looks just now, for whoever films them elsewhere.
#[derive(Clone, Copy, Default)]
pub struct Shape {
    pub guise: usize,
    pub hurt: u32,
}
/// The place among the guises of somebody of this kin who has this share of
/// their health.
pub fn guise(f: &Fighter, kin: u8, left: f32) -> usize {
    if f.beaten.is_some() && left <= 0.5 { f.kin.len() + 1 } else { kin as usize }
}
/// Everything they can turn up in, but for the look itself.
fn others(f: &Fighter) -> Vec<&Kin> {
    f.kin.iter().chain(&f.beaten).collect()
}
/// Sculpts a fighter, with the gang.
pub fn sculpt(f: &Fighter) -> Model {
    let kin: Vec<Look> = others(f).iter().map(|k| f.look.kin(k)).collect();
    Model::family(&f.look, &kin, detail(f.hero))
}

/// Grid size for a sculpt: finer for heroes.
pub fn detail(hero: bool) -> f32 {
    if hero { 1.28 } else { 1.53 }
}
/// Everything about a fighter that changes their shape.
pub fn shape_key(f: &Fighter) -> u32 {
    let mut l = f.look.clone();
    l.palette.clear();
    l.hurt.clear();
    let mut kin: Vec<Kin> = others(f).into_iter().cloned().collect();
    kin.iter_mut().for_each(|k| k.palette.clear());
    stamp(&serde_json::to_string(&(l, kin)).unwrap_or_default()) ^ detail(f.hero).to_bits()
}
fn features(l: &Look) -> [f32; 4] {
    // White brows over black sockets, for those with white hair.
    let pale = l.palette.get("beard").or(l.palette.get("hair")).is_some_and(|c| [1, 3, 5].iter().all(|i| c.get(*i..i + 2).and_then(|h| u8::from_str_radix(h, 16).ok()).unwrap_or(0) > 170));
    let bits = [(l.build.bust > 0.0, 1), (l.has("lipstick"), 2), (l.has("scar"), 4), (l.has("warpaint"), 8), (l.has("stripesface"), 16), (l.build.gaunt > 0.8, 32), (pale, 128), (l.build.belly > 0.7, 256), (l.has("plaster"), 512), (l.has("ruddy"), 1024), (l.has("heavylids"), 2048), (l.has("freckles"), 4096), (l.has("mole"), 8192), (l.has("stare"), 16384), (l.has("smirk"), 32768), (l.has("sour"), 65536), (l.has("fulllips"), 1 << 21), (["walrus", "handlebar", "moustache", "seabeard"].iter().any(|m| l.has(m)), 1 << 22), (l.has("seabeard") || l.has("bigbeard"), 1 << 23)];
    [0.0, 0.0, if l.has("stubble") { 1.0 } else { 0.0 }, bits.iter().filter(|b| b.0).map(|b| b.1).sum::<i32>() as f32 + (l.laid() << 17) as f32]
}

pub struct Art {
    pals: Tex,
    pal_ix: HashMap<String, usize>,
    /// Rows given back by scenery that is gone, and rows whose colours were edited.
    pal_free: Vec<usize>,
    pal_old: HashSet<String>,
    pal_next: usize,
    who: HashMap<String, Rc<Who>>,
    /// How the players and the boss looked when last seen, so that whoever
    /// films them for a panel shows the same black eye.
    pub shown: HashMap<String, Shape>,
    /// Somebody being tried on in the Workshop: which of the gang, and the
    /// share of health to draw them with, whatever they have.
    pub trial: Option<(String, u8, f32)>,
    geo: HashMap<String, Geo>,
    /// Shapes the helpers are asked to sculpt.
    pub wanted: Vec<String>,
    pub tris: usize,
}

impl Art {
    pub fn new(pals: Tex) -> Art {
        Art { pals, pal_ix: HashMap::new(), pal_free: vec![], pal_old: HashSet::new(), pal_next: 0, who: HashMap::new(), shown: HashMap::new(), trial: None, geo: HashMap::new(), wanted: vec![], tris: 0 }
    }
    /// Lets go of scenery; people and things stay.
    pub fn reset(&mut self) {
        self.shown.clear();
        self.geo.retain(|k, g| {
            let keep = !k.starts_with("s/");
            if !keep {
                g.free();
            }
            keep
        });
        let free = &mut self.pal_free;
        self.pal_ix.retain(|k, i| {
            let keep = !k.starts_with("s/");
            if !keep {
                free.push(*i);
            }
            keep
        });
        // Lowest first, in whatever order the map held them: which signs flicker
        // goes by the number of their row (`scenery::mesh`).
        free.sort_unstable_by(|a, b| b.cmp(a));
    }

    // ---- people -------------------------------------------------------------

    fn admit(&mut self, id: &str, f: &Fighter, m: Model, key: u32) -> Rc<Who> {
        let l = &f.look;
        let (geo, wear) = Geo::pieces(&m.mesh);
        let mut guise = vec![Guise { wear: Geo::default(), gaze: features(l), size: 1.0, bulk: 0.0, build: Stature::PLAIN }];
        guise.extend(others(f).iter().map(|k| Guise { wear: Geo::default(), gaze: features(&l.kin(k)), size: k.size.clamp(0.85, 1.12), bulk: k.bulk.clamp(-1.0, 3.0) * 0.01, build: k.build }));
        for (g, w) in guise.iter_mut().zip(wear) {
            g.wear = w;
        }
        let w = Rc::new(Who { geo, guise, bind: m.bind, head: m.head, cast: [l.build.eyes, l.build.slant, l.build.brows, l.build.mouth], key });
        if let Some(old) = self.who.insert(id.into(), w.clone()) {
            old.geo.free();
        }
        w
    }
    /// The body of a fighter, sculpted on the spot if nobody has yet.
    pub fn who(&mut self, g: &GameData, id: &str) -> Rc<Who> {
        if let Some(w) = self.who.get(id) {
            return w.clone();
        }
        let f = &g.fighters[id];
        self.admit(id, f, sculpt(f), shape_key(f))
    }
    pub fn has(&self, id: &str) -> bool {
        self.who.contains_key(id)
    }
    /// Who is missing, or no longer looks like their design.
    pub fn stale(&self, g: &GameData) -> Vec<String> {
        g.fighters.iter().filter(|(k, f)| self.who.get(*k).is_none_or(|w| w.key != shape_key(f))).map(|(k, _)| k.clone()).collect()
    }
    /// A helper has finished a sculpt.
    pub fn receive(&mut self, g: &GameData, id: &str, key: u32, mesh: Mesh) -> bool {
        let Some(f) = g.fighters.get(id) else { return false };
        if shape_key(f) != key || self.who.get(id).is_some_and(|w| w.key == key) {
            return false;
        }
        let bind = Bind { fist: f.look.fists(), ..Bind::new(&f.look.build, chains(&f.look)) };
        self.admit(id, f, Model::wrap(mesh, bind, &f.look), key);
        true
    }

    /// How to draw one of these who has this share of their health.
    pub fn shape(&self, f: &Fighter, id: &str, kin: u8, left: f32) -> Shape {
        let (kin, left) = match &self.trial {
            Some((who, k, share)) if who == id => (*k, *share),
            _ => (kin, left),
        };
        Shape { guise: guise(f, kin, left), hurt: f.look.marks(left) }
    }

    // ---- things ---------------------------------------------------------------

    pub fn thing(&mut self, model: &str) -> Geo {
        let key = format!("t/{model}");
        if let Some(g) = self.geo.get(&key) {
            return *g;
        }
        let m = scenery::mesh(&props::parts(model), Way { row: 0, px: props::fine(model), wall: false, thing: true });
        let g = Geo::new(&m);
        self.geo.insert(key, g);
        g
    }
    /// A word as solid letters, one metre to the capital, standing on zero and
    /// centred.
    pub fn word(&mut self, s: &str, weight: f32, slant: f32, coarse: f32) -> Geo {
        let key = format!("w/{s}/{weight}/{slant}/{coarse}");
        if let Some(g) = self.geo.get(&key) {
            return *g;
        }
        let g = Geo::new(&letter::solid(s, weight, slant, coarse));
        self.geo.insert(key, g);
        g
    }

    // ---- colours --------------------------------------------------------------

    pub fn pal(&mut self, key: &str, make: impl FnOnce() -> Palette) -> f32 {
        let i = match self.pal_ix.get(key) {
            Some(i) if !self.pal_old.remove(key) => return *i as f32,
            Some(i) => *i,
            None => self.pal_free.pop().unwrap_or_else(|| {
                self.pal_next += 1;
                (self.pal_next - 1).min(PALS - 1)
            }),
        };
        self.pal_ix.insert(key.into(), i);
        self.pals.put(0, i, 256, 1, &make().0);
        i as f32
    }
    /// Mixes the colours of people and things again when they are next drawn.
    /// Rows keep their place: scenery on screen remembers its row number.
    pub fn repaint(&mut self) {
        self.pal_old = self.pal_ix.keys().filter(|k| !k.starts_with("s/")).cloned().collect();
    }
    pub fn fighter_pal(&mut self, g: &GameData, id: &str, tint: &str, guise: usize) -> f32 {
        let key = format!("f/{id}:{tint}:{guise}");
        self.pal(&key, || {
            let d = &g.fighters[id];
            let mut p = d.look.palette.clone();
            if let Some(t) = d.tints.get(tint) {
                p.extend(t.clone());
            }
            if let Some(k) = guise.checked_sub(1).and_then(|i| others(d).get(i).copied()) {
                p.extend(k.palette.clone());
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

    /// The colours of something that belongs to somebody: its own, but for the
    /// `accent`, which is theirs.
    pub fn own_pal(&mut self, g: &GameData, who: &str, tint: &str, id: &str) -> f32 {
        let key = format!("o/{who}:{tint}:{id}");
        self.pal(&key, || {
            let mut p = g.items.get(id).map(|d| d.palette.clone()).unwrap_or_default();
            let f = &g.fighters[who];
            if let Some(c) = f.tints.get(tint).and_then(|t| t.get("accent")).or(f.look.palette.get("accent")) {
                p.insert("accent".into(), c.clone());
            }
            Palette::build(|n| p.get(n).cloned())
        })
    }
    /// What a fighter has about them besides their clothes: the thing in the
    /// hand, while it is there, and the coil of its line on the back, of which
    /// `out` (0 to 1) has been paid out. `hand` and `back` are where those are
    /// now and were a tick ago; everything stands at `at`, where the body does.
    #[allow(clippy::too_many_arguments)]
    pub fn carried(&mut self, g: &GameData, who: &str, tint: &str, it: &str, bones: &mut Bones, hand: Option<[Mat; 2]>, back: [Mat; 2], out: f32, left: f32, at: V3) -> Vec<Body> {
        let mut v = vec![];
        let Some(d) = g.items.get(it) else { return v };
        let pal = if g.fighters[who].wields == it { self.own_pal(g, who, tint, it) } else { self.item_pal(g, it) };
        if let Some(m) = hand {
            v.push(Body::new(self.thing(d.battered(left)), pal, bones.push(&m[..1], &m[1..]), at));
        }
        let n = d.coil.len();
        if n > 0 && g.fighters[who].wields == it {
            let m = &d.coil[((clamp(out, 0.0, 1.0) * n as f32).ceil() as usize).min(n - 1)];
            // The wheel goes round as the line runs off it.
            let spin = M3::rot_x(out * d.line * M / 0.21);
            let b = back.map(|b| {
                let f = M3 { x: v3(b[0][0], b[1][0], b[2][0]), y: v3(b[0][1], b[1][1], b[2][1]), z: v3(b[0][2], b[1][2], b[2][2]) };
                rigid(&f.mul(&spin), v3(b[0][3], b[1][3], b[2][3]) + f.apply(v3(-d.hang[0], d.hang[1], 0.0)), 1.0)
            });
            v.push(Body::new(self.thing(m), pal, bones.push(&b[..1], &b[1..]), at));
        }
        v
    }

    fn piece(&mut self, p: &Piece) -> Geo {
        let mut q = p.clone();
        q.x = 0.0;
        let key = format!("s/{}", serde_json::to_string(&q).unwrap_or_default());
        let row = self.pal(&key, || Palette::set(&q)) as u8;
        if let Some(g) = self.geo.get(&key) {
            return *g;
        }
        let m = match p.kit.as_str() {
            "skyline" | "rooftops" | "harbor" => scenery::far(&q, row),
            _ => scenery::mesh(&sets::sculpt(&q), Way { row, px: 0.006, wall: true, thing: false }),
        };
        self.tris += m.i.len() / 3;
        let g = Geo::new(&m);
        self.geo.insert(key, g);
        g
    }
}

/// How wide the picture is at the back wall, in world units either side.
#[derive(Default)]
pub struct StageArt {
    pub walls: Vec<Placed>,
    /// What each of them does besides standing there.
    pub tricks: Vec<Trick>,
    pub far: Vec<Far>,
    pub floor: Floor,
}

/// Where things that pass in front of the lens stand, metres.
pub const FRONT_Z: f32 = 5.4;

impl StageArt {
    pub fn load(a: &mut Art, s: &Stage) -> StageArt {
        let mut walls = vec![];
        let mut tricks = vec![];
        for p in &s.wall {
            let mut q = p.clone();
            for k in ["ride", "when", "until", "spin", "glow", "glow_color"] {
                q.args.remove(k);
            }
            let geo = a.piece(&q);
            let x = p.x * M;
            walls.push(Placed { geo, at: v3(x, p.num("y", 0.0) * M, WALL_Z + p.num("z", 0.0)), scale: SET_SCALE, x: [x - 0.4, x + p.w * M + 0.4], front: false, sinks: 0.0, spin: [1.0, 0.0], hang: crate::render::UPRIGHT, passes: false });
            tricks.push(Trick::of(p, &s.wall));
        }
        for p in &s.front {
            let geo = a.piece(p);
            let x = p.x * M;
            walls.push(Placed { geo, at: v3(x, 0.42, FRONT_Z), scale: SET_SCALE * 0.86, x: [x - 2.6, x + 4.2], front: true, sinks: if matches!(p.kit.as_str(), "bollards" | "ropes") { 0.85 } else { 0.0 }, spin: [1.0, 0.0], hang: crate::render::UPRIGHT, passes: false });
            tricks.push(Trick::default());
        }
        let mut far = vec![];
        for (list, par, foot, fade) in [(&s.far, 0.10, 226.0, 0.62), (&s.mid, 0.20, 238.0, 0.34)] {
            for p in list.iter().filter(|p| p.kit != "sea") {
                far.push(Far { geo: a.piece(p), par, foot, fade, span: scenery::SPAN });
            }
        }
        StageArt { walls, tricks, far, floor: StageArt::ground(s) }
    }
    pub fn ground(s: &Stage) -> Floor {
        let p = &s.floor;
        let kind = match p.kit.as_str() {
            "flags" => 1,
            "deck" => 2,
            "water" => 3,
            "tiles" => 4,
            _ => 0,
        };
        let c = p.str("color", "#50546a");
        let paint = linear(hex(p.str("paint", "#d8b04a")));
        let kerb = if kind == 0 && p.flag("curb") { 0.62 } else { 0.0 };
        Floor {
            kind,
            tone: ramp(hex(c)).map(linear),
            seed: p.num("seed", 1.0),
            kerb,
            cast: ["window", "crane", "rigging", "pillars"].iter().position(|q| *q == p.str("shadow", "")).map_or(0, |i| i as i32 + 1),
            depth: s.depth.max(60.0) * DEPTH,
            mark: [paint[0], paint[1], paint[2], if kerb > 0.0 { 0.8 } else { 0.0 }],
            drift: 0.0,
            brink: if s.brink[1] > s.brink[0] { s.brink.map(|x| x * M) } else { [-1e6, 1e6] },
            on: !p.kit.is_empty(),
            ..Floor::default()
        }
    }
}
