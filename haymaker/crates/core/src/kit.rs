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
    "idle", "relax", "walk", "run", "skid", "jump_up", "jump_down", "land", "hit_high", "hit_low", "hit_turn", "hit_up", "hit_leg", "hit_out", "tumble", "blown", "folded", "wound", "juggled", "jack", "down", "bounce", "getup", "held", "dangle", "socked", "stun", "hauled", "lurch",
];
const HERO: &[&str] = &["dodge", "sidestep", "parry", "pickup", "victory", "taunt", "clinch", "eat"];
/// What people do while it is somebody else's turn, and how they go down.
const FOE: &[&str] = &["flinch", "stroll", "jeer", "dare", "limber", "spar", "goad", "alone", "swipe", "crumple", "timber", "twirl", "sitdown", "splat", "ride", "untin", "sit", "blocked"];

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
    /// For each move, the clip tick of its deepest wind-up: what a warning holds.
    pub cocked: Vec<f32>,
    pub half: f32,
    pub tall: f32,
    /// What each of the gang adds to how the rest of them stand.
    pub bearings: Vec<haymaker_forge::rig::Pose>,
}

impl Kit {
    pub fn build(id: &str, def: &Fighter, shared: &Library) -> Result<Kit, String> {
        let lib = shared.with(&Library::parse(&def.anims));
        let mut want: Vec<String> = COMMON.iter().map(|s| s.to_string()).collect();
        if def.hero {
            want.extend(HERO.iter().map(|s| s.to_string()));
        } else {
            want.extend(FOE.iter().filter(|n| lib.clips.contains_key(**n)).map(|s| s.to_string()));
        }
        for m in def.moves.values() {
            want.push(m.clip.clone());
            if m.shot.is_some() {
                want.push("haul".into());
            }
        }
        want.extend(lib.clips.contains_key("dazzled").then(|| "dazzled".into()));
        want.extend(def.brain.exit.iter().map(|e| e.clip.clone()));
        let mut clips = vec![];
        let mut clip_ix = HashMap::new();
        let mut tracks = vec![];
        for n in want {
            if clip_ix.contains_key(&n) {
                continue;
            }
            let c = compile(&lib, &n).map_err(|e| format!("fighters/{id}: {e}"))?;
            let j: Vec<Joints> = c.p.iter().map(|p| joints(&solve(&def.look.build, p), p.let_out(&def.look.build))).collect();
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
        let cocked = moves
            .iter()
            .map(|m| {
                let first = m.hits.iter().map(|h| h.at).chain(m.shot.iter().map(|s| s.at)).chain(m.cues.iter().filter(|c| !c.raise.is_empty()).map(|c| c.at)).min().unwrap_or(0) as f32;
                let keys: Vec<f32> = tracks[clip_ix[&m.clip]].keys.iter().copied().filter(|t| *t <= first).collect();
                if m.windup > 0 && keys.len() > 2 { keys[keys.len() - 2] } else { 0.0 }
            })
            .collect();
        let mut bearings = vec![];
        for (i, k) in def.kin.iter().enumerate() {
            let mut p = haymaker_forge::rig::Pose([0.0; haymaker_forge::rig::SLOTS]);
            if !k.bearing.is_null() {
                p.apply(&k.bearing).map_err(|e| format!("fighters/{id}: bearing of kin {}: {e}", i + 1))?;
            }
            bearings.push(p);
        }
        if let Some(d) = def.last.iter().find(|d| !clip_ix.contains_key(&d.clip)) {
            return Err(format!("fighters/{id}: is drawn in \"{}\" on the last page, which is no clip of theirs", d.clip));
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
            cocked,
            half: 15.0 * (0.5 + 0.5 * b.chest.max(b.waist)) * b.height / 1.82,
            tall: b.height * 80.0,
            bearings,
        })
    }
    /// Of kin number `n`, as actors count them: 0 is the look they all share.
    pub fn bearing(&self, n: usize) -> Option<haymaker_forge::rig::Pose> {
        self.bearings.get(n.checked_sub(1)?).copied()
    }
    pub fn clip(&self, n: &str) -> usize {
        self.clip_ix.get(n).copied().unwrap_or(0)
    }
}
