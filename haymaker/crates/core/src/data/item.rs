//! Things: weapons, food, furniture and missiles.

use super::*;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct ItemDef {
    pub name: String,
    /// weapon, food, cash, shot, prop
    pub kind: String,
    /// Which built-in sculpt to use.
    pub model: String,
    pub palette: BTreeMap<String, String>,
    pub dmg: f32,
    pub reach: f32,
    /// How far it sticks out behind the hand: what the joint `butt` strikes with.
    pub butt: f32,
    pub uses: u32,
    /// swing or stab
    pub style: String,
    pub heal: f32,
    pub score: u32,
    pub meter: f32,
    pub react: React,
    pub sfx: String,
    pub fx: String,
    /// Props: hits to break. Shots: 0 breaks on touch.
    pub hp: f32,
    pub gravity: f32,
    /// Leaves burning ground behind for this many ticks.
    pub burns: u32,
    pub blast: f32,
    pub spin: f32,
    /// Thrown, it runs along the floor instead of breaking on it, for so many
    /// ticks, and belts carry it. Then it goes off. A blow sends it back.
    pub fuse: u32,
    /// Flies on a line and drags whoever it hits back to the thrower.
    pub reels: bool,
    /// How long that line is, how fast it comes home, how fast it drags
    /// whoever is on it, how far in front of the thrower they end up, and the
    /// heaviest it will drag at all.
    pub line: f32,
    pub home: f32,
    pub haul: f32,
    pub near: f32,
    pub pulls: f32,
    /// The line of something that `reels`, carried on the back by whoever
    /// wields it: sculpts from a full coil to the last turn of it. They go
    /// through these as it runs out, and back as it comes home.
    pub coil: Vec<String>,
    /// Where on the back it hangs: behind the breastbone, and above it (metres).
    pub hang: [f32; 2],
    pub solid: bool,
    /// Big things: half their width and half their depth. Nobody walks through
    /// them, and `hp` counts damage, not blows.
    pub half: [f32; 2],
    /// Sculpts it goes through as it comes apart. The last one stays behind.
    pub wears: Vec<String>,
    /// Light carried: colour and radius.
    pub light: Option<(String, f32)>,
    /// Something that swings from it on a chain.
    pub hangs: Option<Hung>,
    /// Where it burns while somebody has it: stretches of it, each from x, y to
    /// x, y (metres from the hand, along it and across it).
    pub alight: Vec<[f32; 4]>,
}
/// What hangs from a thing somebody carries, and where.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct Hung {
    /// The item that hangs there, and the one it turns into while the lights
    /// are out.
    pub item: String,
    pub shut: String,
    /// The end of the chain, from the grip: along the thing and across it, metres.
    pub at: [f32; 2],
    /// How long the chain is, and how far below it the middle of the weight.
    pub chain: f32,
    pub low: f32,
}
impl Default for Hung {
    fn default() -> Self {
        Hung { item: String::new(), shut: String::new(), at: [1.0, 0.0], chain: 0.3, low: 0.3 }
    }
}
impl Default for ItemDef {
    fn default() -> Self {
        ItemDef {
            name: String::new(),
            kind: "weapon".into(),
            model: "pipe".into(),
            palette: BTreeMap::new(),
            dmg: 10.0,
            reach: 26.0,
            butt: 0.0,
            uses: 10,
            style: "swing".into(),
            heal: 0.0,
            score: 0,
            meter: 0.0,
            react: React::High,
            sfx: "hit_metal".into(),
            fx: "spark".into(),
            hp: 1.0,
            gravity: 1.0,
            burns: 0,
            blast: 0.0,
            spin: 0.0,
            fuse: 0,
            reels: false,
            line: 250.0,
            home: 13.0,
            haul: 5.2,
            near: 36.0,
            pulls: 9.0,
            coil: vec![],
            hang: [0.185, 0.10],
            solid: false,
            half: [0.0; 2],
            wears: vec![],
            light: None,
            hangs: None,
            alight: vec![],
        }
    }
}
impl ItemDef {
    /// How far gone a thing with this much left is: which of `wears`.
    pub fn worn(&self, hp: f32) -> usize {
        let n = self.wears.len();
        if n < 2 || hp <= 0.0 {
            return n.saturating_sub(1);
        }
        (((1.0 - (hp / self.hp).min(1.0)) * n as f32) as usize).min(n - 1)
    }
    /// The same for something that takes the blows meant for its owner: `left`
    /// goes from 1 to 0, and every sculpt has an equal share of the way.
    pub fn battered(&self, left: f32) -> &str {
        let n = self.wears.len();
        self.wears.get((((1.0 - left).clamp(0.0, 1.0) * n as f32) as usize).min(n.saturating_sub(1))).unwrap_or(&self.model)
    }
    /// The sculpt to show.
    pub fn shape(&self, hp: f32) -> &str {
        self.wears.get(self.worn(hp)).unwrap_or(&self.model)
    }
}
