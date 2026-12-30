//! The director: camera, encounters, arrivals, hazards, lives.

use crate::data::*;
use crate::kit::Kit;
use crate::sim::*;
use haymaker_forge::exact;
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
    pub def: Shared<Stage>,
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

/// How far a fight at the end of its room is looked after, in units.
pub const PAST: f32 = 110.0;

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

const ENTER_WALK: f32 = 0.0;
const ENTER_DROP: f32 = 1.0;
const ENTER_DOOR: f32 = 2.0;
const ENTER_SEA: f32 = 3.0;
const ENTER_LEAP: f32 = 4.0;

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
        let cast = self.run.def.cast.clone();
        for (a, c) in self.actors.iter_mut().zip(&cast) {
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

    pub fn with(data: Rc<GameData>, kits: Rc<Vec<Kit>>, def: Stage, heroes: &[Entry], seed: u32) -> World {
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
            run: Run { left: 0.0, right: VIEW_W, def: def.into(), ..Run::default() },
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
        for p in w.run.def.props.clone() {
            let d = w.data.items.get(&p.item).cloned().unwrap_or_default();
            let id = w.id();
            if d.kind == "prop" {
                w.props.push(Thing { id, item: p.item.into(), x: p.x, z: p.z, hp: d.hp, holds: p.holds.into(), team: 9, ..Thing::default() });
            } else {
                w.things.push(Thing { id, item: p.item.into(), x: p.x, z: p.z, uses: d.uses, team: 9, age: 99, ..Thing::default() });
            }
        }
        w.rig_up();
        w
    }

    pub fn add_hero(&mut self, i: usize, h: &Entry, drop: bool) {
        let kit = self.kit_of(&h.fighter);
        let max = self.kits[kit].def.stats.hp * h.mods.get("hp");
        let id = self.id();
        let mut a = Actor {
            id,
            kit,
            tint: (&h.tint).into(),
            team: 0,
            player: Some(i),
            x: self.cam - 30.0 - 34.0 * i as f32,
            z: self.depth() * (0.45 + 0.25 * i as f32),
            face: 1.0,
            max_hp: max,
            hp: if h.hp > 0.0 { h.hp.min(max) } else { max },
            meter: h.meter,
            mods: h.mods.clone(),
            lives: h.lives,
            score: h.score,
            st: St::Enter,
            mind: Mind { side: ENTER_WALK, gx: self.cam + 120.0 + 46.0 * i as f32, ..Mind::default() },
            ..Actor::default()
        };
        a.clip = self.kits[kit].clip("walk");
        if drop {
            a.x = self.cam + 120.0;
            a.y = 260.0;
            a.mind.side = ENTER_DROP;
            a.inv = 150;
        }
        self.actors.push(a);
    }

    pub fn respawn(&mut self, a: &mut Actor) {
        a.lives -= 1;
        if let Some(n) = a.player.and_then(|p| self.run.falls.get_mut(p)) {
            *n += 1;
        }
        a.hp = a.max_hp;
        a.green = 0.0;
        a.meter = a.meter.max(50.0);
        a.y = 280.0;
        a.vx = 0.0;
        a.vy = 0.0;
        a.vz = 0.0;
        a.spin = 0.0;
        a.fade = 0.0;
        a.st = St::Enter;
        a.t = 0;
        a.mind.side = ENTER_DROP;
        a.inv = 170;
        a.x = clamp(a.x, self.cam + 80.0, self.cam + VIEW_W - 80.0);
        a.clip = self.kits[a.kit].clip("jump_down");
    }

    pub fn entering(&mut self, a: &mut Actor, kit: &Kit) {
        a.ct += 1.0;
        let k = a.mind.side;
        if k == ENTER_DROP {
            a.vy -= 0.42;
            a.y += a.vy;
            a.clip = kit.clip("jump_down");
            if a.y <= 0.0 {
                a.y = 0.0;
                a.vy = 0.0;
                a.st = St::Land;
                a.t = 0;
                a.clip = kit.clip("land");
                a.ct = 0.0;
                self.sfx("land_big", a.x);
                self.events.push(Ev::Dust { x: a.x, z: a.z, big: true });
                if a.team == 0 {
                    self.quake(a.x, a.z, 170.0, 10.0, a.id, 0, a.id);
                } else {
                    self.events.push(Ev::Shake(3.0 + kit.def.stats.weight * 2.0));
                }
            }
            return;
        }
        if k == ENTER_SEA {
            a.vy -= 0.34;
            a.y += a.vy;
            a.vz = if a.z > self.depth() - 12.0 { -1.5 } else { 0.0 };
            a.z += a.vz;
            a.clip = kit.clip(if a.vy > 0.0 { "jump_up" } else { "jump_down" });
            if a.y <= 0.0 && a.vy < 0.0 {
                a.y = 0.0;
                a.vz = 0.0;
                a.st = St::Land;
                a.t = 0;
                a.clip = kit.clip("land");
                self.sfx("land", a.x);
                self.events.push(Ev::Dust { x: a.x, z: a.z, big: true });
            }
            return;
        }
        if k == ENTER_LEAP {
            // Across the gap from the stair.
            a.vy -= 0.34;
            a.y += a.vy;
            a.x += a.mind.gx;
            a.clip = kit.clip(if a.vy > 0.0 { "jump_up" } else { "jump_down" });
            if a.y <= 0.0 {
                a.y = 0.0;
                a.vy = 0.0;
                a.st = St::Land;
                a.t = 0;
                a.ct = 0.0;
                a.clip = kit.clip("land");
                self.sfx("land_big", a.x);
                self.events.push(Ev::Dust { x: a.x, z: a.z, big: true });
                self.events.push(Ev::Shake(2.0 + kit.def.stats.weight * 1.5));
            }
            return;
        }
        if k == ENTER_DOOR {
            a.fade = clamp(1.0 - a.t as f32 / 22.0, 0.0, 1.0);
            a.z = clamp(a.t as f32 * 0.45, 0.0, 14.0);
            self.set_clip(a, "walk");
            if a.t > 34 {
                a.fade = 0.0;
                a.st = St::Idle;
                a.t = 0;
            }
            return;
        }
        let d = a.mind.gx - a.x;
        a.face = if d >= 0.0 { 1.0 } else { -1.0 };
        let run = a.team == 1 && kit.def.brain.runs;
        self.set_clip(a, if run { "run" } else { "walk" });
        // Somebody in the doorway: round him, not through him.
        let block = self.actors.iter().find(|o| a.team == 1 && o.id != 0 && o.id != a.id && o.team == 1 && !o.gone && o.st != St::Fly && (o.x - a.x) * a.face > -10.0 && (o.x - a.x) * a.face < 74.0 && (o.z - a.z).abs() < 30.0).map(|o| (o.z, o.st == St::Enter));
        let mut haste = 1.0;
        if let Some((z, enters)) = block {
            haste = if enters { 0.35 } else { 0.7 };
            let out = if z > self.depth() - 32.0 || a.z < z && z > 32.0 { -1.0 } else { 1.0 };
            a.z = clamp(a.z + out * 1.5, 2.0, self.depth() - 2.0);
        }
        a.x += a.face * haste * if run { kit.def.stats.run * 0.85 } else { kit.def.stats.walk * 1.1 } * self.data.tuning.pace;
        a.vx = 0.0;
        // The card slams in as they come through the edge of the page, before
        // anybody has laid a hand on them.
        let on = (self.cam + 64.0..self.cam + VIEW_W - 64.0).contains(&a.x);
        if a.boss && !a.mind.named && (on || d.abs() < 6.0) && self.run.tether.as_ref().is_none_or(|t| t.ends[0] != a.id) {
            // One card for a pair of them, once they are both here.
            a.mind.named = true;
            self.events.push(Ev::BossIntro(a.id));
        }
        // Whoever meets a hero on the way to their mark has arrived.
        let met = a.team == 1 && on && self.heroes().any(|h| h.alive() && (h.x - a.x).abs() < if a.boss { 190.0 } else { 90.0 });
        if d.abs() < 6.0 || met && (!a.boss || a.mind.named) {
            a.st = St::Idle;
            a.t = 0;
        }
    }

    /// Which of a gang is next: they take turns, so that four of them are four
    /// different men, and the same four in a replay.
    fn turn(&mut self, kit: usize) -> u8 {
        let n = self.kits[kit].def.kin.len() as u8 + 1;
        let turns = &mut self.run.turns;
        turns.resize(turns.len().max(kit + 1), 0);
        turns[kit] = (turns[kit] + 1) % n;
        (turns[kit] + n - 1) % n
    }

    pub fn spawn(&mut self, s: &Spawn) -> u32 {
        let kit = self.kit_of(&s.who);
        let kin = if s.kin < 0 { self.turn(kit) } else { (s.kin as usize).min(self.kits[kit].def.kin.len()) as u8 };
        let players = self.heroes().filter(|h| h.lives > 0 || h.alive()).count().max(1) as f32;
        let t = &self.data.tuning;
        let def = &self.kits[kit].def;
        let boss = def.brain.boss;
        let hp = def.stats.hp * s.hp.max(0.05) * t.enemy_hp * (1.0 + (players - 1.0) * if boss { 0.7 } else { 0.25 });
        let (poise, guard) = (def.stats.poise, def.stats.guard);
        let sack = def.brain.sack.clone();
        let id = self.id();
        let z = if s.z >= 0.0 { s.z.min(self.depth()) } else { self.rng.range(8.0, self.depth() - 6.0) };
        let mut a = Actor {
            id,
            kit,
            kin,
            tint: (&s.tint).into(),
            team: 1,
            boss,
            z,
            face: -1.0,
            hp,
            max_hp: hp,
            poise,
            guard,
            st: St::Enter,
            ..Actor::default()
        };
        a.clip = self.kits[kit].clip("walk");
        a.mind.sack = sack;
        // They know why they have come.
        a.mind.think = self.rng.int(8);
        a.mind.cool = if boss { 20 } else { 0 } + self.rng.int(24);
        let inset = 40.0 + self.rng.range(0.0, 70.0);
        match s.from.as_str() {
            "left" => {
                a.x = self.cam - self.run.past[0] - 46.0;
                a.face = 1.0;
                a.mind.gx = self.cam + inset;
            }
            "drop" => {
                a.x = clamp(self.run.left + s.x, self.cam + 60.0, self.cam + VIEW_W - 60.0);
                a.y = 300.0;
                a.mind.side = ENTER_DROP;
            }
            "door" => {
                a.x = self.run.left + s.x;
                a.z = 0.0;
                a.fade = 1.0;
                a.mind.side = ENTER_DOOR;
            }
            "tin" => {
                // Dropped on a belt, and carried in.
                (a.x, a.z) = self.hatch().unwrap_or((self.run.left + s.x, a.z));
                a.y = 300.0;
                let ticks = 128 + self.rng.int(16);
                self.shut(&mut a, ticks);
            }
            "sea" => {
                a.x = self.run.left + s.x;
                a.z = self.depth() + 26.0;
                a.y = 1.0;
                a.vy = 7.2;
                a.mind.side = ENTER_SEA;
                self.events.push(Ev::Burst { x: a.x, y: -20.0, z: a.z, r: 1.0 });
                self.sfx("splash", a.x);
            }
            "wait" => {
                a.x = self.run.left + s.x;
                a.st = St::Idle;
            }
            _ => {
                a.x = self.cam + VIEW_W + self.run.past[1] + 46.0;
                a.mind.gx = self.cam + VIEW_W - inset;
            }
        }
        if self.run.brink[1] > 0.0 && matches!(s.from.as_str(), "left" | "right") {
            // 46 ticks in the air, whoever they are.
            let (lo, hi) = self.run.rim();
            let to = if s.from == "left" { lo + inset * 0.7 } else { hi - inset * 0.7 };
            a.face = if s.from == "left" { 1.0 } else { -1.0 };
            a.mind.side = ENTER_LEAP;
            a.mind.gx = (to - a.x) / 46.0;
            a.y = 175.0;
            a.vy = 4.18;
            self.sfx("jump", a.x);
        }
        if boss && s.from != "right" && s.from != "left" {
            self.events.push(Ev::BossIntro(id));
        }
        if !s.item.is_empty() {
            let uses = self.data.items.get(&s.item).map(|d| d.uses).unwrap_or(5);
            a.item = Some(Held { item: (&s.item).into(), uses });
        }
        if a.x > 0.0 {
            a.mind.side = if a.mind.side == ENTER_WALK { ENTER_WALK } else { a.mind.side };
        }
        self.actors.push(a);
        id
    }

    /// Runaways do not hold up a fight.
    pub(crate) fn live_foes(&self) -> usize {
        self.actors.iter().filter(|a| a.team == 1 && !a.gone && !a.lost && a.hp > 0.0 && self.kits[a.kit].def.brain.flees == 0).count()
    }

    pub fn step_stage(&mut self) {
        if self.still {
            let w = (self.run.def.length - VIEW_W).max(0.0);
            let x = self.heroes().find(|h| h.alive()).map(|h| h.x);
            if let Some(x) = x {
                self.cam += clamp((clamp(x - VIEW_W * 0.46, 0.0, w) - self.cam) * 0.09, -7.0, 7.0);
            }
            (self.run.left, self.run.right) = (self.cam, self.cam + VIEW_W);
            self.run.phase = Phase::Roam;
            return;
        }
        self.run.t += 1;
        if self.run.phase != Phase::Done {
            self.run.time += 1;
        }
        // Camera.
        let up: Vec<(f32, f32)> = self.heroes().filter(|h| h.alive() && h.st != St::Enter).map(|h| (h.x, h.face)).collect();
        let next = self.run.def.encounters.get(self.run.enc).map(|e| e.x).unwrap_or(self.run.def.length - VIEW_W);
        if !up.is_empty() {
            let n = up.len() as f32;
            let mean = up.iter().map(|u| u.0).sum::<f32>() / n;
            let lead = up.iter().map(|u| u.1).sum::<f32>() / n * 34.0;
            let (lo, hi) = match self.run.phase {
                Phase::Roam => (self.cam, next.max(self.cam)),
                // A fight has a room, and the room has some give.
                _ => {
                    let (give, end) = (self.data.tuning.give, (self.run.def.length - VIEW_W).max(0.0));
                    let hi = (self.run.right - VIEW_W).max(self.run.left);
                    // Not as far as the next one, or that would begin on top of it.
                    let then = self.run.def.encounters.get(self.run.enc + 1).map_or(end, |e| if e.x > self.run.left { e.x - 12.0 } else { end });
                    ((self.run.left - give).max(0.0).min(self.run.left), (hi + give).min(end).min(then).max(hi))
                }
            };
            let want = clamp(mean + lead - VIEW_W * if self.run.phase == Phase::Roam { 0.42 } else { 0.5 }, lo, hi);
            self.cam += clamp((want - self.cam) * 0.09, -5.0, 5.0);
            if (want - self.cam).abs() < 0.3 {
                self.cam = want;
            }
            let fight = self.run.phase == Phase::Fight;
            // Beyond a brink there is nothing underfoot, but plenty to look at.
            let airy = self.run.brink[1] > 0.0;
            let past = |stuck: bool, spare: f32| if fight && stuck { if airy { PAST } else { clamp(spare, 0.0, PAST) } } else { 0.0 };
            self.run.past = [past(self.cam <= lo + 2.0, self.cam), past(self.cam >= hi - 2.0, self.run.def.length - VIEW_W - self.cam)];
        }
        if self.run.phase == Phase::Roam {
            self.run.left = self.cam;
            self.run.right = self.cam + VIEW_W;
        }
        match self.run.phase {
            Phase::Roam => {
                if let Some(e) = self.run.def.encounters.get(self.run.enc).cloned() {
                    // Whoever is next does not wait at the far end of an empty
                    // street: they come and meet them, as far as a fight may
                    // spill anyway.
                    let meet = if e.boss || e.whole || !e.before.is_empty() || self.run.t < 50 { 0.0 } else { self.data.tuning.meet.min(self.data.tuning.give) };
                    if self.cam >= e.x - 1.0 - meet && self.run.t >= e.wait {
                        self.run.phase = Phase::Fight;
                        self.run.wave = 0;
                        self.run.t = 0;
                        self.floor(self.run.enc);
                        self.run.left = e.x;
                        self.run.right = e.x + e.width.max(VIEW_W);
                        for f in &e.start {
                            self.raise(f);
                        }
                        self.run.speak = e.before.clone();
                    }
                }
            }
            Phase::Fight => {
                let e = self.run.def.encounters[self.run.enc].clone();
                if !self.run.speak.is_empty() && self.come(&e) {
                    self.paused = true;
                    let s = std::mem::take(&mut self.run.speak);
                    self.events.push(Ev::Scene(s));
                }
                let mut due = vec![];
                self.run.queue.retain_mut(|q| {
                    if q.0 == 0 {
                        due.push(q.1.clone());
                        false
                    } else {
                        q.0 -= 1;
                        true
                    }
                });
                for s in due {
                    let id = self.spawn(&s);
                    self.tie(id);
                }
                if self.run.queue.is_empty() {
                    let left = self.live_foes();
                    if self.run.wave < e.waves.len() {
                        // Whoever lies on the floor is nobody to fight: the next
                        // ones do not wait for them to get up.
                        let up = self.actors.iter().filter(|a| a.team == 1 && a.alive() && !matches!(a.st, St::Down | St::Fly | St::GetUp | St::Thrown)).count();
                        if left.min(up + (left > 2) as usize * left) <= if self.run.wave == 0 { 99 } else if e.overlap == 0 { 0 } else { (e.overlap + self.data.tuning.crowding) as usize } {
                            for (i, s) in e.waves[self.run.wave].iter().enumerate() {
                                self.run.queue.push(((s.delay + i as u32 * 14) * 2 / 3, s.clone()));
                            }
                            self.run.wave += 1;
                            self.run.waves_run += 1;
                        }
                    } else if left == 0 && self.actors.iter().all(|a| a.team == 0 || a.gone || (a.fade > 0.5 || !a.boss && a.hp <= 0.0 && a.y <= 0.0 && matches!(a.st, St::Down | St::Dead)) && !self.bowing(a) || a.st == St::Tinned && a.t > 190 || a.st == St::Pose && a.hp <= 0.0 && a.t > 70 || self.kits[a.kit].def.brain.flees > 0) {
                        self.run.enc += 1;
                        self.run.tether = None;
                        self.run.t = 0;
                        for f in &e.end {
                            self.raise(f);
                        }
                        let last = self.run.enc >= self.run.def.encounters.len();
                        self.run.phase = if last { Phase::Clear } else { Phase::Roam };
                        for a in &mut self.actors {
                            a.mind.slot = false;
                        }
                        if !e.after.is_empty() {
                            self.paused = true;
                            self.events.push(Ev::Scene(e.after.clone()));
                        }
                        if self.run.def.encounters.get(self.run.enc).is_some_and(|n| n.x > self.cam + 8.0) {
                            self.events.push(Ev::Go);
                        }
                    }
                }
            }
            Phase::Clear if self.run.def.brief => {
                if self.run.t > 84 {
                    self.run.phase = Phase::Done;
                }
            }
            Phase::Clear => {
                if self.run.t == 40 {
                    let kits = self.kits.clone();
                    for a in &mut self.actors {
                        if a.team == 0 && a.alive() && a.grounded() {
                            a.st = St::Pose;
                            a.t = 0;
                            a.ct = 0.0;
                            a.vx = 0.0;
                            a.vz = 0.0;
                            a.face = 1.0;
                            a.clip = kits[a.kit].clip("victory");
                            a.item = None;
                        }
                    }
                    self.events.push(Ev::Clear);
                }
                if self.run.t > 200 {
                    self.run.phase = Phase::Done;
                }
            }
            Phase::Done => {}
        }
        self.belts();
        self.tethers();
        self.tide();
        self.rooms();
        self.sluice();
        self.hoists();
        self.sling();
        self.shine();
        self.hazards();
        self.bulk();
        self.bonus();
        if !self.run.over && self.tick > 10 && self.actors.iter().any(|a| a.team == 0) && self.actors.iter().filter(|a| a.team == 0).all(|a| a.st == St::Dead && a.lives <= 0 && a.t > 50) {
            self.run.over = true;
            self.events.push(Ev::Over);
        }
    }

    /// Whether whoever has something to say before a fight stands where they can
    /// be seen by now: they come further in than the others do. Somebody who is
    /// not in the fight speaks from wherever they are.
    fn come(&mut self, e: &Encounter) -> bool {
        let Some(say) = self.data.story.scenes.get(&self.run.speak) else { return true };
        let says = |who: &str| who != "lead" && say.iter().any(|l| l.who == who);
        if !e.waves.first().is_some_and(|w| w.iter().any(|s| says(&s.who))) || self.run.t > 420 {
            return true;
        }
        let (lo, hi) = (self.cam + 220.0, self.cam + VIEW_W - 220.0);
        let (mut here, mut at) = (false, 0.0);
        for a in self.actors.iter_mut().filter(|a| a.team == 1 && !a.gone && says(&self.kits[a.kit].id)) {
            at = a.x;
            if a.st == St::Enter && a.mind.gx > 0.0 && a.mind.side == 0.0 {
                a.mind.gx = clamp(a.mind.gx, lo, hi);
            }
            here |= a.st != St::Enter && a.y <= 0.0 && a.fade < 0.2;
        }
        if here {
            self.stand_back(at);
        }
        here
    }

    /// Before a word is said, the heroes stand where they can be told apart from
    /// whoever says it, and look at them.
    fn stand_back(&mut self, b: f32) {
        let (lo, hi) = (self.cam + 60.0, self.cam + VIEW_W - 60.0);
        for (i, a) in self.actors.iter_mut().filter(|a| a.team == 0 && a.alive() && a.free()).enumerate() {
            let need = 118.0 + 52.0 * i as f32;
            if (a.x - b).abs() < need {
                let side = if a.x < b && b - need > lo || b + need > hi { -1.0 } else { 1.0 };
                a.x = b + side * need;
            }
            a.face = if b > a.x { 1.0 } else { -1.0 };
        }
    }

    /// Another coin: everybody back in.
    pub fn revive(&mut self, lives: i32) {
        self.run.over = false;
        for i in 0..self.actors.len() {
            if self.actors[i].team == 0 {
                let mut a = std::mem::take(&mut self.actors[i]);
                a.lives = lives;
                a.score /= 2;
                a.gone = false;
                self.respawn(&mut a);
                self.actors[i] = a;
            }
        }
    }

    /// Begins part of the way along a stage: everybody walks in there.
    pub fn open(&mut self, x: f32) {
        let x = x.clamp(0.0, (self.run.def.length - VIEW_W).max(0.0));
        self.cam += x;
        (self.run.left, self.run.right) = (self.cam, self.cam + VIEW_W);
        for a in self.actors.iter_mut().filter(|a| a.team == 0) {
            a.x += x;
            a.mind.gx += x;
        }
    }

    /// Drops everyone further along, as if the fights before had been won.
    pub fn jump(&mut self, x: f32) {
        let x = x.clamp(0.0, (self.run.def.length - VIEW_W).max(0.0));
        self.run.enc = self.run.def.encounters.iter().filter(|e| e.x < x - 1.0).count();
        self.run.works = Default::default();
        self.run.sea = Default::default();
        self.run.phase = if self.run.enc >= self.run.def.encounters.len() && !self.run.def.encounters.is_empty() { Phase::Clear } else { Phase::Roam };
        self.run.queue.clear();
        self.run.wave = 0;
        self.run.t = 60;
        self.run.over = false;
        self.cam = x;
        self.run.left = x;
        self.run.right = x + VIEW_W;
        self.actors.retain(|a| a.team == 0);
        for (i, a) in self.actors.iter_mut().enumerate() {
            a.x = x + 150.0 + 50.0 * i as f32;
            a.y = 0.0;
            a.st = St::Idle;
            a.t = 0;
        }
    }

    /// Drops everyone at the start of a fight, with every flag before it raised.
    pub fn skip(&mut self, n: usize) {
        let list = self.run.def.encounters.clone();
        let Some(e) = list.get(n) else { return };
        self.jump(e.x);
        self.run.enc = n;
        self.run.phase = Phase::Roam;
        self.run.raised.clear();
        for e in &list[..n] {
            for f in e.start.iter().chain(&e.end) {
                self.raise(f);
            }
        }
        self.floor(n);
        self.run.t = e.wait.max(60) - 60;
    }
    /// Raises a script flag: the picture hears of it, and so do the hazards.
    pub fn raise(&mut self, f: &str) {
        self.raise_by(f, 0);
    }
    /// The same, on somebody's say-so.
    pub fn raise_by(&mut self, f: &str, by: u32) {
        self.events.push(Ev::Flag(f.into()));
        if let Some(o) = f.strip_prefix("belts:") {
            self.order(o);
        }
        if f == "brake" {
            self.cord(by);
        }
        if f == "sluice" {
            self.turn_wheel();
        }
        if f == "snap" {
            self.part();
        }
        if f == "hoist" {
            for n in 0..self.run.rigs.len() {
                if (self.run.def.hoists[n].x - self.cam - VIEW_W * 0.5).abs() < VIEW_W * 0.5 {
                    self.let_go(n, true);
                }
            }
        }
        if matches!(f, "dark" | "light") || f.starts_with("ship:") {
            self.hail(f, by);
        }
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

    /// A quick fingerprint of what can be seen of the fight. For every field there
    /// is, see [`World::digest`].
    pub fn hash(&self) -> u64 {
        let mut h = 0xcbf2_9ce4_8422_2325u64 ^ self.tick;
        let mut put = |v: u32| h = (h ^ v as u64).wrapping_mul(0x100_0000_01b3);
        for a in &self.actors {
            for v in [a.x, a.y, a.z, a.vx, a.vy, a.hp, a.ct, a.meter] {
                put(v.to_bits());
            }
            put(a.clip as u32);
            put(a.id);
        }
        for t in self.things.iter().chain(&self.props) {
            put(t.x.to_bits());
            put(t.y.to_bits());
        }
        put(self.cam.to_bits());
        put(self.run.works.ran.to_bits());
        put(self.run.works.slide.to_bits());
        put(self.run.sea.night + self.run.sea.ship.as_ref().map_or(0, |s| s.t * 1000 + s.n as u32));
        if let Some(t) = &self.run.tether {
            put(t.x.to_bits());
            put(t.taut.to_bits());
        }
        h
    }

    /// Big things are in the way.
    fn bulk(&mut self) {
        for k in 0..self.props.len() {
            let p = &self.props[k];
            let Some(d) = self.data.items.get(&p.item).filter(|d| d.half[0] > 0.0) else { continue };
            let (px, pz, w, deep) = (p.x, p.z, d.half[0] + 12.0, d.half[1]);
            let far = self.depth();
            for a in &mut self.actors {
                let (dx, dz) = (a.x - px, a.z - pz);
                let (ox, oz) = (w - dx.abs(), deep - dz.abs());
                if ox <= 0.0 || oz <= 0.0 || a.y > 74.0 || a.st == St::Enter {
                    continue;
                }
                // Out by the nearest side that has room to stand.
                let side = if dz >= 0.0 { 1.0 } else { -1.0 };
                let z = pz + side * deep;
                if oz * 3.0 < ox && z >= 0.0 && z <= far {
                    a.z = z;
                } else {
                    a.x += if dx >= 0.0 { ox } else { -ox };
                }
            }
        }
    }

    /// Damage to something big, in points, where it was hit.
    pub fn batter(&mut self, k: usize, dmg: f32, at: [f32; 3], dir: f32, by: usize) {
        let [x, y, z] = at;
        let item = self.props[k].item.clone();
        let def = self.data.items.get(&item).cloned().unwrap_or_default();
        let was = def.worn(self.props[k].hp);
        self.props[k].hp = (self.props[k].hp - dmg).max(0.0);
        self.props[k].jolt = if dmg >= 10.0 { 8 } else { 5 };
        self.actors[by].score += (dmg * 20.0) as u32;
        let power = clamp(dmg / 16.0, 0.35, 1.0);
        self.events.push(Ev::Hit { x, y, z: z + 2.0, dir, fx: def.fx.clone(), power, dmg, team: 9 });
        self.sfx(&def.sfx, x);
        let now = def.worn(self.props[k].hp);
        if now == was {
            return;
        }
        // It gives.
        self.events.push(Ev::Break { x, y: 60.0, z: z + 4.0, item: item.clone() });
        self.sfx("glass", x);
        self.sfx("crate", x);
        if self.props[k].hp > 0.0 {
            self.events.push(Ev::Shake(7.0));
            self.actors[by].stop = 10;
            return;
        }
        let (px, pz) = (self.props[k].x, self.props[k].z);
        self.actors[by].stop = 16;
        self.sfx("boom", px);
        self.events.push(Ev::Burst { x: px, y: 40.0, z: pz, r: def.half[0] });
        self.events.push(Ev::Shake(14.0));
        self.events.push(Ev::Flash(0.8));
        self.events.push(Ev::Slow(34));
    }

    /// The clock of a bonus round.
    fn bonus(&mut self) {
        let Some(b) = self.run.def.bonus.clone() else { return };
        if self.run.phase != Phase::Roam {
            return;
        }
        if !self.run.begun {
            self.run.begun = true;
            self.run.clock = (b.seconds * 60.0) as u32;
        }
        let data = self.data.clone();
        let left: f32 = self.props.iter().filter(|p| data.items.get(&p.item).is_some_and(|d| d.half[0] > 0.0)).map(|p| p.hp).sum();
        if self.run.after == 0 {
            // The first moments are for reading the call.
            if self.run.t > 70 && left > 0.0 {
                self.run.clock = self.run.clock.saturating_sub(1);
                let c = self.run.clock;
                if c > 0 && c <= 300 && c % 60 == 0 {
                    self.sfx("count", self.cam + VIEW_W * 0.5);
                }
            }
            if left > 0.0 && self.run.clock > 0 {
                return;
            }
            self.run.won = left <= 0.0;
            if self.run.won {
                let n = b.score + b.spare * (self.run.clock / 60);
                for a in self.actors.iter_mut().filter(|a| a.team == 0) {
                    a.score += n;
                }
            }
        }
        self.run.after += 1;
        let scene = if self.run.won { &b.win } else { &b.lose };
        if self.run.after == 100 && !scene.is_empty() {
            self.paused = true;
            self.events.push(Ev::Scene(scene.clone()));
        }
        if self.run.after > 104 {
            self.run.phase = Phase::Clear;
            self.run.t = 0;
        }
    }

    /// What a hazard is doing this tick, and where.
    pub fn peril(&self, h: &Hazard) -> Peril {
        let every = h.every.max(1) as u64;
        let press = h.kind == "press";
        let round = press.then(|| self.run.works.round.get(self.nth(h))).flatten();
        let at = round.map_or((self.tick + h.x as u64 * 7) % every, |r| *r as u64);
        let warn = h.warning() as u64;
        // Nothing upstages somebody making an entrance.
        let grand = h.kind == "shock" && self.actors.iter().any(|a| a.boss && a.st == St::Enter);
        // Nor does a wire spit that is under water: it has blown its fuse.
        let grand = grand || h.kind == "shock" && self.run.gate.t > 0;
        let calm = grand || matches!(self.run.phase, Phase::Clear | Phase::Done);
        let mut p = Peril { x: h.x, z: h.z, w: h.w * 0.5, d: h.d * 0.5, top: 12.0, warn: 0.0, on: -1.0, first: false };
        if press {
            p.x = self.hang(h, 1.0).0;
            p.top = 150.0;
            if h.rail != 0.0 && self.run.works.shifting() {
                return p;
            }
        }
        if h.kind == "wire" && !(h.x..h.x + h.w).contains(&(self.cam + 320.0)) || calm {
            return p;
        }
        if at < h.on as u64 {
            p.on = at as f32 / h.on.max(1) as f32;
            p.first = at == 0;
        } else if at + warn >= every {
            p.warn = 1.0 - (every - at) as f32 / warn as f32;
            p.first = at + warn == every;
        }
        match h.kind.as_str() {
            "steam" => p.top = 74.0,
            // Over the wall, and across the street towards us.
            "wave" => {
                p.d = 15.0;
                p.top = 40.0;
                p.z = -10.0 + (p.on * 1.9).clamp(0.0, 1.0) * (self.depth() + 24.0);
            }
            // Dragged down the train from the front, at ankle height.
            "wire" => {
                p.w = 8.0;
                p.d = self.depth();
                p.top = 9.0;
                p.x = self.cam + 700.0 - p.on.max(0.0) * 780.0;
            }
            _ => {}
        }
        p
    }

    fn hazards(&mut self) {
        let hz = self.run.def.hazards.clone();
        for h in &hz {
            if !h.when.is_empty() && !self.run.raised.contains(&h.when) {
                continue;
            }
            if h.kind == "glare" {
                self.glare(h);
                continue;
            }
            if h.kind == "belt" {
                continue;
            }
            let p = self.peril(h);
            if h.kind != "wire" && (p.x - self.cam - 320.0).abs() > 320.0 + p.w {
                continue;
            }
            if p.first {
                let live = p.on >= 0.0;
                match (h.kind.as_str(), live) {
                    ("shock", true) => self.sfx("zap", h.x),
                    ("press", false) => self.sfx("press_up", p.x),
                    ("steam", true) => self.sfx("steam", h.x),
                    ("wave", false) => self.sfx("swell", h.x),
                    ("wave", true) => {
                        self.sfx("breaker", h.x);
                        self.events.push(Ev::Shake(5.0));
                    }
                    ("wire", true) => self.sfx("wire", p.x),
                    ("wire", false) => {
                        // Said twice. After that they know.
                        self.run.told += 1;
                        self.sfx("tell", self.cam + 560.0);
                        if self.run.told < 3 {
                            let heads: Vec<_> = self.actors.iter().filter(|a| a.team == 0 && a.alive()).collect();
                            if let Some(a) = heads.first() {
                                let n = heads.len() as f32;
                                let (x, z) = (heads.iter().map(|a| a.x).sum::<f32>() / n, a.z);
                                self.events.push(Ev::Text { x, y: self.kits[a.kit].tall + 14.0, z, text: "LIVE WIRE! JUMP!".into(), kind: 2 });
                            }
                        }
                    }
                    _ => {}
                }
            }
            if h.kind == "press" {
                if p.on >= 0.0 {
                    self.stamp(h, &p);
                }
                continue;
            }
            // What stays put bites now and then; what moves, as it passes.
            let moves = matches!(h.kind.as_str(), "wave" | "wire");
            if p.on < 0.0 || h.kind == "wave" && p.on > 0.55 {
                continue;
            }
            for i in 0..self.actors.len() {
                let v = &self.actors[i];
                // Knocked into it is another matter from standing in it.
                let sent = v.st == St::Fly && v.team == 1 && v.fried == 0 && self.find(v.by).is_some_and(|k| self.actors[k].team == 0);
                if v.id == 0 || !sent && !v.hittable() || v.y > p.top + if sent { 60.0 } else { 0.0 } {
                    continue;
                }
                if !sent && matches!(v.st, St::Fly | St::Down | St::Enter | St::Held) {
                    continue;
                }
                if !sent && !moves && self.tick % 12 != 0 {
                    continue;
                }
                let (w, d) = if sent { (p.w * 0.7, p.d + 14.0) } else { (p.w, p.d) };
                if (v.x - p.x).abs() < w && (v.z - p.z).abs() < d {
                    let mut v = std::mem::take(&mut self.actors[i]);
                    let away = if sent && v.vx != 0.0 { v.vx.signum() } else if v.x >= p.x { 1.0 } else { -1.0 };
                    let (lift, push, dir, fx, sfx) = match h.kind.as_str() {
                        "steam" => (6.8, 0.7, away, "steam", "steam"),
                        "wave" => (3.6, 4.6, away, "wet", "splash"),
                        "wire" => (3.9, 1.8, -1.0, "zap", "zap"),
                        _ => (4.4, 2.4, away, "zap", "zap"),
                    };
                    let hit = Hit { react: React::Launch, lift, push, stop: 8, fx: fx.into(), sfx: sfx.into(), ..Hit::default() };
                    let by = if v.team == 1 { v.by } else { 0 };
                    let at = (v.x, 30.0f32.max(v.y + 30.0), v.z + 1.0);
                    // Bosses are to be beaten, not left to stand in the wet.
                    let dmg = h.dmg * if v.boss { 0.35 } else if sent { 1.6 } else { 1.0 };
                    self.wound(&mut v, &hit, dmg, dir, by, 9, at);
                    v.fried = 40;
                    if sent {
                        v.stop = 16;
                        v.flash = 6;
                        v.vy = v.vy.max(lift * 1.15);
                        let text = match h.kind.as_str() {
                            "steam" => "STEAMED!",
                            "wave" => "WASHED UP!",
                            _ => "FRIED!",
                        };
                        self.events.push(Ev::Text { x: v.x, y: v.y + 158.0, z: v.z, text: text.into(), kind: 2 });
                        self.events.push(Ev::Shake(7.0));
                        if let Some(k) = self.find(by) {
                            let a = &mut self.actors[k];
                            a.stop = a.stop.max(8);
                            a.score += 500;
                            a.meter = (a.meter + 10.0).min(100.0);
                        }
                    }
                    self.actors[i] = v;
                }
            }
        }
    }
}

/// How far in front of the great lamp the fight is, and half the angle of its
/// beam.
const NEAR: f32 = 300.0;
const FAN: f32 = 0.36;
impl Hazard {
    /// Where the lamp points at a tick: 0 is out of the page, a quarter turn
    /// is along the wall. It has two eyes, back to back.
    pub fn turn(&self, tick: f32) -> f32 {
        let k = tick / self.every.max(1) as f32;
        (k - k.floor() - 0.5) * std::f32::consts::PI
    }
    /// The stretch of street the lamp lights, if any.
    pub fn lit(&self, tick: f32) -> Option<[f32; 2]> {
        let a = self.turn(tick);
        let at = |a: f32| self.x + NEAR * exact::tan(a.clamp(-1.5, 1.5));
        (a.abs() < 1.25).then(|| [at(a - FAN), at(a + FAN)])
    }
}
impl World {
    /// The lamp comes round. Heroes grew up under it; the gang did not.
    fn glare(&mut self, h: &Hazard) {
        let Some([x0, x1]) = h.lit(self.tick as f32) else { return };
        if self.tick % h.every.max(1) as u64 == h.every as u64 * 3 / 10 {
            self.sfx("sweep", h.x);
        }
        for i in 0..self.actors.len() {
            let a = &self.actors[i];
            if a.team != 1 || a.x < x0 || a.x > x1 || a.fried > 0 || !a.hittable() || a.y > 0.0 || !matches!(a.st, St::Idle | St::Walk | St::Run | St::Attack | St::Hit) {
                continue;
            }
            let mut a = std::mem::take(&mut self.actors[i]);
            let tall = self.kits[a.kit].tall;
            a.st = St::Stun;
            a.t = 0;
            a.ct = 0.0;
            a.clip = self.kits[a.kit].clip("stun");
            a.touch = h.on;
            a.vx = 0.0;
            a.vz = 0.0;
            a.fried = h.every * 3 / 4;
            a.mind.slot = false;
            if a.boss || self.run.told < 3 {
                self.run.told += 1;
                self.events.push(Ev::Text { x: a.x, y: (tall + 16.0).min(112.0), z: a.z, text: "BLINDED!".into(), kind: 2 });
            }
            self.actors[i] = a;
        }
    }
}

/// What a hazard is doing this tick.
#[derive(Clone, Copy, Debug)]
pub struct Peril {
    pub x: f32,
    pub z: f32,
    /// Half its size.
    pub w: f32,
    pub d: f32,
    /// How high it reaches. Jump over what is low.
    pub top: f32,
    /// 0 to 1 while it gives warning.
    pub warn: f32,
    /// 0 to 1 while it bites, below 0 when it doesn't.
    pub on: f32,
    /// The first tick of a warning or a bite.
    pub first: bool,
}
