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

/// Every word a [`Look`] may be written in. Any other would be drawn as if it
/// were not there, so the data is held to these when it is loaded.
pub const HAIR: &[&str] = &["bald", "buzz", "short", "flattop", "slicked", "slick", "spiky", "mohawk", "undercut", "ponytail", "topknot", "bun", "braid", "twintails", "bob", "long", "waves", "mane", "curly", "afro", "dreads", "shock", "quiff", "whip", "loaf", "fallen"];
pub const HATS: &[&str] = &["none", "beanie", "cap", "bucket", "bandana", "durag", "captain", "hood", "souwester", "helmet", "diver", "hankie", "topper", "welder", "lantern", "bicorne", "fishhead", "drowned", "greathelm", "nasal", "kettle", "sallet", "crown"];
pub const TOPS: &[&str] = &["bare", "tank", "singlet", "crop", "tee", "shirt", "longsleeve", "hoodie", "mail"];
pub const OVERS: &[&str] = &["none", "vest", "jacket", "coat", "cloak", "robe", "gown", "lifevest", "plate", "bell", "oilskin", "breastplate", "tabard"];
pub const LEGS: &[&str] = &["jeans", "cargo", "baggy", "bells", "camo", "shorts", "trunks", "tights", "overalls"];
pub const SHOES: &[&str] = &["boots", "ankle", "sneakers", "waders", "heels", "bare"];
pub const HANDS: &[&str] = &["bare", "wraps", "gloves", "fingerless", "gauntlets", "opera", "boxing", "rubbers"];
pub const FACES: &[&str] = &["stubble", "moustache", "handlebar", "walrus", "goatee", "chops", "beard", "bigbeard", "seabeard", "mask", "kerchief", "gasmask", "shades", "goggles", "eyepatch", "scar", "lipstick", "warpaint", "stripesface", "plaster", "cigar", "wisps", "bulbnose", "hooknose", "brokennose", "broadnose", "roundcheeks", "bolt", "lens", "ruddy", "freckles", "mole", "fulllips", "heavylids", "stare", "smirk", "sour", "pebbles"];
pub const GEAR: &[&str] = &["belt", "disc", "clasp", "studs", "title", "sash", "rope", "chain", "scarf", "suspenders", "bandolier", "satchel", "pouches", "pockets", "backpack", "tank", "apron", "padr", "padl", "epaulets", "armband", "bracers", "kneepads", "longwraps", "rings", "earrings", "badge", "tattoo", "blackwork", "stripe", "stripes", "plaid", "floral", "legcamo", "highcollar", "turtle", "tight", "panel", "long", "torn", "nofringe", "rows", "spikes", "fur", "knives", "loot", "candle", "anchor", "legplaid", "loadline", "bands", "toecaps", "horns", "headlamp", "jaws", "starfish", "mitt", "pins", "hull", "lifering", "peg", "cape", "shield", "roundshield", "greaves", "scabbard", "coif", "plume", "pale"];
pub const PRINTS: &[&str] = &["none", "rook", "moon", "tide", "bones", "loadline", "undertow"];
pub const BLACKS: &[&str] = &["plain", "half", "jaw", "shards", "weathered", "soot", "under", "brim", "night", "fringe", "", "lamplit", "slash", "salt"];

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct Look {
    pub build: Build,
    /// bare, tank, singlet, crop, tee, shirt, longsleeve, hoodie, mail
    pub top: String,
    /// none, vest, jacket, coat, cloak (a jacket with a boat cloak from the
    /// shoulders), oilskin (buttoned to the chin, a cape to it, candle fat in
    /// `eye` down the cape and along the hem), robe, gown (cut as a fish's tail, scales and all), lifevest, plate,
    /// breastplate (its lips gilt in the accent colour), tabard (over mail, to
    /// the knee: `over`, hemmed in `over2`)
    pub over: String,
    /// Sleeve length of the outer layer, 0 none .. 1 wrist.
    pub sleeve: f32,
    /// jeans, cargo, baggy, bells, camo, shorts, trunks, tights, overalls
    pub legs: String,
    /// boots, ankle, sneakers, waders, heels, bare
    pub shoes: String,
    /// bare, wraps, gloves, fingerless, gauntlets, opera, boxing
    pub hands: String,
    /// bald, buzz, short, flattop, slicked, spiky, mohawk, undercut, ponytail,
    /// topknot, bun, braid, twintails, bob, long, waves, mane, curly, afro, dreads,
    /// shock (on end; under a hat, what sticks out of it), quiff (a prow of
    /// grease over shaved sides), whip (a tail as long as its owner, taped in
    /// the accent colour)
    pub hair: String,
    /// none, beanie, cap, bucket, bandana, durag, captain, hood, souwester,
    /// helmet, diver, hankie (knotted at the corners), topper (a crushed top
    /// hat), fishhead (the skin of a great fish, worn as Hercules wore the lion:
    /// he looks out of its jaws, the rest hangs down his back. Skin `hat`, fins
    /// and gums `over2`, teeth `eye`, eyes `glow`), welder (a mask with a grin painted on it in the lip colour),
    /// lantern (a ship's lamp for a head: the glass is `glow`), bicorne (laced
    /// in the accent colour), drowned (no shape left in it, a brim that hangs,
    /// and candle fat in `eye` run down over all of it), and in steel: greathelm,
    /// nasal, kettle, sallet; crown (in the accent colour, its stones `glow`)
    pub hat: String,
    /// Any of: stubble, moustache, handlebar, walrus, goatee, chops, beard,
    /// bigbeard, seabeard (to the belt, and it swings), bolt (a moustache waxed into lightning), lens (a lamp for a
    /// near eye, in `glow`), mask, kerchief, gasmask, shades, goggles, eyepatch, scar,
    /// lipstick, warpaint, stripesface, plaster, wisps (a beard of strings),
    /// cigar, ruddy (drink, or weather), freckles, mole, a set of the mouth: smirk, sour,
    /// a set of the eyes: heavylids, stare (pinpricks), fulllips, and a nose:
    /// bulbnose, hooknose, brokennose, broadnose; roundcheeks
    pub face: Vec<String>,
    /// How the blacks lie on the face, which is what it is known by across a
    /// street: plain, half (the far side in the dark), jaw (a slate muzzle, with
    /// stubble), shards, weathered, soot (round the eyes, and run), under (lit
    /// from below in the glow colour), brim (dark down to the cheekbones), night
    /// (all of it, but for the ridges), fringe (dark down to the eyes, which
    /// take the accent colour), lamplit (all of it, but for what looks down at a
    /// lamp, and two slits in the glow colour), slash (a cut of ink under each
    /// cheekbone and under the brow), salt (weathered, and hollow in the cheek).
    /// A woman's eyes are made up, but not under shards, slash or salt
    pub blacks: String,
    /// Any of: belt (with disc, clasp, studs or title for a buckle), sash, rope, chain, scarf, suspenders, bandolier,
    /// satchel, pouches, pockets, backpack, tank (air bottle), apron, padr
    /// (near pauldron), padl, epaulets, armband, bracers, kneepads,
    /// longwraps, rings, earrings, badge, tattoo (a tentacle round the near arm),
    /// blackwork (the near arm filled in, but for three rings), stripe, stripes, plaid,
    /// floral, legcamo, highcollar, turtle, tight, panel (dark flanks), long (coat tails), torn,
    /// nofringe, rows (hair that is tied back is plaited flat to the head), spikes (shoulder caps), fur (a ruff on a vest or a coat),
    /// knives (a belt of them across the chest), loot (a sack with a ship's
    /// horn in it), candle (on the brim of a hat), anchor (on the near
    /// forearm), legplaid, loadline (a ship's load mark on a bare belly), bands (round
    /// the sleeves of a jacket or a coat), toecaps, horns (two loudspeakers
    /// on the back, in `over` and `over2`), headlamp (in a harness on the chest,
    /// in `glow`), jaws (a shark's, worn as a collar: `leather`, teeth `over2`),
    /// starfish (in the hair, over the near ear), mitt (a boxing glove on the
    /// near hand only, in the accent colour), hull (rubber waders up over the
    /// belly to the ribs, in the colour of the legs; its `mark` is in `legs2`),
    /// cape (to the heels, lined with `over2`), shield and roundshield (on the
    /// far forearm: `over`, charged with `over2`), greaves, scabbard, coif (a hood
    /// of mail), plume (on a helm, in the accent colour), pale (a stripe of
    /// `over2` down a tabard)
    pub gear: Vec<String>,
    /// Printed on the back of what they wear over the rest, small on its
    /// breast, and large on an apron, a bib or a hull: none, rook, moon, tide
    /// (a ring, a wave and an arrow that goes down),
    /// bones, loadline (a ship's)
    pub mark: String,
    /// What a beating does to them, in steps: a list of marks for each, from
    /// `MARKS`. The steps share out the health bar evenly, and marks stay once
    /// they are there. Left empty it is the usual three; `[[]]` is none at all.
    pub hurt: Vec<Vec<String>>,
    /// Slot name to `#rrggbb`, optionally `#rrggbb shine glow`.
    pub palette: BTreeMap<String, String>,
}
/// Everything a beating can leave on somebody. The shader knows each by the
/// bit of its place in the list, except the last, which is for whoever moves
/// the mouth.
pub const MARKS: [&str; 11] = ["nosebleed", "plaster", "blackeye", "bandage", "knuckles", "torn", "scuffs", "sweat", "cuts", "cracked", "panting"];
/// The mark by which a face knows that it is out of breath.
pub const PANTING: u32 = 1 << 10;

/// One man out of a gang: what he wears otherwise than the rest, laid over
/// their look. What is left out he has in common with them, and it is sculpted
/// once for all: a change of hat costs a hat.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct Kin {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hair: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hat: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub face: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gear: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub blacks: Option<String>,
    /// Laid over the colours of the look and of the tint.
    pub palette: BTreeMap<String, String>,
    /// How big he is beside the rest of them: 1 is as big.
    pub size: f32,
    /// Centimetres of him all round, below the chin, more than the rest have
    /// or, under zero, fewer.
    pub bulk: f32,
    /// The proportions he does not share with them.
    pub build: Stature,
    /// How they carry it when nothing is happening to them: pose channels, all
    /// of them written `"+hip"`, laid over standing, walking and running.
    #[serde(skip_serializing_if = "serde_json::Value::is_null")]
    pub bearing: serde_json::Value,
}
/// How one of a gang is built beside the body they are all sculpted from. It
/// is laid over the bones while he moves, so it costs no sculpture, and it
/// leaves his hands where the fight has put them. 1 is as the rest.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct Stature {
    /// Across the shoulders, and how deep the chest is.
    pub shoulders: f32,
    pub chest: f32,
    /// A paunch: 0 none, 1 a proud one.
    pub belly: f32,
    /// How thick the limbs are.
    pub arms: f32,
    pub legs: f32,
    /// How long the legs are.
    pub leg_len: f32,
}
impl Stature {
    pub const PLAIN: Stature = Stature { shoulders: 1.0, chest: 1.0, belly: 0.0, arms: 1.0, legs: 1.0, leg_len: 1.0 };
    /// Within what a shared skin can bear.
    pub fn sane(&self) -> Stature {
        let c = |x: f32, a: f32, b: f32| x.clamp(a, b);
        Stature { shoulders: c(self.shoulders, 0.8, 1.35), chest: c(self.chest, 0.8, 1.35), belly: c(self.belly, -0.4, 1.4), arms: c(self.arms, 0.75, 1.4), legs: c(self.legs, 0.75, 1.4), leg_len: c(self.leg_len, 0.8, 1.18) }
    }
}
impl Default for Stature {
    fn default() -> Self {
        Stature::PLAIN
    }
}
impl Default for Kin {
    fn default() -> Self {
        Kin { hair: None, hat: None, face: None, gear: None, blacks: None, palette: BTreeMap::new(), size: 1.0, bulk: 0.0, build: Stature::PLAIN, bearing: serde_json::Value::Null }
    }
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
            hurt: vec![],
            palette: BTreeMap::new(),
        }
    }
}
impl Look {
    /// The number the shader knows the mark by.
    pub fn printed(&self) -> u8 {
        // The last of the names is an old one for the tide.
        let n = PRINTS.iter().position(|m| *m == self.mark).unwrap_or(0);
        if n == 6 { 3 } else { n as u8 }
    }
    /// The number the shader knows the blacks of the face by.
    pub fn laid(&self) -> i32 {
        BLACKS.iter().position(|m| *m == self.blacks).unwrap_or(0) as i32
    }
    /// Which marks show when this much of their health is left, 1 to 0, one
    /// bit each.
    pub fn marks(&self, left: f32) -> u32 {
        let bit = |m: &str| MARKS.iter().position(|x| *x == m).map_or(0, |i| 1u32 << i);
        let on = |i: usize, n: usize| left <= 1.0 - (i + 1) as f32 / (n + 1) as f32;
        if self.hurt.is_empty() {
            let all: [&[&str]; 3] = [&["nosebleed", "scuffs"], &["plaster", "blackeye", "torn", "knuckles"], &["bandage", "cuts", "sweat", "panting"]];
            return all.iter().enumerate().filter(|(i, _)| on(*i, 3)).flat_map(|(_, s)| s.iter()).fold(0, |a, m| a | bit(m));
        }
        let n = self.hurt.len();
        self.hurt.iter().enumerate().filter(|(i, _)| on(*i, n)).flat_map(|(_, s)| s.iter()).fold(0, |a, m| a | bit(m))
    }
    /// The look of one of the gang.
    pub fn kin(&self, k: &Kin) -> Look {
        let mut l = self.clone();
        let set = |to: &mut String, from: &Option<String>| if let Some(v) = from { *to = v.clone() };
        set(&mut l.hair, &k.hair);
        set(&mut l.hat, &k.hat);
        set(&mut l.blacks, &k.blacks);
        if let Some(v) = &k.face {
            l.face = v.clone();
        }
        if let Some(v) = &k.gear {
            l.gear = v.clone();
        }
        l.palette.extend(k.palette.clone());
        l
    }
    /// How big their fists are, near and far, with whatever is on them.
    pub fn fists(&self) -> [f32; 2] {
        let b = &self.build;
        let s = b.hands * b.height / 1.82;
        let of = |near: bool| {
            if self.hands == "boxing" { 0.088 } else if near && self.has("mitt") { 0.098 } else if self.hands == "gauntlets" { 0.064 } else { 0.052 }
        };
        [of(true) * s, of(false) * s]
    }
    /// How far what this one wears stands over an ordinary hat, in metres.
    /// Whoever films a face steps back by as much.
    pub fn headroom(&self, k: Option<&Kin>) -> f32 {
        let hat = k.and_then(|k| k.hat.as_ref()).unwrap_or(&self.hat);
        let over = match hat.as_str() { "fishhead" => 0.26, "drowned" => 0.07, "bicorne" => 0.05, w if w.starts_with(':') => 0.09, _ => return 0.0 };
        over * self.build.head * self.build.height / 1.82
    }
    pub fn has(&self, g: &str) -> bool {
        self.gear.iter().any(|x| x == g) || self.face.iter().any(|x| x == g)
    }
}
