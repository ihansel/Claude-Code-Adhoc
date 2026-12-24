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
    /// bare, tank, singlet, crop, tee, shirt, longsleeve, hoodie
    pub top: String,
    /// none, vest, jacket, coat, cloak (a jacket with a boat cloak from the
    /// shoulders), robe, gown (cut as a fish's tail, scales and all), lifevest, plate
    pub over: String,
    /// Sleeve length of the outer layer, 0 none .. 1 wrist.
    pub sleeve: f32,
    /// jeans, cargo, baggy, camo, shorts, trunks, tights, overalls
    pub legs: String,
    /// boots, ankle, sneakers, waders, heels, bare
    pub shoes: String,
    /// bare, wraps, gloves, fingerless, gauntlets, opera, boxing
    pub hands: String,
    /// bald, buzz, short, flattop, slick, spiky, mohawk, undercut, ponytail,
    /// topknot, bun, braid, twintails, bob, long, waves, mane, curly, afro, dreads,
    /// shock (on end; under a hat, what sticks out of it)
    pub hair: String,
    /// none, beanie, cap, bucket, bandana, durag, captain, hood, souwester,
    /// helmet, diver, hankie (knotted at the corners), topper (a crushed top
    /// hat), welder (a mask with a grin painted on it in the lip colour),
    /// lantern (a ship's lamp for a head: the glass is `glow`), bicorne (laced
    /// in the accent colour)
    pub hat: String,
    /// Any of: stubble, moustache, handlebar, walrus, goatee, chops, beard,
    /// bigbeard, bolt (a moustache waxed into lightning), lens (a lamp for a
    /// near eye, in `glow`), mask, kerchief, gasmask, shades, goggles, eyepatch, scar,
    /// lipstick, warpaint, stripesface, plaster, wisps (a beard of strings),
    /// cigar, ruddy (drink, or weather), freckles, mole, a set of the mouth: smirk, sour,
    /// a set of the eyes: heavylids, stare (pinpricks), fulllips, and a nose:
    /// bulbnose, hooknose, brokennose, broadnose
    pub face: Vec<String>,
    /// How the blacks lie on the face, which is what it is known by across a
    /// street: plain, half (the far side in the dark), jaw (a slate muzzle, with
    /// stubble), shards, weathered, soot (round the eyes, and run), under (lit
    /// from below in the glow colour), brim (dark down to the cheekbones), night
    /// (all of it, but for the ridges), fringe (dark down to the eyes, which
    /// take the accent colour)
    pub blacks: String,
    /// Any of: belt (with disc, clasp, studs or title for a buckle), sash, rope, chain, scarf, suspenders, bandolier,
    /// satchel, pouches, pockets, backpack, tank (air bottle), apron, padr
    /// (near pauldron), padl, epaulets, armband, bracers, kneepads,
    /// longwraps, rings, earrings, badge, tattoo, stripe, stripes, plaid,
    /// floral, legcamo, highcollar, turtle, tight, panel (dark flanks), long (coat tails), torn,
    /// nofringe, spikes (shoulder caps), fur (a ruff on a vest or a coat),
    /// knives (a belt of them across the chest), loot (a sack with a ship's
    /// horn in it), candle (on the brim of a hat), anchor (on the near
    /// forearm), legplaid, loadline (a ship's load mark on a bare belly), bands (round
    /// the sleeves of a jacket or a coat), toecaps, horns (two loudspeakers
    /// on the back, in `over` and `over2`), headlamp (in a harness on the chest,
    /// in `glow`), jaws (a shark's, worn as a collar: `leather`, teeth `over2`),
    /// starfish (in the hair, over the near ear)
    pub gear: Vec<String>,
    /// Printed on the back of what they wear over the rest, small on its
    /// breast, and large on an apron or a bib: none, rook, moon, undertow, bones
    pub mark: String,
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
            blacks: "plain".into(),
            gear: vec!["belt".into()],
            mark: "none".into(),
            palette: BTreeMap::new(),
        }
    }
}
impl Look {
    /// The number the shader knows the mark by.
    pub fn printed(&self) -> u8 {
        ["none", "rook", "moon", "undertow", "bones"].iter().position(|m| *m == self.mark).unwrap_or(0) as u8
    }
    /// The number the shader knows the blacks of the face by.
    pub fn laid(&self) -> i32 {
        ["plain", "half", "jaw", "shards", "weathered", "soot", "under", "brim", "night", "fringe"].iter().position(|m| *m == self.blacks).unwrap_or(0) as i32
    }
    pub fn has(&self, g: &str) -> bool {
        self.gear.iter().any(|x| x == g) || self.face.iter().any(|x| x == g)
    }
}
