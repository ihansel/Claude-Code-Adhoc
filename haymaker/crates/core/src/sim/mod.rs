//! The world and everything that hits anything in it.

mod body;
mod crowd;
mod grab;
mod hero;
mod hit;
mod things;

use crate::data::*;
use crate::kit::*;
pub use things::LOOSE;
use haymaker_forge::exact;
use haymaker_forge::math::{clamp, Rng};
use std::collections::BTreeSet;
use std::rc::Rc;

pub const VIEW_W: f32 = 640.0;
pub const VIEW_H: f32 = 360.0;

pub mod btn {
    pub const LEFT: u16 = 1;
    pub const RIGHT: u16 = 2;
    pub const UP: u16 = 4;
    pub const DOWN: u16 = 8;
    pub const HIT: u16 = 16;
    pub const JUMP: u16 = 32;
    pub const SPECIAL: u16 = 64;
    pub const DODGE: u16 = 128;
    pub const SUPER: u16 = 256;
    pub const START: u16 = 512;
    /// Which start key it was, for menus: the one that leaves, or the one that
    /// chooses. A pad's is neither.
    pub const ESC: u16 = 1024;
    pub const ENTER: u16 = 2048;
}
pub(crate) const B_HIT: usize = 0;
pub(crate) const B_JUMP: usize = 1;
pub(crate) const B_SPECIAL: usize = 2;
pub(crate) const B_DODGE: usize = 3;
pub(crate) const B_SUPER: usize = 4;

#[derive(Clone, Copy, Debug, Default)]
pub struct Input {
    pub held: u16,
    pub pressed: u16,
}
impl Input {
    pub fn axis(&self) -> (f32, f32) {
        let h = |b: u16| (self.held & b != 0) as i32 as f32;
        (h(btn::RIGHT) - h(btn::LEFT), h(btn::DOWN) - h(btn::UP))
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum St {
    #[default]
    Idle,
    Walk,
    Run,
    Squat,
    Air,
    Land,
    Attack,
    /// Clinching someone.
    Hold,
    /// Being clinched.
    Held,
    /// Following a throw's track.
    Thrown,
    Hit,
    Fly,
    Down,
    GetUp,
    Dodge,
    Parry,
    Stun,
    /// Beaten, and going down in their own time: see [`ENDS`].
    Reel,
    Pickup,
    /// Shut up in a tin, until `touch`.
    Tinned,
    /// Walking on stage.
    Enter,
    Dead,
    Pose,
}

/// Ways to go down for good, for people who are not sent flying: the clip, the
/// tick the knees (or the seat of the trousers) touch, and the tick the rest does.
pub const ENDS: &[(&str, u32, u32)] = &[("crumple", 13, 32), ("timber", 0, 31), ("twirl", 0, 33), ("sitdown", 11, 45), ("splat", 0, SPLAT)];
/// The last of them: out of the street and into the page.
pub const GLASS: u8 = 4;
/// Ticks from the blow to the page.
pub const SPLAT: u32 = 16;

#[derive(Clone, Copy, Debug, Default)]
pub struct Held {
    pub item: Name,
    pub uses: u32,
}

#[derive(Clone, Debug, Default)]
pub struct Mind {
    pub target: u32,
    /// Has had their name on the page already.
    pub named: bool,
    pub think: u32,
    pub cool: u32,
    pub slot: bool,
    pub slot_t: u32,
    /// Ground still to be covered before the blow falls.
    pub rush: f32,
    pub side: f32,
    pub gx: f32,
    pub gz: f32,
    pub drift: f32,
    /// Ticks spent wanting to turn round: shields are heavy.
    pub turn: u32,
    /// Ticks left of something done while waiting, and the clip of it.
    pub act: u32,
    pub play: usize,
    pub sack: Vec<Name>,
    pub barked: usize,
    pub called: usize,
    /// Ticks for which there has been nobody left but them.
    pub alone: u32,
    pub cued: usize,
    /// How many of the moves they make once they have made.
    pub vowed: usize,
    /// The last trick they played.
    pub trick: Name,
    /// Ticks until they give another order to the belts because they must.
    pub signal: u32,
    pub age: u32,
    /// Ticks for which a blocked blow still pushes them back, and how far in all.
    pub rock: u32,
    pub give: f32,
    /// A boss: how many of the `floors` are behind them, whether they owe an
    /// answer, and whether they have made their first blow.
    pub phase: usize,
    pub owed: bool,
    pub opened: bool,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Mods {
    pub stat: BTreeMap<Name, f32>,
    pub flags: BTreeSet<Name>,
}
impl Mods {
    pub fn get(&self, k: &str) -> f32 {
        self.stat.get(k).copied().unwrap_or(1.0)
    }
    pub fn has(&self, k: &str) -> bool {
        self.flags.contains(k)
    }
    pub fn add(&mut self, p: &Perk) {
        for (k, v) in &p.stat {
            *self.stat.entry(k.into()).or_insert(1.0) *= v;
        }
        self.flags.extend(p.flags.iter().map(Name::from));
    }
}

/// A hook on its way home.
pub const BACK: u32 = u32::MAX;
/// How long somebody past the edge takes to notice.
pub const NOTICE: u32 = 24;
/// How far down the water is, for whoever goes over a brink.
pub const SEA: f32 = 1000.0;
/// The age of somebody who has run off the page.
pub const GONE: u32 = u32::MAX;

#[derive(Clone, Debug, Default)]
pub struct Actor {
    pub id: u32,
    pub kit: usize,
    pub tint: Name,
    /// Which of the gang: 0 is the look itself, 1 the first of its `kin`.
    pub kin: u8,
    pub team: u8,
    pub player: Option<usize>,
    pub boss: bool,
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub vx: f32,
    pub vy: f32,
    pub vz: f32,
    pub face: f32,
    pub st: St,
    pub t: u32,
    pub clip: usize,
    pub ct: f32,
    pub mv: usize,
    pub done: Vec<(u8, u32)>,
    pub linked: bool,
    pub victim: u32,
    pub stop: u32,
    pub jolt: f32,
    pub flash: u32,
    pub tell: u32,
    /// How far through a wind-up, from 0 to 1.
    pub brace: f32,
    /// Ticks until something on the stage can catch this one in the air again.
    pub fried: u32,
    /// Past the edge of the floor and on the way down.
    pub lost: bool,
    /// Which of [`ENDS`] this is.
    pub end: u8,
    pub inv: u32,
    /// Inside the part of a move that nothing can touch.
    pub safe: bool,
    pub hp: f32,
    pub max_hp: f32,
    pub green: f32,
    pub meter: f32,
    pub poise: f32,
    /// What is left of the shield.
    pub guard: f32,
    pub jug: u32,
    pub spin: f32,
    pub spin_v: f32,
    /// The speed a flight settles to: it leaves the fist at three times that.
    pub cruise: f32,
    /// How many blows they have taken without once getting their hands back up.
    pub reels: u32,
    /// Tick of the last time fire made them jump.
    pub burnt: u64,
    pub bounced: bool,
    pub bowl: bool,
    pub by: u32,
    /// Which hero struck them last, when, and which way.
    pub duo: (u32, u64, f32),
    /// How many blows they have had in the air since they were beaten, and when
    /// the last of them was.
    pub spite: (u32, u64),
    pub land_dmg: f32,
    pub quake: f32,
    pub buf: [u32; 5],
    pub chain: usize,
    pub chain_t: u32,
    pub tap: (f32, u32),
    /// How long they have been walking the same way down an empty street.
    pub stroll: u32,
    pub charge: u32,
    pub pummels: u32,
    pub air_hits: u32,
    pub touch: u32,
    pub perfect: bool,
    pub item: Option<Held>,
    /// What they fight with now, if it is no longer what they came with.
    pub wield: Name,
    pub mind: Mind,
    pub mods: Mods,
    pub lives: i32,
    pub score: u32,
    pub combo: u32,
    pub combo_t: u32,
    pub best: u32,
    pub taken: f32,
    pub kos: u32,
    pub fade: f32,
    pub gone: bool,
    /// Speed left over from a run, while the heels dig in.
    pub brake: f32,
}

impl Actor {
    pub fn alive(&self) -> bool {
        self.hp > 0.0 && !self.gone && self.st != St::Dead
    }
    pub fn free(&self) -> bool {
        matches!(self.st, St::Idle | St::Walk | St::Run)
    }
    pub fn grounded(&self) -> bool {
        self.y <= 0.0
    }
    /// Mid-dodge, or in the part of a move that nothing can stop.
    pub fn untouchable(&self) -> bool {
        self.inv > 0 || self.safe && self.st == St::Attack
    }
    /// Can be struck at all.
    pub fn hittable(&self) -> bool {
        self.alive() && !self.untouchable() && !matches!(self.st, St::Thrown | St::GetUp | St::Pose)
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Thing {
    pub id: u32,
    pub item: Name,
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub vx: f32,
    pub vy: f32,
    pub vz: f32,
    pub spin: f32,
    pub uses: u32,
    pub hp: f32,
    pub holds: Name,
    /// 0/1 while in flight as somebody's missile, [`LOOSE`] when harmless.
    pub team: u8,
    pub owner: u32,
    /// Whoever hangs on the line; `BACK` when it is on its way home.
    pub hook: u32,
    /// It holds, and the thrower comes to them.
    pub pull: bool,
    /// A thing or a prop that is being brought home on the line.
    pub load: u32,
    /// Goes over the heads of whoever is nearer to the thrower than this.
    pub over: f32,
    pub jolt: u32,
    pub age: u32,
    /// How many it has gone through.
    pub hits: u32,
    pub gone: bool,
}

#[derive(Clone, Copy, Debug)]
pub struct Fire {
    pub x: f32,
    pub z: f32,
    pub r: f32,
    pub ttl: u32,
    pub team: u8,
}

/// The turns of a fight that a page would find room for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Beat {
    Deflect,
    Fell,
}

#[derive(Clone, Debug)]
pub enum Ev {
    Hit { x: f32, y: f32, z: f32, dir: f32, fx: Name, power: f32, dmg: f32, team: u8 },
    /// The blow that ends a fight: who threw it, who took it, and where.
    Last { by: u32, who: u32, x: f32, y: f32, z: f32, boss: bool },
    Sfx(Name, f32),
    Dust { x: f32, z: f32, big: bool },
    Break { x: f32, y: f32, z: f32, item: Name },
    Shake(f32),
    Slow(u32),
    Flash(f32),
    Text { x: f32, y: f32, z: f32, text: String, kind: u8 },
    Tell(u32),
    /// An ordinary blow is on its way, from here.
    Warn { x: f32, y: f32, z: f32 },
    /// Worth a picture: who is in it, and who did it.
    Beat(Beat, u32, u32),
    /// Somebody went into the press. What is left comes out on this side.
    Tinned { x: f32, z: f32, out: f32, boss: bool },
    /// The load of a hoist is down, on so many of the gang.
    Dropped { n: usize, x: f32, z: f32, got: usize },
    /// A ship has come through the wall, at this berth.
    Ashore { n: usize, x: f32 },
    /// Somebody has been knocked past the end of the floor.
    Overboard(u32),
    /// And a long time afterwards, a long way down.
    Sunk { x: f32, z: f32 },
    /// Three or more sent flying in one go, by whom, and how many.
    Swept { by: u32, n: u32 },
    /// Somebody has hit the page itself, at this x.
    Splat(f32),
    Super(u32),
    /// A word for the page, said by an actor: which cue of the move, and how loud.
    Say { by: u32, n: usize, text: String, loud: f32 },
    /// A camera angle asked for by a move.
    Shot(u32, [f32; 3]),
    Ring { x: f32, y: f32, z: f32, r: f32 },
    Burst { x: f32, y: f32, z: f32, r: f32 },
    Bark(u32, String),
    /// A sound out of somebody's throat: which of the `cry_` sounds.
    Cry(u32, &'static str),
    Scene(String),
    Flag(String),
    BossIntro(u32),
    Ko { boss: bool },
    Go,
    Clear,
    Over,
    Pickup(usize, String),
}

/// Those who have a place in the super that is running: see [`crate::ring`].
#[derive(Clone, Debug, Default)]
pub struct Ringed {
    pub who: Vec<u32>,
    /// How many blows of it have been thrown.
    pub blows: usize,
}

/// What a fight remembers of its own last moments, so as not to repeat itself.
#[derive(Clone, Copy, Debug, Default)]
pub struct Lately {
    /// The tick two heroes last struck as one.
    pub duet: u64,
    pub sweep: Sweep,
    /// Which of [`ENDS`] somebody last went down by, and how many have gone
    /// down since one of them was knocked into the page.
    pub end: u8,
    pub since: u32,
}
/// How many one hero has sent flying in one go, and the tick of the last.
#[derive(Clone, Copy, Debug, Default)]
pub struct Sweep {
    pub by: u32,
    pub n: u32,
    pub at: u64,
}

/// A whole fight, and nothing but the fight: no clock, no handle, no hidden
/// state anywhere else. A clone is therefore a save, and assigning it back a
/// load. What was loaded from files is shared between the two, and so is the
/// stage until somebody writes to it, so that one costs about a microsecond.
/// Take the events out first, or they are heard twice.
#[derive(Clone)]
pub struct World {
    pub data: Rc<GameData>,
    pub kits: Rc<Vec<Kit>>,
    pub tick: u64,
    pub rng: Rng,
    pub actors: Vec<Actor>,
    pub things: Vec<Thing>,
    pub props: Vec<Thing>,
    pub fires: Vec<Fire>,
    pub events: Vec<Ev>,
    pub run: crate::stage::Run,
    pub next_id: u32,
    pub cam: f32,
    /// World ticks to hold everyone but `super_by` still.
    pub hush: u32,
    pub super_by: u32,
    pub ringed: Ringed,
    /// The tick somebody last began a swing at a hero.
    pub swung: u64,
    /// Until this tick the ring stands further off: they have just seen what
    /// happens to people who stand near.
    pub awe: u64,
    pub lately: Lately,
    /// Ticks of slow motion asked for. Whoever draws the fight counts it down:
    /// the fight itself only ever writes to it.
    pub slow: u32,
    pub paused: bool,
    /// Nobody swings first: for practice.
    pub calm: bool,
    /// The director sleeps: no arrivals, no fights, no doors closing.
    pub still: bool,
    /// Heroes cannot lose.
    pub tough: bool,
}

impl World {
    pub fn kit_of(&self, name: &str) -> usize {
        self.kits.iter().position(|k| k.id == name).unwrap_or(0)
    }
    pub fn id(&mut self) -> u32 {
        self.next_id += 1;
        self.next_id
    }
    pub fn sfx(&mut self, n: impl Into<Name>, x: f32) {
        let n = n.into();
        if !n.is_empty() {
            self.events.push(Ev::Sfx(n, x));
        }
    }
    pub fn depth(&self) -> f32 {
        self.run.def.depth
    }
    pub fn heroes(&self) -> impl Iterator<Item = &Actor> {
        self.actors.iter().filter(|a| a.team == 0)
    }
    /// Is somebody in the middle of a finisher? Then the page is theirs.
    pub fn finisher(&self) -> bool {
        self.super_by != 0 && (self.hush > 0 || self.actors.iter().any(|a| a.id == self.super_by && a.st == St::Attack && self.kits[a.kit].moves.get(a.mv).is_some_and(|m| m.cost_meter >= 100.0)))
    }
    pub fn foes(&self) -> impl Iterator<Item = &Actor> {
        self.actors.iter().filter(|a| a.team == 1 && !a.gone)
    }
    pub fn find(&self, id: u32) -> Option<usize> {
        // 0 is nobody: neither the empty place somebody has been lent out of, nor
        // the author of a blow that has none.
        self.actors.iter().position(|a| a.id == id && id != 0)
    }

    /// Takes somebody out of the list while `f` is busy with them, so that it can
    /// have the whole world as well. Until they are back an empty place stands
    /// in for them: number 0, nobody's team mate, no health. So whoever goes
    /// through the list in the meantime skips `id == 0`, and does not take
    /// anybody out or put anybody in before this one; at the end is fine.
    pub fn lend<R>(&mut self, i: usize, f: impl FnOnce(&mut World, &mut Actor) -> R) -> R {
        let mut a = std::mem::take(&mut self.actors[i]);
        let r = f(self, &mut a);
        debug_assert!(self.actors[i].id == 0, "somebody has taken the place of number {}", a.id);
        self.actors[i] = a;
        r
    }

    /// Advances one sixtieth of a second.
    pub fn step(&mut self, inputs: &[Input]) {
        if self.paused {
            return;
        }
        self.tick += 1;
        self.latch();
        let of = |a: &Actor| a.player.and_then(|p| inputs.get(p).copied()).unwrap_or_default();
        for a in self.actors.iter_mut().filter(|a| a.player.is_some()) {
            a.listen(of(a), self.data.tuning.buffer);
        }
        if self.hush > 0 {
            self.hush -= 1;
            // Only whoever called for silence moves in it.
            if let Some(i) = self.find(self.super_by).filter(|&i| self.actors[i].st == St::Attack) {
                self.lend(i, |w, a| w.step_actor(a, Input::default()));
            }
            return;
        }
        for i in 0..self.actors.len() {
            let inp = of(&self.actors[i]);
            self.lend(i, |w, a| w.step_actor(a, inp));
        }
        self.strikes();
        if self.events.iter().any(|e| matches!(e, Ev::Last { .. })) {
            // The page has just stood still for this blow. Once is enough.
            for a in &mut self.actors {
                a.stop = a.stop.min(1);
            }
        }
        self.step_things();
        self.step_fires();
        self.muster();
        self.separate();
        self.berth();
        self.strew();
        self.tally();
        self.furniture();
        self.step_stage();
        self.actors.retain(|a| !a.gone || a.team == 0);
        self.things.retain(|t| !t.gone);
        self.props.retain(|t| !t.gone);
    }
}

/// Ticks the attack button has to be held to be let go of as a charged blow.
const CHARGED: u32 = 34;
/// What `charge` counts from once it has been let go of, and for how many ticks
/// the blow may still come out.
pub(crate) const LOOSED: u32 = 1000;
const LOOSE_FOR: u32 = 10;
/// Whoever lets a blow go by within this many ticks of beginning to dodge has slipped it.
pub(crate) const SLIPS: u32 = 10;
/// Attack and special count as pressed together within this many ticks.
const TOGETHER: u32 = 4;

impl Actor {
    /// Remembers what a player has pressed for as long as it may still count.
    fn listen(&mut self, inp: Input, buffer: u32) {
        for (k, bit) in [btn::HIT, btn::JUMP, btn::SPECIAL, btn::DODGE, btn::SUPER].iter().enumerate() {
            self.buf[k] = if inp.pressed & bit != 0 { buffer } else { self.buf[k].saturating_sub(1) };
        }
        // Attack and special together is the super, on pads without a fifth button.
        let fresh = buffer.saturating_sub(TOGETHER);
        if self.buf[B_HIT] > fresh && self.buf[B_SPECIAL] > fresh && self.meter >= 100.0 {
            self.buf[B_SUPER] = buffer;
        }
        self.charge = if inp.held & btn::HIT != 0 {
            self.charge + 1
        } else if (1..LOOSED - 100).contains(&self.charge) {
            if self.charge > CHARGED { LOOSED } else { 0 }
        } else if self.charge >= LOOSED {
            if self.charge > LOOSED + LOOSE_FOR { 0 } else { self.charge + 1 }
        } else {
            self.charge
        };
    }
    /// How far a raised shield stands in front of a blow going `dir`.
    pub fn bulwark(&self, dir: f32) -> f32 {
        if self.guard > 0.0 && self.face * dir < 0.0 && matches!(self.st, St::Idle | St::Walk | St::Run | St::Land) { 20.0 } else { 0.0 }
    }
}

/// Whether there is floor left in front of somebody.
pub(crate) fn front(z: f32, far: f32) -> bool {
    z < far - 8.0
}

/// The height a tumbling body takes up: it turns about its middle.
pub fn lofted(v: &Actor, k: &Kit) -> (f32, f32) {
    let (mid, half) = (v.y + k.tall * 0.5, k.tall * (0.26 + 0.24 * exact::cos(v.spin.to_radians()).abs()));
    (mid - half, mid + half)
}
