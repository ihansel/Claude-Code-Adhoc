//! What a game says about the screens it is played on: its words, which songs
//! and pictures they use, what is on the title's list, what a long combo is
//! called, and what its own blows and cues look like.
//!
//! All of it is in `data/shell.jsonc`, and all of it may be left out: the code
//! has a word of its own for everything, and that word is the name the file
//! knows it by.

use haymaker_core::data::Files;
use haymaker_forge::clip::parse_jsonc;
use serde::{Deserialize, Serialize};
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::fmt::Display;
use std::rc::Rc;

/// The file it is read from.
pub const FILE: &str = "shell.jsonc";

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct House {
    /// What the code says, and what is said instead. `{}` stands for whatever
    /// is filled in, in the same order.
    pub words: BTreeMap<String, String>,
    /// Which song is played, and which scene shown, where the screens ask for
    /// one by these names.
    pub songs: BTreeMap<String, String>,
    pub scenes: BTreeMap<String, String>,
    /// The title's list. Rows that are left out are not there.
    pub title: Vec<String>,
    /// From how many blows a combo is called what, the least first.
    pub combos: Vec<(u32, String)>,
    /// Blows (`fx` of a hit) and cues of this game's own, or other looks for
    /// the ones there are.
    pub fx: BTreeMap<String, Look>,
}
impl Default for House {
    fn default() -> Self {
        House {
            words: BTreeMap::new(),
            songs: BTreeMap::new(),
            scenes: BTreeMap::new(),
            title: crate::screens::title::ROWS.map(String::from).to_vec(),
            combos: [(8, "NICE"), (15, "SAVAGE"), (30, "UNREAL")].map(|(n, s)| (n, s.into())).to_vec(),
            fx: BTreeMap::new(),
        }
    }
}

/// How something looks and sounds as it happens.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Look {
    /// Begins as this one of the engine's own: bang, super, slash, ice, zap,
    /// sing, steam, wet, fire, grab, wall, slam, parry, block, dent, armor, wood
    /// or spark. Nothing: only what is written here.
    pub like: String,
    pub draw: Vec<Stroke>,
    /// One of these, in letters as large as `size` and coloured `c`.
    pub words: Vec<String>,
    pub size: f32,
    pub c: String,
    pub sound: String,
    /// How far the page jumps, in pixels, how hard the lens is kicked, and how
    /// white it all goes, 0 to 1. The player's options have the last word.
    pub shake: f32,
    pub kick: f32,
    pub flash: f32,
}
/// One thing drawn.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Stroke {
    /// One of [`STROKES`].
    pub what: String,
    pub c: String,
    /// How large, in stage units, and how much larger for a blow of full power.
    pub r: f32,
    pub grow: f32,
    /// How many, how fast, and for how many ticks.
    pub n: u32,
    pub speed: f32,
    pub t: f32,
}
impl Default for Stroke {
    fn default() -> Self {
        Stroke { what: "burst".into(), c: "#ffc24a".into(), r: 24.0, grow: 0.0, n: 8, speed: 6.0, t: 9.0 }
    }
}
/// `crack` is a star behind them and a small one in front, `floor` a ring on
/// the ground, `page` the whole page in one colour, which is rationed.
pub const STROKES: [&str; 11] = ["crack", "burst", "rays", "ring", "floor", "streaks", "light", "page", "embers", "dust", "splash"];

type Words = BTreeMap<String, &'static str>;
#[derive(Default)]
struct Now {
    house: Rc<House>,
    words: Words,
    songs: Words,
    scenes: Words,
}
thread_local! {
    /// One thread, one game. It is asked from everywhere that draws a letter.
    static NOW: RefCell<Now> = RefCell::default();
}

/// Reads the file, and says what is wrong with it.
pub fn read(files: &Files) -> Result<House, String> {
    let Some(text) = files.0.get(FILE) else { return Ok(House::default()) };
    let v = parse_jsonc(text).map_err(|e| format!("{FILE}: {e}"))?;
    let h: House = serde_json::from_value(v).map_err(|e| format!("{FILE}: {e}"))?;
    if let Some(r) = h.title.iter().find(|r| !crate::screens::title::ROWS.contains(&r.as_str())) {
        return Err(format!("{FILE}: the title has no row \"{r}\"; there are {}", crate::screens::title::ROWS.join(", ")));
    }
    if h.title.is_empty() || h.title.iter().all(|r| *r == crate::screens::title::CONTINUE || *r == crate::screens::title::READ) {
        return Err(format!("{FILE}: the title needs a row that is always there"));
    }
    for (k, l) in &h.fx {
        if let Some(s) = l.draw.iter().find(|s| !STROKES.contains(&s.what.as_str())) {
            return Err(format!("{FILE}: fx \"{k}\" draws a \"{}\"; there are {}", s.what, STROKES.join(", ")));
        }
        if let Some(s) = l.draw.iter().find(|s| s.t <= 0.0) {
            return Err(format!("{FILE}: fx \"{k}\": a {} needs a tick or more", s.what));
        }
    }
    if let Some((k, w)) = h.words.iter().find(|(k, w)| k.matches("{}").count() != w.matches("{}").count()) {
        return Err(format!("{FILE}: \"{w}\" has to have as many {{}} as \"{k}\""));
    }
    Ok(h)
}
/// From now on this is how it is.
pub fn settle(h: House) {
    NOW.with(|n| {
        let mut n = n.borrow_mut();
        // Words are kept for good, so that whoever draws them need not copy
        // them. Only new ones are, so editing the file does not fill the memory.
        let fix = |was: &Words, all: &BTreeMap<String, String>| -> Words {
            all.iter().map(|(k, w)| (k.clone(), was.get(k).copied().filter(|x| x == w).unwrap_or_else(|| String::leak(w.clone())))).collect()
        };
        *n = Now { words: fix(&n.words, &h.words), songs: fix(&n.songs, &h.songs), scenes: fix(&n.scenes, &h.scenes), house: Rc::new(h) };
    });
}
pub fn now() -> Rc<House> {
    NOW.with(|n| n.borrow().house.clone())
}
/// What this game says for that.
pub fn say(k: &'static str) -> &'static str {
    NOW.with(|n| n.borrow().words.get(k).copied().unwrap_or(k))
}
/// The same for words the fight came up with.
pub fn told(k: String) -> String {
    NOW.with(|n| n.borrow().words.get(&k).map_or(k, |w| w.to_string()))
}
/// And for a sentence with gaps.
pub fn fill(k: &'static str, with: &[&dyn Display]) -> String {
    let mut parts = say(k).split("{}");
    let mut out = parts.next().unwrap_or("").to_string();
    for (p, w) in parts.zip(with) {
        out += &w.to_string();
        out += p;
    }
    out
}
pub fn song(k: &'static str) -> &'static str {
    NOW.with(|n| n.borrow().songs.get(k).copied().unwrap_or(k))
}
pub fn scene(k: &'static str) -> &'static str {
    NOW.with(|n| n.borrow().scenes.get(k).copied().unwrap_or(k))
}
