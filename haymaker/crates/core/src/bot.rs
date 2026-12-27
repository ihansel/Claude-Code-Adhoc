//! A player made of rules: runs the attract mode and playtests stages headless.

use crate::sim::*;
use crate::stage::Phase;

#[derive(Clone, Debug, Default)]
pub struct Bot {
    t: u32,
    last: u16,
    plan: u32,
    /// Where they were, and for how long they have been walking on the spot.
    spot: (f32, f32, u32),
    /// 0 clumsy .. 1 sharp.
    pub skill: f32,
    /// Plays along with somebody rather than for themselves.
    pub pal: bool,
    /// Ticks into the two taps that begin a run.
    dash: u32,
}

impl Bot {
    pub fn new(skill: f32) -> Bot {
        Bot { skill, ..Bot::default() }
    }
    /// Somebody to go along with a player.
    pub fn pal(skill: f32) -> Bot {
        Bot { skill, pal: true, ..Bot::default() }
    }
    pub fn play(&mut self, w: &World, player: usize) -> Input {
        self.t += 1;
        let Some(a) = w.actors.iter().find(|a| a.player == Some(player)) else { return Input::default() };
        let mut held = 0u16;
        // Whoever they came with, if they came with anybody.
        let boss = w.actors.iter().find(|h| self.pal && h.team == 0 && h.id != a.id && h.alive() && h.st != St::Enter);
        // Two on one is for when it counts: he has them by the collar, there is
        // only one left, or it is a boss. Else everybody has their own.
        let stuck = boss.is_some_and(|h| matches!(h.st, St::Held | St::Stun));
        let left = w.foes().filter(|f| f.alive()).count();
        let mine = |f: &Actor| -> f32 {
            let Some(h) = boss else { return 0.0 };
            let d = (f.x - h.x).abs() + (f.z - h.z).abs() * 2.0;
            if stuck { d * 3.0 } else if f.boss || left < 2 { 0.0 } else if d < 74.0 { 110.0 } else { d * 0.25 }
        };
        let foe = w
            .actors
            .iter()
            .filter(|f| f.team == 1 && f.alive() && !matches!(f.st, St::Enter))
            .min_by_key(|f| ((f.x - a.x).abs() + (f.z - a.z).abs() * 2.0 + if matches!(f.st, St::Down | St::GetUp) { 120.0 } else { 0.0 } + mine(f)) as i32);
        let h = w.tick.wrapping_mul(2654435761) >> 7;
        let roll = |n: u64| h % n;
        let toward = |x: f32, z: f32, near: f32, held: &mut u16| {
            let (dx, dz) = (x - a.x, z - a.z);
            if dx.abs() > near {
                *held |= if dx > 0.0 { btn::RIGHT } else { btn::LEFT };
            }
            if dz.abs() > 5.0 {
                *held |= if dz > 0.0 { btn::DOWN } else { btn::UP };
            }
            dx.abs() <= near && dz.abs() <= 9.0
        };
        // Danger: somebody is mid-swing at us.
        let danger = w.actors.iter().any(|f| {
            f.team == 1 && f.st == St::Attack && (f.x - a.x).abs() < 80.0 && (f.z - a.z).abs() < 16.0 && (a.x - f.x) * f.face > 0.0 && {
                let m = &w.kits[f.kit].moves[f.mv];
                m.hits.first().is_some_and(|q| f.t + 7 >= q.at + m.windup && f.t < q.at + m.windup)
            }
        });
        // Something low is coming along the floor.
        let wire = w.run.def.hazards.iter().filter(|h| h.kind == "wire").any(|h| {
            let p = w.peril(h);
            p.on >= 0.0 && (18.0..46.0).contains(&(p.x - a.x))
        });
        let trawl = w.sweep(a.z).is_some_and(|x| (14.0..52.0).contains(&((x - a.x) * -w.run.tether.as_ref().map_or(1.0, |t| t.dir))));
        // Something as tall as a house is coming through the wall: out of its way,
        // and with luck whoever called it comes after us.
        let sharp = 0.9 - 0.62 * self.skill;
        let ship = w.lane().filter(|l| (l.warn >= sharp && l.warn < 1.0 || l.runs) && (a.x - l.x).abs() < l.w + 22.0);
        // Better: whoever called it comes after us, so put it between us and them.
        let bait = w.lane().filter(|l| self.skill > 0.7 && l.warn > 0.15 && !l.runs && l.warn < 1.0).and_then(|l| {
            let b = w.foes().find(|f| f.alive() && f.boss)?;
            let (s, off) = (if b.x < l.x { 1.0 } else { -1.0 }, l.w + 84.0);
            let to = l.x + s * off;
            ((to - a.x).abs() < 210.0 && (w.cam + 30.0..w.cam + VIEW_W - 30.0).contains(&to)).then_some((to, b.z))
        });
        // A lamp in the face: turn round, or be somewhere else when it comes by.
        let lamp = w.actors.iter().filter(|f| f.id != a.id).find_map(|f| {
            let [x0, x1] = w.beam(f, 5.0)?;
            let near = a.x > x0 - 26.0 && a.x < x1 + 26.0 && (f.x - a.x).abs() > 20.0;
            let sees = (w.tick.saturating_sub(f.t as u64).wrapping_mul(2654435761) >> 9) % 100 < (30.0 + 65.0 * self.skill) as u64;
            (near && sees).then_some(f.x)
        });
        if let Some((x, z)) = bait.filter(|_| a.free()) {
            toward(x, z, 8.0, &mut held);
        } else if let Some(l) = ship.filter(|_| a.free()) {
            let foe = w.foes().filter(|f| f.alive()).min_by_key(|f| (!f.boss, (f.x - a.x).abs() as i32)).map_or(l.x, |f| f.x);
            let out = if (a.x - l.x).abs() > l.w * 0.5 { a.x - l.x } else { l.x - foe };
            let room = |s: f32| (w.cam + 24.0..w.cam + VIEW_W - 24.0).contains(&(l.x + s * (l.w + 20.0)));
            let s = if out >= 0.0 { 1.0 } else { -1.0 };
            held |= if (if room(s) { s } else { -s }) > 0.0 { btn::RIGHT } else { btn::LEFT };
        } else if let Some(x) = lamp.filter(|_| a.free()) {
            held |= if a.x >= x { btn::RIGHT } else { btn::LEFT };
        } else if (w.jolt_in().is_some_and(|n| (6..12).contains(&n)) || w.front_in(a.x).is_some_and(|n| (4..10).contains(&n)) || w.keg_in(a.x, a.z).is_some_and(|n| (5..12).contains(&n))) && a.free() && a.y <= 0.0 && (roll(100) as f32) < 20.0 + 50.0 * self.skill {
            held |= btn::JUMP;
        } else if let Some(x) = w.follow_spot(0.0).filter(|s| s.2 > 1.15 - self.skill * 0.6 && (a.x - s.0[0]).abs() < s.1 + 20.0 && a.free()).map(|s| s.0[0]) {
            // Out of the light, and preferably not the only one in it.
            let room = (w.cam + 60.0..w.cam + VIEW_W - 60.0).contains(&a.x);
            held |= if (a.x >= x) == room { btn::RIGHT } else { btn::LEFT };
        } else if (wire || trawl) && a.free() && a.y <= 0.0 && (roll(100) as f32) < 30.0 + 60.0 * self.skill {
            held |= btn::JUMP;
        } else if a.st == St::Dodge && a.perfect && (roll(100) as f32) < 40.0 + 60.0 * self.skill {
            // Slipped it: that is what the counter is for.
            if self.t % 3 == 0 {
                held |= btn::HIT;
            }
        } else if danger && a.free() && (roll(100) as f32) < 55.0 * self.skill {
            if roll(2) == 0 {
                held |= btn::DODGE;
            } else {
                held |= btn::DODGE | if a.z > w.depth() * 0.5 { btn::UP } else { btn::DOWN };
            }
        } else if let Some(food) = w.things.iter().find(|t| t.team == 9 && (t.x - w.cam - VIEW_W * 0.5).abs() < VIEW_W * 0.5 - 20.0 && w.data.items.get(&t.item).is_some_and(|d| d.kind == "food") && a.hp < a.max_hp * 0.7 && self.t % 600 < 420 && boss.is_none_or(|h| h.hp / h.max_hp > a.hp / a.max_hp + 0.25)) {
            toward(food.x, food.z, 6.0, &mut held);
        } else if let Some((x, z)) = w.ripe(a.x, 2).filter(|_| a.free() && self.skill > 0.5 && !w.calm) {
            // Three birds, one stone.
            let side = if a.x < x { -1.0 } else { 1.0 };
            if toward(x + side * 34.0, z, 8.0, &mut held) || (a.x - x).abs() < 52.0 && (a.z - z).abs() < 14.0 {
                held = if side < 0.0 { btn::RIGHT } else { btn::LEFT };
                if self.t % 6 == 0 {
                    held |= btn::HIT;
                }
            }
        } else if let Some(f) = foe {
            // A raised door keeps people further off, and is hit from there.
            let reach = arm(w, a) + f.bulwark(if f.x >= a.x { 1.0 } else { -1.0 });
            // The one he is busy with is taken from the other side, and not by
            // walking through the two of them.
            let far = boss.filter(|h| a.free() && (h.x - f.x).abs() < 80.0 && (h.z - f.z).abs() < 20.0 && (h.x - f.x) * (a.x - f.x) > 0.0).map(|h| if h.x > f.x { -1.0 } else { 1.0 });
            let there = match far {
                Some(s) => {
                    let z = if f.z > w.depth() * 0.5 { f.z - 30.0 } else { f.z + 30.0 };
                    toward(f.x + s * 46.0, z, 8.0, &mut held);
                    false
                }
                None => toward(f.x, f.z, reach, &mut held),
            };
            // Somebody is still reeling from the last one: finish what was begun.
            let reels = w.foes().filter(|q| matches!(q.st, St::Hit | St::Stun) && (q.x - a.x) * a.face > 0.0 && (q.x - a.x).abs() < reach + 86.0 && (q.z - a.z).abs() < 16.0);
            let string = reels.min_by_key(|q| (q.x - a.x).abs() as i32).filter(|_| (a.st == St::Attack && a.linked || a.free() && a.chain_t > 0) && a.y <= 0.0).map(|q| q.x);
            let floored = matches!(f.st, St::Down | St::GetUp);
            if a.free() && floored && (f.x - a.x).abs() < 74.0 && (f.z - a.z).abs() < 24.0 {
                // Room for them to get up in: the next one starts at arm's length.
                let out = if a.x >= f.x { btn::RIGHT } else { btn::LEFT };
                let room = if out == btn::RIGHT { a.x < w.cam + VIEW_W - 40.0 } else { a.x > w.cam + 40.0 };
                held = if room { out } else { (btn::LEFT | btn::RIGHT) ^ out };
            }
            if self.plan == 0 {
                self.plan = 40 + roll(60) as u32;
            }
            self.plan -= 1;
            if a.st == St::Hold {
                held &= !(btn::LEFT | btn::RIGHT);
                if self.t % 16 == 0 {
                    held |= btn::HIT | if roll(2) == 0 { btn::LEFT } else { btn::RIGHT };
                }
            } else if let Some(x) = string {
                // With a full meter, the end of a chain is where the big one goes.
                let big = a.meter >= 100.0 && a.chain >= 2 && self.t % 11 == 0;
                held = if x > a.x { btn::RIGHT } else { btn::LEFT } | if big { btn::SUPER } else if self.t % if self.pal { 9 } else { 5 } == 0 { btn::HIT } else { 0 };
            } else if a.y > 6.0 {
                if self.t % 6 == 0 {
                    held |= btn::HIT;
                }
            } else if floored && !w.foes().any(|q| q.alive() && !matches!(q.st, St::Down | St::GetUp) && (q.x - a.x).abs() < 70.0 && (q.z - a.z).abs() < 24.0) {
                // Nobody punches the floor.
            } else if far.is_some() {
                // On the way round.
            } else if there || (f.x - a.x).abs() < reach && (f.z - a.z).abs() < 12.0 {
                held |= if f.x > a.x { btn::RIGHT } else { btn::LEFT };
                let crowd = w.foes().filter(|q| q.alive() && (q.x - a.x).abs() < 70.0 && (q.z - a.z).abs() < 24.0).count();
                // Pressed, not leant on: a button that is held does nothing twice.
                if a.meter >= 100.0 && (crowd >= 2 || f.boss) && self.t % 9 == 0 {
                    held |= btn::SUPER;
                } else if crowd >= 3 && a.hp > a.max_hp * 0.4 && self.last & btn::SPECIAL == 0 && roll(3) == 0 {
                    held = btn::SPECIAL;
                } else if self.t % if self.pal { 12 } else { 7 } == 0 {
                    held |= btn::HIT;
                } else if roll(300) == 0 {
                    held |= btn::JUMP;
                }
            } else if a.free() && a.hp > a.max_hp * 0.3 && roll(26) == 0 && line(w, a).is_some_and(|l| (reach + 24.0..l * 0.92).contains(&(f.x - a.x).abs())) && (f.z - a.z).abs() < 26.0 && !matches!(f.st, St::Down | St::GetUp) {
                // Too far for a blow, and there is a line for that.
                held = btn::SPECIAL | if f.x > a.x { btn::RIGHT } else { btn::LEFT };
            }
        } else if let Some((p, half)) = w.props.iter().filter(|p| p.hp > 0.0).find_map(|p| w.data.items.get(&p.item).filter(|d| d.half[0] > 0.0).map(|d| (p, d.half))) {
            // Something big to take apart.
            let side = if a.x < p.x { -1.0 } else { 1.0 };
            let there = toward(p.x + side * (half[0] + 16.0), p.z + 6.0, 14.0, &mut held);
            if there || (a.x - p.x).abs() < half[0] + 34.0 && (a.z - p.z).abs() < half[1] {
                held &= !(btn::LEFT | btn::RIGHT);
                held |= if side < 0.0 { btn::RIGHT } else { btn::LEFT };
                if self.t % 7 == 0 {
                    held |= btn::HIT;
                }
            }
        } else if let Some(h) = boss {
            // A step behind, on the other side of the street, and no further on
            // than the one who decides where this goes.
            let z = if h.z > w.depth() * 0.5 { h.z - 26.0 } else { h.z + 26.0 };
            let mut x = h.x - 92.0 * if h.face >= 0.0 { 1.0 } else { -1.0 };
            if !(w.cam + 50.0..w.cam + VIEW_W - 50.0).contains(&x) {
                x = 2.0 * h.x - x;
            }
            toward(x, z, 16.0, &mut held);
        } else if w.run.phase == Phase::Fight {
            // More of them are coming: they are met in the middle of the floor.
            toward(w.cam + VIEW_W * 0.42, w.depth() * 0.55, 30.0, &mut held);
        } else {
            held |= btn::RIGHT;
            let mid = w.depth() * 0.55;
            if (a.z - mid).abs() > 12.0 {
                held |= if a.z < mid { btn::DOWN } else { btn::UP };
            }
        }
        // Something is in the way: over it, or through it.
        let moves = (a.x - self.spot.0).abs() + (a.z - self.spot.1).abs() > 12.0 || !matches!(a.st, St::Walk | St::Attack | St::Air);
        self.spot = if moves { (a.x, a.z, 0) } else { (self.spot.0, self.spot.1, self.spot.2 + 1) };
        if self.spot.2 > 40 && self.t % 7 == 0 {
            held |= if self.spot.2 > 100 { btn::JUMP } else { btn::HIT };
        }
        // Nobody who is late walks.
        let way = held & (btn::LEFT | btn::RIGHT);
        let late = (boss.is_some_and(|h| (h.x - a.x).abs() > 150.0) || foe.is_some_and(|f| (f.x - a.x).abs() > 170.0 && !w.foes().any(|q| q.alive() && (q.x - a.x).abs() < 90.0))) && a.free() && way != 0 && held & (btn::HIT | btn::JUMP | btn::SPECIAL | btn::DODGE) == 0;
        self.dash = if late { self.dash + 1 } else { 0 };
        if (4..7).contains(&self.dash) && a.st != St::Run {
            held &= !way;
        }
        let pressed = held & !self.last;
        self.last = held;
        Input { held, pressed }
    }
}

/// From how far off the first blow of the chain will do: an arm's length, or
/// that of whatever they fight with.
fn arm(w: &World, a: &Actor) -> f32 {
    let kit = &w.kits[a.kit];
    let near = 40.0 + kit.half;
    if kit.def.wields.is_empty() || a.item.is_some() {
        return near;
    }
    let first = kit.def.binds.chain.first().and_then(|n| kit.move_ix.get(n)).map(|m| &kit.moves[*m]);
    let Some((mv, h)) = first.and_then(|m| m.hits.first().map(|h| (m, h))) else { return near };
    let mut b = a.clone();
    (b.clip, b.ct) = (kit.clip(&mv.clip), h.at as f32 + 1.0);
    (w.reach(&b, h).0[1] - 10.0).max(near)
}
/// How long the line is that they can throw, if they have one.
fn line(w: &World, a: &Actor) -> Option<f32> {
    let kit = &w.kits[a.kit];
    let shot = kit.move_ix.get(&kit.def.binds.special_dir).and_then(|m| kit.moves[*m].shot.as_ref())?;
    w.data.items.get(&shot.item).filter(|d| d.reels).map(|d| d.line)
}
