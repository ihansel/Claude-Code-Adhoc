//! A fighter compiled for play: clip timings, joint tracks and move indices.

use crate::data::*;
use haymaker_forge::clip::*;
use haymaker_forge::rig::solve;
use std::collections::HashMap;

#[derive(Clone, Copy, Debug)]
pub struct FrameInfo {
    /// Index into the fighter's sprite list.
    pub sprite: u32,
    /// Clip tick at which this frame ends.
    pub end: u32,
    pub j: Joints,
}
#[derive(Clone, Debug, Default)]
pub struct ClipInfo {
    pub name: String,
    pub frames: Vec<FrameInfo>,
    pub total: u32,
    pub looped: bool,
}
impl ClipInfo {
    pub fn at(&self, t: f32) -> usize {
        let mut t = t.max(0.0) as u32;
        if self.looped && self.total > 0 {
            t %= self.total;
        }
        self.frames.iter().position(|f| t < f.end).unwrap_or(self.frames.len() - 1)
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
    pub clip_ix: HashMap<String, usize>,
    pub moves: Vec<Move>,
    pub move_ix: HashMap<String, usize>,
    pub frames: u32,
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
        let mut frames = 0;
        for n in want {
            if clip_ix.contains_key(&n) {
                continue;
            }
            let c = expand(&lib, &n).map_err(|e| format!("fighters/{id}: {e}"))?;
            let mut end = 0;
            let fr = c
                .frames
                .iter()
                .map(|f| {
                    end += f.ticks as u32;
                    frames += 1;
                    FrameInfo { sprite: frames - 1, end, j: joints(&solve(&def.look.build, &f.pose)) }
                })
                .collect();
            clip_ix.insert(n.clone(), clips.len());
            clips.push(ClipInfo { name: n, frames: fr, total: end, looped: c.looped });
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
            clip_ix,
            moves,
            move_ix,
            frames,
            half: 15.0 * (0.5 + 0.5 * b.chest.max(b.waist)) * b.height / 1.82,
            tall: b.height * 76.0,
        })
    }
    pub fn clip(&self, n: &str) -> usize {
        self.clip_ix.get(n).copied().unwrap_or(0)
    }
    /// Fingerprint of everything that shapes the sprites (palette excluded).
    pub fn stamp(def: &Fighter, list: &[(haymaker_forge::Pose, Chains)]) -> u32 {
        let mut l = def.look.clone();
        l.palette.clear();
        let mut h = haymaker_forge::pak::stamp(&serde_json::to_string(&l).unwrap_or_default());
        for (p, _) in list {
            for v in p.0 {
                h = (h ^ (v * 2048.0).round() as i32 as u32).wrapping_mul(0x0100_0193);
            }
        }
        h
    }
    /// The poses behind each sprite, in sprite order, for baking.
    pub fn bake_list(def: &Fighter, shared: &Library, kit: &Kit) -> Vec<(haymaker_forge::Pose, Chains)> {
        let lib = shared.with(&Library::parse(&def.anims));
        let mut v = vec![];
        for c in &kit.clips {
            let Ok(clip) = expand(&lib, &c.name) else { continue };
            let ch = simulate(&def.look, &clip);
            v.extend(clip.frames.iter().map(|f| f.pose).zip(ch));
        }
        v
    }
}
