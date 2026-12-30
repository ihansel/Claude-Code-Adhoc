//! The practice room: one move, one dummy, over and over, with everything that
//! matters drawn on top.

use crate::data::*;
use crate::kit::Kit;
use crate::sim::*;

fn key(k: &str) -> u16 {
    match k {
        "left" => btn::LEFT,
        "right" => btn::RIGHT,
        "up" => btn::UP,
        "down" => btn::DOWN,
        "hit" => btn::HIT,
        "jump" => btn::JUMP,
        "special" => btn::SPECIAL,
        "dodge" => btn::DODGE,
        "super" => btn::SUPER,
        _ => 0,
    }
}

/// A rectangle worth seeing: 0 body, 1 hit area, 2 throw, 3 cannot be hit.
#[derive(Clone, Copy, Debug)]
pub struct Zone {
    pub kind: u8,
    pub x: [f32; 2],
    pub y: [f32; 2],
    pub z: f32,
    /// Depth it reaches either way.
    pub dz: f32,
}

impl World {
    /// Bodies and live hit areas, for the overlay.
    pub fn zones(&self) -> Vec<Zone> {
        let mut o = vec![];
        for a in self.actors.iter().filter(|a| a.id != 0 && a.alive()) {
            let k = &self.kits[a.kit];
            let safe = a.inv > 0 || matches!(a.st, St::GetUp | St::Pose | St::Thrown);
            let y = match a.st {
                St::Down => [0.0, 26.0],
                St::Fly => [a.y + 4.0, a.y + k.tall * 0.72],
                _ => [a.y, a.y + k.tall],
            };
            o.push(Zone { kind: if safe { 3 } else { 0 }, x: [a.x - k.half, a.x + k.half], y, z: a.z, dz: 3.0 });
            if a.st != St::Attack {
                continue;
            }
            let mv = &k.moves[a.mv];
            for h in mv.hits.iter().filter(|h| (a.ct as u32) >= h.at && (a.ct as u32) <= h.to) {
                let (x, y) = self.reach(a, h);
                let (l, r) = (a.x + a.face * x[0], a.x + a.face * x[1]);
                o.push(Zone { kind: 1, x: [l.min(r), l.max(r)], y, z: a.z, dz: if h.z > 0.0 { h.z } else { self.data.tuning.depth_range } });
            }
        }
        o
    }

    /// Sets a move up in front of a dummy and plays it.
    pub fn rehearse(&mut self, name: &str, who: &str) -> bool {
        (self.calm, self.still) = (true, true);
        self.things.retain(|t| t.team > 1);
        let ready = self.actors.iter().filter(|a| a.team == 1).count() == 1 && self.actors.iter().any(|a| a.team == 1 && a.alive() && self.kits[a.kit].id == who);
        if !ready {
            self.actors.retain(|a| a.team == 0);
            self.spawn(&Spawn { who: who.into(), from: "wait".into(), x: 0.0, z: 59.0, ..Spawn::default() });
        }
        let (Some(i), Some(j)) = (self.actors.iter().position(|a| a.player == Some(0)), self.actors.iter().position(|a| a.team == 1)) else { return false };
        let kits = self.kits.clone();
        let kit: &Kit = &kits[self.actors[i].kit];
        let Some(mv) = kit.def.moves.get(name) else { return false };
        let b = &kit.def.binds;
        let toss = mv.throw.is_some();
        let clinch = toss || name == b.pummel;
        let style = if name == b.swing { "swing" } else if name == b.stab { "stab" } else { "" };
        let armed = !style.is_empty() || name == b.toss;
        let held = self.data.items.iter().find(|(_, d)| armed && d.kind == "weapon" && (style.is_empty() || d.style == style)).map(|(k, d)| Held { item: k.into(), uses: d.uses });
        let mut a = std::mem::take(&mut self.actors[i]);
        let mut f = std::mem::take(&mut self.actors[j]);
        for x in [&mut a, &mut f] {
            (x.vx, x.vy, x.vz, x.y) = (0.0, 0.0, 0.0, 0.0);
            (x.hp, x.green, x.stop, x.t, x.ct, x.inv, x.jug) = (x.max_hp, 0.0, 0, 0, 0.0, 0, 0);
            (x.st, x.clip) = (St::Idle, kits[x.kit].clip("idle"));
        }
        (a.x, a.z, a.face, a.meter, a.item) = (self.cam + 280.0, 60.0, 1.0, 100.0, held);
        if mv.air {
            (a.y, a.vy, a.st) = (46.0, 3.0, St::Air);
        }
        (f.x, f.z, f.face, f.by, f.tint) = (a.x + if mv.shot.as_ref().is_some_and(|s| s.item != "floor") { 170.0 } else if mv.shot.is_some() { 110.0 } else { 46.0 }, 59.0, -1.0, 0, Name::default());
        // Whoever fights with a long thing likes them at the end of it.
        if let (Some(h), None, false, false) = (mv.hits.first().filter(|h| matches!(h.joint, Joint::Item | Joint::Butt)), &mv.shot, clinch, armed) {
            (a.clip, a.ct) = (kits[a.kit].clip(&mv.clip), h.at as f32);
            f.x = if name == b.back { a.x + self.reach(&a, h).0[0] + h.r * 1.2 } else { f.x.max(a.x + self.reach(&a, h).0[1] - h.r * 1.2) };
            (a.clip, a.ct) = (kits[a.kit].clip("idle"), 0.0);
        }
        if name == b.back {
            (f.x, f.face) = (f.x.min(a.x - 34.0), 1.0);
        }
        if clinch {
            (f.st, f.by, f.x) = (if toss { St::Thrown } else { St::Held }, a.id, a.x + 26.0);
            f.clip = kits[f.kit].clip("held");
            a.victim = f.id;
        }
        let (x, z, flick) = (a.x, a.z, !b.flick.is_empty() && name == b.flick);
        self.actors[i] = a;
        self.actors[j] = f;
        if let Some(it) = self.data.items.iter().find(|(_, d)| flick && d.kind == "weapon").map(|(k, _)| k.clone()) {
            // Something on the floor to do it with, already on its way up.
            let id = self.drop_item(&it, 0, x + 26.0, z);
            if let Some(t) = self.things.iter_mut().find(|t| t.id == id) {
                (t.vy, t.y) = (6.4, 1.0);
            }
        }
        self.perform(i, name)
    }

    /// A trick on its card: the hero who may have it, and its gang.
    pub fn trick(data: std::rc::Rc<GameData>, kits: std::rc::Rc<Vec<Kit>>, hero: &crate::stage::Entry, p: &Perk) -> World {
        let s = &p.show;
        let mut e = crate::stage::Entry { fighter: hero.fighter.clone(), tint: hero.tint.clone(), lives: 3, meter: s.meter, ..Default::default() };
        e.mods.add(p);
        let mut w = World::with(data, kits, Stage { length: 4000.0, ..Stage::default() }, &[e], 7);
        (w.calm, w.still) = (true, true);
        w.cam = 1000.0;
        (w.run.left, w.run.right) = (w.cam, w.cam + VIEW_W);
        for (who, x, z, hp) in &s.gang {
            let id = w.spawn(&Spawn { who: who.clone(), from: "wait".into(), x: 294.0 + x, z: 60.0 + z, ..Spawn::default() });
            if let Some(a) = w.actors.iter_mut().find(|a| a.id == id) {
                (a.face, a.hp) = (if *x > 0.0 { -1.0 } else { 1.0 }, a.max_hp * hp);
            }
        }
        let idle = w.kits[w.actors[0].kit].clip("idle");
        let a = &mut w.actors[0];
        (a.x, a.z, a.face, a.st, a.clip) = (w.cam + 294.0, 60.0, 1.0, St::Idle, idle);
        a.hp = a.max_hp * s.hp;
        a.green = a.max_hp * s.green;
        if !p.item.is_empty() {
            a.item = Some(Held { item: (&p.item).into(), uses: 99 });
        }
        w.events.clear();
        w
    }
    /// What happens in it on this tick, and what the hero's hands do.
    pub fn cue(&mut self, s: &Show) -> Input {
        let now = self.tick as u32;
        // Nobody drops their supper on a card.
        let data = self.data.clone();
        self.things.retain(|t| t.team != 9 || data.items.get(&t.item).is_some_and(|i| i.kind == "weapon"));
        let mut i = Input::default();
        for (at, who, what) in &s.play {
            if let Some(k) = what.strip_prefix('+') {
                let (k, n) = k.split_once('*').map_or((k, 2), |(k, n)| (k, n.parse().unwrap_or(2)));
                let bits = k.split('+').fold(0, |b, k| b | key(k));
                if (*at..*at + n).contains(&now) {
                    i.held |= bits;
                    i.pressed |= if now == *at { bits } else { 0 };
                }
            } else if now == *at && *who < self.actors.len() {
                let kits = self.kits.clone();
                let def = &kits[self.actors[*who].kit].def;
                let name = def.binds.named(what).unwrap_or(what);
                if def.moves.get(name).is_some_and(|m| m.throw.is_some()) {
                    // Whoever is thrown has to be held first.
                    if let Some(j) = (1..self.actors.len()).find(|j| self.actors[*j].alive()) {
                        let (x, id, face, z) = { let a = &self.actors[*who]; (a.x, a.id, a.face, a.z) };
                        let f = &mut self.actors[j];
                        (f.st, f.by, f.x, f.z, f.t, f.ct) = (St::Thrown, id, x + face * 26.0, z - 1.0, 0, 0.0);
                        f.clip = kits[f.kit].clip("held");
                        self.actors[*who].victim = self.actors[j].id;
                    }
                }
                self.perform(*who, name);
            }
        }
        i
    }
}
