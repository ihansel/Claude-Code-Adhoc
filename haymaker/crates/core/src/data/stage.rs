//! A stage: what stands in it, who comes, and what the place itself does.

use super::*;

/// One arrival.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct Spawn {
    pub who: String,
    pub tint: String,
    /// left, right, drop, door, sea, wait, tin (dropped on a belt in one)
    pub from: String,
    /// Offset from the arena's left edge, for drop, door, sea and wait.
    pub x: f32,
    pub z: f32,
    pub delay: u32,
    pub item: String,
    pub hp: f32,
    /// Which of the gang, from 0; below zero, whoever's turn it is.
    pub kin: i32,
}
impl Default for Spawn {
    fn default() -> Self {
        Spawn { who: String::new(), tint: String::new(), from: "right".into(), x: 320.0, z: -1.0, delay: 0, item: String::new(), hp: 1.0, kin: -1 }
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct Encounter {
    /// Camera position at which the fight starts.
    pub x: f32,
    /// Arena width; 0 is one screen.
    pub width: f32,
    pub waves: Vec<Vec<Spawn>>,
    /// The next wave comes when this many are left.
    pub overlap: u32,
    /// Dialogue scene played first / after.
    pub before: String,
    pub after: String,
    pub boss: bool,
    /// Script flags raised on start and end: thunder, lamp, music:<song>, wave
    pub start: Vec<String>,
    pub end: Vec<String>,
    /// Ticks of quiet before it starts, once the last fight is over.
    pub wait: u32,
    /// The floor is whole here, whatever the stage's `brink` says.
    pub whole: bool,
    /// The first two to come in are tied together, and are the bosses here.
    pub tie: Option<Tie>,
    /// For somebody taller than the page: the closest the camera comes (1 is
    /// the street, less is further off) and how many metres higher it looks.
    pub lens: Option<[f32; 2]>,
}

/// Two on one line. Each can be anybody at all.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct Tie {
    /// What the two of them are called together, on the card and over the bar.
    pub name: String,
    pub title: String,
    /// How far they can get from each other.
    pub len: f32,
    pub color: String,
    /// What the line does to whoever it catches.
    pub dmg: f32,
    /// Ticks between one run down the street with it and the next; 0 for never.
    pub every: u32,
    pub speed: f32,
    /// What one shouts to the other before that.
    pub call: String,
    /// Share of their health the last one loses every second.
    pub bleed: f32,
    /// What is written over the last one, and what they say.
    pub alone: String,
    pub last: String,
}
impl Default for Tie {
    fn default() -> Self {
        Tie { name: String::new(), title: String::new(), len: 170.0, color: "#ff5a2a".into(), dmg: 14.0, every: 520, speed: 5.2, call: "NOW!".into(), bleed: 0.02, alone: "ONE BREATH LEFT".into(), last: "...".into() }
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct PropAt {
    pub item: String,
    pub x: f32,
    pub z: f32,
    pub holds: String,
}

/// The key for something, painted on the road as tall as the street is deep.
/// It jumps up and flies apart as soon as somebody does it.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct Lesson {
    /// `hit`, `jump`, `special`, `dodge`, `super`, `grab` or `run`.
    pub deed: String,
    pub say: String,
    pub x: f32,
    pub z: f32,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct Hazard {
    /// `shock`: a live patch of floor. `steam`: a vent, up to head height.
    /// `wave`: over the sea wall and across the street. `wire`: dragged along
    /// the train at ankle height while the fight is between `x` and `x + w`.
    /// `glare`: the great lamp at `x`, going round once in two times `every`;
    /// it hurts nobody, but the gang cannot see for `on` ticks after.
    /// `belt`: a floor that carries everything on it along, at `speed`.
    /// `press`: comes down on whoever is under it, and `makes` something of
    /// the gang.
    pub kind: String,
    pub x: f32,
    pub z: f32,
    pub w: f32,
    pub d: f32,
    pub every: u32,
    pub on: u32,
    pub dmg: f32,
    /// A press on a rail: how far along it hangs once the belt has been turned
    /// round, from `x`. It goes to whichever end the belt feeds.
    pub rail: f32,
    /// A press that does not wait for its time when one of the gang lies under
    /// it.
    pub keen: bool,
    /// Sleeps until this flag has been raised.
    pub when: String,
    /// A belt's speed, in units a tick, and which way it runs: less than 0 is to
    /// the left. A press sends out what it makes on that side.
    pub speed: f32,
    /// The item a press makes of somebody.
    pub makes: String,
}
impl Hazard {
    pub const KINDS: [&'static str; 7] = ["shock", "steam", "wave", "wire", "glare", "belt", "press"];
    /// Ticks of warning before it bites.
    pub fn warning(&self) -> u32 {
        match self.kind.as_str() {
            "wave" => 66,
            "wire" => 34,
            _ => 44,
        }
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct Lamp {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub color: String,
    pub r: f32,
    pub power: f32,
    /// steady, buzz, flame, pulse
    pub mode: String,
    pub cone: bool,
}

pub use haymaker_forge::sets::Piece;

/// What the light behind a fight falls through.
pub const LIGHTS: [&str; 7] = ["lamp", "blinds", "door", "arch", "headlamps", "beam", "spot"];

pub(crate) fn full() -> f32 {
    1.0
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct Mood {
    pub key: String,
    pub ambient: String,
    pub rim: String,
    /// Direction the key light comes from: x, y, z.
    pub key_dir: [f32; 3],
    pub rim_dir: [f32; 3],
    pub haze: String,
    pub haze_amount: f32,
    pub sky: Vec<String>,
    /// The five colours the scenery is printed in: ink, cool wash, warm wash,
    /// paper, spot. Left out, they are mixed from the light.
    pub page: Vec<String>,
    /// Other sets of five, by name, for the cue `page:<name>`.
    pub pages: BTreeMap<String, Vec<String>>,
    pub rain: f32,
    pub wind: f32,
    pub wet: f32,
    pub storm: bool,
    pub saturation: f32,
    pub contrast: f32,
    /// Background scroll in pixels per tick, for stages that move.
    pub drift: f32,
    /// The slab of light a fight stands against: 0 none, 1 as strong as it goes.
    #[serde(default = "full")]
    pub slab: f32,
    /// The shape of it, one of [`LIGHTS`]; left out, a street lamp.
    pub light: String,
}

/// A round against the clock: take the big thing apart before time is up.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct Bonus {
    pub seconds: f32,
    /// Points for finishing, and for every second left over.
    pub score: u32,
    pub spare: u32,
    /// What is called out at the start.
    pub call: String,
    /// Dialogue scenes for when it was done, and when it was not.
    pub win: String,
    pub lose: String,
}
impl Default for Bonus {
    fn default() -> Self {
        Bonus { seconds: 30.0, score: 10000, spare: 500, call: "SMASH IT!".into(), win: String::new(), lose: String::new() }
    }
}

/// The brakes of a train. The cue `brake` pulls the cord; `tell` ticks later the
/// wheels lock, and whoever is standing is thrown along the deck, gang and
/// heroes alike. Whoever is in the air is not.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct Brake {
    /// Ticks of fighting from one time to the next; 0, only when somebody pulls it.
    pub every: u32,
    pub tell: u32,
    /// Ticks it stands still.
    pub halt: u32,
    pub dmg: f32,
    /// How hard they are thrown; below 0, to the left.
    pub push: f32,
    /// What is shouted the first times, and once two or more have gone down
    /// under a hero who jumped.
    pub call: String,
    pub thrown: String,
}
impl Default for Brake {
    fn default() -> Self {
        Brake { every: 0, tell: 66, halt: 54, dmg: 6.0, push: 5.0, call: "BRAKES! JUMP!".into(), thrown: "ALL CHANGE!".into() }
    }
}

/// A gate with the sea behind it. The cue `sluice` opens it; `tell` ticks later
/// the front comes down the street, and for `run` ticks everything that lies on
/// the ground goes along with it.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct Sluice {
    /// Ticks of fighting from one time to the next; 0, only on the cue.
    pub every: u32,
    /// By the clock against a boss too.
    pub bosses: bool,
    pub tell: u32,
    pub run: u32,
    /// How hard it pulls, in units a tick; below 0, to the left.
    pub pull: f32,
    /// How deep it is, in metres.
    pub deep: f32,
    /// How many of them it brings, and what they are.
    pub kegs: u32,
    pub keg: String,
    /// What is shouted the first times, and at two or more bowled over by one.
    pub call: String,
    pub bowled: String,
}
impl Default for Sluice {
    fn default() -> Self {
        Sluice { every: 0, bosses: false, tell: 80, run: 330, pull: 1.15, deep: 0.30, kegs: 5, keg: "keg".into(), call: "THE SLUICE! JUMP!".into(), bowled: "SKITTLES!".into() }
    }
}
impl Sluice {
    pub fn way(&self) -> f32 {
        if self.pull < 0.0 { -1.0 } else { 1.0 }
    }
}

/// A deck on ropes. It leans to the side with more weight on it, and whatever
/// lies there slides. The cue `snap` has a rope part; `tell` ticks later it is
/// gone, and that side stays down.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct Sling {
    /// How far over it goes at the most, in degrees.
    pub most: f32,
    /// How much one person of ordinary weight at the very edge is worth, of 1.
    pub weigh: f32,
    /// How fast somebody lying down slides when it is all the way over, in
    /// units a tick.
    pub slide: f32,
    /// Which fight the rope goes in, counted from 0, and after which wave.
    pub snap: Option<[usize; 2]>,
    pub tell: u32,
    /// What it does to whoever is standing.
    pub dmg: f32,
    /// What is shouted when it begins to go, and what it sounds like.
    pub call: String,
    pub gone: String,
}
impl Default for Sling {
    fn default() -> Self {
        Sling { most: 7.0, weigh: 0.36, slide: 2.6, snap: None, tell: 90, dmg: 6.0, call: "THE ROPE!".into(), gone: "TWANNNG!".into() }
    }
}

/// A load that swings over the street from a crane, and the winch at the wall
/// that has the other end of the rope.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct Hoist {
    /// The place it hangs over, how far to either side it swings, and in how
    /// many ticks there and back.
    pub x: f32,
    pub z: f32,
    pub swing: f32,
    pub beat: u32,
    /// How high the bottom of it is.
    pub high: f32,
    /// Half as wide as what it comes down on, and what that costs. A hero pays
    /// less than half.
    pub r: f32,
    pub dmg: f32,
    /// Where the winch is, and which prop.
    pub winch: [f32; 2],
    pub item: String,
    /// What hangs there, what that is once it has come down, and what lies about
    /// by itself.
    pub load: String,
    pub heap: String,
    pub bits: String,
    /// For how many ticks people slip on it.
    pub slick: u32,
    /// After how many ticks there is another one; 0, never.
    pub again: u32,
    /// Shouted when two or more were under it.
    pub call: String,
    /// What the winch says for itself, the first times it is worth hitting.
    pub hint: String,
}
impl Default for Hoist {
    fn default() -> Self {
        Hoist { x: 0.0, z: 60.0, swing: 70.0, beat: 220, high: 196.0, r: 62.0, dmg: 34.0, winch: [0.0, 6.0], item: "winch".into(), load: "net".into(), heap: "heap".into(), bits: "fish".into(), slick: 420, again: 0, call: "CATCH OF THE DAY!".into(), hint: "HIT THE WINCH!".into() }
    }
}

/// An audience. While the lights are out its follow-spot goes after the heroes,
/// and whoever stands in it for long enough has bottles thrown at them,
/// whichever side they are on.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct House {
    /// Ticks of somebody in the light before they throw.
    pub patience: u32,
    /// How wide the spot is, and how quick whoever works it.
    pub wide: f32,
    pub quick: f32,
    /// How many they throw, what, and what one costs.
    pub throws: u32,
    pub item: String,
    pub dmg: f32,
    /// How long one of the gang is dizzy after it.
    pub daze: u32,
    /// What they shout, and what is said when it was the star they hit.
    pub call: String,
    pub thrown: String,
}
impl Default for House {
    fn default() -> Self {
        House { patience: 130, wide: 240.0, quick: 1.0, throws: 4, item: "bottle".into(), dmg: 7.0, daze: 50, call: "BOOO!".into(), thrown: "TOUGH CROWD!".into() }
    }
}

/// Rocks, and a street behind them. The cue `ship:call` brings a ship in at the
/// berth nearest the hero, `ship:self` at the one nearest whoever called, and
/// `ship:2` at that one; never where the last one came in, unless told.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct Reef {
    /// Where along the stage they come through the wall. The flag `breach:0`
    /// goes up for the first of these when it has been used.
    pub berths: Vec<f32>,
    /// How wide a ship is, on the ground.
    pub w: f32,
    /// Ticks between the horn and the hull, and how long it lies there.
    pub tell: u32,
    pub stay: u32,
    pub dmg: f32,
    /// The share of a boss's health it takes, if that is more.
    pub boss: f32,
    /// What is painted on them, in turn.
    pub names: Vec<String>,
    /// The sculpt of the bow.
    pub hull: String,
}
impl Default for Reef {
    fn default() -> Self {
        Reef { berths: vec![], w: 124.0, tell: 96, stay: 62, dmg: 24.0, boss: 0.18, names: vec!["HOPE".into()], hull: "bow".into() }
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct Stage {
    pub name: String,
    pub place: String,
    pub clock: String,
    /// How a picture is framed: zoom, then how far right and up in metres.
    pub lens: [f32; 3],
    /// Printed in ink and paper alone, but for the hottest colours.
    pub stark: bool,
    pub length: f32,
    /// Walkable depth.
    pub depth: f32,
    pub music: String,
    pub boss_music: String,
    pub mood: Mood,
    pub floor: Piece,
    pub sky: Piece,
    pub far: Vec<Piece>,
    pub mid: Vec<Piece>,
    pub wall: Vec<Piece>,
    pub front: Vec<Piece>,
    pub lamps: Vec<Lamp>,
    pub props: Vec<PropAt>,
    pub hazards: Vec<Hazard>,
    pub encounters: Vec<Encounter>,
    /// Painted on the road for whoever has never played this before.
    pub lessons: Vec<Lesson>,
    /// Where the floor ends, left and right. Whoever is knocked past it is
    /// gone. Both 0: it doesn't.
    pub brink: [f32; 2],
    /// A shaft that goes by while the flag `rise` is up: metres a second, and
    /// how tall each piece of it is.
    pub lift: [f32; 2],
    /// Where ships come ashore when somebody calls them.
    pub reef: Option<Reef>,
    /// It is a train, and has brakes.
    pub brake: Option<Brake>,
    /// It lies lower than the sea, behind a gate.
    pub sluice: Option<Sluice>,
    /// It is a deck that hangs on ropes, and goes down where people stand.
    pub sling: Option<Sling>,
    /// Loads over people's heads.
    pub hoists: Vec<Hoist>,
    /// Somebody is watching, and not for free.
    pub house: Option<House>,
    /// No fight, only something to break and a clock.
    pub bonus: Option<Bonus>,
    /// Once it is won it is over: nobody takes a bow.
    pub brief: bool,
    /// For story pictures: who stands where.
    pub cast: Vec<Cast>,
    /// Lighthouse beam: x, y, sweep speed, strength.
    pub beam: [f32; 4],
    /// A great lamp that cuts its light out of the page: place along the scene,
    /// height, seconds a turn, and how wide its beam is in degrees.
    pub beacon: [f32; 4],
    /// Camera drift for pictures: from, to, ticks.
    pub pan: [f32; 3],
}
