//! A stage while it is being played: who runs it and what they keep track of.
//!
//! [`director`] sends in the fights, [`door`] has people come in, [`camera`] looks,
//! [`hazard`] bites, [`big`] is in the way. What else a place can do is a
//! [`Device`](crate::device::Device).

mod big;
mod camera;
mod director;
mod door;
mod hash;
mod hazard;

pub use hazard::Peril;

use crate::data::*;
use crate::device::Shelf;
use crate::kit::Kit;
use crate::sim::*;
use haymaker_forge::math::{clamp, Rng};
use std::rc::Rc;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Phase {
    #[default]
    Roam,
    Fight,
    Clear,
    Done,
}

#[derive(Clone, Debug, Default)]
pub struct Run {
    /// The stage as its file has it. Shared, because a world is copied whole and
    /// nothing in a fight changes it: `Rc::make_mut` for whoever must.
    pub def: Rc<Stage>,
    /// How often the wire has been announced.
    pub told: u32,
    pub enc: usize,
    /// How far each gang has got through its own.
    pub turns: Vec<u8>,
    pub phase: Phase,
    pub wave: usize,
    pub queue: Vec<(u32, Spawn)>,
    pub left: f32,
    pub right: f32,
    pub t: u32,
    pub time: u32,
    pub over: bool,
    pub waves_run: u32,
    pub begun: bool,
    /// Ticks left on the clock of a bonus round, then ticks since it ended.
    pub clock: u32,
    pub after: u32,
    pub won: bool,
    /// Where the floor ends just now; both 0 when it doesn't.
    pub brink: [f32; 2],
    /// Every flag raised so far.
    pub raised: Vec<String>,
    /// What the belts and the presses are doing.
    pub works: crate::belts::Works,
    /// Two on one line, if there are any.
    pub tether: Option<crate::tether::Tether>,
    /// Whether the lights are out, and what is coming in from the sea.
    pub sea: crate::wreck::Sea,
    /// Whether the train is on time, and what the house thinks of this.
    pub train: crate::house::Train,
    pub crowd: crate::house::Crowd,
    pub gate: crate::sluice::Gate,
    /// How a deck on ropes hangs just now.
    pub hung: crate::sling::Hung,
    /// What the loads over the street are doing, and the winch of each.
    pub rigs: Vec<crate::hoist::Rig>,
    pub winches: Vec<u32>,
    /// Everybody held their breath this tick, and the place with them.
    pub held: bool,
    /// What the devices of the game's own keep.
    pub shelf: Shelf,
    /// How often somebody has been told about them, and when.
    pub hinted: u32,
    pub hint: u64,
    /// What is said before this fight, until whoever says it is there.
    pub speak: String,
    /// How far to the left and right of the page there is still something to see:
    /// where the page itself may go no further, and the street does.
    pub past: [f32; 2],
    /// Lives each player has lost here.
    pub falls: [u32; 2],
}
impl Run {
    /// How far a picture `k` of the way to the next tick shows the place to be. In
    /// a tick in which nothing moved it is all the way there already: without that
    /// a wave shakes by twelve units, sixty times a second, for as long as a super
    /// goes on in front of it.
    pub fn part(&self, k: f32) -> f32 {
        if self.held { 1.0 } else { k }
    }
    /// How far to either side there is something to stand on.
    pub fn rim(&self) -> (f32, f32) {
        if self.brink[1] > self.brink[0] { (self.brink[0] + 12.0, self.brink[1] - 12.0) } else { (-1e9, 1e9) }
    }
    /// Nothing underfoot at this x.
    pub fn beyond(&self, x: f32) -> bool {
        self.brink[1] > self.brink[0] && (x < self.brink[0] || x > self.brink[1])
    }
    pub fn last_wave(&self) -> bool {
        self.phase == Phase::Fight && self.queue.is_empty() && self.def.encounters.get(self.enc).is_some_and(|e| self.wave >= e.waves.len())
    }
}

/// How a player comes into a stage.
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Entry {
    pub fighter: String,
    pub tint: String,
    pub mods: Mods,
    pub lives: i32,
    pub score: u32,
    pub hp: f32,
    pub meter: f32,
}

impl World {
    pub fn new(data: Rc<GameData>, kits: Rc<Vec<Kit>>, stage: &str, heroes: &[Entry], seed: u32) -> World {
        let def = data.stages.get(stage).cloned().unwrap_or_default();
        World::with(data, kits, def, heroes, seed)
    }

    /// A picture: the cast holds its poses and nobody fights.
    pub fn picture(data: Rc<GameData>, kits: Rc<Vec<Kit>>, def: Stage) -> World {
        let cast = def.cast.clone();
        let mut w = World::with(data, kits, def, &[], 1);
        for c in &cast {
            let kit = w.kit_of(&c.who);
            let id = w.id();
            let clip = w.kits[kit].clip(if c.clip.is_empty() { "relax" } else { &c.clip });
            let item = (!c.item.is_empty()).then(|| Held { item: (&c.item).into(), uses: 1 });
            let kin = w.turn(kit);
            w.actors.push(Actor { id, kit, kin, tint: (&c.tint).into(), team: 2, x: c.x, y: c.y, z: c.z, face: if c.left { -1.0 } else { 1.0 }, st: St::Pose, clip, ct: c.hold.max(id as f32 * 7.0 * (c.hold <= 0.0) as i32 as f32), hp: 1.0, max_hp: 1.0, item, ..Actor::default() });
        }
        w
    }
    /// Moves a picture on by a tick.
    pub fn live(&mut self) {
        self.tick += 1;
        for (a, c) in self.actors.iter_mut().zip(&self.run.def.cast) {
            if c.hold <= 0.0 {
                a.ct += 1.0;
            }
        }
        let [a, b, t] = self.run.def.pan;
        if t > 0.0 {
            let k = (self.tick as f32 / t).min(1.0);
            self.cam = a + (b - a) * k * k * (3.0 - 2.0 * k);
        } else {
            self.cam = a;
        }
    }

    pub fn with(data: Rc<GameData>, kits: Rc<Vec<Kit>>, mut def: Stage, heroes: &[Entry], seed: u32) -> World {
        def.settle(&data.hazards);
        let mut w = World {
            data,
            kits,
            tick: 0,
            rng: Rng::new(seed),
            actors: vec![],
            things: vec![],
            props: vec![],
            fires: vec![],
            events: vec![],
            run: Run { left: 0.0, right: VIEW_W, def: Rc::new(def), ..Run::default() },
            next_id: 0,
            cam: 0.0,
            hush: 0,
            ringed: Ringed::default(),
            super_by: 0,
            swung: 0,
            awe: 0,
            lately: Lately { since: 3, ..Lately::default() },
            slow: 0,
            paused: false,
            calm: false,
            still: false,
            tough: false,
        };
        w.floor(0);
        for (i, h) in heroes.iter().enumerate() {
            w.add_hero(i, h, false);
        }
        for p in w.run.def.clone().props.iter().cloned() {
            let d = w.data.items.get(&p.item).cloned().unwrap_or_default();
            let id = w.id();
            if d.kind == "prop" {
                w.props.push(Thing { id, item: p.item.into(), x: p.x, z: p.z, hp: d.hp, holds: p.holds.into(), team: 9, ..Thing::default() });
            } else {
                w.things.push(Thing { id, item: p.item.into(), x: p.x, z: p.z, uses: d.uses, team: 9, age: 99, ..Thing::default() });
            }
        }
        w.fit();
        w
    }

    /// Raises a script flag: the picture hears of it, and so does every device.
    pub fn raise(&mut self, f: &str) {
        self.raise_by(f, 0);
    }
    /// The same, on somebody's say-so.
    pub fn raise_by(&mut self, f: &str, by: u32) {
        self.events.push(Ev::Flag(f.into()));
        self.heard(f, by);
        if !self.run.raised.iter().any(|r| r == f) {
            self.run.raised.push(f.into());
        }
    }
    /// Lays the floor for a fight.
    fn floor(&mut self, n: usize) {
        let whole = self.run.def.encounters.get(n).is_some_and(|e| e.whole);
        self.run.brink = if whole { [0.0; 2] } else { self.run.def.brink };
    }

    /// Has somebody perform a named move, wherever they are.
    pub fn perform(&mut self, i: usize, name: &str) -> bool {
        let mut a = std::mem::take(&mut self.actors[i]);
        let ok = self.start(&mut a, name);
        self.actors[i] = a;
        ok
    }
}
