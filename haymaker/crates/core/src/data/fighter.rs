//! Who somebody is: their numbers, their look, and how they think.

use super::*;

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
    /// The first thing a boss does once the talking is over: a move that is
    /// announced, from wherever they stand.
    pub opener: String,
    /// Shares of health, from the top down, that nothing takes a boss past before
    /// they have answered. A boss with none of them can be beaten in one go.
    pub floors: Vec<f32>,
    /// The answer: made on reaching a floor, and on getting their guard back. Give
    /// the move `armor`, or it is no answer.
    pub answer: String,
    /// How many blows keep a boss in the air before they come down whatever is
    /// thrown at them; 0 any number.
    pub juggles: u32,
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
        Brain { nerve: 0.5, ring: 95.0, far: 0.0, evade: 0.0, runs: false, boss: false, tactics: vec![], barks: vec![], last: vec![], calls: vec![], send: String::new(), release: String::new(), cues: vec![], once: vec![], rides: false, fair: false, exit: None, opener: String::new(), floors: vec![], answer: String::new(), juggles: 0, flees: 0, sack: vec![] }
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
