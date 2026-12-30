//! How people come into a stage: heroes through the edge of the page, everybody
//! else by the door, the roof, the sea or the end of a belt.

use super::*;

/// How somebody comes in: kept in `mind.side` until they are there.
const ENTER_WALK: f32 = 0.0;
const ENTER_DROP: f32 = 1.0;
const ENTER_DOOR: f32 = 2.0;
const ENTER_SEA: f32 = 3.0;
const ENTER_LEAP: f32 = 4.0;

impl World {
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
        let run = a.team == 1 && (kit.def.brain.runs || !a.boss && self.thin());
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
    pub(super) fn turn(&mut self, kit: usize) -> u8 {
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
}
