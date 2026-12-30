//! Moves: hits, cues, throws, shots, and which button does what.

use super::*;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct Stats {
    pub hp: f32,
    pub walk: f32,
    pub depth: f32,
    pub run: f32,
    pub jump: f32,
    pub power: f32,
    pub weight: f32,
    /// Hits this fighter shrugs off before flinching. Refills when it breaks.
    pub poise: f32,
    /// What the shield in hand takes from the front before it is torn away;
    /// 0 for nobody with a shield.
    pub guard: f32,
    /// Can be clinched.
    pub grab: bool,
    /// Can clinch by walking in.
    pub score: u32,
}
impl Default for Stats {
    fn default() -> Self {
        Stats { hp: 100.0, walk: 1.7, depth: 1.15, run: 3.7, jump: 6.6, power: 1.0, weight: 1.0, poise: 0.0, guard: 0.0, grab: true, score: 100 }
    }
}

#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum React {
    #[default]
    High,
    Low,
    /// Off the feet and spinning.
    Launch,
    /// Driven into the ground.
    Slam,
    /// Dizzy on the spot, wide open.
    Stun,
}

#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Joint {
    #[default]
    HandR,
    HandL,
    FootR,
    FootL,
    KneeR,
    ElbowR,
    Head,
    Chest,
    /// All round the body.
    Around,
    /// The business end of what is in the hand, and the other end of it.
    Item,
    Butt,
}

/// What a blow can look like as it lands. `block`, `grab`, `parry`, `steam`,
/// `wall` and `armor` the engine uses itself.
pub const FX: [&str; 18] = ["spark", "bang", "super", "slash", "ice", "zap", "sing", "steam", "wet", "fire", "grab", "wall", "slam", "parry", "block", "dent", "armor", "wood"];

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct Hit {
    pub at: u32,
    pub to: u32,
    pub joint: Joint,
    pub r: f32,
    pub dmg: f32,
    pub stun: u32,
    pub push: f32,
    pub lift: f32,
    pub stop: u32,
    pub react: React,
    /// Depth reach; 0 uses the global default.
    pub z: f32,
    pub fx: Name,
    pub sfx: Name,
    pub shake: f32,
    /// Reaches bodies on the ground.
    pub otg: bool,
    /// Cannot be parried.
    pub heavy: bool,
    /// Sends the body flying fast enough to bowl others over.
    pub bowl: bool,
    /// Leaves alone whoever is off their feet already.
    pub spares: bool,
}
impl Hit {
    /// A plain jab: whatever a hit in the data does not say.
    pub const PLAIN: Hit = Hit {
        at: 0,
        to: 0,
        joint: Joint::HandR,
        r: 14.0,
        dmg: 6.0,
        stun: 18,
        push: 1.8,
        lift: 0.0,
        stop: 6,
        react: React::High,
        z: 0.0,
        fx: Name::word("spark"),
        sfx: Name::word("hit_light"),
        shake: 0.0,
        otg: false,
        heavy: false,
        bowl: false,
        spares: false,
    };
}
impl Default for Hit {
    fn default() -> Self {
        Hit::PLAIN
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct Glide {
    pub at: u32,
    pub to: u32,
    pub vx: f32,
    pub vy: f32,
    /// Homes in depth towards the target.
    pub home: f32,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct Cue {
    pub at: u32,
    pub sfx: Name,
    pub fx: Name,
    /// A word drawn across the picture, and how loud it is (1 is a shout).
    pub say: String,
    pub loud: f32,
    /// Turns the fighter round.
    pub turn: bool,
    /// Ticks for which everybody else holds still.
    pub hold: u32,
    /// Raises a cue, as a fight does at its start: `belts:turn`, `page:brine`,
    /// `dark`, `ship:call`.
    pub raise: String,
    /// From now on they fight with this item instead of what they `wield`.
    pub wield: Name,
    /// Oil goes up in front of them: how far off, how wide, for how many ticks.
    pub burn: [f32; 3],
    /// A camera angle, kept until the next one or the end of the move:
    /// closeness (1 is the street), tilt in degrees, metres up.
    pub shot: Option<[f32; 3]>,
}

/// A lamp swung across the street: whoever it catches looking is blinded, their
/// own side as well. It does not catch those with their back to it, those who
/// dodge, or those with somebody or something solid between them and it.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct Beam {
    /// Clip ticks between which it is lit.
    pub at: u32,
    pub to: u32,
    /// Where it falls: clip tick, units in front of them (below 0, behind).
    pub path: Vec<[f32; 2]>,
    /// Half as wide as the light on the ground, 200 units off.
    pub wide: f32,
    /// Ticks for which a hero sees nothing. The gang are not used to it and
    /// take twice as long.
    pub stun: u32,
}

/// Where a thrown body is, relative to the thrower: tick, x, y, spin angle.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct Throw {
    pub track: Vec<[f32; 4]>,
    pub release: u32,
    pub dmg: f32,
    pub vx: f32,
    pub vy: f32,
    /// Radius of the shock where the body lands, 0 for none.
    pub quake: f32,
    /// What the right and the left hand have hold of until the release: nape,
    /// neck, chest, back, belt, waist, thigh, ankle_r, ankle_l, wrist_r,
    /// wrist_l. Anything else leaves that hand to the clip.
    pub grip: [String; 2],
    /// Held on a rope instead of by hand: it is drawn from the fist to what
    /// `grip` names, and round and round a whole bundle.
    pub rope: bool,
    /// Whoever they swing into goes down as well.
    pub sweep: bool,
    /// At this tick, everybody within this many units is taken along: a net.
    pub net: [f32; 2],
    /// Between these ticks what they wield stands in the floor beside them.
    pub plant: [f32; 2],
    /// On the way to the release both of them go deeper into the street, or
    /// nearer, to the nearest belt: that is where the body is put down.
    pub onto_belt: bool,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct Shot {
    pub at: u32,
    /// Key into items; `held` for what is in the hand, `floor` for whatever
    /// weapon lies at their feet.
    pub item: Name,
    pub vx: f32,
    pub vy: f32,
    pub y: f32,
    pub count: u32,
    /// Aim at where the target stands instead of flying flat.
    pub lob: bool,
    /// For a thing that `reels`: the move in which the thrower comes flying
    /// down the line at somebody too heavy to be hauled up it.
    pub pull: String,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct Move {
    /// What the move list and the super card call it.
    pub name: String,
    pub clip: String,
    /// Playback rate of the clip.
    #[serde(default = "one")]
    pub speed: f32,
    pub hits: Vec<Hit>,
    pub glide: Vec<Glide>,
    pub cues: Vec<Cue>,
    /// Joint that leaves a swoosh.
    pub trail: Option<Joint>,
    pub armor: Option<[u32; 2]>,
    pub invuln: Option<[u32; 2]>,
    /// Earliest tick at which another action may interrupt, after connecting.
    pub cancel: u32,
    pub cost_hp: f32,
    pub cost_meter: f32,
    /// For supers: what becomes of everybody who stands near while it runs.
    pub ring: Option<Ring>,
    pub throw: Option<Throw>,
    pub shot: Option<Shot>,
    /// Shows a warning glint: this one hurts.
    pub tell: bool,
    /// Ticks spent holding the first pose before the clip plays.
    pub windup: u32,
    /// Follow-up that plays on its own when this one connects.
    pub then: Option<String>,
    /// Uses gravity while playing, ends on landing.
    pub air: bool,
    /// The page is black and white for as long as it lasts.
    pub ink: bool,
    /// What is heard as it begins, before any warning: a blade drawn.
    pub sfx: Name,
    /// Key into items: something in the right hand for this move alone, drawn
    /// from wherever they keep it. A `shot` in the same move takes it out of it.
    pub with: Name,
    /// Clip tick at which the feet are back on the ground. A leap waits just
    /// short of it and goes on from there the moment it lands. 0 for none.
    pub land: u32,
    /// Light, thrown in people's faces.
    pub beam: Option<Beam>,
    /// Ticks they stand there open and out of breath if it hits nobody at all.
    pub spent: u32,
}

/// Which move answers which input.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct Binds {
    pub chain: Vec<String>,
    /// Chain finisher with up/down held.
    pub finish_lift: String,
    /// Chain finisher with forward held.
    pub finish_push: String,
    pub charge: String,
    pub back: String,
    pub dash: String,
    pub air: String,
    pub air_down: String,
    pub air_neutral: String,
    pub special: String,
    pub special_dir: String,
    pub special_air: String,
    pub superm: String,
    pub pummel: String,
    pub throw_fwd: String,
    pub throw_back: String,
    pub swing: String,
    pub stab: String,
    pub toss: String,
    /// For somebody whose hands are full with what they wield: a weapon on the
    /// floor is not picked up but goes straight into this.
    pub flick: String,
    /// How far off their feet somebody held is lifted, in units: strong arms.
    pub hoist: f32,
}

impl Binds {
    /// Every one of them that names a single move.
    pub const NAMES: [&'static str; 19] = ["finish_lift", "finish_push", "charge", "back", "dash", "air", "air_down", "air_neutral", "special", "special_dir", "special_air", "superm", "pummel", "throw_fwd", "throw_back", "swing", "stab", "toss", "flick"];
    /// The move behind a bind.
    pub fn named(&self, n: &str) -> Option<&String> {
        Some(match n {
            "chain" => self.chain.last()?,
            "finish_lift" => &self.finish_lift,
            "finish_push" => &self.finish_push,
            "charge" => &self.charge,
            "back" => &self.back,
            "dash" => &self.dash,
            "air" => &self.air,
            "air_down" => &self.air_down,
            "air_neutral" => &self.air_neutral,
            "special" => &self.special,
            "special_dir" => &self.special_dir,
            "special_air" => &self.special_air,
            "superm" => &self.superm,
            "pummel" => &self.pummel,
            "throw_fwd" => &self.throw_fwd,
            "throw_back" => &self.throw_back,
            "swing" => &self.swing,
            "stab" => &self.stab,
            "toss" => &self.toss,
            "flick" => &self.flick,
            _ => return None,
        })
    }
}
