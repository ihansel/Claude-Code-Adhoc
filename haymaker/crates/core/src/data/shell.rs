//! What a game says about the screens it is played on: its words, which songs
//! and pictures they use, what is on the title's list, what a long combo is
//! called, and what its own blows and cues look like. All of it is in
//! `shell.jsonc`, and all of it may be left out: the engine has a word of its
//! own for everything, and that word is the name the file knows it by.

use super::*;

/// Everything that can be on the title's list.
pub const ROWS: [&str; 9] = ["CONTINUE", "READ YOUR COMIC", "1 PLAYER", "WITH A PARTNER", "2 PLAYERS", "THE LONG NIGHT", "TRAINING", "OPTIONS", "CREDITS"];
/// The songs and the pictures the screens ask for by name.
pub const SONGS: [&str; 6] = ["title", "select", "story", "over", "clear", "dawn"];
pub const SCENES: [&str; 4] = ["title", "select", "ferry", "dawn"];
/// The looks of a blow the engine has itself.
pub const LOOKS: [&str; 18] = ["bang", "super", "slash", "ice", "zap", "sing", "steam", "wet", "fire", "grab", "wall", "slam", "parry", "block", "dent", "armor", "wood", "spark"];

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Shell {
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
    pub fx: BTreeMap<String, Effect>,
}
impl Default for Shell {
    fn default() -> Self {
        Shell {
            words: BTreeMap::new(),
            songs: BTreeMap::new(),
            scenes: BTreeMap::new(),
            title: ROWS.map(String::from).to_vec(),
            combos: [(8, "NICE"), (15, "SAVAGE"), (30, "UNREAL")].map(|(n, s)| (n, s.into())).to_vec(),
            fx: BTreeMap::new(),
        }
    }
}

/// How something looks and sounds as it happens.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Effect {
    /// Begins as this one of the engine's own: `bang super slash ice zap sing
    /// steam wet fire grab wall slam parry block dent armor wood spark`.
    /// Nothing: only what is written here.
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
    /// One of `crack burst rays ring floor streaks light page embers dust splash`.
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
