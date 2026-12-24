//! A fighter compiled for play: clip timings, joint tracks and move indices.

use crate::data::*;
use haymaker_forge::anim::{compile, Track};
use haymaker_forge::clip::*;
use haymaker_forge::rig::solve;
use std::collections::HashMap;
use std::rc::Rc;

#[derive(Clone, Debug, Default)]
pub struct ClipInfo {
    pub name: String,
    /// Joints at every tick, read off the same motion that is drawn.
    pub j: Vec<Joints>,
    pub total: u32,
    pub looped: bool,
}
impl ClipInfo {
    pub fn at(&self, t: f32) -> &Joints {
        let t = t.max(0.0) as usize;
        let n = self.j.len();
        &self.j[if self.looped { t % n } else { t.min(n - 1) }]
    }
}

/// Clips every fighter needs whatever its moves are.
const COMMON: &[&str] = &[
    "idle", "relax", "walk", "run", "jump_up", "jump_down", "land", "hit_high", "hit_low", "tumble", "down", "bounce", "getup", "held", "stun",
];
const HERO: &[&str] = &["dodge", "sidestep", "parry", "pickup", "victory", "taunt", "clinch", "eat"];

#[derive(Clone, Debug)]
pub struct Kit {
    pub id: String,
    pub def: Fighter,
    pub clips: Vec<ClipInfo>,
    /// The motion itself, clip for clip.
    pub tracks: Rc<Vec<Track>>,
    pub clip_ix: HashMap<String, usize>,
    pub moves: Vec<Move>,
    pub move_ix: HashMap<String, usize>,
    pub half: f32,
    pub tall: f32,
}

impl Kit {
    pub fn build(id: &str, def: &Fighter, shared: &Library) -> Result<Kit, String> {
        let lib = shared.with(&Library::parse(&def.anims));
        let mut want: Vec<String> = COMMON.iter().map(|s| s.to_string()).collect();
        if def.hero {
            want.extend(HERO.iter().map(|s| s.to_string()));
        }
        for m in def.moves.values() {
            want.push(m.clip.clone());
        }
        let mut clips = vec![];
        let mut clip_ix = HashMap::new();
        let mut tracks = vec![];
        for n in want {
            if clip_ix.contains_key(&n) {
                continue;
            }
            let c = compile(&lib, &n).map_err(|e| format!("fighters/{id}: {e}"))?;
            let j: Vec<Joints> = c.p.iter().map(|p| joints(&solve(&def.look.build, p))).collect();
            clip_ix.insert(n.clone(), clips.len());
            clips.push(ClipInfo { name: n, total: if c.turn { 36 } else { j.len() as u32 }, looped: c.looped, j });
            tracks.push(c);
        }
        let mut moves = vec![];
        let mut move_ix = HashMap::new();
        for (k, m) in &def.moves {
            move_ix.insert(k.clone(), moves.len());
            moves.push(m.clone());
        }
        let b = &def.look.build;
        Ok(Kit {
            id: id.into(),
            def: def.clone(),
            clips,
            tracks: Rc::new(tracks),
            clip_ix,
            moves,
            move_ix,
            half: 15.0 * (0.5 + 0.5 * b.chest.max(b.waist)) * b.height / 1.82,
            tall: b.height * 80.0,
        })
    }
    pub fn clip(&self, n: &str) -> usize {
        self.clip_ix.get(n).copied().unwrap_or(0)
    }
}
