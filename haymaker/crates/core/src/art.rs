//! What needs baking, and how. The bench tool runs these jobs ahead of time; the
//! Workshop runs the same jobs in the browser when a design changes.

use crate::data::*;
use crate::kit::Kit;
use haymaker_forge::bake::*;
use haymaker_forge::body::sculpt;
use haymaker_forge::clip::*;
use haymaker_forge::pak::{stamp, stamp_bytes, Set};
use haymaker_forge::rig::solve;
use haymaker_forge::{letter, look::mat, props, sets, Pose};

/// Changes whenever the sculpting code does, so a stale pak never lies.
const BODY_CODE: u32 = {
    let mut h = stamp_bytes(include_bytes!("../../forge/src/body.rs"), 1);
    h = stamp_bytes(include_bytes!("../../forge/src/bake.rs"), h);
    h = stamp_bytes(include_bytes!("../../forge/src/rig.rs"), h);
    stamp_bytes(include_bytes!("../../forge/src/sdf.rs"), h)
};
const SET_CODE: u32 = stamp_bytes(include_bytes!("../../forge/src/sets.rs"), stamp_bytes(include_bytes!("../../forge/src/letter.rs"), 2));
const PROP_CODE: u32 = stamp_bytes(include_bytes!("../../forge/src/props.rs"), 3);

/// Angles a held or thrown item is baked at.
pub const TURNS: usize = 24;
pub const MOODS: [&str; 4] = ["calm", "angry", "hurt", "laugh"];
/// Pixels per metre for portraits and for the big figures on menus.
pub const FACE_PPM: f32 = 230.0;
pub const BIG_PPM: f32 = 150.0;
pub const MINI_PPM: f32 = 96.0;
pub const CHARM_PPM: f32 = 170.0;
pub const SPIN: usize = 16;

/// A set of sprites to bake: its key, fingerprint and one closure-free job per
/// frame, so the work can be split over cores or animation frames.
pub struct Batch {
    pub key: String,
    pub stamp: u32,
    pub jobs: Vec<Job>,
}
#[derive(Clone)]
pub enum Job {
    Frame(Box<(haymaker_forge::Look, Pose, Chains)>, f32, Option<[f32; 4]>),
    Thing(String, f32),
    /// A charm at one step of its spin.
    Charm(String, f32),
    Piece(sets::Piece),
    Word(String, f32, f32, f32),
}
impl Job {
    pub fn run(&self, ss: usize) -> Sprite {
        match self {
            Job::Frame(b, ppm, None) => bake_frame(&b.0, &b.1, &b.2, *ppm, ss).0,
            Job::Frame(b, ppm, clip) => bake_in(&sculpt(&b.0, &solve(&b.0.build, &b.1), &b.2), *ppm, ss, *clip),
            Job::Thing(m, deg) => bake(&props::thing(m, *deg, if *deg == 0.0 { 0.3 } else { 0.25 }), PPM, ss),
            Job::Charm(m, yaw) => bake(&props::thing(m, 0.0, *yaw), CHARM_PPM, ss),
            Job::Piece(p) => sets::bake_piece(p, ss),
            Job::Word(s, cap, w, slant) => letter::emboss(s, *cap, *w, *slant, mat::TOP, mat::ACCENT, mat::INK),
        }
    }
}
impl Batch {
    pub fn bake(&self, ss: usize) -> Set {
        Set { key: self.key.clone(), stamp: self.stamp, frames: self.jobs.iter().map(|j| j.run(ss)).collect() }
    }
}

pub fn fighter(g: &GameData, id: &str, kit: &Kit) -> Batch {
    let def = &g.fighters[id];
    let list = Kit::bake_list(def, &g.anims, kit);
    let stamp = Kit::stamp(def, &list) ^ BODY_CODE;
    Batch { key: format!("fighter/{id}"), stamp, jobs: list.into_iter().map(|(p, c)| Job::Frame(Box::new((def.look.clone(), p, c)), PPM, None)).collect() }
}

/// Head and shoulders in four moods.
pub fn faces(g: &GameData, id: &str) -> Batch {
    let def = &g.fighters[id];
    let lib = g.anims.with(&Library::parse(&def.anims));
    let mut jobs = vec![];
    let mut st = stamp(id) ^ BODY_CODE;
    if let Ok(c) = expand(&lib, "relax") {
        let ch = simulate(&def.look, &c);
        for m in MOODS {
            let mut p = c.frames[0].pose;
            let (yaw, face): ([f32; 3], [f32; 3]) = match m {
                "angry" => ([40.0, 6.0, 0.0], [0.25, 0.0, 1.0]),
                "hurt" => ([30.0, 12.0, -8.0], [0.6, 0.8, 0.0]),
                "laugh" => ([42.0, -10.0, 0.0], [1.0, 0.0, 0.4]),
                _ => ([40.0, 0.0, 0.0], [0.0, 0.0, 0.5]),
            };
            p.0[15..18].copy_from_slice(&yaw);
            p.0[50..53].copy_from_slice(&face);
            let k = solve(&def.look.build, &p);
            let h = project(k.head, FACE_PPM);
            st ^= Kit::stamp(def, &[(p, vec![])]).rotate_left(jobs.len() as u32);
            jobs.push(Job::Frame(Box::new((def.look.clone(), p, ch[0].clone())), FACE_PPM, Some([h[0] - 50.0, h[1] - 46.0, h[0] + 46.0, h[1] + 50.0])));
        }
    }
    Batch { key: format!("faces/{id}"), stamp: st, jobs }
}

/// The little head beside a health bar.
pub fn mini(g: &GameData, id: &str) -> Batch {
    let def = &g.fighters[id];
    let lib = g.anims.with(&Library::parse(&def.anims));
    let mut jobs = vec![];
    let mut st = stamp(id) ^ BODY_CODE;
    if let Ok(c) = expand(&lib, "relax") {
        let ch = simulate(&def.look, &c);
        for face in [[0.0, 0.0, 0.9], [0.7, 0.9, 0.0f32]] {
            let mut p = c.frames[0].pose;
            p.0[15..18].copy_from_slice(&[42.0, 2.0, 0.0]);
            p.0[50..53].copy_from_slice(&face);
            let h = project(solve(&def.look.build, &p).head, MINI_PPM);
            st ^= Kit::stamp(def, &[(p, vec![])]).rotate_left(jobs.len() as u32);
            jobs.push(Job::Frame(Box::new((def.look.clone(), p, ch[0].clone())), MINI_PPM, Some([h[0] - 17.0, h[1] - 18.0, h[0] + 17.0, h[1] + 15.0])));
        }
    }
    Batch { key: format!("mini/{id}"), stamp: st, jobs }
}

/// The idle stance, twice life size.
pub fn big(g: &GameData, id: &str) -> Batch {
    let def = &g.fighters[id];
    let lib = g.anims.with(&Library::parse(&def.anims));
    let mut jobs = vec![];
    let mut list = vec![];
    if let Ok(c) = expand(&lib, "idle") {
        for (f, ch) in c.frames.iter().zip(simulate(&def.look, &c)) {
            list.push((f.pose, vec![]));
            jobs.push(Job::Frame(Box::new((def.look.clone(), f.pose, ch)), BIG_PPM, None));
        }
    }
    Batch { key: format!("big/{id}"), stamp: Kit::stamp(def, &list) ^ BODY_CODE, jobs }
}

pub fn item(id: &str, d: &ItemDef) -> Batch {
    let turns = matches!(d.kind.as_str(), "weapon" | "shot");
    let jobs = if turns { (0..TURNS).map(|i| Job::Thing(d.model.clone(), i as f32 * 360.0 / TURNS as f32)).collect() } else { vec![Job::Thing(d.model.clone(), 0.0)] };
    Batch { key: format!("item/{id}"), stamp: stamp(&d.model) ^ turns as u32 ^ PROP_CODE, jobs }
}

/// The spinning charm on a trick card.
pub fn charm(icon: &str) -> Batch {
    let m = format!("i_{icon}");
    let k = std::f32::consts::TAU / SPIN as f32;
    Batch { key: format!("charm/{icon}"), stamp: stamp(&m) ^ PROP_CODE ^ 1, jobs: (0..SPIN).map(|i| Job::Charm(m.clone(), i as f32 * k + 0.3)).collect() }
}

/// Splinters and scraps.
pub fn debris() -> Vec<Batch> {
    ["plank", "shard"].iter().map(|m| Batch { key: format!("item/{m}"), stamp: stamp(m) ^ PROP_CODE, jobs: (0..12).map(|i| Job::Thing(m.to_string(), i as f32 * 30.0)).collect() }).collect()
}

pub fn piece_key(p: &sets::Piece) -> String {
    let mut q = p.clone();
    // Colours live in the palette, so they do not change the drawing.
    q.x = 0.0;
    for k in sets::COLOURS {
        q.args.remove(k);
    }
    format!("set/{:08x}", stamp(&serde_json::to_string(&q).unwrap_or_default()))
}
pub fn piece(p: &sets::Piece) -> Batch {
    Batch { key: piece_key(p), stamp: SET_CODE, jobs: vec![Job::Piece(p.clone())] }
}

/// Everything the game ships with.
pub fn everything(g: &GameData) -> Result<Vec<Batch>, String> {
    let mut v = vec![];
    for (k, f) in &g.fighters {
        v.push(fighter(g, k, &Kit::build(k, f, &g.anims)?));
        v.push(faces(g, k));
        v.push(mini(g, k));
        if f.hero || f.brain.boss {
            v.push(big(g, k));
        }
    }
    v.extend(g.items.iter().map(|(k, d)| item(k, d)));
    v.extend(debris());
    let icons: std::collections::BTreeSet<&String> = g.perks.values().map(|p| &p.icon).collect();
    v.extend(icons.into_iter().map(|i| charm(i)));
    let mut seen = std::collections::HashSet::new();
    for s in g.stages.values().chain(g.scenes.values()) {
        for p in s.wall.iter().chain(&s.front) {
            if seen.insert(piece_key(p)) {
                v.push(piece(p));
            }
        }
    }
    Ok(v)
}
