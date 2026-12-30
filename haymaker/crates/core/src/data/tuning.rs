//! How it all feels: the numbers behind every fight.

use super::*;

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
    /// How much faster a body that was sent flying comes down than it went up.
    pub drop: f32,
    /// How high its feet may go, in stage units, whatever sent it there: higher
    /// than this and it is behind the health bars. 0: no matter.
    pub lid: f32,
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
    /// How much less every blow of a juggle does than the one before.
    pub juggle_scale: f32,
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
    pub lunge: Lunge,
    pub flight: Flight,
    pub meter: Meter,
    pub duet: Duet,
    pub spite: Spite,
    pub block: Block,
    pub mob: Mob,
}

/// How a gang stands about while it waits for its turn: distances in stage
/// units, on top of what each of them keeps by himself (`ring` in his brain).
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct Mob {
    /// Air between two bodies who wait, besides what each of them is wide: arms
    /// and a stance take up more of the page than a body does.
    pub elbow: f32,
    /// How much further back with somebody in front whose turn it is.
    pub rear: f32,
    /// How much further off everybody stands for a moment after somebody was sent
    /// flying. A crowd that opens and closes is alive.
    pub gasp: f32,
    /// Less than this between the hero and the edge of the page, and nobody goes there.
    pub pinch: f32,
    /// How far the wings of a big one may stand off the ordinary page, either
    /// side: the eye steps back to see them.
    pub wing: f32,
    /// Two of them nearer to each other than `close` along the street keep at least
    /// `lane` between them in depth, whatever they are doing. 0: they do not.
    pub lane: f32,
    pub close: f32,
    /// The nearest anybody goes to hit somebody: less, and two people are one.
    pub reach: f32,
    /// The longest the last one left waits between two blows of his, in ticks.
    pub sole: u32,
    /// Where a fight brings its groups one at a time (`overlap` 0): the share of
    /// health the last of one still has when the next sets out.
    pub early: f32,
}
impl Default for Mob {
    fn default() -> Self {
        Mob { elbow: 52.0, rear: 44.0, gasp: 38.0, pinch: 104.0, wing: 44.0, lane: 18.0, close: 46.0, reach: 50.0, sole: 14, early: 0.3 }
    }
}

/// What a blow on a raised shield does to whoever is behind it.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct Block {
    /// Ticks for which both of them stand still.
    pub hold: u32,
    /// How far an ordinary one sends him back, and how many times that the
    /// heaviest does.
    pub slide: f32,
    pub heavy: f32,
    /// How long he slides, and has nothing else on his mind.
    pub ticks: u32,
    /// The one that breaks it: how long that stands still, how far he goes, and
    /// how long everything runs slowly afterwards.
    pub shatter: u32,
    pub fling: f32,
    pub slow: u32,
}
impl Default for Block {
    fn default() -> Self {
        Block { hold: 4, slide: 15.0, heavy: 1.8, ticks: 9, shatter: 12, fling: 30.0, slow: 16 }
    }
}

/// How far a blow goes to meet whoever it is meant for, in units, and how fast
/// at most, in units a tick.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct Lunge {
    /// The second blow of a chain and all after it: they go after whoever the
    /// one before has sent back.
    pub chain: [f32; 2],
    /// A hero's first, and one of the gang's.
    pub hero: [f32; 2],
    pub foe: [f32; 2],
}
impl Default for Lunge {
    fn default() -> Self {
        Lunge { chain: [92.0, 17.0], hero: [60.0, 9.0], foe: [34.0, 6.0] }
    }
}

/// How somebody goes through the air who has been sent there.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct Flight {
    /// Speed upwards, in units a tick, where the hit does not say: off the
    /// ground, and for one more blow in the air.
    pub lift: f32,
    pub again: f32,
    /// They leave the fist this many times as fast as the push says, and settle
    /// to this share of it: like a shot, and then only so far.
    pub burst: f32,
    pub cruise: f32,
}
impl Default for Flight {
    fn default() -> Self {
        Flight { lift: 4.6, again: 2.7, burst: 1.82, cruise: 0.62 }
    }
}

/// What fills the super meter, which is full at 100.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct Meter {
    /// For every blow that lands, and for every point of damage it does.
    pub hit: f32,
    pub dmg: f32,
    /// For every point of damage taken.
    pub hurt: f32,
    /// For a blow turned aside, and for one slipped at the last moment.
    pub parry: f32,
    pub slip: f32,
    /// For something thrown that is sent back.
    pub back: f32,
}
impl Default for Meter {
    fn default() -> Self {
        Meter { hit: 0.8, dmg: 0.14, hurt: 0.35, parry: 14.0, slip: 8.0, back: 10.0 }
    }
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
            lunge: Lunge::default(),
            flight: Flight::default(),
            meter: Meter::default(),
            duet: Duet::default(),
            spite: Spite::default(),
            block: Block::default(),
            mob: Mob::default(),
            pace: 1.0,
            tempo: 1.0,
            enemy_tempo: 1.0,
            air_speed: 1.0,
            gravity: 0.34,
            drop: 1.0,
            lid: 0.0,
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
            juggle_scale: 0.10,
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
