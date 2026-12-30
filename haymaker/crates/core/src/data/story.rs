//! The story: pages, choices, ranks and tricks.

use super::*;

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
    /// What the engine says in words of its own, and what this game says there
    /// instead: `"SALTY": "GRIM"`.
    pub words: BTreeMap<String, String>,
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
    /// The engine's own word for something, unless the game has a better one.
    pub fn word<'a>(&'a self, ours: &'a str) -> &'a str {
        self.words.get(ours).map_or(ours, |w| w)
    }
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
