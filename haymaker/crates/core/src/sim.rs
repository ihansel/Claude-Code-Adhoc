//! The world and everything that hits anything in it.

use crate::data::*;
use crate::kit::*;
use haymaker_forge::math::{clamp, Rng};
use std::collections::{BTreeMap, BTreeSet};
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
const B_HIT: usize = 0;
const B_JUMP: usize = 1;
const B_SPECIAL: usize = 2;
const B_DODGE: usize = 3;
const B_SUPER: usize = 4;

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

#[derive(Clone, Debug, Default)]
pub struct Held {
    pub item: String,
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
    pub sack: Vec<String>,
    pub barked: usize,
    pub called: usize,
    /// Ticks for which there has been nobody left but them.
    pub alone: u32,
    pub cued: usize,
    /// How many of the moves they make once they have made.
    pub vowed: usize,
    /// The last trick they played.
    pub trick: String,
    /// Ticks until they give another order to the belts because they must.
    pub signal: u32,
    pub age: u32,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Mods {
    pub stat: BTreeMap<String, f32>,
    pub flags: BTreeSet<String>,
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
            *self.stat.entry(k.clone()).or_insert(1.0) *= v;
        }
        self.flags.extend(p.flags.iter().cloned());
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
    pub tint: String,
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
    pub wield: String,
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

#[derive(Clone, Debug, Default)]
pub struct Thing {
    pub id: u32,
    pub item: String,
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub vx: f32,
    pub vy: f32,
    pub vz: f32,
    pub spin: f32,
    pub uses: u32,
    pub hp: f32,
    pub holds: String,
    /// 0/1 while in flight as somebody's missile, 9 when harmless.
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

#[derive(Clone, Debug)]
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
    Hit { x: f32, y: f32, z: f32, dir: f32, fx: String, power: f32, dmg: f32, team: u8 },
    /// The blow that ends a fight: who threw it, who took it, and where.
    Last { by: u32, who: u32, x: f32, y: f32, z: f32, boss: bool },
    Sfx(String, f32),
    Dust { x: f32, z: f32, big: bool },
    Break { x: f32, y: f32, z: f32, item: String },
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
    /// Who has a place in the super that is running: see [`crate::ring`].
    pub ringed: Vec<u32>,
    /// How many blows of it have been thrown.
    pub rung: usize,
    /// The tick somebody last began a swing at a hero.
    pub swung: u64,
    /// The tick two heroes last struck as one.
    pub duets: u64,
    /// Until this tick the ring stands further off: they have just seen what
    /// happens to people who stand near.
    pub awe: u64,
    /// How many the same hero has sent flying in one go, who, and when last.
    pub haul: (u32, u32, u64),
    /// The last way somebody went down, and how many have since one of them
    /// was knocked into the page.
    pub last_end: u8,
    pub since: u32,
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
    pub fn sfx(&mut self, n: &str, x: f32) {
        if !n.is_empty() {
            self.events.push(Ev::Sfx(n.into(), x));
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
        self.actors.iter().position(|a| a.id == id)
    }

    /// Advances one sixtieth of a second.
    pub fn step(&mut self, inputs: &[Input]) {
        if self.paused {
            return;
        }
        self.tick += 1;
        {
            let w = &mut self.run.works;
            (w.was, w.slid) = (w.ran, w.slide);
            if let Some(e) = &mut w.errand {
                e.was = e.x;
            }
        }
        for i in 0..self.actors.len() {
            if let Some(p) = self.actors[i].player {
                let inp = inputs.get(p).copied().unwrap_or_default();
                let b = self.data.tuning.buffer;
                let a = &mut self.actors[i];
                for (k, bit) in [btn::HIT, btn::JUMP, btn::SPECIAL, btn::DODGE, btn::SUPER].iter().enumerate() {
                    a.buf[k] = if inp.pressed & bit != 0 { b } else { a.buf[k].saturating_sub(1) };
                }
                // Attack and special together is the super, on pads without a fifth button.
                if a.buf[B_HIT] > b.saturating_sub(4) && a.buf[B_SPECIAL] > b.saturating_sub(4) && a.meter >= 100.0 {
                    a.buf[B_SUPER] = b;
                }
                if inp.held & btn::HIT != 0 {
                    a.charge += 1;
                } else if a.charge > 0 && a.charge < 900 {
                    a.charge = if a.charge > 34 { 1000 } else { 0 };
                } else if a.charge >= 1000 {
                    a.charge = if a.charge > 1010 { 0 } else { a.charge + 1 };
                }
            }
        }
        if self.hush > 0 {
            self.hush -= 1;
            // Only whoever called for silence moves in it.
            if let Some(i) = self.find(self.super_by).filter(|&i| self.actors[i].st == St::Attack) {
                let mut a = std::mem::take(&mut self.actors[i]);
                self.step_actor(&mut a, Input::default());
                self.actors[i] = a;
            }
            return;
        }
        for i in 0..self.actors.len() {
            let inp = self.actors[i].player.and_then(|p| inputs.get(p).copied()).unwrap_or_default();
            let mut a = std::mem::take(&mut self.actors[i]);
            self.step_actor(&mut a, inp);
            self.actors[i] = a;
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
        self.strew();
        self.tally();
        self.furniture();
        self.step_stage();
        self.actors.retain(|a| !a.gone || a.team == 0);
        self.things.retain(|t| !t.gone);
        self.props.retain(|t| !t.gone);
    }

    pub fn set_clip(&self, a: &mut Actor, name: &str) {
        let c = self.kits[a.kit].clip(name);
        if a.clip != c {
            a.clip = c;
            a.ct = 0.0;
        }
    }
    fn go(&self, a: &mut Actor, st: St, clip: &str) {
        a.st = st;
        a.t = 0;
        a.clip = self.kits[a.kit].clip(clip);
        a.ct = 0.0;
        a.brake = 0.0;
    }
    fn idle(&self, a: &mut Actor) {
        self.go(a, St::Idle, if a.team == 0 || a.mind.age < 1_000_000 { "idle" } else { "relax" });
        a.jug = 0;
        a.bowl = false;
    }

    pub fn start(&mut self, a: &mut Actor, name: &str) -> bool {
        a.mind.rush = 0.0;
        let Some(&m) = self.kits[a.kit].move_ix.get(name) else { return false };
        let mv = self.kits[a.kit].moves[m].clone();
        if mv.cost_meter > 0.0 && a.meter < mv.cost_meter {
            return false;
        }
        a.meter -= mv.cost_meter;
        if a.team == 0 {
            // Whatever they do next, they do it with the thing back in hand.
            self.recall(a);
        }
        if mv.cost_hp > 0.0 {
            // Specials are paid for in green health, never the last point.
            let c = mv.cost_hp.min(a.hp - 1.0).max(0.0);
            a.hp -= c;
            a.green += c;
        }
        a.st = St::Attack;
        a.t = 0;
        a.ct = 0.0;
        a.mv = m;
        a.clip = self.kits[a.kit].clip(&mv.clip);
        a.done.clear();
        a.safe = mv.invuln.is_some_and(|w| w[0] == 0);
        a.brake = 0.0;
        a.brace = 0.0;
        a.linked = false;
        self.sfx(&mv.sfx, a.x);
        // Whoever puts their back into it lets everybody know.
        if mv.cost_meter >= 100.0 {
            self.events.push(Ev::Cry(a.id, "cry_roar"));
        } else if mv.tell || mv.hits.iter().any(|h| h.heavy || h.react == React::Launch && h.dmg >= 8.0) {
            self.events.push(Ev::Cry(a.id, "cry_hup"));
        }
        a.charge = if a.charge >= 1000 { 0 } else { a.charge };
        if !mv.air && a.grounded() {
            a.vx *= 0.3;
            a.vz = 0.0;
        }
        if mv.tell {
            a.tell = mv.windup.max(16);
            self.events.push(Ev::Tell(a.id));
        }
        if mv.cost_meter >= 100.0 {
            self.hush = 27;
            self.super_by = a.id;
            self.events.push(Ev::Super(a.id));
        }
        true
    }

    fn step_actor(&mut self, a: &mut Actor, inp: Input) {
        if a.gone || a.id == 0 {
            return;
        }
        a.flash = a.flash.saturating_sub(1);
        a.fried = a.fried.saturating_sub(1);
        a.tell = a.tell.saturating_sub(1);
        if a.stop > 0 {
            a.stop -= 1;
            return;
        }
        a.jolt *= 0.7;
        a.inv = a.inv.saturating_sub(1);
        a.chain_t = a.chain_t.saturating_sub(1);
        if a.combo_t > 0 {
            // With nobody left to hit, the count has been read soon enough.
            if self.run.phase != crate::stage::Phase::Fight && !self.run.def.encounters.is_empty() && !self.calm {
                a.combo_t = a.combo_t.min(45);
            }
            a.combo_t -= 1;
            if a.combo_t == 0 {
                self.bank_combo(a);
            }
        }
        a.t += 1;
        let kits = self.kits.clone();
        let kit = &kits[a.kit];
        let clip = &kit.clips[a.clip];
        let g = self.data.tuning.gravity;
        if a.team == 1 && a.hp <= 0.0 && a.y <= 0.0 && matches!(a.st, St::Idle | St::Walk | St::Run | St::Land | St::Attack | St::GetUp | St::Stun) {
            // Something that was not a blow finished them. They go down all the same.
            a.hp = 0.1;
            let (by, dir) = (a.by, -a.face);
            self.wound(a, &Hit { react: React::Launch, push: 3.2, stop: 6, fx: "hit".into(), sfx: "hit_heavy".into(), ..Hit::default() }, 1.0, dir, by, 0, (a.x, 60.0, a.z));
            return;
        }
        match a.st {
            St::Idle | St::Walk | St::Run => {
                a.ct += 1.0;
                if a.team == 0 {
                    self.hero_ground(a, inp, kit);
                } else {
                    self.think(a, kit);
                }
            }
            St::Squat => {
                if a.t >= 3 {
                    a.vy = kit.def.stats.jump;
                    self.go(a, St::Air, "jump_up");
                    a.air_hits = 0;
                    self.sfx("jump", a.x);
                    self.events.push(Ev::Dust { x: a.x, z: a.z, big: false });
                }
            }
            St::Air => {
                a.ct += 1.0;
                if a.vy < 0.5 {
                    self.set_clip(a, "jump_down");
                }
                if a.team == 0 {
                    let (dx, dz) = inp.axis();
                    let top = kit.def.stats.run * 1.05 * self.data.tuning.pace;
                    a.vx = clamp(a.vx + dx * 0.17, -top, top);
                    a.vz = dz * kit.def.stats.depth * 0.7 * self.data.tuning.pace;
                    self.hero_air(a, inp, kit);
                }
                self.fall(a, g);
            }
            St::Land => {
                a.vx *= 0.6;
                if a.t >= 6 {
                    self.idle(a);
                }
            }
            St::Attack => {
                self.attacking(a, inp, kit);
                a.safe = a.st == St::Attack && kit.moves[a.mv].invuln.is_some_and(|w| (a.ct as u32) >= w[0] && (a.ct as u32) <= w[1]);
            }
            St::Hold => self.holding(a, inp, kit),
            St::Held => {
                a.ct += 1.0;
                if self.find(a.by).map(|i| self.actors[i].st).is_none_or(|s| !matches!(s, St::Hold | St::Attack)) {
                    self.idle(a);
                }
            }
            St::Thrown => {
                // Nobody has hold of anybody from inside a tin.
                if a.t > 150 || self.find(a.by).is_some_and(|i| self.actors[i].st == St::Tinned) {
                    a.st = St::Fly;
                }
            }
            St::Hit => {
                a.ct += 1.0;
                a.vx *= 0.84;
                a.vz *= 0.8;
                if a.t >= a.touch {
                    self.idle(a);
                    a.mind.cool = a.mind.cool.max(12);
                }
            }
            St::Stun => {
                a.ct += 1.0;
                a.vx *= 0.84;
                if a.t >= a.touch {
                    self.idle(a);
                }
            }
            St::Fly => {
                if a.lost && a.t < NOTICE {
                    // For a moment nothing happens. Then they look down.
                    a.vx *= 0.80;
                    a.vz = 0.0;
                    a.y = 3.0 * (a.t as f32 * 0.5).sin();
                    a.ct += 1.6;
                    return self.drift(a);
                }
                if a.lost && a.t == NOTICE {
                    self.go(a, St::Fly, "fly");
                    a.t = NOTICE + 1;
                    a.vy = 0.0;
                    a.spin_v = -0.13 * a.face;
                    self.sfx("fall", a.x);
                }
                a.spin += a.spin_v;
                let heavy = 1.0 + a.jug as f32 * self.data.tuning.juggle_weight;
                let k = self.data.tuning.air_speed;
                a.vy -= g * heavy * (0.85 + 0.15 * kit.def.stats.weight) * k;
                a.y += a.vy * k;
                if a.vx * a.cruise > a.cruise * a.cruise {
                    a.vx += (a.cruise - a.vx) * 0.15;
                }
                if a.lost {
                    a.vx *= 0.97;
                    if a.y < -SEA {
                        self.sfx("plip", a.x);
                        self.events.push(Ev::Sunk { x: a.x, z: a.z });
                        a.st = St::Dead;
                        a.gone = true;
                    }
                    return self.drift(a);
                }
                self.walls(a);
                if a.y <= 0.0 && a.vy < 0.0 && a.team == 1 && !a.boss && self.run.beyond(a.x) {
                    self.over_the_edge(a);
                    return;
                }
                // A tumbling body turns about its middle, so it lands lower.
                let floor = if a.bounced { 0.0 } else { -kit.tall * 0.36 };
                if a.y <= floor && a.vy < 0.0 {
                    self.crash(a, inp);
                }
            }
            St::Down => {
                a.vx *= 0.8;
                a.ct += 1.0;
                let dead = a.hp <= 0.0;
                if dead && self.bow_out(a) {
                    return;
                }
                if dead && a.boss && a.t == 16 {
                    self.send_for(a);
                }
                if dead && a.boss && a.t > 40 && self.run.works.errand.is_none() {
                    self.release(a, a.t - 41);
                }
                if let Some(e) = self.run.works.errand.filter(|e| dead && e.who == a.id) {
                    // Somebody is coming for them.
                    let z = self.run.def.hazards[e.n].z;
                    a.z += clamp(z - a.z, -1.4, 1.4);
                    a.t = a.t.min(40);
                } else if dead {
                    // The street is for whoever is still in it.
                    let (lies, goes) = if a.team == 0 || a.boss { (46, 30) } else { (26, 18) };
                    if a.t > lies {
                        a.fade = (a.t - lies) as f32 / goes as f32;
                        if a.t > lies + goes {
                            a.st = St::Dead;
                            a.t = 0;
                            a.gone = a.team == 1;
                        }
                    }
                } else if a.t > if a.team == 0 { self.data.tuning.floored } else if self.actors.iter().any(|o| o.id != 0 && o.id != a.id && o.team == 1 && o.alive() && !matches!(o.st, St::Down | St::Fly | St::Thrown)) { 30 } else {
                    // Nobody else is on their feet: no time to lie about.
                    12 + a.id % 3 * 8
                } {
                    self.go(a, St::GetUp, "getup");
                }
            }
            St::Reel => {
                a.vx *= 0.86;
                a.ct += 1.0;
                let (_, knees, flat) = ENDS[a.end as usize];
                let glass = a.end == GLASS;
                if a.t == knees && knees > 0 {
                    self.sfx("thud_s", a.x);
                    self.events.push(Ev::Dust { x: a.x, z: a.z, big: false });
                }
                if a.t == flat {
                    if glass {
                        self.sfx("slam", a.x);
                        self.sfx("hit_heavy", a.x);
                        self.events.push(Ev::Shake(11.0));
                        self.events.push(Ev::Splat(self.cam + 320.0 + a.face * 165.0));
                    } else {
                        self.sfx("thud", a.x);
                        self.events.push(Ev::Dust { x: a.x - a.face * if a.end == 0 { -40.0 } else { 40.0 }, z: a.z, big: true });
                        self.events.push(Ev::Shake(2.5));
                    }
                    self.fell(a);
                }
                let left = flat + if glass { 20 } else { 34 };
                if a.t > left {
                    a.fade = if glass { 0.0 } else { (a.t - left) as f32 / 26.0 };
                    if a.t > left + 26 || glass {
                        a.st = St::Dead;
                        a.t = 0;
                        a.gone = true;
                    }
                }
            }
            St::GetUp => {
                a.ct += if a.team == 0 { self.data.tuning.rise.max(0.2) } else { 1.0 };
                if a.ct as u32 >= clip.total {
                    a.inv = if a.team == 0 { 62 } else if a.boss { 24 } else { 8 };
                    self.idle(a);
                    if a.team == 0 {
                        // Room to begin again in: whoever stood over them is sent
                        // back a step, and has to think about it.
                        self.swung = self.swung.max(self.tick);
                        self.events.push(Ev::Ring { x: a.x, y: 0.0, z: a.z, r: 70.0 });
                        for o in self.actors.iter_mut().filter(|o| o.id != 0 && o.team == 1 && !o.boss && o.grounded() && o.free() && (o.x - a.x).abs() < 96.0 && (o.z - a.z).abs() < 60.0) {
                            let out = if o.x >= a.x { 1.0 } else { -1.0 };
                            o.vx = out * (110.0 - (o.x - a.x).abs()) * 0.11;
                        }
                    }
                    if a.boss {
                        // Up again, and it is personal.
                        (a.mind.cool, a.mind.think) = (0, 0);
                    }
                }
            }
            St::Dodge => {
                a.ct += 1.0;
                let k = if a.t < 14 { 1.0 } else { 0.86 };
                a.vx *= k;
                a.vz *= k;
                if a.t == 18 {
                    self.events.push(Ev::Dust { x: a.x, z: a.z, big: false });
                }
                if a.t > if a.perfect { 8 } else { 15 } && a.buf[B_HIT] > 0 && !kit.def.binds.dash.is_empty() {
                    a.buf[B_HIT] = 0;
                    if a.perfect {
                        // Behind whoever missed, and they do not know it yet.
                        if let Some(f) = self.actors.iter().filter(|f| f.id != 0 && f.team != a.team && f.alive() && (f.x - a.x).abs() < 170.0 && (f.z - a.z).abs() < 60.0).min_by_key(|f| (f.st != St::Attack, (f.x - a.x).abs() as i32)) {
                            a.face = if f.x >= a.x { 1.0 } else { -1.0 };
                            a.z += clamp(f.z - a.z, -14.0, 14.0);
                        }
                    }
                    self.start(a, &kit.def.binds.dash);
                } else if a.ct as u32 >= clip.total {
                    self.idle(a);
                }
            }
            St::Parry => {
                a.ct += 1.0;
                a.vx *= 0.7;
                if a.perfect && (a.buf[B_HIT] > 0 || a.buf[B_SPECIAL] > 0) {
                    a.perfect = false;
                    self.idle(a);
                } else if a.ct as u32 >= clip.total {
                    self.idle(a);
                }
            }
            St::Pickup => {
                a.ct += 1.0;
                a.vx = 0.0;
                if a.ct as u32 >= clip.total {
                    self.idle(a);
                }
            }
            St::Enter => self.entering(a, kit),
            St::Tinned => self.tinned(a),
            St::Dead => {
                if a.team == 0 && !a.gone && a.t > 50 && a.lives > 0 {
                    self.respawn(a);
                }
            }
            St::Pose => a.ct += 1.0,
        }
        if !matches!(a.st, St::Fly | St::Air | St::Thrown | St::Attack | St::Enter | St::Tinned) && a.y > 0.0 && a.st != St::Held {
            a.y = (a.y - 5.0).max(0.0);
        }
        if a.st != St::Thrown && a.st != St::Held {
            a.x += a.vx;
            a.z += a.vz;
            self.keep_in(a);
        }
        if a.st == St::Idle {
            a.vx *= 0.5;
            a.vz *= 0.5;
        }
    }

    /// Nothing under them. It counts as beaten, and it counts for more.
    pub(crate) fn over_the_edge(&mut self, a: &mut Actor) {
        a.lost = true;
        a.inv = 9999;
        a.item = None;
        a.y = 0.0;
        a.vy = 0.0;
        a.spin = 0.0;
        a.spin_v = 0.0;
        a.face = if a.vx >= 0.0 { -1.0 } else { 1.0 };
        a.t = 0;
        a.ct = 0.0;
        a.clip = self.kits[a.kit].clip("stun");
        self.sfx("oops", a.x);
        self.events.push(Ev::Text { x: clamp(a.x, self.cam + 70.0, self.cam + VIEW_W - 70.0), y: 128.0, z: a.z, text: "OVERBOARD!".into(), kind: 2 });
        self.events.push(Ev::Overboard(a.id));
        self.fell(a);
        if let Some(k) = self.find(a.by).filter(|k| self.actors[*k].team == 0) {
            let h = &mut self.actors[k];
            h.score += 500;
            h.meter = (h.meter + 8.0).min(100.0);
        }
    }
    fn drift(&self, a: &mut Actor) {
        a.x += a.vx;
        a.z += a.vz;
    }

    pub(crate) fn keep_in(&self, a: &mut Actor) {
        if a.st == St::Enter || a.mind.age == GONE {
            return;
        }
        if a.team == 0 || a.boss || a.st != St::Fly {
            let (lo, hi) = self.run.rim();
            a.x = clamp(a.x, lo, hi);
            if matches!(a.st, St::Down | St::Dead) || a.st == St::Reel && a.t > 10 {
                // Nobody lies on nothing: they pull their head in, unless it is
                // downhill that way.
                let head = a.x - a.face * if a.st == St::Reel && a.end == 0 { -46.0 } else { 46.0 };
                let over = if head < lo { lo - head } else { hi.min(head) - head };
                if over * self.run.hung.lean[1] > -0.12 * over.abs() {
                    a.x += clamp(over, -2.2, 2.2);
                }
            }
        }
        a.z = clamp(a.z, 0.0, self.depth());
        let (lo, hi) = (self.cam + 14.0, self.cam + VIEW_W - 14.0);
        if a.st == St::Fly {
            a.x = clamp(a.x, lo - self.run.past[0], hi + self.run.past[1]);
        } else if a.team == 0 {
            a.x = clamp(a.x, lo, hi);
        } else {
            let give = self.data.tuning.give;
            a.x = clamp(a.x, self.run.left - give - 60.0, self.run.right + give + 60.0);
            if a.boss && a.st != St::Enter && self.run.phase == crate::stage::Phase::Fight {
                // Wherever the page goes, whoever it is about is on it: the
                // presses, for one, do not reach beyond it.
                a.x += clamp(clamp(a.x, lo + 16.0, hi - 16.0) - a.x, -6.0, 6.0);
            }
        }
    }

    // ---- players -------------------------------------------------------------

    fn hero_ground(&mut self, a: &mut Actor, inp: Input, kit: &Kit) {
        let b = &kit.def.binds;
        let (dx, dz) = inp.axis();
        if self.common_cancels(a, inp, kit) {
            return;
        }
        if a.buf[B_JUMP] > 0 {
            a.buf[B_JUMP] = 0;
            a.vx = dx * self.data.tuning.pace * if a.st == St::Run { kit.def.stats.run } else { kit.def.stats.walk * 1.15 };
            a.vz = 0.0;
            self.go(a, St::Squat, "crouch");
            self.set_clip(a, "land");
            return;
        }
        if a.buf[B_HIT] > 0 {
            a.buf[B_HIT] = 0;
            if self.try_pickup(a) {
                return;
            }
            if a.st == St::Run {
                if self.start(a, &b.dash) {
                    return;
                }
            }
            if dx != 0.0 {
                a.face = dx;
            }
            self.next_strike(a, inp, kit);
            return;
        }
        if a.charge >= 1000 && !b.charge.is_empty() && a.item.is_none() {
            a.charge = 0;
            self.start(a, &b.charge);
            return;
        }
        // Walk, and run on a double tap.
        if inp.pressed & (btn::LEFT | btn::RIGHT) != 0 && dx != 0.0 {
            if a.tap.0 == dx && a.tap.1 > 0 {
                a.st = St::Run;
                a.t = 0;
                self.events.push(Ev::Dust { x: a.x, z: a.z, big: false });
            }
            a.tap = (dx, 15);
        }
        a.tap.1 = a.tap.1.saturating_sub(1);
        // Nobody strolls down an empty street with the next fight in sight.
        let jog = self.data.tuning.jog;
        a.stroll = if self.run.phase == crate::stage::Phase::Roam && a.st == St::Walk && dx == a.face && dz == 0.0 { a.stroll + 1 } else { 0 };
        if jog > 0 && a.stroll > jog {
            a.st = St::Run;
            a.t = 0;
            a.stroll = 0;
            self.events.push(Ev::Dust { x: a.x, z: a.z, big: false });
        }
        let sp = a.mods.get("speed") * self.data.tuning.pace;
        if a.st == St::Run && dx != a.face {
            // Nobody stops dead. The heels dig in, and whatever is pressed
            // next still happens at once.
            a.st = if dx == 0.0 { St::Idle } else { St::Walk };
            a.brake = a.vx;
            if dx == 0.0 {
                self.set_clip(a, "skid");
            }
            self.sfx("skid", a.x);
            self.events.push(Ev::Dust { x: a.x + a.face * 16.0, z: a.z, big: false });
        }
        a.brake *= self.data.tuning.skid;
        if a.brake.abs() < 0.3 {
            a.brake = 0.0;
        }
        if a.st == St::Run {
            a.vx = dx * kit.def.stats.run * sp;
            a.vz = dz * kit.def.stats.depth * 1.25 * sp;
            self.set_clip(a, "run");
            if a.t % 14 == 0 {
                self.sfx("step", a.x);
                self.events.push(Ev::Dust { x: a.x - a.face * 14.0, z: a.z, big: false });
            }
        } else if dx != 0.0 || dz != 0.0 {
            a.st = St::Walk;
            if dx != 0.0 {
                a.face = dx;
            }
            a.vx = dx * kit.def.stats.walk * sp;
            if a.brake * dx < 0.0 {
                // Turned on the run: the ground comes along for a step.
                a.vx += a.brake;
            }
            a.vz = dz * kit.def.stats.depth * sp;
            self.set_clip(a, "walk");
            self.try_clinch(a, dx, kit);
        } else if kit.clip_ix.get("skid") == Some(&a.clip) && (a.ct as u32) < kit.clips[a.clip].total {
            a.st = St::Idle;
            a.vx = a.brake;
            a.vz = 0.0;
            a.touch = 0;
            if a.ct as u32 == 5 {
                self.events.push(Ev::Dust { x: a.x + a.face * 18.0, z: a.z, big: false });
            }
        } else {
            a.st = St::Idle;
            a.vx = 0.0;
            a.vz = 0.0;
            a.touch = 0;
            self.set_clip(a, "idle");
        }
        self.scoop(a);
    }

    /// Dodge, parry, special and super: the buttons that work almost anywhere.
    fn common_cancels(&mut self, a: &mut Actor, inp: Input, kit: &Kit) -> bool {
        let b = &kit.def.binds;
        let (dx, dz) = inp.axis();
        if a.buf[B_SUPER] > 0 && a.meter >= 100.0 && !b.superm.is_empty() {
            a.buf = [0; 5];
            if dx != 0.0 {
                a.face = dx;
            }
            return self.start(a, &b.superm);
        }
        if a.buf[B_SPECIAL] > 0 {
            a.buf[B_SPECIAL] = 0;
            let n = if dx != 0.0 && !b.special_dir.is_empty() {
                a.face = dx;
                &b.special_dir
            } else {
                &b.special
            };
            return self.start(a, n);
        }
        if a.buf[B_DODGE] > 0 {
            a.buf[B_DODGE] = 0;
            a.perfect = false;
            if dx == 0.0 && dz == 0.0 {
                self.go(a, St::Parry, "parry");
                self.sfx("whoosh_s", a.x);
                a.vx = 0.0;
                a.vz = 0.0;
            } else {
                if dx != 0.0 {
                    a.face = dx;
                }
                let long = dx != 0.0;
                self.go(a, St::Dodge, if long { "dodge" } else { "sidestep" });
                a.vx = dx * 4.3;
                a.vz = dz * if long { 1.6 } else { 3.0 };
                a.inv = self.data.tuning.dodge_invuln;
                self.sfx("dodge", a.x);
                self.events.push(Ev::Dust { x: a.x, z: a.z, big: false });
            }
            return true;
        }
        false
    }

    fn hero_air(&mut self, a: &mut Actor, inp: Input, kit: &Kit) {
        let b = &kit.def.binds;
        if a.buf[B_HIT] > 0 && a.air_hits < 2 {
            a.buf[B_HIT] = 0;
            a.air_hits += 1;
            let (dx, dz) = inp.axis();
            if dx != 0.0 {
                a.face = dx;
            }
            let n = if dz > 0.0 && !b.air_down.is_empty() {
                &b.air_down
            } else if a.vx.abs() < 0.9 && !b.air_neutral.is_empty() {
                &b.air_neutral
            } else {
                &b.air
            };
            self.start(a, n);
        } else if a.buf[B_SPECIAL] > 0 && !b.special_air.is_empty() {
            a.buf[B_SPECIAL] = 0;
            self.start(a, &b.special_air);
        }
    }

    /// Picks the next link of the ground chain.
    fn next_strike(&mut self, a: &mut Actor, inp: Input, kit: &Kit) {
        let b = &kit.def.binds;
        let (dx, dz) = inp.axis();
        if let Some(h) = &a.item {
            let style = self.data.items.get(&h.item).map(|i| i.style.clone()).unwrap_or_default();
            let n = if dz < 0.0 && !b.toss.is_empty() {
                &b.toss
            } else if style == "stab" && !b.stab.is_empty() {
                &b.stab
            } else {
                &b.swing
            };
            self.start(a, &n.clone());
            return;
        }
        // Someone right behind gets the back attack.
        if dx == 0.0 && a.chain == 0 && !b.back.is_empty() {
            let near = |s: f32| self.foes().any(|f| f.hittable() && (f.x - a.x) * s * a.face > 0.0 && (f.x - a.x).abs() < 46.0 && (f.z - a.z).abs() < 13.0 && f.grounded());
            if near(-1.0) && !near(1.0) {
                self.start(a, &b.back);
                return;
            }
        }
        let i = if a.chain_t > 0 { a.chain.min(b.chain.len().saturating_sub(1)) } else { 0 };
        let last = i + 1 >= b.chain.len();
        let n = if last && dz != 0.0 && !b.finish_lift.is_empty() {
            &b.finish_lift
        } else if last && dx != 0.0 && !b.finish_push.is_empty() {
            &b.finish_push
        } else {
            match b.chain.get(i) {
                Some(n) => n,
                None => return,
            }
        };
        if self.start(a, n) {
            a.chain = i;
        }
    }

    /// Lets go of a line, and has it home at once.
    fn recall(&mut self, a: &Actor) {
        for t in &mut self.things {
            let own = t.team == a.team && t.owner == a.id && !t.item.is_empty();
            t.gone |= own && self.data.items.get(&t.item).is_some_and(|d| d.reels);
        }
    }

    /// The cast is over and the line is still out: they stand and haul. A
    /// dodge, a special or a jump lets go of it.
    fn tend(&mut self, a: &mut Actor, inp: Input, kit: &Kit) {
        a.vx *= 0.7;
        a.vz *= 0.7;
        a.ct += 1.0;
        let line = self.things.iter().find(|t| t.owner == a.id && t.team == a.team && !t.gone && self.data.items.get(&t.item).is_some_and(|d| d.reels));
        let Some(home) = line.map(|t| t.hook == BACK && t.load == 0) else {
            self.idle(a);
            return self.hero_ground(a, inp, kit);
        };
        if a.t > 220 || a.buf[B_JUMP] > 0 {
            self.recall(a);
        } else if home && a.buf[B_HIT] > 0 {
            // It is only the rope now, and somebody is in a hurry.
            self.idle(a);
            self.hero_ground(a, inp, kit);
        } else if a.ct > 3.0 {
            self.common_cancels(a, inp, kit);
        }
    }

    /// Down the line, feet first. The clip waits, one tick short of the blow,
    /// until there is somebody to land it on.
    fn ride(&mut self, a: &mut Actor, n: usize, kit: &Kit) {
        let mv = &kit.moves[a.mv];
        let at = mv.hits.first().map_or(0, |h| h.at) as f32;
        a.ct = (a.ct + mv.speed.max(0.2)).min(at - 1.0);
        let Some(k) = self.find(self.things[n].hook).filter(|k| self.actors[*k].alive() && a.t < 60) else {
            self.things[n].gone = true;
            return;
        };
        let mut b = a.clone();
        b.ct = at;
        let foot = mv.hits.first().and_then(|h| self.knuckle(&b, h)).map_or(40.0, |p| (p[0] - a.x) * a.face);
        let v = &self.actors[k];
        a.face = if v.x >= a.x { 1.0 } else { -1.0 };
        let left = (v.x - a.x) * a.face - v.bulwark(a.face) - foot - 4.0;
        // Off the ground with a jerk, then as fast as he can be reached.
        let fast = (a.t as f32 * 2.6).min(self.data.items[&self.things[n].item].home);
        (a.vx, a.vy) = (0.0, 0.0);
        a.x += a.face * clamp(left, 0.0, fast);
        a.vz = clamp((v.z + 1.0 - a.z) * 0.3, -4.0, 4.0);
        a.y += (20.0 - a.y) * 0.22;
        a.inv = 2;
        if a.t % 5 == 0 {
            self.events.push(Ev::Dust { x: a.x - a.face * 20.0, z: a.z, big: false });
        }
        if left <= fast {
            a.ct = at - 0.01;
            a.vz = 0.0;
            a.vy = 0.6;
        }
    }

    fn attacking(&mut self, a: &mut Actor, inp: Input, kit: &Kit) {
        let mv = &kit.moves[a.mv];
        if a.team == 0 && mv.shot.is_some() && kit.clip_ix.get("haul") == Some(&a.clip) {
            return self.tend(a, inp, kit);
        }
        if let Some(n) = self.things.iter().position(|t| t.pull && t.owner == a.id && !t.gone) {
            if a.ct < mv.hits.first().map_or(0, |h| h.at) as f32 - 0.5 {
                return self.ride(a, n, kit);
            }
        }
        let sp = if mv.speed > 0.0 { mv.speed } else { 1.0 } * if a.team == 0 { self.data.tuning.tempo } else { self.data.tuning.enemy_tempo };
        // The wind-up holds the first pose: that is the player's warning.
        // It goes to the deepest one in the clip, and there it waits.
        let cocked = kit.cocked[a.mv];
        let windup = mv.windup + if mv.windup > 0 { (cocked / sp) as u32 } else { 0 };
        let (t0, t1) = if a.t <= windup {
            let u = (a.t as f32 / (windup as f32 * 0.6).clamp(3.0, 12.0)).min(1.0);
            (0.0, 0.5 + cocked * (1.0 - (1.0 - u) * (1.0 - u)))
        } else {
            (if a.t == windup + 1 { 0.0 } else { a.ct }, a.ct + sp)
        };
        a.ct = t1;
        let clip = &kit.clips[a.clip];
        let over = |at: u32| t0 < at as f32 && t1 >= at as f32 || at == 0 && a.t == 1;
        if a.t <= windup {
            a.vx *= 0.7;
            a.vz *= 0.7;
            a.brace = a.t as f32 / windup as f32;
            if a.mind.rush > 0.0 {
                // At a run under the warning, but not after anybody: the last
                // of it is in a straight line, and whoever steps aside is safe.
                let left = (windup + 1 - a.t).max(1) as f32;
                let v = (a.mind.rush / left).min(9.5);
                a.mind.rush -= v;
                a.vx = a.face * v;
                if let Some(o) = self.find(a.mind.target).map(|i| &self.actors[i]).filter(|_| left > 6.0) {
                    a.vz = clamp((o.z - a.z) / (left - 5.0), -3.6, 3.6);
                }
            }
            if a.t == 4 && a.team == 1 && !mv.tell {
                // A spark on the fist that is coming.
                let mut b = a.clone();
                b.ct = cocked;
                let [x, y] = mv.hits.first().and_then(|h| self.knuckle(&b, h)).unwrap_or([a.x, a.y + kit.tall * 0.8]);
                // Above the head: the fist is behind somebody as often as not.
                self.events.push(Ev::Warn { x: x * 0.4 + a.x * 0.6, y: y.max(a.y + kit.tall + 6.0), z: a.z });
            }
            return;
        }
        a.brace = 0.0;
        for (n, c) in mv.cues.iter().enumerate() {
            if over(c.at) {
                self.sfx(&c.sfx, a.x);
                if !c.say.is_empty() {
                    self.events.push(Ev::Say { by: a.id, n, text: c.say.clone(), loud: if c.loud > 0.0 { c.loud } else { 1.0 } });
                }
                if let Some(s) = c.shot {
                    self.events.push(Ev::Shot(a.id, s));
                }
                if c.turn {
                    a.face = -a.face;
                }
                if !c.raise.is_empty() {
                    self.raise_by(&c.raise, a.id);
                }
                if !c.wield.is_empty() {
                    // Whatever hung from the old one does not come along.
                    let old = if a.wield.is_empty() { &self.kits[a.kit].def.wields } else { &a.wield };
                    if let Some(h) = self.data.items.get(old).and_then(|d| d.hangs.as_ref()) {
                        self.events.push(Ev::Break { x: a.x + c.burn[0] * a.face, y: 14.0, z: a.z + 2.0, item: h.item.clone() });
                    }
                    a.wield = c.wield.clone();
                }
                if c.burn[2] > 0.0 {
                    let x = a.x + c.burn[0] * a.face;
                    self.fires.push(Fire { x, z: a.z, r: c.burn[1], ttl: c.burn[2] as u32, team: a.team });
                    self.events.push(Ev::Burst { x, y: 8.0, z: a.z, r: c.burn[1] });
                }
                if c.hold > 0 {
                    self.hush = self.hush.max(c.hold);
                    self.super_by = a.id;
                }
                match c.fx.as_str() {
                    "" => {}
                    "dust" => self.events.push(Ev::Dust { x: a.x, z: a.z, big: true }),
                    "quake" => {
                        self.events.push(Ev::Ring { x: a.x + a.face * 34.0, y: 0.0, z: a.z, r: 90.0 });
                        self.events.push(Ev::Shake(7.0));
                    }
                    "burst" => self.events.push(Ev::Burst { x: a.x, y: 60.0, z: a.z, r: 60.0 }),
                    _ => {}
                }
            }
        }
        let ct = a.ct as u32;
        let mut gliding = false;
        for g in &mv.glide {
            if ct >= g.at && ct < g.to {
                gliding = true;
                a.vx = g.vx * a.face;
                if g.vy != 0.0 && over(g.at.max(1)) {
                    a.vy = g.vy;
                    a.y = a.y.max(0.1);
                }
                if g.home > 0.0 {
                    let tz = if a.team == 0 { self.near_foe(a, 180.0).map(|i| self.actors[i].z) } else { self.find(a.mind.target).map(|i| self.actors[i].z) };
                    if let Some(z) = tz {
                        a.vz = clamp((z - a.z) * 0.12, -g.home, g.home);
                    }
                }
            }
        }
        let airborne = a.y > 0.0;
        if !airborne && mv.throw.is_none() && mv.cost_meter == 0.0 {
            // Whoever has been sent back by the last blow is followed by the next:
            // a chain that has begun does not fall short of them.
            let (far, fast) = if a.team == 0 && a.chain > 0 { (92.0, 17.0) } else if a.team == 0 { (60.0, 9.0) } else { (34.0, 6.0) };
            if a.linked && mv.hits.len() == 1 && matches!(mv.hits[0].joint, Joint::Item | Joint::Butt) {
                a.vx *= 0.35;
            } else if let Some(h) = mv.hits.first().filter(|h| !matches!(h.joint, Joint::Around | Joint::Item | Joint::Butt)) {
                if a.linked && mv.hits.len() == 1 {
                    // The blow has landed: the weight stops here and goes on in him.
                    a.vx *= 0.35;
                } else if let Some(d) = self.ahead(a, 140.0) {
                    let mut b = a.clone();
                    b.ct = h.at as f32 + 1.0;
                    let want = self.knuckle(&b, h).map(|t| (t[0] - a.x) * a.face).unwrap_or(d) + 6.0;
                    let ticks = ((h.at as f32 - a.ct) / sp).max(1.0);
                    if ct <= h.at && d > want && d - want < far {
                        a.vx = a.face * (a.vx * a.face).max(((d - want) / ticks).min(fast));
                        gliding = true;
                    } else if d < want * 0.8 {
                        a.vx *= 0.25;
                    }
                }
            }
        }
        // A long weapon keeps its distance, but not a distance it cannot cover.
        if !airborne && a.team == 0 && mv.throw.is_none() && mv.cost_meter == 0.0 && !gliding && !a.linked {
            if let Some(h) = mv.hits.first().filter(|h| matches!(h.joint, Joint::Item | Joint::Butt) && ct <= h.at) {
                if let Some(d) = self.ahead(a, 200.0) {
                    let mut b = a.clone();
                    b.ct = h.at as f32 + 1.0;
                    let want = self.knuckle(&b, h).map_or(d, |t| (t[0] - a.x) * a.face) + h.r * 0.5;
                    if d > want && d - want < 56.0 {
                        a.vx = a.face * ((d - want) / ((h.at as f32 - a.ct) / sp).max(1.0)).min(7.0);
                        gliding = true;
                    }
                }
            }
        }
        // A blow for all round needs them in the round: a step towards the
        // nearest, if there is one within a step.
        if !airborne && a.team == 0 && mv.throw.is_none() && mv.cost_meter == 0.0 && !gliding && !a.linked {
            if let Some(h) = mv.hits.first().filter(|h| matches!(h.joint, Joint::Around) && ct <= h.to) {
                if let Some(d) = self.ahead(a, h.r + 64.0).filter(|d| *d > h.r * 0.75) {
                    a.vx = a.face * ((d - h.r * 0.75) / ((h.to as f32 - a.ct) * 0.7 / sp).max(1.0)).min(6.0);
                    gliding = true;
                }
            }
        }
        // Off the ground they drift that way as well, but only so far.
        if airborne && a.team == 0 && !gliding && !a.linked && mv.cost_meter == 0.0 {
            if let Some(h) = mv.hits.first().filter(|h| ct <= h.to) {
                if let Some(d) = self.ahead(a, 130.0) {
                    let want = if matches!(h.joint, Joint::Around) { h.r * 0.7 } else { self.knuckle(a, h).map_or(d, |t| ((t[0] - a.x) * a.face).max(12.0)) };
                    let need = clamp((d - want) * 0.16, 0.0, 3.4);
                    let now = a.vx * a.face;
                    if now < need {
                        a.vx = a.face * (now + (need - now).min(0.7));
                    }
                }
            }
        }
        if !gliding && !airborne {
            a.vx *= 0.72;
            a.vz *= 0.7;
        }
        if airborne {
            // A hit in the air holds you up for a moment.
            let g = self.data.tuning.gravity * if a.linked && a.vy < 1.0 { 0.55 } else { 1.0 };
            let k = self.data.tuning.air_speed;
            a.vy -= g * k;
            a.y += a.vy * k;
            if a.y <= 0.0 && a.vy < 0.0 {
                a.y = 0.0;
                a.vy = 0.0;
                self.sfx("land", a.x);
                self.events.push(Ev::Dust { x: a.x, z: a.z, big: false });
                if mv.air {
                    self.go(a, St::Land, "land");
                    return;
                }
                if mv.land > 0 {
                    // Feet down: whoever was holding their breath lets it go.
                    a.ct = a.ct.max(mv.land as f32);
                    self.hush = 0;
                }
            } else if mv.land > 0 {
                a.ct = a.ct.min(mv.land as f32 - 0.5);
            }
        }
        if let Some(s) = &mv.shot {
            if over(s.at) {
                self.shoot(a, s, kit);
            }
        }
        if let Some(th) = &mv.throw {
            self.carry_throw(a, th, t0, t1);
        } else if let Some(i) = self.find(a.victim).filter(|i| self.actors[*i].st == St::Held && self.actors[*i].by == a.id && self.actors[*i].stop == 0) {
            let mut v = std::mem::take(&mut self.actors[i]);
            self.pin(a, &mut v);
            self.actors[i] = v;
        }
        let end = ct >= clip.total;
        let last_hit = mv.hits.iter().map(|h| h.to).max().unwrap_or(0);
        if a.team == 0 && mv.throw.is_none() {
            let can = if mv.cancel > 0 { mv.cancel } else { last_hit + 2 };
            if a.linked && ct >= can {
                let chain = &kit.def.binds.chain;
                let is_chain = a.item.is_none() && chain.get(a.chain).is_some_and(|n| kit.move_ix.get(n) == Some(&a.mv));
                if a.buf[B_HIT] > 0 && is_chain && a.chain + 1 < chain.len() && !airborne {
                    a.buf[B_HIT] = 0;
                    a.chain += 1;
                    a.chain_t = 2;
                    let (dx, _) = inp.axis();
                    if dx != 0.0 {
                        a.face = dx;
                    }
                    self.next_strike(a, inp, kit);
                    return;
                }
                if a.buf[B_HIT] > 0 && a.item.is_some() && !airborne {
                    a.buf[B_HIT] = 0;
                    self.next_strike(a, inp, kit);
                    return;
                }
                if a.buf[B_HIT] > 0 && airborne && a.air_hits < 3 {
                    a.air_hits = a.air_hits.min(1);
                    self.hero_air(a, inp, kit);
                    if a.t == 0 {
                        return;
                    }
                }
                if a.buf[B_JUMP] > 0 && !airborne {
                    // Jump-cancel out of anything that landed: launchers want following.
                    a.buf[B_JUMP] = 0;
                    let (dx, _) = inp.axis();
                    a.vx = dx * kit.def.stats.walk * 1.3 * self.data.tuning.pace;
                    self.go(a, St::Squat, "land");
                    return;
                }
            }
            let special = mv.cost_hp > 0.0 || mv.cost_meter > 0.0;
            if !airborne && !special && ((a.linked && ct > mv.hits.first().map(|h| h.at).unwrap_or(0) + 1) || (last_hit > 0 && ct > last_hit + 3)) && self.common_cancels(a, inp, kit) {
                return;
            }
        }
        if end && a.team == 0 && a.y <= 0.0 && mv.shot.is_some() && self.things.iter().any(|t| t.owner == a.id && t.team == 0 && !t.gone && self.data.items.get(&t.item).is_some_and(|d| d.reels)) {
            a.t = 1;
            return self.set_clip(a, "haul");
        }
        if end {
            if a.linked && a.team == 0 && kit.def.binds.chain.get(a.chain).is_some_and(|n| kit.move_ix.get(n) == Some(&a.mv)) && a.chain + 1 < kit.def.binds.chain.len() {
                a.chain += 1;
                a.chain_t = self.data.tuning.chain_window;
            } else {
                a.chain = 0;
            }
            if a.y > 0.0 {
                self.go(a, St::Air, "jump_down");
            } else if self.find(a.victim).is_some_and(|i| self.actors[i].st == St::Held && self.actors[i].by == a.id && self.actors[i].alive()) {
                self.go(a, St::Hold, "clinch");
            } else if mv.spent > 0 && !a.linked {
                // All of that for nothing: now it is somebody else's turn.
                self.go(a, St::Stun, "stun");
                a.touch = mv.spent;
                a.vx = 0.0;
                self.events.push(Ev::Dust { x: a.x, z: a.z, big: false });
            } else {
                self.idle(a);
            }
        }
    }

    fn fall(&mut self, a: &mut Actor, g: f32) {
        let k = self.data.tuning.air_speed;
        a.vy -= g * k;
        a.y += a.vy * k;
        if a.y <= 0.0 && a.vy < 0.0 {
            a.y = 0.0;
            a.vy = 0.0;
            self.go(a, St::Land, "land");
            self.sfx("land", a.x);
            self.events.push(Ev::Dust { x: a.x, z: a.z, big: false });
        }
    }

    /// How far off the nearest enemy in front stands, if there is one to hit.
    fn ahead(&self, a: &Actor, r: f32) -> Option<f32> {
        let z = self.data.tuning.depth_range;
        self.actors.iter().filter(|f| f.id != 0 && f.team != a.team && f.alive() && f.y < 90.0 && f.inv == 0 && f.st != St::Down && (f.z - a.z).abs() < z).map(|f| (f.x - a.x) * a.face - f.bulwark(a.face)).filter(|d| *d > 0.0 && *d < r).min_by(f32::total_cmp)
    }
    fn near_foe(&self, a: &Actor, r: f32) -> Option<usize> {
        let mut best = (r, None);
        for (i, f) in self.actors.iter().enumerate() {
            if f.id != 0 && f.team != a.team && f.alive() {
                let d = (f.x - a.x).abs() + (f.z - a.z).abs() * 1.5;
                if d < best.0 {
                    best = (d, Some(i));
                }
            }
        }
        best.1
    }

    // ---- holds ------------------------------------------------------------------

    fn try_clinch(&mut self, a: &mut Actor, dx: f32, kit: &Kit) {
        if a.item.is_some() || kit.def.binds.throw_fwd.is_empty() {
            return;
        }
        let hit = self.actors.iter().position(|f| {
            f.id != 0
                && f.team != a.team
                && f.alive()
                && !f.untouchable()
                && f.grounded()
                // Not through a shield, but round the back of it.
                && (f.guard <= 0.0 || f.face * dx > 0.0 || f.st == St::Stun)
                && self.kits[f.kit].def.stats.grab
                && matches!(f.st, St::Idle | St::Walk | St::Run | St::Hit | St::Stun)
                && (f.x - a.x) * dx > 0.0
                && (f.x - a.x).abs() < 25.0 + self.kits[f.kit].half * 0.5
                && (f.z - a.z).abs() < 9.0
        });
        let Some(i) = hit else {
            a.touch = 0;
            return;
        };
        a.touch += 1;
        if a.touch < 5 {
            return;
        }
        a.touch = 0;
        a.victim = self.actors[i].id;
        a.pummels = 0;
        a.vx = 0.0;
        a.vz = 0.0;
        self.go(a, St::Hold, "clinch");
        self.sfx("grab", a.x);
        let mut v = std::mem::take(&mut self.actors[i]);
        v.by = a.id;
        v.vx = 0.0;
        v.vz = 0.0;
        v.mind.slot = false;
        self.go(&mut v, St::Held, if kit.def.binds.hoist > 0.0 { "dangle" } else { "held" });
        self.pin(a, &mut v);
        self.actors[i] = v;
        self.events.push(Ev::Hit { x: a.x + a.face * 18.0, y: 78.0, z: a.z + 1.0, dir: a.face, fx: "grab".into(), power: 0.2, dmg: 0.0, team: 0 });
    }

    fn pin(&self, a: &Actor, v: &mut Actor) {
        let (k, q) = (&self.kits[a.kit], &self.kits[v.kit]);
        // A fist in the collar, and as far off as the arm behind it reaches: a
        // blow that pulls the arm in pulls them in with it.
        let hand = k.clips[a.clip].at(a.ct).hand_l[0] as f32;
        let gap = clamp(hand + q.clips[q.clip("held")].at(0.0).head[0] as f32 * 0.5 + 6.0, 30.0, 92.0);
        let was = (v.x - a.x) * a.face;
        v.x = a.x + a.face * (was + clamp(gap - was, -6.0, 6.0));
        v.z = a.z - 0.5;
        v.y = 0.0;
        v.face = -a.face;
    }

    fn holding(&mut self, a: &mut Actor, inp: Input, kit: &Kit) {
        a.ct += 1.0;
        let Some(i) = self.find(a.victim) else {
            self.idle(a);
            return;
        };
        if self.actors[i].st != St::Held || !self.actors[i].alive() {
            self.idle(a);
            return;
        }
        let b = &kit.def.binds;
        let (dx, _) = inp.axis();
        let mut v = std::mem::take(&mut self.actors[i]);
        self.pin(a, &mut v);
        self.actors[i] = v;
        if a.buf[B_HIT] > 0 {
            a.buf[B_HIT] = 0;
            let n = if dx == a.face {
                &b.throw_fwd
            } else if dx == -a.face && !b.throw_back.is_empty() {
                &b.throw_back
            } else if a.pummels >= 2 {
                &b.throw_fwd
            } else {
                a.pummels += 1;
                &b.pummel
            };
            let throwing = self.kits[a.kit].move_ix.get(n).is_some_and(|m| self.kits[a.kit].moves[*m].throw.is_some());
            if self.start(a, n) && throwing {
                self.actors[i].st = St::Thrown;
                self.actors[i].t = 0;
                self.actors[i].clip = self.kits[self.actors[i].kit].clip("held");
            }
            return;
        }
        if a.buf[B_JUMP] > 0 || a.buf[B_SPECIAL] > 0 || a.buf[B_DODGE] > 0 || a.t > 130 {
            // Let go, with a shove.
            let id = self.actors[i].id;
            self.actors[i].vx = a.face * 2.4;
            self.actors[i].touch = 14;
            self.actors[i].st = St::Hit;
            self.actors[i].t = 0;
            let _ = id;
            self.idle(a);
        }
    }

    fn carry_throw(&mut self, a: &mut Actor, th: &Throw, t0: f32, t1: f32) {
        let t = t1;
        if th.net[1] > 0.0 && t0 < th.net[0] && t >= th.net[0] {
            // Everybody goes in, but for those nobody lifts.
            let kits = self.kits.clone();
            for v in self.actors.iter_mut().filter(|v| v.id != 0 && v.team != a.team && v.alive() && kits[v.kit].def.stats.grab) {
                if (v.x - a.x).abs() < th.net[1] && !matches!(v.st, St::Enter | St::Pose | St::Dead) && !v.lost {
                    (v.st, v.by, v.t, v.stop, v.jug) = (St::Thrown, a.id, 0, 0, 0);
                    // How far from the middle of it all they were.
                    v.touch = ((v.x - a.x) * a.face + 2000.0) as u32;
                }
            }
        }
        if let Some(z) = th.onto_belt.then(|| self.near_belt(a.x, a.z)).flatten().filter(|_| t < th.release as f32) {
            a.z += clamp(z - a.z, -1.5, 1.5);
        }
        let bag: Vec<usize> = (0..self.actors.len()).filter(|i| self.actors[*i].st == St::Thrown && self.actors[*i].by == a.id && self.actors[*i].id != 0).collect();
        let Some(&i) = bag.first() else { return };
        let tr = &th.track;
        let (mut x, mut y, mut s) = tr.first().map(|k| (k[1], k[2], k[3])).unwrap_or((24.0, 0.0, 0.0));
        for w in tr.windows(2) {
            if t >= w[0][0] {
                let k = clamp((t - w[0][0]) / (w[1][0] - w[0][0]).max(1.0), 0.0, 1.0);
                x = w[0][1] + (w[1][1] - w[0][1]) * k;
                y = w[0][2] + (w[1][2] - w[0][2]) * k;
                s = w[0][3] + (w[1][3] - w[0][3]) * k;
            }
        }
        // From wherever he was held, not from a mark on the floor.
        if let ([p, q, ..], true) = (&tr[..], th.net[1] == 0.0) {
            let was = (self.actors[i].x - a.x) * a.face;
            if t0 <= 0.0 {
                a.touch = clamp(was - p[1], 0.0, 40.0) as u32;
            }
            x += a.touch as f32 * (1.0 - clamp((t - p[0]) / (q[0] - p[0]).max(1.0), 0.0, 1.0));
        }
        let kits = self.kits.clone();
        let mods = (a.mods.get("throw"), a.mods.has("blast_throw"), self.data.tuning.hero_damage);
        let freed = t0 < th.release as f32 && t >= th.release as f32;
        for (n, &i) in bag.iter().enumerate() {
            let v = &mut self.actors[i];
            v.t = 0;
            (v.x, v.y, v.z, v.spin) = (a.x + a.face * x, y, a.z - 0.5, s);
            if th.net[1] > 0.0 {
                // Drawn together first, then a heap of them, all ways up.
                let k = clamp((t - th.net[0]) / (tr.first().map_or(0.0, |k| k[0]) - th.net[0]).max(1.0), 0.0, 1.0);
                let from = v.touch as f32 - 2000.0;
                let lay = [[0.0, 0.0, 0.0], [-15.0, 7.0, 38.0], [14.0, 9.0, -44.0], [-3.0, 22.0, 82.0], [-22.0, 24.0, -20.0], [18.0, 28.0, 130.0], [2.0, 38.0, -100.0]][n % 7];
                let to = x + lay[0];
                v.x = a.x + a.face * (from + (to - from) * k * k);
                v.y = y + lay[1] * k;
                v.z = a.z - 1.0 - (n % 3) as f32 * 2.0;
                v.spin = (s + lay[2]) * k;
            }
            v.face = -a.face;
            if th.net[1] > 0.0 || th.sweep {
                let (lo, hi) = self.run.rim();
                v.x = clamp(v.x, lo.max(self.cam + 16.0), hi.min(self.cam + VIEW_W - 16.0));
            }
            v.clip = kits[v.kit].clip(if s.abs() > 8.0 || y > 6.0 { "tumble" } else if th.net[1] > 0.0 { "hauled" } else { "held" });
            if freed {
                v.st = St::Fly;
                v.vx = a.face * th.vx * if n % 2 == 1 { 0.6 } else { 1.0 };
                v.vy = th.vy + (n % 4) as f32 * 0.5;
                v.spin_v = if th.vx.abs() > 2.0 { 17.0 } else { 6.0 };
                v.bowl = true;
                v.bounced = false;
                v.by = a.id;
                v.jug = 1;
                v.land_dmg = th.dmg * if a.team == 0 { mods.0 * mods.2 } else { self.data.tuning.enemy_damage };
                v.quake = if n == 0 { th.quake.max(if mods.1 { 70.0 } else { 0.0 }) } else { 0.0 };
                v.clip = kits[v.kit].clip("tumble");
                let mut v = std::mem::take(&mut self.actors[i]);
                self.lay(&mut v, 1.0, 60.0);
                self.actors[i] = v;
            }
        }
        if th.sweep {
            let (x, y, z) = (self.actors[i].x, self.actors[i].y, self.actors[i].z);
            self.mow(x, y, z, if x >= a.x { 1.0 } else { -1.0 }, self.actors[i].id, a.id, a.team);
        }
        if freed {
            a.linked = true;
            self.sfx("whoosh", a.x);
        }
    }

    /// Something heavy goes by, and whoever of the other side stands there is
    /// bowled over.
    #[allow(clippy::too_many_arguments)]
    fn mow(&mut self, x: f32, y: f32, z: f32, dir: f32, but: u32, by: u32, team: u8) {
        for k in 0..self.actors.len() {
            let v = &self.actors[k];
            if v.id == 0 || v.id == but || v.team == team || team == u8::MAX && (v.id == by || v.boss) || !v.hittable() || matches!(v.st, St::Down | St::Fly | St::Held | St::Enter) {
                continue;
            }
            if (v.x - x).abs() < 26.0 && (v.z - z).abs() < 20.0 && (v.y - y).abs() < 70.0 {
                let h = Hit { dmg: 18.0, react: React::Launch, lift: 4.4, push: 3.0, stop: 5, fx: "spark".into(), sfx: "hit_heavy".into(), ..Hit::default() };
                let mut v = std::mem::take(&mut self.actors[k]);
                let at = ((v.x + x) * 0.5, y + 40.0, v.z);
                self.wound(&mut v, &h, 9.0, dir, by, team, at);
                self.actors[k] = v;
            }
        }
    }

    // ---- flight and landing ---------------------------------------------------------

    fn walls(&mut self, a: &mut Actor) {
        let (lo, hi) = (self.cam - self.run.past[0] + 15.0, self.cam + VIEW_W + self.run.past[1] - 15.0);
        if (a.x + a.vx <= lo && a.vx < -2.4) || (a.x + a.vx >= hi && a.vx > 2.4) {
            a.vx = -a.vx * self.data.tuning.wall_bounce;
            a.vy = a.vy.max(3.3);
            a.jug += 1;
            // Back it comes, through whoever was standing there to watch.
            a.bowl = a.team == 1 && !a.boss;
            self.lay(a, if a.spin_v < 0.0 { 1.0 } else { -1.0 }, 90.0);
            a.stop = 7;
            a.hp = if a.hp > 0.0 { (a.hp - 3.0).max(if a.team == 0 { 1.0 } else { 0.0 }) } else { a.hp };
            self.sfx("wall", a.x);
            self.events.push(Ev::Shake(5.0));
            self.events.push(Ev::Hit { x: a.x, y: a.y + 40.0, z: a.z, dir: -a.vx.signum(), fx: "wall".into(), power: 0.8, dmg: 0.0, team: 9 });
        }
    }

    fn crash(&mut self, a: &mut Actor, inp: Input) {
        let speed = -a.vy;
        let kit_weight = self.kits[a.kit].def.stats.weight;
        a.y = 0.0;
        if a.land_dmg > 0.0 {
            let d = a.land_dmg;
            a.land_dmg = 0.0;
            a.hp -= d;
            a.flash = 5;
            self.credit(a.by, d, true);
            self.events.push(Ev::Hit { x: a.x, y: 8.0, z: a.z, dir: 0.0, fx: "slam".into(), power: 1.0, dmg: d, team: a.team ^ 1 });
            self.sfx("slam", a.x);
            self.events.push(Ev::Shake(6.0));
            let hold = clamp(5.0 + d * 0.22, 6.0, 13.0) as u32;
            a.stop = hold;
            if let Some(i) = self.find(a.by).filter(|i| self.actors[*i].st == St::Attack) {
                self.actors[i].stop = hold;
            }
            if a.quake > 0.0 {
                let q = a.quake;
                a.quake = 0.0;
                self.quake(a.x, a.z, q, 9.0, a.by, a.team ^ 1, a.id);
            }
        }
        // Tap jump as you land to roll out of it.
        if a.team == 0 && a.buf[B_JUMP] > 0 && a.hp > 0.0 {
            a.buf[B_JUMP] = 0;
            let (dx, _) = inp.axis();
            self.go(a, St::Dodge, "dodge");
            a.vx = if dx != 0.0 { dx } else { -a.face } * 3.2;
            a.vy = 0.0;
            a.inv = 22;
            a.spin = 0.0;
            self.sfx("dodge", a.x);
            return;
        }
        self.events.push(Ev::Dust { x: a.x, z: a.z, big: speed > 4.0 });
        if speed > 2.6 {
            self.rock(a.x, speed * kit_weight);
        }
        if !a.bounced && speed > 2.6 {
            a.bounced = true;
            a.vy = (speed * 0.40).min(3.6);
            a.vx *= 0.55;
            a.clip = self.kits[a.kit].clip("bounce");
            a.ct = 0.0;
            a.spin = 0.0;
            a.spin_v = 0.0;
            self.sfx("thud", a.x);
            return;
        }
        self.sfx("thud_s", a.x);
        a.vy = 0.0;
        a.spin = 0.0;
        a.bowl = false;
        a.jug = 0;
        self.go(a, St::Down, "down");
        if a.hp <= 0.0 {
            self.fell(a);
        }
    }

    /// Called once when a body with no health left hits the floor.
    pub(crate) fn fell(&mut self, a: &mut Actor) {
        a.hp = 0.0;
        a.mind.slot = false;
        if let Some(h) = a.item.take() {
            self.drop_item(&h.item, h.uses, a.x, a.z);
        }
        if a.team == 1 {
            let s = self.kits[a.kit].def.stats.score;
            if let Some(i) = self.find(a.by).filter(|i| self.actors[*i].team == 0) {
                self.actors[i].score += s;
                self.actors[i].kos += 1;
            }
            self.events.push(Ev::Ko { boss: a.boss });
        } else {
            self.sfx("hero_down", a.x);
        }
    }

    /// A ring of force along the ground.
    pub fn quake(&mut self, x: f32, z: f32, r: f32, dmg: f32, by: u32, team: u8, skip: u32) {
        self.events.push(Ev::Ring { x, y: 0.0, z, r });
        self.events.push(Ev::Shake(7.0));
        self.sfx("quake", x);
        for i in 0..self.actors.len() {
            let v = &self.actors[i];
            if v.id == 0 || v.team == team || v.id == skip || !v.hittable() || v.y > 26.0 {
                continue;
            }
            let d = ((v.x - x).powi(2) + ((v.z - z) * 2.2).powi(2)).sqrt();
            if d < r {
                let h = Hit { dmg, react: React::Launch, lift: 5.0, push: 2.2, stop: 5, fx: "spark".into(), sfx: "hit_heavy".into(), ..Hit::default() };
                let dir = if v.x >= x { 1.0 } else { -1.0 };
                let mut v = std::mem::take(&mut self.actors[i]);
                let (hx, hz) = (v.x, v.z);
                self.wound(&mut v, &h, dmg, dir, by, team, (hx, 20.0, hz));
                self.actors[i] = v;
            }
        }
    }

    // ---- strikes -----------------------------------------------------------------------

    /// Where a hit reaches: x range in facing direction, and height range.
    /// Where the striking limb ends this instant, on stage, or the business
    /// end of what is in the hand. None for blows that go all the way round.
    fn knuckle(&self, a: &Actor, h: &Hit) -> Option<[f32; 2]> {
        let j = self.kits[a.kit].clips[a.clip].at(a.ct);
        let p = match h.joint {
            Joint::HandR => j.hand_r,
            Joint::HandL => j.hand_l,
            Joint::FootR => j.foot_r,
            Joint::FootL => j.foot_l,
            Joint::KneeR => j.knee_r,
            Joint::ElbowR => j.elbow_r,
            Joint::Head => j.head,
            Joint::Chest => j.chest,
            Joint::Item | Joint::Butt => {
                // A thing of their own meets you with its end. Held level and at
                // seven tenths, a swordfish comes out of your back.
                let [c, s, out] = j.along();
                let l = if h.joint == Joint::Butt {
                    out - self.butt(a)
                } else if j.rod != [0; 3] {
                    self.item_reach(a) * 0.90 + out
                } else {
                    self.item_reach(a) * if a.item.is_none() { 0.7 + 0.27 * clamp((c - 0.8) * 8.0, 0.0, 1.0) } else { 0.7 }
                };
                return Some([a.x + a.face * (j.hand_r[0] as f32 + c * l), a.y + j.hand_r[1] as f32 + s * l]);
            }
            Joint::Around => return None,
        };
        Some([a.x + a.face * p[0] as f32, a.y + p[1] as f32])
    }
    /// Times a tumbling body's turn so that it comes down flat on its back.
    fn lay(&self, v: &mut Actor, way: f32, least: f32) {
        let (t, k) = (&self.data.tuning, &self.kits[v.kit]);
        let fall = t.gravity * (1.0 + v.jug as f32 * t.juggle_weight) * (0.85 + 0.15 * k.def.stats.weight) * t.air_speed;
        let drop = (v.y + k.tall * 0.36).max(0.0) / t.air_speed;
        let ticks = ((v.vy + (v.vy * v.vy + 2.0 * fall * drop).sqrt()) / fall).max(6.0);
        let mut turn = ((-90.0 - v.spin) * way).rem_euclid(360.0);
        if turn < least {
            turn += 360.0;
        }
        v.spin_v = way * turn / ticks;
    }
    /// Stands a struck body where the blow meets it: the jaw on the knuckles,
    /// not the chest on the elbow. Done on the first tick of the freeze, so
    /// the picture that is held is the one with contact in it.
    fn seat(&self, v: &mut Actor, tip: [f32; 2], dir: f32, most: f32) {
        let k = &self.kits[v.kit];
        let j = k.clips[v.clip].at(0.0);
        let b = &k.def.look.build;
        let y = tip[1] - v.y;
        let (part, r) = if y > (j.head[1] + j.chest[1]) as f32 * 0.5 { (j.head, 7.0 * b.head) } else { (j.chest, 11.0 * b.chest) };
        let want = tip[0] + dir * r - v.face * part[0] as f32;
        v.x += dir * clamp((want - v.x) * dir, -6.0, most);
    }

    pub fn reach(&self, a: &Actor, h: &Hit) -> ([f32; 2], [f32; 2]) {
        let kit = &self.kits[a.kit];
        let c = &kit.clips[a.clip];
        let j = c.at(a.ct);
        let long = a.mods.get("reach");
        let p = match h.joint {
            Joint::HandR => j.hand_r,
            Joint::HandL => j.hand_l,
            Joint::FootR => j.foot_r,
            Joint::FootL => j.foot_l,
            Joint::KneeR => j.knee_r,
            Joint::ElbowR => j.elbow_r,
            Joint::Head => j.head,
            Joint::Chest => j.chest,
            Joint::Around => return ([-h.r * long, h.r * long], [a.y, a.y + kit.tall]),
            Joint::Item | Joint::Butt => {
                let [c, s, out] = j.along();
                let l = if h.joint == Joint::Butt { out - self.butt(a) } else { self.item_reach(a) + out };
                return self.span(a, j.hand_r[0] as f32 + c * l, j.hand_r[1] as f32 + s * l * 0.6, h.r * long);
            }
        };
        self.span(a, p[0] as f32, p[1] as f32, h.r * long)
    }
    fn item_reach(&self, a: &Actor) -> f32 {
        self.data.items.get(self.tool(a)).map(|i| i.reach).unwrap_or(24.0)
    }
    /// How far the other end of it is behind the hand.
    fn butt(&self, a: &Actor) -> f32 {
        self.data.items.get(self.tool(a)).map(|i| i.butt).unwrap_or(0.0)
    }
    /// What is in the hand: what they picked up, what this move brings with it,
    /// or what they always carry.
    pub fn tool<'a>(&'a self, a: &'a Actor) -> &'a str {
        let k = &self.kits[a.kit];
        let with = k.moves.get(a.mv).filter(|m| a.st == St::Attack && m.shot.as_ref().is_none_or(|s| a.ct < s.at as f32)).map_or("", |m| &m.with);
        match &a.item {
            Some(h) => &h.item,
            None if !with.is_empty() => with,
            None => self.wields(a),
        }
    }
    /// What they always carry, or have since taken up instead.
    pub fn wields<'a>(&'a self, a: &'a Actor) -> &'a str {
        if a.wield.is_empty() { &self.kits[a.kit].def.wields } else { &a.wield }
    }
    fn span(&self, a: &Actor, x: f32, y: f32, r: f32) -> ([f32; 2], [f32; 2]) {
        // From the body out to the limb, so nobody hides inside a punch.
        let (lo, hi) = if x >= 0.0 { (2.0, x + r) } else { (x - r, -2.0) };
        ([lo, hi], [a.y + y - r * 1.3, a.y + y + r * 1.3])
    }

    fn strikes(&mut self) {
        let kits = self.kits.clone();
        for i in 0..self.actors.len() {
            if self.actors[i].st != St::Attack || self.actors[i].stop > 0 || self.actors[i].id == 0 {
                continue;
            }
            let mv = &kits[self.actors[i].kit].moves[self.actors[i].mv];
            let ct = self.actors[i].ct as u32;
            for (hi, h) in mv.hits.iter().enumerate() {
                if ct < h.at || ct > h.to {
                    continue;
                }
                let (rx, ry) = self.reach(&self.actors[i], h);
                let (ax, az, face, team, id) = {
                    let a = &self.actors[i];
                    (a.x, a.z, a.face, a.team, a.id)
                };
                let zr = if h.z > 0.0 { h.z } else { self.data.tuning.depth_range };
                let mut any = false;
                for k in 0..self.actors.len() {
                    let v = &self.actors[k];
                    if k == i || v.id == 0 || v.team == team || self.actors[i].done.contains(&(hi as u8, v.id)) {
                        continue;
                    }
                    let held = matches!(v.st, St::Held) && v.by != id;
                    if held || (v.z - az).abs() > zr || v.st == St::Thrown || !v.alive() && v.st != St::Fly {
                        continue;
                    }
                    let vk = &kits[v.kit];
                    let low = v.st == St::Down;
                    if low && !h.otg || h.spares && v.st == St::Fly || matches!(v.st, St::GetUp | St::Pose | St::Dead) {
                        continue;
                    }
                    let (vy0, vy1) = if low { (0.0, 26.0) } else if v.st == St::Fly { lofted(v, vk) } else { (v.y, v.y + vk.tall) };
                    let d = (v.x - ax) * face - v.bulwark(face);
                    if d + vk.half < rx[0] || d - vk.half > rx[1] || ry[1] < vy0 || ry[0] > vy1 {
                        continue;
                    }
                    if v.untouchable() {
                        // Dodged through it with nothing to spare?
                        if v.st == St::Dodge && v.t < 10 && !v.perfect {
                            self.perfect_dodge(k, ax);
                        }
                        continue;
                    }
                    let px = ax + face * clamp(rx[1].min(d + vk.half * 0.4).max(rx[0]), -90.0, 140.0);
                    let py = clamp((ry[0] + ry[1]) * 0.5, vy0 + 6.0, vy1);
                    // The mark goes where the knuckles are.
                    let (px, py) = match self.knuckle(&self.actors[i], h) {
                        // Somebody inside the swing of a long thing is hit by
                        // the shaft of it, not out where its point is.
                        Some(t) if matches!(h.joint, Joint::Item | Joint::Butt) => {
                            let (far, at) = ((t[0] - ax) * face, (v.x - ax) * face);
                            (ax + face * if at >= 0.0 { far.min(at + vk.half * 0.6) } else { far.max(at - vk.half * 0.6) }, clamp(t[1], vy0 + 6.0, vy1 + 4.0))
                        }
                        Some(t) if h.joint != Joint::Chest => (t[0], clamp(t[1], vy0 + 6.0, vy1 + 4.0)),
                        _ => (px, py),
                    };
                    // A super goes off behind the one who does it.
                    let pz = if h.joint == Joint::Around && mv.cost_meter > 0.0 { az - 14.0 } else { az.max(v.z) };
                    any |= self.land(i, k, hi, h, (px, py, pz));
                }
                if team == 0 {
                    any |= self.smash(i, hi, h, rx, ry, zr);
                    any |= self.bat(i, h, rx, ry, zr);
                }
                if any {
                    self.actors[i].linked = true;
                    if let Some(n) = &mv.then {
                        let vi = self.actors[i].victim;
                        let mut a = std::mem::take(&mut self.actors[i]);
                        if self.start(&mut a, n) && kits[a.kit].moves[a.mv].throw.is_some() {
                            if let Some(v) = self.find(vi) {
                                if self.actors[v].alive() {
                                    self.actors[v].st = St::Thrown;
                                    self.actors[v].by = a.id;
                                    self.actors[v].t = 0;
                                    self.actors[v].spin = 0.0;
                                }
                            }
                        }
                        self.actors[i] = a;
                        break;
                    }
                }
            }
        }
        // Flying bodies knock over whoever they meet.
        for i in 0..self.actors.len() {
            let f = &self.actors[i];
            if f.st != St::Fly || !f.bowl || f.stop > 0 || f.vx.abs() < 1.1 {
                continue;
            }
            let (fx, fy, fz, vx, by, id, team) = (f.x, f.y, f.z, f.vx, f.by, f.id, f.team);
            for k in 0..self.actors.len() {
                let v = &self.actors[k];
                if k == i || v.team != team || !v.hittable() || v.st == St::Down || v.st == St::Fly || v.st == St::Held {
                    continue;
                }
                if (v.x - fx).abs() < 40.0 && (v.z - fz).abs() < 34.0 && (v.y - fy).abs() < 70.0 {
                    let h = Hit { dmg: 18.0, react: React::Launch, lift: 4.4, push: 3.0, stop: 5, fx: "spark".into(), sfx: "hit_heavy".into(), ..Hit::default() };
                    let mut v = std::mem::take(&mut self.actors[k]);
                    let at = ((v.x + fx) * 0.5, fy + 40.0, v.z);
                    self.wound(&mut v, &h, 18.0, vx.signum(), by, team ^ 1, at);
                    self.actors[k] = v;
                    self.actors[i].vx *= 0.75;
                    self.actors[i].stop = 4;
                    let _ = id;
                }
            }
        }
    }

    /// Where a body will lie that is in the air now: over the ground, up and
    /// down once more, and how long till it first touches.
    fn landing(&self, a: &Actor) -> (f32, f32, f32) {
        let t = &self.data.tuning;
        let g = t.gravity * (1.0 + a.jug as f32 * t.juggle_weight) * (0.85 + 0.15 * self.kits[a.kit].def.stats.weight);
        let k = t.air_speed;
        let fall = |y: f32, v: f32| (v + (v * v + 2.0 * g * y.max(0.0)).sqrt()) / (g * k);
        let n = fall(a.y, a.vy);
        let v = if a.cruise * a.vx > 0.0 { a.cruise } else { a.vx };
        let skid = if a.bounced { v * 4.0 } else { v * 0.55 * (2.0 * (0.4 * (a.vy * a.vy + 2.0 * g * a.y.max(0.0)).sqrt()).min(3.6) / (g * k) + 4.0) };
        (a.x + v * n + skid, a.z + a.vz * n, n)
    }

    /// Bodies come down where there is floor. Each in the air knows where it is
    /// going to lie, and if somebody lies there already, or is about to, it
    /// drifts to the nearest row that is free: a body on the floor is wide and
    /// low, and in rows each of them can be seen.
    fn strew(&mut self) {
        if self.hush > 0 {
            return;
        }
        let flies = |a: &Actor| a.id != 0 && a.team == 1 && a.st == St::Fly && !a.lost && !a.boss && a.stop == 0;
        let far = self.run.def.depth;
        // Where everybody lies, or will.
        let mut taken: Vec<(u32, f32, f32)> = self.actors.iter().filter(|a| a.id != 0 && a.team == 1 && !a.gone && matches!(a.st, St::Down | St::GetUp | St::Reel)).map(|a| (a.id, a.x, a.z)).collect();
        for i in 0..self.actors.len() {
            if !flies(&self.actors[i]) {
                continue;
            }
            let a = &self.actors[i];
            // First of all: is there anybody left to knock down? A body thrown at
            // a crowd finds one, a lane or two off if need be. Nobody sees it
            // drift, but everybody feels like a good shot.
            if a.bowl && !a.bounced && a.vx.abs() > 2.0 {
                let dir = a.vx.signum();
                let pin = self.actors.iter().filter(|o| o.id != 0 && o.id != a.id && o.team == 1 && !o.boss && o.hittable() && o.grounded() && o.hp > 0.0 && matches!(o.st, St::Idle | St::Walk | St::Run | St::Land | St::Hit | St::Stun | St::Attack));
                let pin = pin.map(|o| ((o.x - a.x) * dir, o.z - a.z)).filter(|(d, z)| (16.0..210.0).contains(d) && z.abs() < 24.0 + d * 0.32).min_by(|p, q| (p.0 + p.1.abs()).total_cmp(&(q.0 + q.1.abs())));
                if let Some((d, z)) = pin {
                    let n = (d / a.vx.abs()).max(3.0);
                    let a = &mut self.actors[i];
                    a.vz += (clamp(z / n, -3.0, 3.0) - a.vz) * 0.4;
                    continue;
                }
            }
            let (x, z, n) = self.landing(a);
            let crush = |x: f32, z: f32| taken.iter().map(|t| (1.0 - (t.1 - x).abs() / 96.0).max(0.0) * (1.0 - (t.2 - z).abs() / 34.0).max(0.0)).sum::<f32>();
            let mut best = (crush(x, z) * 100.0 - 6.0, z, 1.0);
            for lane in 0..8 {
                for pull in [1.0, 1.25, 0.75] {
                    let q = 6.0 + lane as f32 * (far - 12.0) / 7.0;
                    let to = a.x + (x - a.x) * pull;
                    let c = crush(to, q) * 100.0 + (q - z).abs() * 0.22 + if pull != 1.0 { 5.0 } else { 0.0 };
                    if c < best.0 {
                        best = (c, q, pull);
                    }
                }
            }
            let a = &mut self.actors[i];
            if n > 3.0 {
                let want = clamp((best.1 - a.z) / n, -2.1, 2.1);
                a.vz += (want - a.vz) * 0.35;
                let k = 1.0 + (best.2 - 1.0) * 0.12;
                a.vx *= k;
                a.cruise *= k;
            }
            let (id, x) = (a.id, a.x + (x - a.x) * best.2);
            taken.push((id, x, best.1));
        }
    }

    /// One more off his feet, and who by. Three in one go open the ring.
    fn count_in(&mut self, by: u32) {
        if by == 0 {
            return;
        }
        let n = if self.haul.0 == by && self.tick < self.haul.2 + 40 { self.haul.1 + 1 } else { 1 };
        self.haul = (by, n, self.tick);
        self.awe = self.tick + if n > 1 { 64 } else { 40 };
        if n == 3 {
            // Time enough to see all of them go.
            self.slow = self.slow.max(16);
            self.events.push(Ev::Shake(7.0));
        }
    }
    /// Says how many it was, once no more of them are coming.
    fn tally(&mut self) {
        let (by, n, at) = self.haul;
        if n < 3 || self.tick < at + 40 {
            return;
        }
        self.haul = (0, 0, 0);
        let Some(h) = self.actors.iter_mut().find(|h| h.id == by && h.team == 0) else { return };
        h.score += 100 * n * n;
        h.meter = (h.meter + 4.0 * n as f32).min(100.0);
        self.events.push(Ev::Swept { by, n });
    }

    fn perfect_dodge(&mut self, k: usize, from: f32) {
        let v = &mut self.actors[k];
        v.perfect = true;
        // All the way past them, not half: whoever slips a blow comes out at
        // their back with room to swing.
        let (dir, n) = (v.vx.signum(), 20.0 - v.t as f32);
        if v.vx.abs() > 1.0 && (from - v.x) * dir > -20.0 {
            v.vx = dir * clamp((from + dir * 72.0 - v.x) * dir / n, 4.3, 9.0);
        }
        let (x, y, z) = (self.actors[k].x, self.actors[k].y, self.actors[k].z);
        if self.actors[k].team == 0 {
            self.actors[k].meter = (self.actors[k].meter + 8.0).min(100.0);
            self.slow = self.slow.max(if self.actors[k].mods.has("slow_dodge") { 90 } else { 14 });
            self.events.push(Ev::Text { x, y: y + 130.0, z, text: "SLIP!".into(), kind: 1 });
            self.sfx("perfect", x);
        }
    }

    /// Resolves one attacker, one victim, one hit. Returns whether it connected.
    fn land(&mut self, i: usize, k: usize, hi: usize, h: &Hit, at: (f32, f32, f32)) -> bool {
        let t = self.data.tuning.clone();
        // Parry: the last instant before a blow is the best defence.
        let v = &self.actors[k];
        if v.st == St::Parry && v.t <= t.parry_window && !h.heavy {
            let (vx, vf) = (v.x, v.face);
            let vid = self.actors[k].id;
            self.actors[i].done.push((hi as u8, vid));
            let face = if self.actors[i].x >= vx { 1.0 } else { -1.0 };
            let mut v = std::mem::take(&mut self.actors[k]);
            v.face = if face != 0.0 { face } else { vf };
            v.stop = 12;
            v.perfect = true;
            v.meter = (v.meter + 14.0).min(100.0);
            v.inv = 16;
            let echo = v.mods.has("echo_parry");
            let id = v.id;
            self.actors[k] = v;
            let a = &mut self.actors[i];
            a.stop = 14;
            a.st = St::Stun;
            a.t = 0;
            a.touch = if a.boss { 34 } else { 62 };
            a.clip = self.kits[a.kit].clip("stun");
            a.ct = 0.0;
            a.vx = face * 2.8;
            a.jolt = 4.0;
            self.events.push(Ev::Hit { x: at.0, y: at.1, z: at.2, dir: face, fx: "parry".into(), power: 1.0, dmg: 0.0, team: 0 });
            self.events.push(Ev::Text { x: vx, y: 132.0, z: at.2, text: "DEFLECT!".into(), kind: 1 });
            self.events.push(Ev::Shake(4.0));
            self.sfx("parry", at.0);
            self.events.push(Ev::Beat(Beat::Deflect, id, self.actors[i].id));
            if echo {
                self.quake(vx, at.2, 110.0, 12.0, id, 0, id);
            }
            return false;
        }
        let vid = self.actors[k].id;
        self.actors[i].done.push((hi as u8, vid));
        {
            let (a, v) = (&self.actors[i], &self.actors[k]);
            // Less than no push: a blow at whoever is behind, and off that way.
            let dir = if h.joint == Joint::Around { if v.x >= a.x { 1.0 } else { -1.0 } } else if h.push < 0.0 { -a.face } else { a.face };
            // From above there is nothing in the way.
            if v.guard > 0.0 && !(h.react == React::Slam && a.y > 20.0) {
                let heavy = if h.heavy || h.shake >= 5.0 { 2.6 } else if matches!(h.react, React::Launch | React::Slam) || h.joint == Joint::Item { 1.7 } else { 1.0 };
                // Three of a chain are enough for any door.
                let cost = h.dmg.max(9.0) * heavy;
                let mut v = std::mem::take(&mut self.actors[k]);
                let met = self.shield(&mut v, cost, dir, at);
                self.actors[k] = v;
                if met {
                    let a = &mut self.actors[i];
                    a.stop = 6;
                    a.vx = -dir * 0.8;
                    self.credit_block(i);
                    return true;
                }
            }
        }
        let a = &self.actors[i];
        let kit = &self.kits[a.kit];
        let mut dmg = h.dmg * kit.def.stats.power * if a.team == 0 { t.hero_damage * a.mods.get("power") } else { t.enemy_damage };
        let mut h = h.clone();
        if h.joint == Joint::Item {
            if let Some(it) = self.data.items.get(self.tool(a)) {
                dmg = (h.dmg + it.dmg) * kit.def.stats.power * if a.team == 0 { a.mods.get("weapon") * a.mods.get("power") * t.hero_damage } else { t.enemy_damage };
                if a.item.is_some() {
                    h.sfx = it.sfx.clone();
                    if h.react == React::High {
                        h.react = it.react;
                        if it.react == React::Launch && h.lift == 0.0 {
                            h.lift = 4.6;
                            h.push = 3.4;
                        }
                    }
                }
            }
        }
        // Later links of a long juggle do less; the crowd still counts them.
        let jug = self.actors[k].jug as f32;
        dmg *= 1.0 / (1.0 + jug * 0.10);
        let (face, id, team, burn, shock) = (
            if h.joint == Joint::Around { if self.actors[k].x >= a.x { 1.0 } else { -1.0 } } else if h.push < 0.0 { -a.face } else { a.face },
            a.id,
            a.team,
            a.mods.has("burn_air") && a.y > 0.0,
            a.mods.has("shock_finish") && h.react == React::Launch && a.y <= 0.0,
        );
        h.push = h.push.abs();
        self.actors[i].victim = self.actors[k].id;
        let stop = ((h.stop as f32 + dmg * 0.12) * t.hitstop) as u32;
        self.actors[i].stop = stop.min(18);
        let tip = self.knuckle(&self.actors[i], &h);
        let mut v = std::mem::take(&mut self.actors[k]);
        let flew = v.st == St::Fly;
        let fresh = !matches!(v.st, St::Hit | St::Stun);
        self.wound(&mut v, &h, dmg, face, id, team, at);
        if let Some(t) = tip.filter(|_| v.t == 0 && matches!(v.st, St::Hit | St::Fly | St::Stun)) {
            if flew {
                // Mid-air there is no pose to match: bring the middle to the blow.
                let mid = v.y + self.kits[v.kit].tall * 0.5;
                v.x += face * clamp((t[0] + face * 14.0 - v.x) * face, -14.0, 24.0);
                v.y += clamp(t[1] + 6.0 - mid, -26.0, 26.0);
            } else {
                // A long thing of one's own shoves them further.
                let own = matches!(h.joint, Joint::Item | Joint::Butt) && self.actors[i].item.is_none();
                self.seat(&mut v, t, face, if own { 52.0 } else { 38.0 });
                // One fist, several faces: each next one stands a body further.
                // Placed once, at the first blow, or a flurry walks them out of
                // reach of its own last one; and a super keeps whoever it has.
                let n = self.actors.iter().filter(|o| o.id != 0 && o.id != id && o.by == id && o.t < 5 && matches!(o.st, St::Hit | St::Stun | St::Fly) && (o.x - v.x).abs() < 30.0).count() as f32;
                v.x += if fresh && self.hush == 0 { face * 20.0 * n.min(3.0) } else { 0.0 };
            }
            self.keep_in(&mut v);
        } else if h.joint == Joint::Around && v.t == 0 && v.st == St::Fly && !flew {
            // A blow all round clears a space: whoever is in it goes to the
            // edge, one behind the other, and the striker stands in the middle.
            let a = &self.actors[i];
            let n = a.done.iter().filter(|d| d.0 == hi as u8).count() as f32;
            let want = 34.0 + (h.r * 0.16).min(24.0) + (n - 1.0) * 14.0;
            v.x += face * clamp(want - (v.x - a.x) * face, 0.0, 40.0);
            if self.kits[a.kit].moves[a.mv].cost_meter > 0.0 {
                // The one whose page it is stands in front.
                v.z = v.z.min((a.z - 4.0).max(1.0));
            }
            self.keep_in(&mut v);
        }
        self.actors[k] = v;
        // Weapons wear out.
        if h.joint == Joint::Item {
            let mut broke = None;
            if let Some(it) = self.actors[i].item.as_mut() {
                it.uses = it.uses.saturating_sub(1);
                if it.uses == 0 {
                    broke = Some(it.item.clone());
                }
            }
            if let Some(n) = broke {
                self.actors[i].item = None;
                self.events.push(Ev::Break { x: at.0, y: at.1, z: at.2, item: n });
                self.sfx("snap", at.0);
            }
        }
        if burn {
            self.fires.push(Fire { x: at.0, z: at.2, r: 26.0, ttl: 90, team: 0 });
        }
        if shock {
            self.quake(at.0, at.2, 80.0, 7.0, id, team, self.actors[k].id);
        }
        let a = &mut self.actors[i];
        if a.y > 0.0 {
            a.vy = a.vy.max(1.4);
        }
        true
    }

    /// Whether a shield took the blow. It faces one way, and it does not last.
    pub fn shield(&mut self, v: &mut Actor, cost: f32, dir: f32, at: (f32, f32, f32)) -> bool {
        if v.guard <= 0.0 || v.face * dir >= 0.0 || v.y > 4.0 || !matches!(v.st, St::Idle | St::Walk | St::Run | St::Land) {
            return false;
        }
        let full = self.kits[v.kit].def.stats.guard.max(1.0);
        let state = |g: f32| ((1.0 - g.max(0.0) / full) * 3.0) as u32;
        let was = state(v.guard);
        v.guard -= cost;
        if v.guard > 0.0 && state(v.guard) > was {
            // Seen and heard: this is getting somewhere.
            self.events.push(Ev::Hit { x: at.0, y: at.1, z: at.2 + 1.5, dir, fx: "dent".into(), power: 1.0, dmg: 0.0, team: 0 });
            self.events.push(Ev::Shake(3.0));
            v.vx += dir * 2.2;
        }
        v.stop = 5;
        v.jolt = 4.0;
        v.vx = dir * 1.7;
        self.events.push(Ev::Hit { x: at.0, y: at.1, z: at.2 + 1.0, dir, fx: "block".into(), power: clamp(cost / 24.0, 0.2, 1.0), dmg: 0.0, team: 0 });
        self.sfx("block", at.0);
        if v.guard <= 0.0 {
            // Torn out of the hands: theirs a moment ago, yours if you like.
            let kits = self.kits.clone();
            let kit = &kits[v.kit];
            v.st = St::Stun;
            v.t = 0;
            v.touch = 100;
            v.clip = kit.clip("stun");
            v.ct = 0.0;
            v.vx = dir * 2.4;
            v.mind.slot = false;
            if !kit.def.wields.is_empty() {
                let id = self.id();
                let uses = self.data.items.get(&kit.def.wields).map(|d| d.uses).unwrap_or(6);
                self.things.push(Thing { id, item: kit.def.wields.clone(), x: v.x, y: 60.0, z: v.z + 0.5, vx: dir * 2.0, vy: 5.4, uses, team: 9, ..Thing::default() });
            }
            self.events.push(Ev::Text { x: v.x, y: kit.tall + 12.0, z: v.z, text: "WIDE OPEN".into(), kind: 2 });
            self.events.push(Ev::Shake(5.0));
            self.sfx("guard_break", v.x);
        }
        true
    }

    /// A blocked blow keeps a combo alive but adds nothing to it.
    fn credit_block(&mut self, i: usize) {
        let w = self.data.tuning.combo_timeout;
        let a = &mut self.actors[i];
        if a.team == 0 && a.combo > 0 {
            a.combo_t = a.combo_t.max(w / 2);
        }
    }

    /// Damage, reaction, credit. Everything that hurts goes through here.
    #[allow(clippy::too_many_arguments)]
    pub fn wound(&mut self, v: &mut Actor, h: &Hit, dmg: f32, dir: f32, by: u32, team: u8, at: (f32, f32, f32)) {
        if v.st == St::Tinned {
            return self.clang(v, h, dmg, dir, by, team, at);
        }
        let both = self.duet(v, h, dmg, dir, by, team, at);
        let (h, dmg) = both.as_ref().map_or((h, dmg), |b| (&b.0, b.1));
        let more = self.spite(v, h, dmg, by, team, at);
        let h = more.as_ref().unwrap_or(h);
        let t = self.data.tuning.clone();
        let kits = self.kits.clone();
        let kit = &kits[v.kit];
        let first = v.hp > 0.0;
        // Nobody goes down before the count is over.
        let dmg = if self.spared(v) { dmg.min((v.hp - 1.0).max(0.0)) } else { dmg };
        v.hp -= dmg;
        if self.tough && v.team == 0 {
            v.hp = v.hp.max(1.0);
        }
        v.by = by;
        v.taken += dmg;
        v.jolt = 5.0 + dmg * 0.2;
        let stop = (((h.stop as f32 + dmg * 0.12) * t.hitstop) as u32).min(18);
        // Whoever is playing has to feel it, whatever it was.
        let felt = v.team == 0 && h.stop >= 4;
        let stop = if felt { stop.max(8) } else { stop };
        v.stop = stop;
        // A jab blinks white, a haymaker burns: one picture, two, or three.
        v.flash = 3 + (stop >= 7) as u32 + (stop >= 11) as u32;
        if v.team == 0 {
            // Green health is only a loan until you are hit.
            v.green = 0.0;
            v.meter = (v.meter + dmg * 0.35).min(100.0);
            self.bank_combo(v);
            if v.mods.has("thorns") && team == 1 {
                if let Some(i) = self.find(by) {
                    let f = &mut self.actors[i];
                    f.hp -= dmg * 0.4;
                    f.flash = 5;
                    f.by = v.id;
                }
            }
        }
        self.credit(by, dmg, false);
        if !v.mind.sack.is_empty() {
            // A runaway spills something with every blow, and all of it at the last.
            for n in 0..if v.hp <= 0.0 { v.mind.sack.len() } else { 1 } {
                let it = v.mind.sack.remove(0);
                let (id, x) = (self.id(), clamp(v.x, self.cam + 20.0, self.cam + VIEW_W - 20.0));
                let vx = self.rng.range(-1.6, 1.6) + dir * 0.6;
                self.things.push(Thing { id, item: it, x, y: 40.0, z: v.z + 0.5, vx, vy: 4.0 + 0.5 * n as f32, vz: self.rng.range(-0.5, 0.5), uses: 1, team: 9, ..Thing::default() });
            }
        }
        let power = clamp(dmg / 22.0, 0.15, 1.0);
        self.events.push(Ev::Hit { x: at.0, y: at.1, z: at.2, dir, fx: h.fx.clone(), power, dmg, team });
        self.sfx(&h.sfx, at.0);
        // Hits have three parts: the fist, the body, and a moment later the
        // person. Not with every tap, or it is a farmyard.
        if v.hp <= 0.0 && first && !(v.team == 0 && self.tough) {
            self.events.push(Ev::Cry(v.id, "cry_ko"));
        } else if h.react == React::Launch || dmg >= 11.0 || self.rng.chance(if v.team == 0 { 0.8 } else { 0.35 }) {
            self.events.push(Ev::Cry(v.id, "cry_pain"));
        }
        if h.shake > 0.0 || dmg > 14.0 {
            self.events.push(Ev::Shake(h.shake.max(dmg * 0.18)));
        }
        let dead = v.hp <= 0.0;
        // The first of a pair is not the end of anything.
        if dead && first && v.boss && self.mate(v.id).is_none() {
            self.slow = t.slowmo_ko * 2;
            // No silence after it: the page has had its moment, now they fly.
            self.hush = 0;
            self.super_by = 0;
            self.events.push(Ev::Flash(1.0));
            self.events.push(Ev::Last { by, who: v.id, x: at.0, y: at.1, z: at.2, boss: true });
        } else if dead && first && v.team == 1 && self.actors.iter().filter(|a| a.id != 0 && a.id != v.id && a.team == 1 && a.alive()).count() == 0 && self.run.last_wave() {
            self.slow = self.slow.max(t.slowmo_ko / 2);
            self.events.push(Ev::Last { by, who: v.id, x: at.0, y: at.1, z: at.2, boss: false });
        } else if dead && first && v.team == 1 && stop >= 9 {
            self.events.push(Ev::Beat(Beat::Fell, v.id, by));
        }
        // Armour and poise decide whether it staggers at all.
        let armored = v.st == St::Attack && kit.moves[v.mv].armor.is_some_and(|w| (v.ct as u32) >= w[0] && (v.ct as u32) <= w[1]);
        let airborne = v.st == St::Fly || v.y > 4.0;
        if !dead && !airborne && v.st != St::Held {
            let blow = dmg * if matches!(h.react, React::Launch | React::Slam) { 1.6 } else { 1.0 };
            if armored {
                v.stop = stop / 2;
                self.events.push(Ev::Hit { x: at.0, y: at.1, z: at.2, dir, fx: "armor".into(), power: 0.3, dmg: 0.0, team });
                return;
            }
            if kit.def.stats.poise > 0.0 && v.st != St::Stun {
                v.poise -= blow;
                if v.poise > 0.0 {
                    v.stop = stop / 2;
                    // They stand it, but they are not furniture: every blow
                    // moves them, and every third of the way to breaking them
                    // is answered with a face. Nobody stands through a finisher.
                    let third = kit.def.stats.poise / 3.0;
                    let reels = self.hush > 0 && v.boss;
                    let shows = reels || (v.poise / third).ceil() < ((v.poise + blow) / third).ceil() || self.finisher() && v.st != St::Hit;
                    if matches!(v.st, St::Idle | St::Walk | St::Run) || reels && v.st == St::Hit {
                        let w = 1.0 / (0.6 + 0.4 * kit.def.stats.weight);
                        v.x += dir * (h.push.abs() * w * 4.0).clamp(5.0, 17.0);
                        if shows {
                            v.st = St::Hit;
                            v.t = 0;
                            v.ct = 0.0;
                            v.touch = if v.boss { 20 } else { 14 };
                            v.reels += 1;
                            // The larger they are, the further it has to be seen:
                            // thrown back, folded, turned round, chin in the air.
                            v.clip = kit.clip(match v.reels % 4 {
                                _ if !v.boss => if h.react == React::Low { "hit_low" } else { "hit_high" },
                                0 => "hit_turn",
                                1 => "hit_out",
                                2 => "hit_low",
                                _ => "hit_up",
                            });
                        }
                        self.keep_in(v);
                    }
                    return;
                }
                v.poise = kit.def.stats.poise;
                if v.boss {
                    // A broken guard is a real opening.
                    v.st = St::Stun;
                    v.t = 0;
                    v.touch = 95;
                    v.clip = kit.clip("stun");
                    v.ct = 0.0;
                    v.vx = dir * 1.6;
                    self.events.push(Ev::Text { x: v.x, y: kit.tall + 12.0, z: v.z, text: "GUARD BREAK".into(), kind: 2 });
                    self.sfx("guard_break", v.x);
                    return;
                }
            }
        }
        if let Some(i) = self.actors.iter().position(|a| a.id != 0 && a.id == v.victim && a.by == v.id && matches!(a.st, St::Held | St::Thrown)) {
            // Whoever was being held gets away.
            let mut f = std::mem::take(&mut self.actors[i]);
            self.idle(&mut f);
            f.spin = 0.0;
            self.actors[i] = f;
        }
        v.mind.slot = false;
        v.mind.act = 0;
        let w = 1.0 / (0.6 + 0.4 * kit.def.stats.weight);
        let push = h.push * t.knockback * w;
        let launch = dead || airborne || matches!(h.react, React::Launch | React::Slam);
        if v.st == St::Held && !launch {
            v.ct = 0.0;
            v.clip = kit.clip(if h.react == React::Low { "jack" } else { "socked" });
            return;
        }
        if dir != 0.0 {
            v.face = -dir;
        }
        if dead && first {
            // The one that does it holds a moment longer.
            v.stop = (v.stop + 3).min(18);
            if v.team == 1 && !v.boss && !airborne && self.ending(v, h, dmg, dir, by, push) {
                return;
            }
        }
        if launch {
            if v.item.is_some() && dmg > 8.0 {
                let it = v.item.take().unwrap();
                self.drop_item(&it.item, it.uses, v.x, v.z);
            }
            let slam = h.react == React::Slam;
            let was = v.st == St::Fly;
            if v.team == 1 && !was {
                self.startle(v.x, v.z);
            }
            v.st = St::Fly;
            v.t = 0;
            v.clip = kit.clip("tumble");
            if v.bounced {
                v.y = v.y.max(2.0) - kit.tall * 0.30;
            }
            if v.team == 1 && !was {
                self.count_in(by);
            } else if v.team == 0 && !was {
                // They open the ring for a hero as well, to have a look.
                self.awe = self.awe.max(self.tick + 56);
            }
            v.bounced = false;
            v.jug += 1;
            v.y = if was { v.y } else { v.y.max(1.0) };
            if slam {
                v.vy = -6.0;
                v.vx = dir * push * 0.6;
                v.land_dmg = 0.0;
            } else {
                let lift = if h.lift > 0.0 { h.lift } else if airborne { 2.7 } else { 4.6 };
                v.vy = lift * w.min(1.15) / (1.0 + (v.jug as f32 - 1.0) * 0.06) + if dead && !airborne { 0.8 } else { 0.0 };
                v.vx = dir * push.max(if airborne { 1.0 } else { 1.6 });
            }
            if !was {
                v.spin = 0.0;
            }
            // Being hit from the front rolls the body backwards, and it always
            // comes down on its back: once over for a lift, laid flat for a shove.
            let shove = !was && !slam && push > 4.2 && h.lift < 6.0;
            // What it was decides how they go: folded round a boot, spun by a hook.
            let middle = at.1 - v.y < kit.tall * 0.54;
            v.clip = kit.clip(match h.joint {
                _ if was => "juggled",
                _ if h.lift >= 6.0 => "tumble",
                Joint::HandL | Joint::ElbowR | Joint::Around if !middle => "wound",
                _ if middle => "folded",
                _ if shove => "blown",
                _ => "tumble",
            });
            v.ct = 0.0;
            if shove {
                v.spin = -8.0;
            }
            self.lay(v, -1.0, if shove { 60.0 } else { 150.0 });
            v.bowl = h.bowl || v.vx.abs() > 3.2;
            // Several sent off by one blow go like skittles, not like a parcel:
            // each a little further, a little lower, and into another lane.
            let n = self.actors.iter().filter(|o| o.id != 0 && o.id != v.id && o.st == St::Fly && o.by == by && o.t < 9 && (o.x - v.x).abs() < 70.0).count() as f32;
            v.vz = 0.0;
            if n > 0.0 && !was {
                // A super may not have finished with them yet.
                if self.hush == 0 {
                    v.vx *= 1.0 + 0.44 * n;
                    v.vy *= 1.0 - (0.09 * n).min(0.3);
                }
                let to = if n as u32 % 2 == 1 { -1.0 } else { 1.0 } * if v.z < 30.0 { -1.0 } else { 1.0 };
                v.vz = to * (0.5 + 0.25 * n).min(1.1);
            }
            // Off the fist like a shot, and then only as far as before.
            v.cruise = if slam || push < 3.0 { 0.0 } else { v.vx * 0.62 };
            if v.cruise != 0.0 {
                v.vx *= 1.82;
            }
            if v.team == 1 && h.lift >= 7.0 {
                self.sfx("launch", at.0);
            }
        } else if h.react == React::Stun {
            v.st = St::Stun;
            v.t = 0;
            v.touch = h.stun.max(50);
            v.clip = kit.clip("stun");
            v.ct = 0.0;
            v.vx = dir * push;
        } else {
            v.reels = if v.st == St::Hit { v.reels + 1 } else { 1 };
            v.st = St::Hit;
            v.t = 0;
            v.touch = h.stun;
            // It goes by where the blow lands, what it comes with, and how many
            // there have been: folded by one in the body, spun by whatever comes
            // round the side, and the fourth finds nobody at home.
            let up = (at.1 - v.y) / kit.tall;
            let was = v.clip;
            v.clip = kit.clip(match (h.react, h.joint) {
                _ if v.reels >= 4 && v.reels % 2 == 0 => "hit_out",
                _ if up < 0.34 => "hit_leg",
                (React::Low, _) => "hit_low",
                (_, Joint::KneeR | Joint::ElbowR | Joint::Head) if up > 0.55 => "hit_up",
                (_, Joint::HandL | Joint::Around) if h.stop >= 5 => "hit_turn",
                _ if up < 0.56 => "hit_low",
                _ if v.reels == 3 => "hit_out",
                _ => "hit_high",
            });
            // Nor does anybody take the second like the first: head, body, head.
            if v.reels > 1 && v.clip == was {
                let low = kit.clip("hit_low");
                v.clip = if was != low { low } else { kit.clip(if v.reels % 2 == 0 { "hit_turn" } else { "hit_high" }) };
            }
            // Two of a trade struck by one blow do not take it as twins.
            let kit_ = v.kit;
            if self.actors.iter().any(|o| o.id != 0 && o.id != v.id && o.kit == kit_ && o.st == St::Hit && o.clip == v.clip && o.ct < 3.0) {
                v.clip = kit.clip(if h.react == React::Low { "hit_high" } else if v.clip == kit.clip("hit_turn") { "hit_low" } else { "hit_turn" });
            }
            v.ct = 0.0;
            // Being hit sends people somewhere, on their feet as well.
            // More with every one of a string, and by whoever has the weight for it.
            let mass = self.find(by).map_or(1.0, |i| self.kits[self.actors[i].kit].def.stats.weight.clamp(0.9, 1.3));
            v.vx = dir * push * if v.team == 1 { t.shove * mass * (0.85 + 0.3 * (v.reels as f32 - 1.0).min(3.0)) } else { 1.7 };
            // Blows land at the end of an arm, not chest to chest.
            // Two broad people need more of it.
            if let Some(i) = self.find(by) {
                let o = &self.actors[i];
                let arm = t.arm + (self.kits[o.kit].half + kit.half - 32.0).max(0.0) * 0.8;
                let short = clamp(arm - (v.x - o.x) * dir, 0.0, 44.0);
                // Some of the way at once, under the flash of it.
                v.x += dir * (short * 0.4).min(12.0);
                v.vx += dir * short * 0.14;
            }
            v.vz = 0.0;
        }
    }

    /// Picks how somebody beaten on their feet goes down, never the same way
    /// twice running. False when it is the ordinary way: through the air.
    fn ending(&mut self, v: &mut Actor, h: &Hit, dmg: f32, dir: f32, by: u32, push: f32) -> bool {
        self.since += 1;
        let hard = matches!(h.react, React::Launch | React::Slam) || push > 4.2;
        let hero = self.find(by).filter(|i| self.actors[*i].team == 0).map(|i| self.actors[i].x);
        let pick = if hard {
            // Now and then one of them leaves the street altogether.
            // Not while anybody is about to do something the player must see.
            let page = hero.is_some() && self.live_foes() < 3 && !self.foes().any(|f| f.st == St::Attack) && self.since > 11 && dmg > 9.0 && h.react == React::Launch && self.hush == 0 && self.rng.chance(0.4);
            if !page { return false } else { GLASS }
        } else {
            let n = self.rng.int(4) as u8;
            if n == self.last_end { (n + 1) % 4 } else { n }
        };
        if !self.kits[v.kit].clip_ix.contains_key(ENDS[pick as usize].0) {
            return false;
        }
        if pick == GLASS {
            self.since = 0;
        } else {
            self.last_end = pick;
        }
        self.go_down(v, pick, dir * push);
        if pick == GLASS {
            // On the side of the page the hero is not using.
            v.face = if hero.unwrap_or(v.x) - self.cam > VIEW_W * 0.5 { -1.0 } else { 1.0 };
        }
        true
    }
    /// Starts one of [`ENDS`].
    pub fn go_down(&mut self, v: &mut Actor, way: u8, push: f32) {
        self.startle(v.x, v.z);
        v.end = way;
        v.st = St::Reel;
        v.t = 0;
        v.ct = 0.0;
        v.y = 0.0;
        v.vy = 0.0;
        v.vz = 0.0;
        v.vx = if way == GLASS { 0.0 } else { clamp(push, -2.6, 2.6) };
        v.clip = self.kits[v.kit].clip(ENDS[way as usize].0);
    }

    /// Rewards for whoever did the hurting.
    pub(crate) fn credit(&mut self, by: u32, dmg: f32, quiet: bool) {
        let t = self.data.tuning.clone();
        let Some(i) = self.find(by) else { return };
        let a = &mut self.actors[i];
        if a.team != 0 {
            return;
        }
        if !quiet {
            a.combo += 1;
            a.best = a.best.max(a.combo);
        }
        a.combo_t = t.combo_timeout;
        a.score += (dmg * (10.0 + a.combo.min(40) as f32 * 0.5)) as u32;
        a.meter = (a.meter + (0.8 + dmg * 0.14) * a.mods.get("meter")).min(100.0);
        let back = (dmg * t.regain * a.mods.get("regain")).min(a.green);
        a.green -= back;
        a.hp += back;
    }

    fn bank_combo(&mut self, a: &mut Actor) {
        if a.combo >= 5 {
            a.score += a.combo * a.combo * 5;
        }
        a.combo = 0;
        a.combo_t = 0;
    }

    /// Hits on crates and barrels.
    fn smash(&mut self, i: usize, hi: usize, h: &Hit, rx: [f32; 2], ry: [f32; 2], zr: f32) -> bool {
        let (ax, az, face) = (self.actors[i].x, self.actors[i].z, self.actors[i].face);
        // What they always carry counts here as it does on people.
        let own = self.data.items.get(self.wields(&self.actors[i])).filter(|_| h.joint == Joint::Item && self.actors[i].item.is_none());
        let dmg = h.dmg + own.map_or(0.0, |d| d.dmg);
        let mut any = false;
        for k in 0..self.props.len() {
            let p = &self.props[k];
            let key = (hi as u8, p.id);
            let d = (p.x - ax) * face;
            let [w, deep] = self.data.items.get(&p.item).map(|d| d.half).unwrap_or_default();
            let (w, deep, top) = (w.max(16.0), deep + 4.0, if w > 0.0 { 110.0 } else { 60.0 });
            if self.actors[i].done.contains(&key) || (p.z - az).abs() > zr + deep || d + w < rx[0] || d - w > rx[1] || ry[0] > top || p.hp <= 0.0 {
                continue;
            }
            if w > 16.0 {
                // Where the blow lands on something this size.
                let (at, big) = (clamp(ax + face * (rx[0] + rx[1]) * 0.5, p.x - w, p.x + w), dmg >= 10.0);
                let to = [at, clamp((ry[0] + ry[1]) * 0.5, 16.0, 96.0), clamp(az, p.z - deep, p.z + deep)];
                self.actors[i].done.push(key);
                self.actors[i].stop = if big { 8 } else { 4 };
                self.batter(k, dmg, to, face, i);
                any = true;
                continue;
            }
            self.actors[i].done.push(key);
            self.actors[i].stop = 4;
            any = true;
            self.hurt_prop(k, dmg, ry[0].clamp(10.0, 44.0));
        }
        any
    }
    pub fn hurt_prop(&mut self, k: usize, dmg: f32, y: f32) {
        if self.data.items.get(&self.props[k].item).is_some_and(|d| d.half[0] > 0.0) {
            return;
        }
        if let Some(n) = self.winch(self.props[k].id) {
            // Whoever is in the middle of hitting somebody did not mean the winch.
            let sure = dmg < 90.0 && !self.actors.iter().any(|a| a.team == 0 && a.st == St::Attack && a.done.iter().any(|d| self.actors.iter().any(|v| v.id != 0 && v.id == d.1)));
            let (p, went) = (&self.props[k], self.run.rigs[n].load == crate::hoist::Load::Up);
            let (x, z) = (p.x, p.z);
            self.props[k].jolt = 8;
            self.events.push(Ev::Hit { x, y, z: z + 1.0, dir: 0.0, fx: "spark".into(), power: 0.5, dmg: 0.0, team: 9 });
            self.sfx("hit_metal", x);
            if went {
                self.let_go(n, sure);
            }
            return;
        }
        let p = &mut self.props[k];
        p.hp -= if dmg > 10.0 { 2.0 } else { 1.0 };
        p.jolt = 8;
        let (x, z, item) = (p.x, p.z, p.item.clone());
        let broke = p.hp <= 0.0;
        let holds = p.holds.clone();
        self.events.push(Ev::Hit { x, y, z: z + 1.0, dir: 0.0, fx: "wood".into(), power: 0.4, dmg: 0.0, team: 9 });
        let def = self.data.items.get(&item).cloned().unwrap_or_default();
        self.sfx(if broke { "crate" } else { "knock" }, x);
        if broke {
            self.props[k].gone = true;
            self.events.push(Ev::Break { x, y: 20.0, z, item: item.clone() });
            self.events.push(Ev::Shake(3.0));
            if !holds.is_empty() {
                let uses = self.data.items.get(&holds).map(|d| d.uses).unwrap_or(1);
                let id = self.drop_item(&holds, uses, x, z);
                if let Some(t) = self.things.iter_mut().find(|t| t.id == id) {
                    t.vy = 3.6;
                    t.y = 16.0;
                }
            }
            if def.blast > 0.0 {
                self.blast(x, z, def.blast, def.dmg, 0);
            }
        }
    }
    /// An explosion: hurts everybody, sets nothing apart.
    pub fn blast(&mut self, x: f32, z: f32, r: f32, dmg: f32, by: u32) {
        self.events.push(Ev::Burst { x, y: 26.0, z, r });
        self.events.push(Ev::Shake(12.0));
        self.sfx("boom", x);
        for i in 0..self.actors.len() {
            let v = &self.actors[i];
            if v.id == 0 || !v.hittable() {
                continue;
            }
            let d = ((v.x - x).powi(2) + ((v.z - z) * 1.8).powi(2)).sqrt();
            if d < r {
                let k = if v.team == 0 { 0.5 } else { 1.0 };
                let dir = if v.x >= x { 1.0 } else { -1.0 };
                let h = Hit { react: React::Launch, lift: 6.8, push: 3.6, stop: 8, fx: "fire".into(), sfx: String::new(), ..Hit::default() };
                let mut v = std::mem::take(&mut self.actors[i]);
                let at = (v.x, 50.0, v.z);
                let who = if by != 0 { by } else { self.actors.iter().find(|a| a.team == 0 && a.id != 0).map(|a| a.id).unwrap_or(0) };
                let who = if v.team == 1 { who } else { 0 };
                self.wound(&mut v, &h, dmg * k, dir, who, 9, at);
                self.actors[i] = v;
            }
        }
        for k in 0..self.props.len() {
            if self.props[k].hp > 0.0 && (self.props[k].x - x).abs() < r && !self.props[k].gone {
                self.props[k].hp = 0.5;
                self.hurt_prop(k, 20.0, 20.0);
            }
        }
    }

    // ---- items ----------------------------------------------------------------------------

    pub fn drop_item(&mut self, item: &str, uses: u32, x: f32, z: f32) -> u32 {
        let id = self.id();
        let uses = if uses == 0 { self.data.items.get(item).map(|d| d.uses).unwrap_or(1) } else { uses };
        self.things.push(Thing { id, item: item.into(), x: clamp(x, self.cam + 20.0, self.cam + VIEW_W - 20.0), z: z + 0.5, y: 10.0, vy: 2.6, uses, team: 9, ..Thing::default() });
        id
    }

    fn try_pickup(&mut self, a: &mut Actor) -> bool {
        if a.item.is_some() {
            return false;
        }
        let near = self.things.iter().position(|t| {
            t.team == 9 && t.y < 4.0 && self.data.items.get(&t.item).is_some_and(|d| d.kind == "weapon") && (t.x - a.x).abs() < 28.0 && (t.z - a.z).abs() < 14.0
        });
        let Some(i) = near else { return false };
        let flick = &self.kits[a.kit].def.binds.flick;
        if !flick.is_empty() {
            // No hand free: up off the floor with it, and `shoot` finds it
            // again. If nobody does, it falls back to where it lay.
            let flick = flick.clone();
            let t = &mut self.things[i];
            (t.vy, t.vx, t.y, t.age) = (6.4, 0.0, 1.0, 0);
            t.x = a.x + a.face * 26.0;
            t.z = a.z + 1.0;
            return self.start(a, &flick);
        }
        let t = self.things.remove(i);
        a.item = Some(Held { item: t.item, uses: t.uses });
        a.vx = 0.0;
        a.vz = 0.0;
        self.go(a, St::Pickup, "pickup");
        self.sfx("pickup", a.x);
        true
    }

    /// Food and money come up just by walking over them.
    fn scoop(&mut self, a: &mut Actor) {
        for i in 0..self.things.len() {
            let t = &self.things[i];
            if t.team != 9 || t.gone || t.age < 16 || t.y > 20.0 || (t.x - a.x).abs() > 22.0 || (t.z - a.z).abs() > 13.0 {
                continue;
            }
            let Some(d) = self.data.items.get(&t.item).cloned() else { continue };
            if d.kind != "food" && d.kind != "cash" {
                continue;
            }
            if d.heal > 0.0 && a.hp >= a.max_hp && d.score == 0 {
                continue;
            }
            let (x, z) = (t.x, t.z);
            self.things[i].gone = true;
            a.hp = (a.hp + d.heal).min(a.max_hp);
            a.green = a.green.min(a.max_hp - a.hp);
            a.meter = (a.meter + d.meter).min(100.0);
            a.score += d.score;
            self.sfx(if d.heal > 0.0 { "eat" } else { "coin" }, x);
            let text = if d.heal > 0.0 { format!("+{}", d.heal as i32) } else if d.meter > 0.0 { "STAR".into() } else { format!("{}", d.score) };
            self.events.push(Ev::Text { x, y: 40.0, z, text, kind: if d.heal > 0.0 { 3 } else { 0 } });
            if let Some(p) = a.player {
                self.events.push(Ev::Pickup(p, t_name(&d)));
            }
        }
    }

    fn shoot(&mut self, a: &mut Actor, s: &Shot, kit: &Kit) {
        let c = &kit.clips[a.clip];
        let j = *c.at(a.ct);
        if s.item == "floor" {
            let near = |t: &&mut Thing| t.team == 9 && !t.gone && (t.x - a.x).abs() < 52.0 && (t.z - a.z).abs() < 18.0;
            let weapon = |t: &&mut Thing| self.data.items.get(&t.item).is_some_and(|d| d.kind == "weapon");
            if let Some(t) = self.things.iter_mut().filter(near).find(weapon) {
                (t.team, t.owner, t.age) = (a.team, a.id, 0);
                (t.vx, t.vy, t.vz) = (a.face * s.vx, s.vy, 0.0);
                t.y = if s.y > 0.0 { s.y } else { t.y.max(40.0) };
                a.stop = 4;
                let own = self.data.items.get(&t.item).map(|d| d.fx.clone()).filter(|f| !f.is_empty());
                self.events.push(Ev::Hit { x: a.x + a.face * 30.0, y: if s.y > 0.0 { s.y + 8.0 } else { 70.0 }, z: a.z + 1.0, dir: a.face, fx: own.unwrap_or("wood".into()), power: 0.4, dmg: 0.0, team: 9 });
                self.sfx("knock", a.x);
            }
            return;
        }
        // A held weapon is what leaves the hand; otherwise the move's own item.
        let (item, uses) = match a.item.take() {
            Some(h) if s.item == "held" || a.team == 0 => (h.item, h.uses),
            Some(h) => {
                a.item = Some(h);
                (s.item.clone(), 1)
            }
            None => (s.item.clone(), 1),
        };
        let tgt = self.find(a.mind.target).map(|i| (self.actors[i].x, self.actors[i].z));
        for n in 0..s.count.max(1) {
            let id = self.id();
            let fan = n as f32 - (s.count.max(1) - 1) as f32 * 0.5;
            let (mut vx, mut vy, mut vz) = (a.face * s.vx, s.vy, fan * 0.8);
            let y = if s.y > 0.0 { s.y } else { j.hand_r[1] as f32 };
            let mut x = a.x + a.face * j.hand_r[0] as f32;
            if let (true, Some((tx, tz))) = (s.lob, tgt) {
                // Solve for a landing at the target's feet.
                let g = self.data.tuning.gravity;
                let time = (vy + (vy * vy + 2.0 * g * y).sqrt()) / g;
                vx = clamp((tx + fan * 46.0 - x) / time, -7.0, 7.0);
                vz = (tz - a.z) / time;
            }
            let mut over = 0.0;
            if a.team == 0 {
                if let Some(d) = self.data.items.get(&item).filter(|d| d.reels) {
                    // A line is thrown at somebody, or at least at something. It
                    // is met with the point, which is a good way from the hand,
                    // unless there is somebody nearer than that.
                    let tip = j.hand_r[0] as f32 + if d.butt > 0.0 { d.reach } else { 0.0 };
                    x = a.x + a.face * tip;
                    if let Some([far, z, high]) = self.mark(a, d.line, d.reach * 0.9) {
                        over = if far > d.reach * 0.9 { far - 16.0 } else { 0.0 };
                        x = a.x + a.face * tip.min(far - 6.0).max(4.0);
                        let time = ((far - tip) / s.vx.abs().max(1.0)).max(1.0);
                        vz = clamp((z - a.z) / time, -2.4, 2.4);
                        vy = clamp((high - y) / time, -7.0, 5.0);
                    }
                }
            }
            self.things.push(Thing { id, item: item.clone(), x, y, z: a.z + 0.5, vx, vy, vz, uses, team: a.team, owner: a.id, over, ..Thing::default() });
        }
        self.sfx("whoosh", a.x);
    }

    /// What a line would be thrown at: how far off it is, its row, its middle.
    /// The nearest body that is out of `arm`'s reach: those within it are only
    /// in the way, and will be sorry when the line comes back.
    fn mark(&self, a: &Actor, far: f32, arm: f32) -> Option<[f32; 3]> {
        let ok = |x: f32, z: f32, y: f32| ((x - a.x) * a.face > 12.0 && (x - a.x).abs() < far && (z - a.z).abs() < 34.0).then_some([(x - a.x).abs(), z, y]);
        let least = |a: [f32; 3], b: [f32; 3]| if (b[0] < arm, b[0]) < (a[0] < arm, a[0]) { b } else { a };
        let foe = self.actors.iter().filter(|v| v.id != 0 && v.team != a.team && v.hittable() && !matches!(v.st, St::Down | St::Enter));
        let foe = foe.filter_map(|v| ok(v.x, v.z, v.y + self.kits[v.kit].tall * 0.62)).reduce(least);
        foe.or_else(|| self.things.iter().filter(|t| self.tows(t)).chain(self.props.iter().filter(|p| self.tows(p))).filter_map(|t| ok(t.x, t.z, 20.0)).reduce(least))
    }
    /// Whether something without a will of its own comes along on a line.
    fn tows(&self, t: &Thing) -> bool {
        !t.gone && self.data.items.get(&t.item).is_some_and(|d| if t.hp > 0.0 { d.half[0] == 0.0 } else { t.team == 9 && matches!(d.kind.as_str(), "weapon" | "food" | "cash") })
    }

    fn step_things(&mut self) {
        let g = self.data.tuning.gravity;
        for i in 0..self.things.len() {
            let mut t = std::mem::take(&mut self.things[i]);
            t.age += 1;
            let d = self.data.items.get(&t.item).cloned().unwrap_or_default();
            let live = t.team != 9;
            let rolls = live && d.fuse > 0;
            let mut spent = rolls && t.age >= d.fuse;
            if live && d.reels && self.reel(&mut t) {
                self.things[i] = t;
                continue;
            }
            if t.y > 0.0 || t.vy > 0.0 || live {
                t.x += t.vx;
                if t.team == 9 {
                    // What is to be picked up stays where somebody can stand.
                    let (lo, hi) = self.run.rim();
                    t.x = clamp(t.x, lo, hi);
                }
                t.z = clamp(t.z + t.vz, 0.0, self.depth());
                t.vy -= g * if live { d.gravity } else { 1.0 };
                t.y += t.vy;
                t.spin += t.vx * 5.0 + d.spin * t.vx.signum();
                if rolls && !spent {
                    self.roll(&mut t);
                }
            }
            if spent {
                (t.y, t.vy) = (0.0, -1.0);
            }
            if live {
                for k in 0..self.actors.len() {
                    let v = &self.actors[k];
                    if v.team == t.team || !v.alive() || matches!(v.st, St::Down | St::GetUp | St::Thrown | St::Pose | St::Enter) || v.st == St::Fly && d.uses > 1 && rolls {
                        continue;
                    }
                    let kk = &self.kits[v.kit];
                    if t.over > 0.0 && self.find(t.owner).is_some_and(|o| (v.x - self.actors[o].x).abs() < t.over) {
                        continue;
                    }
                    if (v.x - t.x).abs() > kk.half + 9.0 || (v.z - t.z).abs() > 14.0 || t.y > v.y + kk.tall || t.y < v.y - 4.0 {
                        continue;
                    }
                    if v.untouchable() {
                        if v.st == St::Dodge && v.t < 10 && !v.perfect {
                            self.perfect_dodge(k, f32::NAN);
                        }
                        continue;
                    }
                    if v.st == St::Parry && v.t <= self.data.tuning.parry_window {
                        // Send it back where it came from.
                        let v = &mut self.actors[k];
                        t.team = v.team;
                        t.owner = v.id;
                        t.vx = -t.vx * 1.4;
                        t.vz = 0.0;
                        t.vy = t.vy.max(1.0);
                        v.stop = 8;
                        v.perfect = true;
                        v.meter = (v.meter + 10.0).min(100.0);
                        self.events.push(Ev::Hit { x: t.x, y: t.y, z: t.z, dir: t.vx.signum(), fx: "parry".into(), power: 0.7, dmg: 0.0, team: 0 });
                        self.sfx("parry", t.x);
                        break;
                    }
                    let owner = self.find(t.owner);
                    let mul = owner.map(|o| if self.actors[o].team == 0 { self.actors[o].mods.get("weapon") * self.actors[o].mods.get("power") * self.data.tuning.hero_damage } else { self.data.tuning.enemy_damage }).unwrap_or(1.0);
                    let h = Hit {
                        react: if d.react == React::High { React::Low } else { d.react },
                        lift: 4.6,
                        push: 2.8,
                        stop: 7,
                        stun: 24,
                        fx: d.fx.clone(),
                        sfx: d.sfx.clone(),
                        ..Hit::default()
                    };
                    let dmg = d.dmg * 1.2 * mul;
                    let dir = if t.vx == 0.0 { 1.0 } else { t.vx.signum() };
                    let mut v = std::mem::take(&mut self.actors[k]);
                    let at = (t.x, t.y, t.z.max(v.z));
                    let met = self.shield(&mut v, dmg, dir, at);
                    if !met {
                        self.wound(&mut v, &h, dmg, dir, t.owner, t.team, at);
                    }
                    let mut caught = d.reels && !met && v.alive() && v.st == St::Stun;
                    if let (true, true, Some(o)) = (d.reels, v.alive(), owner.filter(|o| self.actors[*o].team == 0)) {
                        let st = &self.kits[v.kit].def.stats;
                        let ok = st.grab && !v.boss && st.weight <= d.pulls;
                        let mut a = std::mem::take(&mut self.actors[o]);
                        a.linked = true;
                        a.victim = v.id;
                        a.stop = 7;
                        let on = self.kits[a.kit].moves[a.mv].shot.as_ref().map(|s| s.pull.clone()).filter(|_| a.st == St::Attack && a.y <= 0.0).unwrap_or_default();
                        if ok && !met {
                            // Out of the air too, if that is where they are.
                            caught = true;
                            (v.st, v.t, v.touch, v.ct, v.vx, v.spin, v.spin_v) = (St::Stun, 0, 40, 0.0, 0.0, 0.0, 0.0);
                            v.clip = self.kits[v.kit].clip("hauled");
                            v.stop = v.stop.max(8);
                            self.events.push(Ev::Shake(4.0));
                            self.sfx("snap", t.x);
                        } else if self.start(&mut a, &on) {
                            // Nobody shifts him. So be it.
                            t.pull = true;
                            t.gone = false;
                            a.stop = 9;
                            self.events.push(Ev::Shake(5.0));
                            self.sfx("snap", t.x);
                        }
                        self.actors[o] = a;
                    }
                    let vid = v.id;
                    self.actors[k] = v;
                    if d.reels {
                        t.hook = if caught || t.pull { vid } else { BACK };
                        t.vx = 0.0;
                        t.age = 0;
                    } else if d.burns > 0 || d.blast > 0.0 {
                        t.y = 0.0;
                        t.vy = -1.0;
                        spent = true;
                    } else if rolls && t.uses > 1 {
                        // Heavier than they are: on to the next.
                        t.uses -= 1;
                        t.vx *= 0.94;
                        t.vy = 2.4;
                        t.jolt = 8;
                        t.hits += 1;
                        let word = self.run.def.sluice.as_ref().map(|s| s.bowled.clone());
                        if let Some(text) = word.filter(|_| t.hits == 2 && t.team != 1) {
                            self.events.push(Ev::Text { x: t.x, y: 150.0, z: t.z, text, kind: 2 });
                        }
                    } else {
                        t.vx *= -0.25;
                        t.vy = 3.0;
                        t.team = 9;
                        t.uses = t.uses.saturating_sub(3);
                        if t.uses == 0 {
                            t.gone = true;
                            self.events.push(Ev::Break { x: t.x, y: t.y, z: t.z, item: t.item.clone() });
                        }
                    }
                    break;
                }
            }
            if t.y <= 0.0 && t.vy <= 0.0 {
                t.y = 0.0;
                if rolls && !spent {
                    t.vy = if t.vy < -2.0 { -t.vy * 0.3 } else { 0.0 };
                } else if t.team != 9 && (d.burns > 0 || d.blast > 0.0) {
                    if d.burns > 0 {
                        self.fires.push(Fire { x: t.x, z: t.z, r: 34.0, ttl: d.burns, team: t.team });
                        self.events.push(Ev::Burst { x: t.x, y: 8.0, z: t.z, r: 34.0 });
                        self.sfx("glass", t.x);
                        self.sfx("fire", t.x);
                    }
                    if d.blast > 0.0 {
                        self.blast(t.x, t.z, d.blast, d.dmg, t.owner);
                    }
                    t.gone = true;
                } else {
                    if t.vy < -2.0 {
                        t.vy = -t.vy * 0.35;
                        t.vx *= 0.5;
                        self.sfx("clink", t.x);
                    } else {
                        t.vy = 0.0;
                        t.vx = 0.0;
                        t.spin = 0.0;
                    }
                    t.team = 9;
                    if d.kind == "shot" {
                        t.gone = true;
                    }
                }
            }
            if t.x < self.cam - 120.0 || t.x > self.cam + VIEW_W + 120.0 {
                t.gone = t.gone || t.team != 9 || t.x < self.cam - 120.0;
            }
            self.things[i] = t;
        }
        for p in &mut self.props {
            p.jolt = p.jolt.saturating_sub(1);
        }
    }

    /// A hook on a line: out, home again, or with somebody on it. Returns
    /// whether it has already been moved.
    fn reel(&mut self, t: &mut Thing) -> bool {
        let Some(o) = self.find(t.owner) else {
            t.gone = true;
            return true;
        };
        let d = self.data.items.get(&t.item).cloned().unwrap_or_default();
        let hero = self.actors[o].team == 0;
        let (ox, oy, oz) = (self.actors[o].x + self.actors[o].face * 20.0, self.actors[o].y + 70.0, self.actors[o].z);
        // Hit whoever holds the line and it goes slack.
        let slack = !self.actors[o].alive() || matches!(self.actors[o].st, St::Hit | St::Fly | St::Stun | St::Down | St::Dead | St::Thrown | St::Held | St::Dodge | St::Reel);
        if t.pull {
            // Fast in somebody who will not budge: `ride` does the rest, and
            // once the blow is in it comes out again.
            let a = &self.actors[o];
            let on = !slack && a.st == St::Attack && t.age < 80 && self.kits[a.kit].moves[a.mv].hits.first().is_some_and(|h| a.ct < h.to as f32 + 1.0);
            match self.find(t.hook) {
                Some(k) if on => {
                    let v = &self.actors[k];
                    (t.x, t.y, t.z) = (v.x - self.actors[o].face * (v.bulwark(self.actors[o].face) + 8.0), v.y + self.kits[v.kit].tall * 0.6, v.z + 1.0);
                }
                _ => t.gone = true,
            }
            return true;
        }
        if t.hook == 0 {
            if slack || (t.x - ox).abs() > d.line {
                t.hook = BACK;
                t.age = 0;
                (t.vx, t.vy) = (0.0, 0.0);
                if d.butt > 0.0 {
                    // From now on it is the hand's end of it that is coming.
                    t.x -= (t.x - ox).signum() * d.reach.min((t.x - ox).abs());
                }
            } else if hero {
                let at = |q: &&Thing| (q.x - t.x).abs() < 9.0 + t.vx.abs() * 0.5 && (q.z - t.z).abs() < 15.0;
                let load = self.props.iter().filter(|p| self.tows(p)).find(at).or_else(|| self.things.iter().filter(|q| self.tows(q)).find(at)).map(|q| (q.id, q.x));
                if let Some((id, x)) = load {
                    (t.load, t.hook, t.age, t.x, t.vx) = (id, BACK, 0, x, 0.0);
                    let a = &mut self.actors[o];
                    (a.linked, a.stop) = (true, 4);
                    self.events.push(Ev::Hit { x, y: 24.0, z: t.z + 1.0, dir: t.vx.signum(), fx: "wood".into(), power: 0.4, dmg: 0.0, team: 9 });
                    self.sfx("snap", x);
                }
            }
            return false;
        }
        if t.hook == BACK {
            let (dx, dy) = (ox - t.x, oy - t.y);
            if t.load != 0 {
                return self.tow(t, o, &d, slack);
            }
            t.x += clamp(dx * 0.25, -d.home, d.home);
            t.y += dy * 0.25;
            t.z += (oz + 0.5 - t.z) * 0.25;
            t.gone = slack || dx.abs() < 14.0 || t.age > 60;
            return true;
        }
        let Some(k) = self.find(t.hook) else {
            t.hook = BACK;
            return true;
        };
        let near = (self.actors[k].x - ox).abs() < d.near;
        if slack || near || self.actors[k].st != St::Stun || t.age > 70 {
            if slack && !near {
                self.sfx("snap", t.x);
            }
            let v = &mut self.actors[k];
            if v.st == St::Stun {
                v.vx = 0.0;
                v.touch = v.t + if near && hero { 46 } else if near { 26 } else { 4 };
                v.clip = self.kits[v.kit].clip("stun");
            }
            if near && !slack && !hero {
                // Straight into whatever is waiting there.
                let m = &mut self.actors[o].mind;
                m.cool = 0;
                m.slot = true;
                m.slot_t = 0;
            }
            t.hook = BACK;
            t.gone = slack || near && hero;
            return true;
        }
        let v = &mut self.actors[k];
        if v.stop == 0 {
            // It bites, it takes up the slack, and then there is no arguing.
            let fast = if hero { (3.0 + v.t as f32 * 1.1).min(d.haul) } else { d.haul };
            v.vx = (ox - v.x).signum() * fast;
            v.vz = clamp((oz - v.z) * 0.2, -2.0, 2.0);
            v.z += v.vz;
            v.face = (ox - v.x).signum();
            v.touch = v.t + 40;
            // On a line nobody stands there: they lean against it with both heels.
            if let Some(&c) = self.kits[v.kit].clip_ix.get("skid").filter(|_| v.team == 0) {
                (v.clip, v.ct) = (c, 4.0 + (v.t % 6) as f32 * 0.25);
            }
            if hero {
                let (x, y, z, dir, id) = (v.x, v.y, v.z, v.face, v.id);
                if v.t % 4 == 0 {
                    self.events.push(Ev::Dust { x, z, big: false });
                }
                let (by, team) = (t.owner, t.team);
                self.mow(x, y, z, dir, id, by, team);
            } else if v.team == 0 {
                // Whoever hauls a hero in hauls him through whoever stands there,
                // friends or not: nobody hangs on a line behind a broad back.
                let (x, y, z, dir, id) = (v.x, v.y, v.z, v.face, v.id);
                // Bodies keep a body's width between them: it has to reach that far.
                let (by, team) = (t.owner, u8::MAX);
                self.mow(x + dir * 30.0, y, z, dir, id, by, team);
            }
        }
        let v = &self.actors[k];
        (t.x, t.y, t.z) = (v.x + v.face * 6.0, v.y + 84.0, v.z + 1.0);
        true
    }

    /// Something on the line that has no say in it, through whoever is in the way.
    fn tow(&mut self, t: &mut Thing, o: usize, d: &ItemDef, slack: bool) -> bool {
        let (ax, az, face) = (self.actors[o].x, self.actors[o].z, self.actors[o].face);
        let to = ax + face * (d.near + 4.0);
        let step = clamp(to - t.x, -d.haul, d.haul);
        let done = slack || step.abs() < 1.0 || t.age > 70;
        t.x += step;
        t.z += clamp((az - t.z) * 0.2, -2.0, 2.0);
        t.y = 18.0;
        let (x, z, dir, by, team) = (t.x, t.z, if step >= 0.0 { 1.0 } else { -1.0 }, t.owner, t.team);
        let mut heavy = false;
        if let Some(q) = self.props.iter_mut().find(|q| q.id == t.load && !q.gone) {
            (q.x, q.z, q.jolt) = (x, z, 4);
            heavy = true;
        } else if let Some(q) = self.things.iter_mut().find(|q| q.id == t.load && !q.gone && q.team == 9) {
            (q.x, q.z, q.y, q.vx, q.vy, q.vz) = (x, z, 6.0, 0.0, 0.0, 0.0);
            q.age = q.age.max(16);
        } else {
            t.load = 0;
            return true;
        }
        if heavy {
            self.mow(x, 0.0, z, dir, 0, by, team);
        }
        if done {
            t.load = 0;
            t.gone = true;
        }
        true
    }

    fn step_fires(&mut self) {
        for f in &mut self.fires {
            f.ttl = f.ttl.saturating_sub(1);
        }
        self.fires.retain(|f| f.ttl > 0);
        if self.tick % 20 != 0 {
            return;
        }
        for fi in 0..self.fires.len() {
            let f = self.fires[fi].clone();
            for i in 0..self.actors.len() {
                let v = &self.actors[i];
                if v.id == 0 || v.team == f.team || !v.hittable() || v.y > 14.0 || matches!(v.st, St::Fly | St::Down | St::Held) {
                    continue;
                }
                if (v.x - f.x).abs() < f.r && (v.z - f.z).abs() < f.r * 0.45 {
                    let mut v = std::mem::take(&mut self.actors[i]);
                    // Once it makes a hero jump, and clear of it. After that it
                    // only hurts: nobody is held in a fire by the fire.
                    if v.team == 0 {
                        let out = if v.x >= f.x { 1.0 } else { -1.0 };
                        if v.burnt > 0 && self.tick < v.burnt + 90 {
                            v.hp = (v.hp - 2.0).max(1.0);
                            v.flash = 3;
                            self.events.push(Ev::Hit { x: v.x, y: 30.0, z: v.z + 1.0, dir: out, fx: "fire".into(), power: 0.1, dmg: 2.0, team: f.team });
                        } else {
                            v.burnt = self.tick.max(1);
                            let h = Hit { react: React::Low, stun: 10, push: 5.0, stop: 3, fx: "fire".into(), sfx: "burn".into(), ..Hit::default() };
                            let at = (v.x, 30.0, v.z + 1.0);
                            self.wound(&mut v, &h, 5.0, out, 0, f.team, at);
                        }
                        self.actors[i] = v;
                        continue;
                    }
                    let h = Hit { react: React::Low, stun: 14, push: 0.6, stop: 2, fx: "fire".into(), sfx: "burn".into(), ..Hit::default() };
                    let at = (v.x, 30.0, v.z + 1.0);
                    let who = self.actors.iter().find(|a| a.id != 0 && a.team == f.team).map(|a| a.id).unwrap_or(0);
                    self.wound(&mut v, &h, 5.0, 0.0, who, f.team, at);
                    self.actors[i] = v;
                }
            }
        }
    }

    /// Nobody walks through a crate. A step deeper or nearer takes them round
    /// it, whichever way is shorter and has room.
    fn furniture(&mut self) {
        let far = self.run.def.depth;
        for k in 0..self.props.len() {
            let p = &self.props[k];
            if p.hp <= 0.0 || p.gone || !self.data.items.get(&p.item).is_some_and(|d| d.solid && d.half[0] <= 0.0) {
                continue;
            }
            let (px, pz) = (p.x, p.z);
            for i in 0..self.actors.len() {
                let a = &self.actors[i];
                if a.id == 0 || !a.grounded() || !(a.free() || a.st == St::Land) {
                    continue;
                }
                let (rx, rz) = (14.0 + self.kits[a.kit].half * 0.5, 11.0);
                let (dx, dz) = ((a.x - px) / rx, (a.z - pz) / rz);
                let d = (dx * dx + dz * dz).sqrt();
                if d >= 1.0 {
                    continue;
                }
                if a.boss && a.st != St::Land && a.vx.abs() + a.vz.abs() > 0.3 {
                    // They did not get where they are by walking round things.
                    self.props[k].hp = 1.0;
                    self.hurt_prop(k, 99.0, 30.0);
                    break;
                }
                let side = if pz < rz + 2.0 { 1.0 } else if pz > far - rz - 2.0 { -1.0 } else if dz.abs() > 0.05 { dz.signum() } else if pz > far * 0.5 { -1.0 } else { 1.0 };
                let z = pz + side * rz * (1.0 - dx * dx).max(0.0).sqrt();
                let (step, into) = (clamp(z - a.z, -1.7, 1.7), a.vx * (px - a.x) > 0.0);
                let a = &mut self.actors[i];
                a.z = clamp(a.z + step, 0.0, far);
                if into && (z - a.z).abs() > 3.0 {
                    // Not round it yet: no further until they are.
                    a.x -= a.vx * 0.85;
                }
            }
        }
    }

    /// Bodies keep a little room between them, on the page above all: a step
    /// deeper into the street hardly shows, a step to the side does.
    /// A fight has a clear front: whoever is only waiting and has ended up
    /// between it and the viewer gets out of the picture, to the nearer side.
    fn clear(&mut self) {
        for h in 0..self.actors.len() {
            let o = &self.actors[h];
            if o.id == 0 || o.team != 0 || !o.alive() {
                continue;
            }
            // From the hero to whoever they are busy with.
            let (z, mut lo, mut hi) = (o.z, o.x, o.x);
            for v in self.actors.iter().filter(|v| v.team == 1 && v.id != 0 && v.by == o.id && matches!(v.st, St::Hit | St::Stun | St::Held | St::Attack) && (v.x - o.x).abs() < 130.0) {
                (lo, hi) = (lo.min(v.x), hi.max(v.x));
            }
            for e in self.actors.iter_mut().filter(|e| e.team == 1 && e.id != 0 && e.free() && !e.mind.slot && !e.boss && e.z > z + 6.0) {
                let wide = 44.0 + self.kits[e.kit].half;
                let (l, r) = (e.x - (lo - wide), hi + wide - e.x);
                if l <= 0.0 || r <= 0.0 {
                    continue;
                }
                // Not off the page: then it is the long way round.
                let left = if lo - wide < self.cam + 22.0 { false } else if hi + wide > self.cam + VIEW_W - 22.0 { true } else { l < r };
                e.x += if left { -(l * 0.10).min(2.0) } else { (r * 0.10).min(2.0) };
            }
        }
    }

    /// Two heroes do not stand in one another, and nobody stands in the picture
    /// of somebody else's heavy blow.
    fn share(&mut self, i: usize, k: usize) {
        let (a, b) = (&self.actors[i], &self.actors[k]);
        if a.gone || b.gone || a.id == 0 || b.id == 0 {
            return;
        }
        let (dx, dz) = (b.x - a.x, b.z - a.z);
        let side = if dx >= 0.0 { 1.0 } else { -1.0 };
        if a.team == 0 && b.team == 0 {
            let loose = |o: &Actor| o.grounded() && o.stop == 0 && matches!(o.st, St::Idle | St::Walk | St::Run | St::Attack | St::Land);
            let (la, lb) = (loose(a), loose(b));
            if self.hush > 0 && (a.id == self.super_by || b.id == self.super_by) && dx.abs() < 118.0 {
                // It is the other one's page: out of the picture.
                let (o, away) = if a.id == self.super_by { (k, side) } else { (i, -side) };
                let o = &mut self.actors[o];
                if o.grounded() && !matches!(o.st, St::Down | St::GetUp) {
                    o.x += away * ((118.0 - dx.abs()) * 0.16).min(5.0);
                }
                return;
            }
            if dx.abs() < 84.0 && dz.abs() < 62.0 && a.grounded() && b.grounded() && (la || lb) {
                // A shoulder, not a wall: walking on wins. Whoever is held in a
                // blow stays put, and the other makes all of the room.
                let (p, far) = ((1.0 - dx.abs() / 84.0) * 3.4, self.run.def.depth);
                // One in front and one behind can both be seen; two in one place
                // are nobody. At the kerb it is the other who gives.
                let z = if dz >= 0.0 { 1.5 } else { -1.5 } * (1.0 - dz.abs() / 34.0).max(0.0);
                let (wa, wb) = match (la, lb) {
                    (true, true) => (1.0, 1.0),
                    (true, false) => (1.6, 0.0),
                    _ => (0.0, 1.6),
                };
                // Nobody is held up by a friend: who walks into one goes round.
                let give = |o: &Actor, d: f32| if o.vx * d < -0.2 { 0.0 } else { d };
                let (da, db) = (give(a, -side * p * wa), give(b, side * p * wb));
                self.actors[i].x += da;
                self.actors[k].x += db;
                self.actors[i].z = clamp(self.actors[i].z - z * wa, 0.0, far);
                self.actors[k].z = clamp(self.actors[k].z + z * wb, 0.0, far);
            }
            return;
        }
        // Whoever is held in a big hit, and whoever happens to be next to them.
        let held = |o: &Actor| o.stop >= 4 && matches!(o.st, St::Hit | St::Fly | St::Stun | St::Attack);
        let by = |o: &Actor| o.team == 1 && !o.boss && o.stop == 0 && o.grounded() && (o.free() || o.st == St::Hit);
        let (one, away) = if held(a) && by(b) { (k, side) } else if held(b) && by(a) { (i, -side) } else { return };
        if dx.abs() < 58.0 && dz.abs() < 46.0 {
            let far = self.run.def.depth;
            let o = &mut self.actors[one];
            o.x += away * (58.0 - dx.abs()).min(3.4);
            // Better behind it than in front of it.
            o.z = clamp(o.z - 0.7, 0.0, far);
        }
    }

    fn separate(&mut self) {
        const WIDE: f32 = 100.0;
        // Whoever is doubled over a fist takes up more room in front.
        const DOUBLED: f32 = 10.0;
        self.clear();
        for i in 0..self.actors.len() {
            for k in i + 1..self.actors.len() {
                self.share(i, k);
                let (a, b) = (&self.actors[i], &self.actors[k]);
                if a.team != b.team && a.id != 0 && b.id != 0 && a.grounded() && b.grounded() {
                    let (h, f) = if a.team == 0 { (i, k) } else { (k, i) };
                    let (o, e) = (&self.actors[h], &self.actors[f]);
                    let (dx, dz) = (e.x - o.x, (e.z - o.z).abs());
                    let away = if dx >= 0.0 { 1.0 } else { -1.0 };
                    // Nobody is worn by anybody. Whoever can be caught hold of may
                    // come close enough for it, and a boss may not even do that.
                    let loose = |o: &Actor| matches!(o.st, St::Idle | St::Walk | St::Run | St::Land | St::Hit | St::Stun | St::Attack | St::Parry) || o.st == St::Dodge && o.t > 14;
                    let open = e.guard <= 0.0 || e.face * -away < 0.0 || e.st == St::Stun;
                    // Only by walking into them: everybody else gets a body's width.
                    let holds = matches!(o.st, St::Walk | St::Run) && o.vx * away > 0.2;
                    let body = if self.kits[e.kit].def.stats.grab && !e.boss && open && holds { 28.0 } else { (self.kits[o.kit].half + self.kits[e.kit].half + 14.0).max(46.0) + if matches!(e.st, St::Hit | St::Stun) && !e.boss { DOUBLED } else { 0.0 } + if open { 0.0 } else { e.bulwark(away) * 0.8 } };
                    if dx.abs() < body && dz < 16.0 && loose(o) && loose(e) && (o.stop == 0 || e.stop == 0) {
                        let short = body - dx.abs();
                        // The one who is swinging keeps their feet.
                        let (p, q) = match (matches!(o.st, St::Attack | St::Parry), e.st == St::Attack) {
                            // Whoever is held in a blow is not moved at all.
                            _ if o.stop > 0 => (0.0, 1.0),
                            _ if e.stop > 0 => (1.0, 0.0),
                            (true, false) => (0.0, 1.0),
                            (false, true) => (1.0, 0.0),
                            _ => (0.5, 0.5),
                        };
                        self.actors[h].x -= away * (short * 0.7).min(7.0) * p;
                        self.actors[f].x += away * (short * 0.7).min(7.0) * q;
                        continue;
                    }
                    // A broad one hides more of the street than a thin one, and
                    // most of all from in front.
                    // A boss goes where a boss is going.
                    let hides = 64.0 + if e.boss { 0.0 } else { ((self.kits[e.kit].half - 15.0).max(0.0) + if e.z > o.z { 10.0 } else { 0.0 }) * 1.2 };
                    if dz >= 16.0 && dz < if e.boss { 54.0 } else { 70.0 } && dx.abs() < hides && e.free() && (o.free() || o.st == St::Attack) {
                        // One behind the other is one picture of two people:
                        // whoever is not busy steps out of it, boss or no boss.
                        let step = ((hides - dx.abs()) * 0.12).clamp(0.3, 3.6);
                        self.actors[f].x += away * step;
                    }
                    let (o, e) = (&self.actors[h], &self.actors[f]);
                    if o.free() && e.free() {
                        // Fighters size each other up at arm's length. Only the
                        // hero may close that gap, by walking into a hold.
                        let gap = self.data.tuning.room + (self.kits[o.kit].half + self.kits[e.kit].half - 32.0) * 0.6 + e.bulwark(-e.face);
                        if dx.abs() < gap && dz < 9.0 && o.vx * dx <= 0.1 {
                            self.actors[f].x += away * (gap - dx.abs()).min(1.9);
                        }
                    } else if e.free() && matches!(o.st, St::Down | St::GetUp | St::Hit | St::Fly | St::Stun) && dx.abs() < 72.0 && dz < 34.0 {
                        // Nobody stands on, or in front of, somebody who is down.
                        self.actors[f].x += away * ((72.0 - dx.abs()) * 0.14).min(2.4);
                    } else if matches!(e.st, St::Down) && matches!(o.st, St::Idle | St::Walk | St::Land | St::Attack) && dx.abs() < 62.0 && dz < 26.0 && e.stop == 0 {
                        // Nor does a hero stand in whoever they have just put
                        // there: the fallen slide on a little, and a hero with
                        // nothing else to do takes half a step back.
                        let short = 62.0 - dx.abs();
                        let edge = |x: f32| (x - self.cam).min(self.cam + VIEW_W - x);
                        let slides = e.t < 30 && edge(e.x) > 60.0;
                        let back = matches!(o.st, St::Idle | St::Attack) && !slides;
                        // With the edge of the page behind them: over the body.
                        let away = if edge(o.x) < 70.0 { (o.x - self.cam - VIEW_W * 0.5).signum() } else { away };
                        if slides {
                            self.actors[f].x += away * (short * 0.10).min(2.2);
                        }
                        if back {
                            self.actors[h].x -= away * (short * 0.10).clamp(0.6, 1.9);
                        }
                    } else if e.boss && !e.free() && matches!(o.st, St::Down | St::GetUp) && dx.abs() < 60.0 && dz < 30.0 {
                        // A boss with something to say is not moved. The hero is.
                        self.actors[h].x -= away * ((60.0 - dx.abs()) * 0.12).min(3.0);
                    }
                    continue;
                }
                // The fallen, and those on their way down, roll clear of each other.
                let limp = |o: &Actor| o.team == 1 && o.id != 0 && o.y <= 0.0 && o.stop == 0 && matches!(o.st, St::Down | St::Reel | St::GetUp);
                if limp(a) && limp(b) {
                    let (dx, dz) = (b.x - a.x, b.z - a.z);
                    let near = 1.0 - dx.abs() / 104.0;
                    if near > 0.0 && dz.abs() < 26.0 {
                        let (x, z) = (if dx >= 0.0 { 1.5 } else { -1.5 } * near, if dz >= 0.0 { 0.9 } else { -0.9 });
                        let far = self.run.def.depth;
                        for (n, s) in [(i, -1.0), (k, 1.0)] {
                            let o = &mut self.actors[n];
                            // Only while they still slide, not once they lie there.
                            let slides = if o.st == St::Down && o.t > 22 { 0.0 } else { 1.0 };
                            o.x += s * x * slides;
                            o.z = clamp(o.z + s * z * slides, 0.0, far);
                        }
                    }
                    continue;
                }
                // And nobody stands on a friend who is down: a step to the side.
                let stands = |o: &Actor| o.team == 1 && o.id != 0 && !o.boss && o.stop == 0 && o.y <= 0.0 && matches!(o.st, St::Idle | St::Walk);
                if limp(a) && stands(b) || limp(b) && stands(a) {
                    let (s, l) = if stands(a) { (i, k) } else { (k, i) };
                    let (dx, dz) = (self.actors[s].x - self.actors[l].x, self.actors[s].z - self.actors[l].z);
                    if dx.abs() < 58.0 && dz.abs() < 26.0 {
                        let far = self.run.def.depth;
                        let o = &mut self.actors[s];
                        o.x += if dx >= 0.0 { 1.0 } else { -1.0 } * (1.0 - dx.abs() / 58.0) * 2.6;
                        // Behind, if it is all the same: a body on the floor is low.
                        o.z = clamp(o.z + if dz > 4.0 && front(o.z, far) { 0.7 } else { -0.7 }, 0.0, far);
                    }
                    continue;
                }
                // Two in the air together part, far enough to be told from each
                // other and near enough for one more blow to find them both.
                let airs = |o: &Actor| o.team == 1 && o.id != 0 && o.stop == 0 && o.st == St::Fly && !o.lost && !o.boss;
                if self.hush == 0 && airs(a) && airs(b) {
                    let (dx, dy, dz) = (b.x - a.x, (b.y - a.y).abs(), b.z - a.z);
                    let near = 1.0 - dx.abs() / 72.0;
                    if near > 0.0 && dy < 70.0 {
                        let (x, z) = (if dx >= 0.0 { 3.4 } else { -3.4 } * near, if dz >= 0.0 { 0.5 } else { -0.5 });
                        let far = self.run.def.depth;
                        for (n, s) in [(i, -1.0), (k, 1.0)] {
                            self.actors[n].x += s * x;
                            self.actors[n].z = clamp(self.actors[n].z + s * z, 0.0, far);
                        }
                    }
                    continue;
                }
                // Two caught by the same fist drift apart as they reel.
                let gives = |o: &Actor| o.free() || matches!(o.st, St::Hit | St::Stun) && o.stop == 0;
                // Whoever is in the middle of a blow, or of falling over, is not
                // moved, but is made room for.
                let swings = |o: &Actor| matches!(o.st, St::Attack | St::Reel) && o.grounded();
                let up = |o: &Actor| o.team == 1 && o.id != 0 && (gives(o) || swings(o));
                if !up(a) || !up(b) || self.ringed.contains(&a.id) && self.ringed.contains(&b.id) {
                    continue;
                }
                let (dx, dz) = (b.x - a.x, b.z - a.z);
                // Those taking the same beating fan out, but not out of reach
                // of the blow that finishes it.
                let taking = |o: &Actor| matches!(o.st, St::Hit | St::Stun);
                let wide = if taking(a) && taking(b) { if self.hush > 0 { 26.0 } else { 78.0 } } else { WIDE } + (self.kits[a.kit].half + self.kits[b.kit].half - 32.0) * 0.8 + if a.boss != b.boss { 26.0 } else { 0.0 };
                let near = 1.0 - dz.abs() / 160.0;
                if dx.abs() < wide && near > 0.0 {
                    // Whoever's turn it is walks on; the other makes way.
                    let (p, q) = match (a.mind.slot || swings(a), b.mind.slot || swings(b)) {
                        // Two blows at once out of one place are nobody's blow.
                        _ if swings(a) && swings(b) => (0.35, 0.35),
                        _ if swings(a) => (0.0, 1.0),
                        _ if swings(b) => (1.0, 0.0),
                        // A body knocked into the next one takes his place.
                        _ if a.free() != b.free() => if a.free() { (1.0, 0.0) } else { (0.0, 1.0) },
                        (true, false) => (0.0, 1.0),
                        (false, true) => (1.0, 0.0),
                        _ => (0.5, 0.5),
                    };
                    let k0 = (1.0 - dx.abs() / wide) * near.max(0.3);
                    let hard = if a.free() || b.free() { 4.6 } else { 3.0 };
                    // Two who are going opposite ways pass, one behind the other,
                    // instead of holding each other up.
                    let walks = |o: &Actor| matches!(o.st, St::Walk | St::Run);
                    let pass = walks(a) && walks(b) && (b.vx - a.vx) * dx < 0.0 && dz.abs() < 34.0;
                    let s = if dx >= 0.0 { hard } else { -hard } * if pass { k0 * 0.25 } else { k0 };
                    let z = if dz >= 0.0 { 1.0 } else { -1.0 } * if pass { 2.4 } else { 0.8 * k0 };
                    let far = self.run.def.depth;
                    let (lo, hi) = (self.cam + 22.0 - self.wing(), self.cam + VIEW_W - 22.0 + self.wing());
                    let push = |x: f32, d: f32| if d < 0.0 && x < lo || d > 0.0 && x > hi { x } else { x + d };
                    self.actors[i].x = push(self.actors[i].x, -s * p);
                    self.actors[k].x = push(self.actors[k].x, s * q);
                    self.actors[i].z = clamp(self.actors[i].z - z * p, 0.0, far);
                    self.actors[k].z = clamp(self.actors[k].z + z * q, 0.0, far);
                }
            }
        }
    }
}

impl Actor {
    /// How far a raised shield stands in front of a blow going `dir`.
    pub fn bulwark(&self, dir: f32) -> f32 {
        if self.guard > 0.0 && self.face * dir < 0.0 && matches!(self.st, St::Idle | St::Walk | St::Run | St::Land) { 20.0 } else { 0.0 }
    }
}

/// Whether there is floor left in front of somebody.
fn front(z: f32, far: f32) -> bool {
    z < far - 8.0
}

/// The height a tumbling body takes up: it turns about its middle.
pub fn lofted(v: &Actor, k: &Kit) -> (f32, f32) {
    let (mid, half) = (v.y + k.tall * 0.5, k.tall * (0.26 + 0.24 * v.spin.to_radians().cos().abs()));
    (mid - half, mid + half)
}

fn t_name(d: &ItemDef) -> String {
    d.name.clone()
}
