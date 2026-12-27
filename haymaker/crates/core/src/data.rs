//! The game as data. Everything a designer touches is declared here and lives
//! in `data/*.jsonc`; the simulation never hard-codes a character or a stage.

use haymaker_forge::clip::{parse_jsonc, Library};
use haymaker_forge::look::{Kin, Look};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;

include!(concat!(env!("OUT_DIR"), "/files.rs"));

fn one() -> f32 {
    1.0
}

/// Global feel. The first place to look when the game should hit harder.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct Tuning {
    /// How fast everybody gets about.
    pub pace: f32,
    /// How fast heroes swing, and how fast the gang does.
    pub tempo: f32,
    pub enemy_tempo: f32,
    /// How fast time runs for anything off the ground. Arcs keep their shape.
    pub air_speed: f32,
    pub gravity: f32,
    /// Multiplies every hit's freeze.
    pub hitstop: f32,
    pub shake: f32,
    pub knockback: f32,
    pub hero_damage: f32,
    pub enemy_damage: f32,
    pub enemy_hp: f32,
    /// Ticks an early button press is remembered.
    pub buffer: u32,
    /// Ticks after a combo hit in which the next press continues the chain.
    pub chain_window: u32,
    pub combo_timeout: u32,
    /// How much heavier a body gets with every juggle hit.
    pub juggle_weight: f32,
    pub wall_bounce: f32,
    pub parry_window: u32,
    pub dodge_invuln: u32,
    /// Enemies allowed to attack one hero at once.
    pub attackers: u32,
    /// 0 patient .. 1 relentless.
    pub aggression: f32,
    /// Share of dealt damage that wins back spent (green) health.
    pub regain: f32,
    pub depth_range: f32,
    /// How far those who wait their turn pace up and down while they do. 0 has them stand.
    pub prowl: f32,
    /// Ticks without a blow from any of them after which one more may go, and goes. 0: no hurry.
    pub press: u32,
    /// Least number of ticks between two blows from a gang.
    pub beat: u32,
    /// How many more than an encounter's `overlap` may still be standing when its
    /// next wave comes; not where it says 0.
    pub crowding: u32,
    /// How far short of its place a fight begins: the first ones come and meet
    /// whoever is on the way. No more than `give`, and never for a boss.
    pub meet: f32,
    /// Ticks of walking down a street with nobody in it before a hero runs by
    /// themselves; 0 never.
    pub jog: u32,
    /// How long a hero lies on the floor, in ticks, and how much faster than
    /// drawn they get up.
    pub floored: u32,
    pub rise: f32,
    /// How far somebody whose turn it is may storm in under the warning of a blow. 0: they walk.
    pub rush: f32,
    /// From how far off whoever is not called yet stands easy, hands down. 0: nobody does.
    pub ease: f32,
    /// The room two fighters leave between them until somebody swings.
    pub room: f32,
    /// How far off a struck body is kept.
    pub arm: f32,
    /// How large people are drawn, 1 being as they were sculpted. Smaller, the
    /// same distances leave more street between them.
    pub stature: f32,
    /// How much further than its `push` a blow sends an enemy who stays on their feet.
    pub shove: f32,
    /// How hard bystanders spring back from somebody sent flying next to them.
    pub recoil: f32,
    /// How far a fight may spill past its place, on either side.
    pub give: f32,
    pub slowmo_ko: u32,
    /// The share of their speed a runner keeps with every tick of braking.
    pub skid: f32,
    /// How far limbs go their own way when a body is sent flying: 0 keeps to
    /// the drawn pose, 1 is a rag doll with opinions.
    pub limp: f32,
    /// How far those who wait their turn stand in the dark, 0 to 1.
    pub lurk: f32,
    /// How far they are drawn in ink and the shadow colour of the page alone.
    pub frieze: f32,
    /// How long inset panels stay on the page, against the usual. 0: none.
    pub insets: f32,
    /// How loud people grunt and shout, against the usual. 0: not at all.
    pub voices: f32,
    pub duet: Duet,
    pub spite: Spite,
}

/// Blows on somebody who is beaten and has not come down yet.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct Spite {
    /// The one that ends it. 0: nobody counts.
    pub blows: u32,
    /// Points for the first, twice that for the second, and so on.
    pub pay: u32,
    /// Points and super meter for the last.
    pub last: u32,
    pub meter: f32,
    pub push: f32,
    /// Key into items: what falls out of them.
    pub drop: String,
    pub call: String,
}
impl Default for Spite {
    fn default() -> Self {
        Spite { blows: 4, pay: 100, last: 1000, meter: 15.0, push: 11.0, drop: "purse".into(), call: "OVERKILL!".into() }
    }
}

/// Two heroes striking the same body at almost the same time.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct Duet {
    /// How many ticks may lie between the two blows. 0: there is no such thing.
    pub window: u32,
    /// The least time from one of these to the next, in ticks.
    pub every: u32,
    /// What it does, against what the second blow would have done.
    pub dmg: f32,
    pub push: f32,
    pub lift: f32,
    /// Super meter it is worth to each of them.
    pub meter: f32,
    pub call: String,
    /// The same, when they stood on either side of him.
    pub vice: String,
}
impl Default for Duet {
    fn default() -> Self {
        Duet { window: 14, every: 150, dmg: 1.7, push: 6.4, lift: 4.6, meter: 8.0, call: "TOGETHER!".into(), vice: "SANDWICH!".into() }
    }
}
impl Default for Tuning {
    fn default() -> Self {
        Tuning {
            duet: Duet::default(),
            spite: Spite::default(),
            pace: 1.0,
            tempo: 1.0,
            enemy_tempo: 1.0,
            air_speed: 1.0,
            gravity: 0.34,
            hitstop: 1.0,
            shake: 1.0,
            knockback: 1.0,
            hero_damage: 1.0,
            enemy_damage: 1.0,
            enemy_hp: 1.0,
            buffer: 12,
            chain_window: 26,
            combo_timeout: 130,
            juggle_weight: 0.11,
            wall_bounce: 0.62,
            parry_window: 11,
            dodge_invuln: 18,
            attackers: 2,
            aggression: 0.5,
            regain: 0.45,
            depth_range: 15.0,
            prowl: 15.0,
            press: 45,
            beat: 26,
            rush: 0.0,
            ease: 128.0,
            room: 68.0,
            arm: 62.0,
            stature: 0.9,
            crowding: 1,
            meet: 210.0,
            jog: 16,
            floored: 10,
            rise: 1.6,
            shove: 2.2,
            recoil: 14.0,
            give: 230.0,
            slowmo_ko: 40,
            skid: 0.84,
            limp: 1.0,
            lurk: 1.0,
            frieze: 0.0,
            insets: 1.0,
            voices: 1.0,
        }
    }
}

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

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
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
    pub fx: String,
    pub sfx: String,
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
impl Default for Hit {
    fn default() -> Self {
        Hit {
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
            fx: "spark".into(),
            sfx: "hit_light".into(),
            shake: 0.0,
            otg: false,
            heavy: false,
            bowl: false,
            spares: false,
        }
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
    pub sfx: String,
    pub fx: String,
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
    pub wield: String,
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
    pub item: String,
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
    pub sfx: String,
    /// Key into items: something in the right hand for this move alone, drawn
    /// from wherever they keep it. A `shot` in the same move takes it out of it.
    pub with: String,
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

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct Tactic {
    #[serde(rename = "move")]
    pub mv: String,
    pub min: f32,
    pub max: f32,
    pub weight: f32,
    /// Ticks to wait after using it.
    pub cool: u32,
    /// Only below this share of health.
    pub below: f32,
    pub above: f32,
    /// Also done, whatever else is going on, when the belt they stand on has
    /// less than this many units to go to a press. With a `weight` of 0, only
    /// then.
    pub mouth: f32,
    /// Only with a weapon lying at their feet.
    pub loose: bool,
    /// Only while the lights are out, or only while they are not.
    pub dark: Option<bool>,
    /// Never twice running: something else that is a trick has to come between.
    pub trick: bool,
}
impl Default for Tactic {
    fn default() -> Self {
        Tactic { mv: String::new(), min: 0.0, max: 44.0, weight: 1.0, cool: 70, below: 1.01, above: -0.01, mouth: 0.0, loose: false, dark: None, trick: false }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct Brain {
    /// 0 hangs back .. 1 always in your face.
    pub nerve: f32,
    /// Distance kept while waiting for a turn.
    pub ring: f32,
    /// Distance liked when attacking from afar (0 = close in).
    pub far: f32,
    /// Chance to sidestep a swing that is about to land.
    pub evade: f32,
    /// Runs when far away.
    pub runs: bool,
    /// Ignores the attack queue.
    pub boss: bool,
    pub tactics: Vec<Tactic>,
    /// Never fights: grabs loot, keeps away and is gone after this many ticks.
    pub flees: u32,
    /// What falls out of a runaway's sack, one thing for every blow.
    pub sack: Vec<String>,
    /// Lines shouted at health thresholds: [share, text].
    pub barks: Vec<(f32, String)>,
    /// What they say on finding that everybody else in the gang is gone.
    pub last: Vec<String>,
    /// Reinforcements at health thresholds: [share, fighter, count]. Those at 0
    /// come when it is over, to make up the number.
    pub calls: Vec<(f32, String, u32)>,
    /// How whoever is called arrives: as `from` in an arrival. Left out, from
    /// the left and the right in turn.
    pub send: String,
    /// A clip for the rest of the gang once this one is finished: one after
    /// the other they stop fighting, do that, and are out of it. Left out,
    /// they fight on.
    pub release: String,
    /// Cues raised at health thresholds, as an encounter raises them at its
    /// start: [share, cue].
    pub cues: Vec<(f32, String)>,
    /// Moves made once, at health thresholds: [share, move].
    pub once: Vec<(f32, String)>,
    /// Stands on a belt that goes their way with their arms folded (the clip
    /// `ride`) instead of walking, and steps on to one if there is one.
    pub rides: bool,
    /// A boss who waits, when somebody is reeling or in the air from what others
    /// have done to them. Anybody else does so anyway.
    pub fair: bool,
    /// How a boss goes, instead of lying there until they fade.
    pub exit: Option<Exit>,
}
/// The last thing somebody does.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct Exit {
    /// Ticks they lie there first; everything after counts from then.
    pub after: u32,
    pub clip: String,
    /// How long it takes, and when they are no longer to be seen.
    pub ticks: u32,
    pub gone: u32,
    /// When they say the first of their `last` lines.
    pub say: u32,
    /// Cues raised and sounds made on the way: [tick, cue].
    pub cues: Vec<(u32, String)>,
    pub sounds: Vec<(u32, String)>,
    /// The item that is left where they were.
    pub leaves: String,
}
impl Default for Brain {
    fn default() -> Self {
        Brain { nerve: 0.5, ring: 95.0, far: 0.0, evade: 0.0, runs: false, boss: false, tactics: vec![], barks: vec![], last: vec![], calls: vec![], send: String::new(), release: String::new(), cues: vec![], once: vec![], rides: false, fair: false, exit: None, flees: 0, sack: vec![] }
    }
}

/// Places for everybody round a super.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct Ring {
    /// From how far off they are in it.
    pub reach: f32,
    /// How far from the striker the first of them stands, and each next one
    /// from the one before.
    pub first: f32,
    pub step: f32,
    /// How far behind and in front of the striker's own line they take turns.
    pub lane: f32,
    /// Until which tick of the clip.
    pub to: f32,
    /// How much of a blow goes round to those it did not land on, and for how
    /// long they reel.
    pub share: f32,
    pub stun: u32,
}
impl Default for Ring {
    fn default() -> Ring {
        Ring { reach: 210.0, first: 56.0, step: 34.0, lane: 26.0, to: 90.0, share: 0.5, stun: 34 }
    }
}

/// A drawing of somebody in the middle of a blow, and where the lens stands.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct Strike {
    pub clip: String,
    /// Which tick of it.
    pub t: f32,
    /// How far the lens stands round to the front of them, and above, radians.
    pub yaw: f32,
    pub pitch: f32,
    /// How far off, in metres: the nearer, the larger what comes at the reader.
    pub dist: f32,
    /// How much of them is on the strip, in metres from top to bottom.
    pub tall: f32,
    /// How far the face is turned to the reader, degrees.
    pub turn: f32,
    /// What is in the middle: metres ahead of the head, and above it.
    pub at: [f32; 2],
}
impl Default for Strike {
    fn default() -> Strike {
        Strike { clip: String::new(), t: 0.0, yaw: 0.8, pitch: -0.1, dist: 2.0, tall: 1.2, turn: 38.0, at: [0.0, -0.15] }
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct Fighter {
    pub name: String,
    pub title: String,
    /// What the page says beside their name the first time they turn up.
    pub tag: String,
    /// The clip a hero strikes on the cover; left out, how they stand.
    pub cover: String,
    /// How they are drawn on the last page of a fight, one after the other.
    /// Left out: a portrait.
    pub last: Vec<Strike>,
    pub bio: String,
    /// Copies another fighter first, then lays this one over it.
    pub base: Option<String>,
    pub hero: bool,
    pub look: Look,
    /// Alternative palettes by name.
    pub tints: BTreeMap<String, BTreeMap<String, String>>,
    /// The rest of the gang: each a few things laid over `look`. Arrivals take
    /// turns at being the look itself and each of these.
    pub kin: Vec<Kin>,
    /// Laid over `look` in the same way once half their health is gone: the hat
    /// knocked off, the hair come down.
    pub beaten: Option<Kin>,
    pub stats: Stats,
    pub binds: Binds,
    pub moves: BTreeMap<String, Move>,
    pub brain: Brain,
    /// Pose and clip overrides, same format as anims.jsonc.
    pub anims: Value,
    /// Item always in hand (bosses).
    pub wields: String,
    /// The sculpt of the tin they come in, or are shut up in: `bigtin` if left
    /// out.
    pub tin: String,
    /// How far hair or hat stands up over an ordinary head, metres: portraits
    /// from the shoulders up step back to have it in.
    pub crest: f32,
    /// Signature colour: trails, health bar, name plate.
    pub color: String,
    /// Pitch of the chatter under their dialogue; 0 is 1.
    pub voice: f32,
    /// Something over the face: how much of the voice gets out, as the highest
    /// pitch that does, in Hz. 0 for all of it.
    pub mask: f32,
    /// The sound of the near foot coming down, if it is not an ordinary one.
    pub tread: String,
    /// Place on the select screen and in the cast roll.
    pub order: u32,
    /// Ratings shown on the select screen, 0..5.
    pub power: u32,
    pub speed: u32,
    pub reach: u32,
}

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

fn full() -> f32 {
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

/// A figure posed in a picture.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct Cast {
    pub who: String,
    pub tint: String,
    pub clip: String,
    /// Holds the clip at this tick when positive.
    pub hold: f32,
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub left: bool,
    pub item: String,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct Line {
    pub who: String,
    pub side: String,
    pub text: String,
    /// calm, angry, hurt, laugh, smug, shock, sad or grim: the face it is said
    /// with, and the one it ends on, if that is another.
    pub mood: String,
    pub then: String,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct Node {
    /// panels, stage, choice, perk, credits
    pub kind: String,
    pub id: String,
    pub stage: String,
    pub scene: String,
    pub title: String,
    pub panels: Vec<Panel>,
    /// Text and destination node.
    pub choices: Vec<(String, String)>,
    /// What each choice shows of the stage it leads to.
    pub views: Vec<Vista>,
    pub next: String,
}

/// A stage as a picture: where the camera is, and who is there. Somebody called
/// `lead` or `second` is whoever is playing.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct Vista {
    /// Place along the stage, height, and how near.
    pub cam: [f32; 3],
    pub cast: Vec<Cast>,
}

/// Names in a picture that stand for whoever is, or is not, playing.
pub const PLAYING: [&str; 3] = ["lead", "second", "other"];

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct Panel {
    pub art: String,
    pub text: String,
    /// Where it lies on the page: left, top, width, height out of 640 by 360.
    /// Without one, the panels of a page share it out among themselves.
    pub pane: [f32; 4],
    /// How much further right its left and right sides lie at the top, and how
    /// much higher its top and foot at the right.
    pub skew: [f32; 4],
    /// What the camera is on: place along the scene, height, and how near.
    pub cam: [f32; 3],
    /// How far people may step out of the panel.
    pub burst: f32,
    /// The corner its words are in: tl, tr, bl or br.
    pub corner: String,
    /// It is the first of a new page.
    pub turn: bool,
    pub sfx: String,
    /// Who is in it, in place of the scene's own people. `lead` and `second`
    /// are whoever plays, and every `other` is the next hero who is left.
    pub cast: Vec<Cast>,
    /// How far the lens hangs above it, per metre away. Left out it is the
    /// street's 0.335; 0.02 is eye level, with the horizon in the picture.
    pub slope: f32,
    /// Ticks of darkness before the great lamp of its scene comes on.
    pub dark: f32,
    /// How whoever plays stands in that light the first time it comes round: a
    /// clip, seen as a black shape as tall as the page.
    pub shade: String,
    /// What whoever plays says in it: a key of `lead_lines`.
    pub say: String,
}

/// What a hero does to whoever picks them: one blow at the glass of their panel.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct Pick {
    /// A clip of theirs, and the tick of it that lands.
    pub clip: String,
    pub at: f32,
    /// The lens as it lands: how far round to their front it stands in degrees,
    /// how many metres off, and how many metres of them it shows.
    pub lens: [f32; 3],
    /// What it is aimed at, in metres from their head: across and up.
    pub aim: [f32; 2],
    /// Where that cracks the glass: 0 to 1 across the panel and down it, and how
    /// far the cracks run in page pixels.
    pub on: [f32; 3],
    pub sfx: String,
}
impl Default for Pick {
    fn default() -> Self {
        Pick { clip: "cross".into(), at: 10.0, lens: [55.0, 2.2, 0.95], aim: [0.0, 0.0], on: [0.6, 0.5, 60.0], sfx: "glass".into() }
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct Story {
    pub title: String,
    pub subtitle: String,
    /// Whose face is behind the hero on the cover.
    pub villain: String,
    pub start: String,
    pub nodes: Vec<Node>,
    pub scenes: BTreeMap<String, Vec<Line>>,
    /// The lead hero's own words where a scene line says `who: "lead"`.
    pub lead_lines: BTreeMap<String, BTreeMap<String, String>>,
    /// What the narrator says beside the moments kept from a fight, by what
    /// they were: big, combo, super, blast, splat, over, boss, down, last. `{who}`, `{foe}`
    /// and `{n}` are filled in.
    pub asides: BTreeMap<String, Vec<String>>,
    /// What each hero does on the page where they are picked.
    pub picks: BTreeMap<String, Pick>,
    /// The marks a fight is given, the best first: the first of them that asks
    /// for nothing that was not done.
    pub ranks: Vec<Rank>,
}

/// What a mark asks for. Whatever is left out is not asked.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct Rank {
    /// S, A, B or C.
    pub mark: String,
    /// Health lost at most, in whole bars of whoever fought.
    pub taken: f32,
    /// Lives lost at most.
    pub falls: u32,
    /// Seconds past the time the stage should take, at most; below zero it has
    /// to be quicker than that.
    pub over: i32,
    /// Hits in a row at least, once.
    pub combo: u32,
}
impl Default for Rank {
    fn default() -> Self {
        Rank { mark: "C".into(), taken: 1e6, falls: 1000, over: 1_000_000, combo: 0 }
    }
}
/// How somebody fought, for a [`Rank`].
#[derive(Clone, Copy, Debug)]
pub struct Fought {
    pub taken: f32,
    pub bar: f32,
    pub falls: u32,
    pub sec: u32,
    pub par: u32,
    pub combo: u32,
}
impl Story {
    /// The mark for a fight, and what the next one up still asked for.
    pub fn rank(&self, f: &Fought) -> (String, Option<(String, Vec<String>)>) {
        let short = |r: &Rank| -> Vec<String> {
            let most = (r.taken * f.bar).floor();
            let sec = (f.par as i32 + r.over).max(0) as u32;
            [
                (f.taken.floor() > most, format!("{most} DAMAGE OR LESS")),
                (f.falls > r.falls, match r.falls { 0 => "NO LIFE LOST".into(), 1 => "ONE LIFE LOST AT MOST".into(), n => format!("{n} LIVES LOST AT MOST") }),
                (f.sec > sec, format!("{}:{:02} OR LESS", sec / 60, sec % 60)),
                (f.combo < r.combo, format!("{} HITS IN A ROW", r.combo)),
            ].into_iter().filter(|n| n.0).map(|n| n.1).collect()
        };
        let i = self.ranks.iter().position(|r| short(r).is_empty()).unwrap_or(self.ranks.len().max(1) - 1);
        let next = i.checked_sub(1).and_then(|k| self.ranks.get(k)).map(|r| (r.mark.clone(), short(r)));
        (self.ranks.get(i).map_or("C".into(), |r| r.mark.clone()), next)
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct Perk {
    pub name: String,
    pub text: String,
    pub icon: String,
    pub color: String,
    /// What is put in their hand for it, if they have nothing of their own.
    pub item: String,
    /// power, hp, speed, meter, regain, throw, weapon, reach
    pub stat: BTreeMap<String, f32>,
    /// shock_finish, burn_air, blast_throw, slow_dodge, echo_parry, thorns
    pub flags: Vec<String>,
    /// The trick played on its card. Without it the card shows a heavy blow.
    pub show: Show,
}

impl Perk {
    /// What its card shows.
    pub fn shown(&self) -> Show {
        let mut s = self.show.clone();
        if s.play.is_empty() {
            s.play.push((8, 0, "charge".into()));
        }
        s
    }
}

/// A few seconds of a fight that show what a trick does, over and over: the
/// real fight, with the real trick, and everybody told what to do.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct Show {
    /// Who it is played on: a fighter, how many pixels in front of the hero
    /// (below zero behind), how many nearer to us, and how much of their health
    /// they still have.
    pub gang: Vec<(String, f32, f32, f32)>,
    /// What happens: the tick, who (0 the hero, 1 the first of the gang) and
    /// what: a move of theirs or one of the hero's `binds`. For the hero it may
    /// also be keys, `+hit` or `+right*30`: held that many ticks.
    pub play: Vec<(u32, usize, String)>,
    /// Ticks until it starts again, and the tick that a card shows while it waits.
    pub long: u32,
    pub still: u32,
    /// Where we look: pixels in front of where the hero starts, metres up, and
    /// how many metres are to be seen from top to bottom.
    pub lens: [f32; 3],
    /// Whether the lens goes along with the hero.
    pub follow: bool,
    /// What the hero starts with: shares of health and of health to be won back,
    /// and the super meter.
    pub hp: f32,
    pub green: f32,
    pub meter: f32,
    /// A bar on the card: `hp` or `meter`.
    pub bar: String,
}
impl Default for Show {
    fn default() -> Self {
        Show { gang: vec![], play: vec![], long: 100, still: 20, lens: [40.0, 1.4, 2.6], follow: false, hp: 1.0, green: 0.0, meter: 100.0, bar: String::new() }
    }
}

#[derive(Clone, Debug, Default)]
pub struct GameData {
    pub tuning: Tuning,
    pub anims: Library,
    pub fighters: BTreeMap<String, Fighter>,
    pub items: BTreeMap<String, ItemDef>,
    pub stages: BTreeMap<String, Stage>,
    /// Pictures: stages nobody fights in.
    pub scenes: BTreeMap<String, Stage>,
    pub perks: BTreeMap<String, Perk>,
    pub night: crate::night::Night,
    pub story: Story,
    pub sfx: Value,
    pub band: Value,
    pub songs: BTreeMap<String, Value>,
}

fn overlay(a: &mut Value, b: &Value) {
    match (a, b) {
        (Value::Object(x), Value::Object(y)) => {
            for (k, v) in y {
                match x.get_mut(k) {
                    Some(w) => overlay(w, v),
                    None => {
                        x.insert(k.clone(), v.clone());
                    }
                }
            }
        }
        (a, b) => *a = b.clone(),
    }
}

fn typed<T: for<'a> Deserialize<'a>>(file: &str, v: Value) -> Result<T, String> {
    serde_json::from_value(v).map_err(|e| format!("{file}: {e}"))
}

/// The raw files, as shipped or as edited live.
#[derive(Clone, Debug)]
pub struct Files(pub BTreeMap<String, String>);
impl Default for Files {
    fn default() -> Self {
        Files(FILES.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect())
    }
}

impl GameData {
    pub fn load(files: &Files) -> Result<GameData, String> {
        let mut g = GameData::default();
        let mut raw: BTreeMap<String, Value> = BTreeMap::new();
        for (name, text) in &files.0 {
            let v = parse_jsonc(text).map_err(|e| format!("{name}: {e}"))?;
            let stem = |p: &str| name.strip_prefix(p).and_then(|s| s.split('.').next()).map(|s| s.to_string());
            if name.starts_with("anims") {
                g.anims = Library::parse(&v);
            } else if name.starts_with("tuning") {
                g.tuning = typed(name, v)?;
            } else if name.starts_with("items") {
                g.items = typed(name, v)?;
            } else if name.starts_with("perks") {
                g.perks = typed(name, v)?;
            } else if name.starts_with("night") {
                g.night = typed(name, v)?;
            } else if name.starts_with("story") {
                g.story = typed(name, v)?;
            } else if name.starts_with("sounds") {
                g.sfx = v;
            } else if name.starts_with("band") {
                g.band = v;
            } else if let Some(s) = stem("fighters/") {
                raw.insert(s, v);
            } else if let Some(s) = stem("stages/") {
                g.stages.insert(s, typed(name, v)?);
            } else if let Some(s) = stem("scenes/") {
                g.scenes.insert(s, typed(name, v)?);
            } else if let Some(s) = stem("songs/") {
                g.songs.insert(s, v);
            }
        }
        for (k, v) in &raw {
            let mut chain = vec![v.clone()];
            let mut b = v.get("base").and_then(|x| x.as_str()).map(|s| s.to_string());
            while let Some(n) = b {
                if chain.len() > 6 {
                    return Err(format!("fighters/{k}: base loops"));
                }
                let p = raw.get(&n).ok_or_else(|| format!("fighters/{k}: no base called \"{n}\""))?;
                chain.push(p.clone());
                b = p.get("base").and_then(|x| x.as_str()).map(|s| s.to_string());
            }
            let mut m = chain.pop().unwrap();
            while let Some(n) = chain.pop() {
                overlay(&mut m, &n);
            }
            g.fighters.insert(k.clone(), typed(&format!("fighters/{k}"), m)?);
        }
        g.check()?;
        Ok(g)
    }

    /// Catches dangling names early, with a message that says where.
    pub fn check(&self) -> Result<(), String> {
        for (k, f) in &self.fighters {
            let lib = self.anims.with(&Library::parse(&f.anims));
            for (m, mv) in &f.moves {
                if !lib.clips.contains_key(&mv.clip) {
                    return Err(format!("fighters/{k}: move {m} wants clip \"{}\", which does not exist", mv.clip));
                }
                if let Some(s) = &mv.shot {
                    if s.item != "held" && s.item != "floor" && !self.items.contains_key(&s.item) {
                        return Err(format!("fighters/{k}: move {m} throws unknown item \"{}\"", s.item));
                    }
                    if !s.pull.is_empty() && f.moves.get(&s.pull).is_none_or(|p| p.hits.is_empty()) {
                        return Err(format!("fighters/{k}: move {m} is pulled into \"{}\", which is no blow", s.pull));
                    }
                }
            }
            if let Some((m, mv)) = f.moves.iter().find(|(_, mv)| !mv.with.is_empty() && !self.items.contains_key(&mv.with)) {
                return Err(format!("fighters/{k}: move {m} is made with \"{}\", which is no item", mv.with));
            }
            let held = f.moves.values().flat_map(|m| m.cues.iter().map(|c| &c.wield)).chain(f.brain.exit.iter().map(|e| &e.leaves));
            if let Some(n) = held.filter(|n| !n.is_empty()).find(|n| !self.items.contains_key(*n)) {
                return Err(format!("fighters/{k}: \"{n}\" is no item"));
            }
            if let Some((m, _)) = f.moves.iter().find(|(_, mv)| mv.beam.as_ref().is_some_and(|b| b.path.len() < 2 || b.path.windows(2).any(|w| w[1][0] <= w[0][0]))) {
                return Err(format!("fighters/{k}: move {m}: a beam needs a path of two places or more, in order"));
            }
            for n in f.brain.tactics.iter().map(|t| &t.mv).chain(f.brain.once.iter().map(|o| &o.1)) {
                if !f.moves.contains_key(n) {
                    return Err(format!("fighters/{k}: tactic uses unknown move \"{n}\""));
                }
            }
            let said = f.moves.values().flat_map(|m| m.cues.iter().map(|c| &c.raise)).chain(f.brain.cues.iter().map(|c| &c.1));
            if let Some(c) = said.filter_map(|c| c.strip_prefix("belts:")).find(|c| crate::belts::Works::default().read(c).is_none()) {
                return Err(format!("fighters/{k}: the belts do not know what \"{c}\" means"));
            }
            let b = &f.binds;
            if f.hero && f.binds.chain.is_empty() {
                return Err(format!("fighters/{k}: a hero needs at least one blow in \"chain\""));
            }
            for n in b.chain.iter().chain([&b.finish_lift, &b.finish_push, &b.charge, &b.back, &b.dash, &b.air, &b.air_down, &b.air_neutral, &b.special, &b.special_dir, &b.special_air, &b.superm, &b.pummel, &b.throw_fwd, &b.throw_back, &b.swing, &b.stab, &b.toss, &b.flick]) {
                if !n.is_empty() && !f.moves.contains_key(n) {
                    return Err(format!("fighters/{k}: bind names unknown move \"{n}\""));
                }
            }
        }
        for (k, s) in &self.scenes {
            for c in &s.cast {
                if !PLAYING.contains(&c.who.as_str()) && !self.fighters.contains_key(&c.who) {
                    return Err(format!("scenes/{k}: nobody called \"{}\"", c.who));
                }
            }
        }
        for (k, s) in &self.stages {
            if let Some(h) = s.hazards.iter().find(|h| !Hazard::KINDS.contains(&h.kind.as_str())) {
                return Err(format!("stages/{k}: no hazard called \"{}\"", h.kind));
            }
            if let Some(h) = s.hazards.iter().find(|h| h.kind == "press" && !self.items.contains_key(&h.makes)) {
                return Err(format!("stages/{k}: the press makes \"{}\", which is no item", h.makes));
            }
            let things = s.hoists.iter().flat_map(|h| [&h.item, &h.load, &h.heap, &h.bits]).chain(s.sluice.iter().map(|s| &s.keg)).chain(s.house.iter().map(|h| &h.item)).chain(s.props.iter().map(|p| &p.item));
            if let Some(i) = things.into_iter().find(|i| !i.is_empty() && !self.items.contains_key(*i)) {
                return Err(format!("stages/{k}: \"{i}\" is no item"));
            }
        }
        for (k, p) in &self.perks {
            if let Some(g) = p.show.gang.iter().find(|g| !self.fighters.contains_key(&g.0)) {
                return Err(format!("perks: \"{k}\" is shown on \"{}\", whom nobody knows", g.0));
            }
            for (_, who, what) in p.show.play.iter().filter(|c| !c.2.starts_with('+')) {
                // Of the heroes any may stand there, so all of them have to know it.
                let can = |f: &Fighter| f.binds.named(what).is_some_and(|m| !m.is_empty()) || f.moves.contains_key(what);
                let ok = match who.checked_sub(1) {
                    None => self.fighters.values().filter(|f| f.hero).all(can),
                    Some(i) => p.show.gang.get(i).and_then(|g| self.fighters.get(&g.0)).is_some_and(can),
                };
                if !ok {
                    return Err(format!("perks: in what \"{k}\" shows, number {who} has no move \"{what}\""));
                }
            }
        }
        if self.story.ranks.last().is_some_and(|r| *r != Rank { mark: r.mark.clone(), ..Rank::default() }) {
            return Err("story: the last of the ranks is for everybody and may ask for nothing".into());
        }
        self.night.check(self)?;
        let known = |id: &str| id.is_empty() || self.story.nodes.iter().any(|n| n.id == id);
        if !known(&self.story.start) {
            return Err(format!("story: it starts at \"{}\", which does not exist", self.story.start));
        }
        if !self.story.villain.is_empty() && !self.fighters.contains_key(&self.story.villain) {
            return Err(format!("story: \"{}\" is on the cover, whom nobody knows", self.story.villain));
        }
        for n in &self.story.nodes {
            if let Some(to) = n.choices.iter().map(|c| &c.1).chain([&n.next]).find(|to| !known(to)) {
                return Err(format!("story: \"{}\" leads to \"{to}\", which does not exist", n.id));
            }
            if n.kind == "stage" && !self.stages.contains_key(&n.stage) {
                return Err(format!("story: \"{}\" wants stages/{}, which does not exist", n.id, n.stage));
            }
        }
        let shown = |n: &Node| n.views.iter().flat_map(|v| &v.cast).chain(n.panels.iter().flat_map(|p| &p.cast)).cloned().collect::<Vec<_>>();
        for c in self.story.nodes.iter().flat_map(shown) {
            if !PLAYING.contains(&c.who.as_str()) && !self.fighters.contains_key(&c.who) {
                return Err(format!("story: a picture shows \"{}\", whom nobody knows", c.who));
            }
        }
        for n in self.story.nodes.iter().flat_map(|n| &n.panels) {
            if !self.scenes.contains_key(&n.art) {
                return Err(format!("story: panel wants scenes/{}, which does not exist", n.art));
            }
            if let Some((h, _)) = self.story.lead_lines.iter().find(|l| !n.say.is_empty() && !l.1.contains_key(&n.say)) {
                return Err(format!("story: a panel has {h} say \"{}\", for which lead_lines has no words", n.say));
            }
        }
        for (k, s) in &self.stages {
            if let Some((n, _)) = s.mood.pages.iter().find(|p| p.1.len() != 5) {
                return Err(format!("stages/{k}: the page \"{n}\" needs five colours"));
            }
            let who = s.encounters.iter().flat_map(|e| e.waves.iter().flatten()).filter_map(|p| self.fighters.get(&p.who)).flat_map(|f| f.brain.cues.iter().map(|c| &c.1).chain(f.moves.values().flat_map(|m| m.cues.iter().map(|c| &c.raise))));
            for f in s.encounters.iter().flat_map(|e| e.start.iter().chain(&e.end)).chain(who) {
                match f.strip_prefix("page:") {
                    Some(n) if !n.is_empty() && !s.mood.pages.contains_key(n) => return Err(format!("stages/{k}: a cue wants the page \"{n}\", which this stage does not have")),
                    _ => {}
                }
            }
            for e in &s.encounters {
                for sp in e.waves.iter().flatten() {
                    if !self.fighters.contains_key(&sp.who) {
                        return Err(format!("stages/{k}: spawn names unknown fighter \"{}\"", sp.who));
                    }
                }
                for sc in [&e.before, &e.after] {
                    if !sc.is_empty() && !self.story.scenes.contains_key(sc) {
                        return Err(format!("stages/{k}: unknown scene \"{sc}\""));
                    }
                }
            }
            if !s.mood.light.is_empty() && !LIGHTS.contains(&s.mood.light.as_str()) {
                return Err(format!("stages/{k}: no light called \"{}\"; there are {}", s.mood.light, LIGHTS.join(", ")));
            }
            if let Some(b) = &s.bonus {
                for sc in [&b.win, &b.lose] {
                    if !sc.is_empty() && !self.story.scenes.contains_key(sc) {
                        return Err(format!("stages/{k}: unknown scene \"{sc}\""));
                    }
                }
                if !s.props.iter().any(|p| self.items.get(&p.item).is_some_and(|d| d.half[0] > 0.0)) {
                    return Err(format!("stages/{k}: a bonus round needs something big to break (an item with \"half\")"));
                }
            }
            for p in &s.props {
                for n in [&p.item, &p.holds] {
                    if !n.is_empty() && !self.items.contains_key(n) {
                        return Err(format!("stages/{k}: unknown item \"{n}\""));
                    }
                }
            }
        }
        Ok(())
    }
}
