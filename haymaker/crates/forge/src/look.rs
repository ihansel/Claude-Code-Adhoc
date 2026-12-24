//! What a character looks like, as data: proportions, wardrobe and palette.

use crate::rig::Build;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Material slots. A sprite pixel stores one of these; the palette decides the
/// colour, so an enemy variant is a second palette and nothing else.
pub mod mat {
    pub const NONE: u8 = 0;
    pub const SKIN: u8 = 1;
    pub const LIP: u8 = 2;
    pub const HAIR: u8 = 3;
    pub const EYE: u8 = 4;
    pub const PUPIL: u8 = 5;
    pub const TOP: u8 = 6;
    pub const TOP2: u8 = 7;
    pub const OVER: u8 = 8;
    pub const OVER2: u8 = 9;
    pub const LEGS: u8 = 10;
    pub const LEGS2: u8 = 11;
    pub const SHOE: u8 = 12;
    pub const SOLE: u8 = 13;
    pub const GLOVE: u8 = 14;
    pub const BELT: u8 = 15;
    pub const METAL: u8 = 16;
    pub const ACCENT: u8 = 17;
    pub const BEARD: u8 = 18;
    pub const HAT: u8 = 19;
    pub const GLOW: u8 = 20;
    pub const LEATHER: u8 = 21;
    pub const INK: u8 = 22;
    pub const WOOD: u8 = 23;
    /// Skin that carries drawn features. Takes its colours from SKIN.
    pub const FACE: u8 = 24;
    pub const COUNT: usize = 32;
    pub const NAMES: [&str; 24] = [
        "none", "skin", "lip", "hair", "eye", "pupil", "top", "top2", "over", "over2", "legs", "legs2", "shoe",
        "sole", "glove", "belt", "metal", "accent", "beard", "hat", "glow", "leather", "ink", "wood",
    ];
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct Look {
    pub build: Build,
    /// bare, tank, tee, longsleeve, crop
    pub top: String,
    /// none, vest, jacket, coat, lifevest
    pub over: String,
    /// Sleeve length of the outer layer, 0 none .. 1 wrist.
    pub sleeve: f32,
    /// jeans, cargo, shorts, tights, overalls
    pub legs: String,
    /// boots, sneakers, waders, bare
    pub shoes: String,
    /// bare, wraps, gloves, fingerless
    pub hands: String,
    /// bald, short, flattop, slick, mohawk, ponytail, bob, braid, curly, long, undercut
    pub hair: String,
    /// none, beanie, cap, bandana, captain, hood, souwester, helmet
    pub hat: String,
    /// Any of: beard, bigbeard, moustache, stubble, mask, gasmask, shades,
    /// goggles, eyepatch, scar, lipstick, warpaint
    pub face: Vec<String>,
    /// Any of: belt, kneepads, padr (near pauldron), padl, suspenders,
    /// satchel, scarf, chain, tattoo, bracers, apron, tank (air bottle)
    pub gear: Vec<String>,
    /// Slot name to `#rrggbb`, optionally `#rrggbb shine glow`.
    pub palette: BTreeMap<String, String>,
}
impl Default for Look {
    fn default() -> Self {
        Look {
            build: Build::default(),
            top: "tank".into(),
            over: "none".into(),
            sleeve: 1.0,
            legs: "jeans".into(),
            shoes: "boots".into(),
            hands: "bare".into(),
            hair: "short".into(),
            hat: "none".into(),
            face: vec![],
            gear: vec!["belt".into()],
            palette: BTreeMap::new(),
        }
    }
}
impl Look {
    pub fn has(&self, g: &str) -> bool {
        self.gear.iter().any(|x| x == g) || self.face.iter().any(|x| x == g)
    }
}
