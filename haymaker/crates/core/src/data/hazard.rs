//! A hazard: what kinds of them there are, in numbers, and where one lies.

use super::*;

/// What a kind of hazard is for. Each of these is a piece of code; everything
/// else about a kind is numbers.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Does {
    /// Throws whoever it touches.
    #[default]
    Hurts,
    /// A lamp that comes round: the gang cannot see for a while.
    Blinds,
    /// A floor that takes along whatever is on it.
    Carries,
    /// Comes down on whoever is under it and makes something of them.
    Eats,
}

/// How it gets about while it bites.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Way {
    /// It lies where it lies.
    #[default]
    Stays,
    /// From the wall across the street, towards us.
    Crosses,
    /// Down the whole page from the right, as deep as the street, while the
    /// fight is between `x` and `x + w`.
    Sweeps,
}

/// How it is drawn.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Sight {
    /// Sparks over a patch of floor, in `color`.
    #[default]
    Sparks,
    /// A grate, and what comes out of it.
    Vent,
    /// Over the sea wall.
    Breaker,
    /// A line dragged along the floor, spitting `color`.
    Line,
    /// Jaws on a stand.
    Jaws,
    /// Nothing of its own: somebody else draws it.
    Unseen,
}

/// One kind of hazard, from `hazards.jsonc`.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct HazardKind {
    #[serde(skip)]
    pub name: String,
    pub does: Does,
    pub way: Way,
    /// Ticks of warning before it bites.
    pub warn: u32,
    /// How high it reaches. Jump over what is low.
    pub top: f32,
    /// Half as thick as it is on the ground, for what moves; what stays is as
    /// big as the stage says.
    pub thick: f32,
    /// How fast it goes, for what moves: 1 is there as it stops biting, 2 in half
    /// the time.
    pub quick: f32,
    /// The share of its time for which it can still hurt somebody.
    pub until: f32,
    /// Whoever stands in it feels it every so many ticks.
    pub beat: u32,
    /// What it does to them: how high, how far, the freeze, the burst and the
    /// sound. How much it costs is up to the stage.
    pub lift: f32,
    pub push: f32,
    pub stop: u32,
    pub fx: String,
    pub sfx: String,
    /// What it costs a boss, times `dmg`, and at least this share of their health.
    pub boss: f32,
    pub least: f32,
    /// What it costs somebody who was knocked into it, times `dmg`; the word for
    /// that, and the points.
    pub sent: f32,
    pub word: String,
    pub score: u32,
    /// What is heard as it begins to warn, and as it begins to bite.
    pub heard: [String; 2],
    /// How hard the page shakes as it begins to bite.
    pub shake: f32,
    /// What is called out over the heroes the first `calls` times.
    pub call: String,
    pub calls: u32,
    /// It waits while a boss makes an entrance.
    pub polite: bool,
    /// Under water it does nothing.
    pub dry: bool,
    pub sight: Sight,
    pub color: String,
    /// For what eats: what is written on what it makes of them, `{}` being who
    /// they were.
    pub labels: Vec<String>,
}
impl Default for HazardKind {
    fn default() -> Self {
        HazardKind {
            name: String::new(),
            does: Does::Hurts,
            way: Way::Stays,
            warn: 44,
            top: 12.0,
            thick: 10.0,
            quick: 1.0,
            until: 1.0,
            beat: 12,
            lift: 4.4,
            push: 2.4,
            stop: 8,
            fx: "hit".into(),
            sfx: "hit_mid".into(),
            boss: 0.35,
            least: 0.0,
            sent: 1.6,
            word: String::new(),
            score: 500,
            heard: Default::default(),
            shake: 0.0,
            call: String::new(),
            calls: 2,
            polite: false,
            dry: false,
            sight: Sight::Sparks,
            color: "#7fe9ff".into(),
            labels: vec![],
        }
    }
}

/// One of them, on a stage.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct Hazard {
    /// One of those in `hazards.jsonc`.
    pub kind: String,
    /// Which one that is, what it does, and which of the stage's hazards this is:
    /// looked up once, by [`Stage::settle`], so that nobody compares names in a
    /// fight.
    #[serde(skip)]
    pub is: usize,
    #[serde(skip)]
    pub does: Does,
    #[serde(skip)]
    pub n: usize,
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

impl Stage {
    /// Looks up what its hazards are. Names nobody knows are for `check` to find.
    pub fn settle(&mut self, kinds: &[HazardKind]) {
        for (n, h) in self.hazards.iter_mut().enumerate() {
            h.n = n;
            if let Some(is) = kinds.iter().position(|k| k.name == h.kind) {
                (h.is, h.does) = (is, kinds[is].does);
            }
        }
    }
}

/// The kinds in the file, by name.
pub(crate) fn kinds(all: BTreeMap<String, HazardKind>) -> Vec<HazardKind> {
    all.into_iter().map(|(name, k)| HazardKind { name, ..k }).collect()
}
