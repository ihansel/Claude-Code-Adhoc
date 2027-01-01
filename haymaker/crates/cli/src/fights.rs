//! Two things the other numbers do not see: what happens when a fight is nearly
//! over, and how long a boss lasts.

use crate::load;
use haymaker_core::bot::Bot;
use haymaker_core::kit::Kit;
use haymaker_core::stage::{Entry, Phase};
use haymaker_core::*;
use std::rc::Rc;

fn table() -> (Rc<GameData>, Rc<Vec<Kit>>) {
    let g = Rc::new(load());
    let kits = Rc::new(g.fighters.iter().map(|(k, f)| Kit::build(k, f, &g.anims).unwrap()).collect());
    (g, kits)
}

/// The end of a fight: one or two of the gang left, and no boss.
#[derive(Default, Clone)]
pub struct Tail {
    /// Fights, ticks of fighting, ticks with only one or two left, and how many
    /// of those with nobody attacking, being hit, or in the air.
    pub fights: u32,
    pub ticks: u32,
    pub few: u32,
    pub dead: u32,
    /// The same while more are still to come.
    pub gap: u32,
    /// Ticks in quiet stretches of more than a second.
    pub long: u32,
    /// For each last man of a gang: how many ticks after he could have (hero on
    /// their feet, him too, and in the picture) he started a blow.
    pub waits: Vec<u32>,
    /// Ticks of fighting with bodies in one place: two of the gang, one of them
    /// and the hero (not in a hold); how many at once were in a blow (0, 1, 2,
    /// 3 and more); and ticks somebody's feet were above the bars.
    pub lump: u32,
    pub hug: u32,
    pub blows: [u32; 4],
    pub high: u32,
    pub lumps: std::collections::BTreeMap<String, u32>,
    /// What hero and foe were doing in the quiet ticks.
    pub why: std::collections::BTreeMap<String, u32>,
}

pub fn tail(st: &str, h: &str, runs: u32, skill: f32) -> Tail {
    let (g, kits) = table();
    let mut c = Tail::default();
    for seed in 0..runs {
        let e = Entry { fighter: h.into(), lives: 9, ..Entry::default() };
        let mut w = World::new(g.clone(), kits.clone(), st, &[e], 77 + seed * 13);
        let mut b = Bot::new(skill);
        let (mut still, mut last, mut enc) = (0, None::<(u32, u32)>, usize::MAX);
        while w.run.phase != Phase::Done && !w.run.over && w.tick < 60 * 60 * 8 {
            let i = b.play(&w, 0);
            w.step(&[i]);
            w.paused = false;
            w.events.clear();
            if w.run.phase != Phase::Fight || w.hush > 0 {
                (still, last) = (0, None);
                continue;
            }
            if enc != w.run.enc {
                enc = w.run.enc;
                c.fights += 1;
            }
            c.ticks += 1;
            let here: Vec<&Actor> = w.foes().filter(|f| f.st != St::Enter && f.st != St::Tinned && f.st != St::Thrown && f.y <= 4.0 && f.fade < 0.3).collect();
            let same = |a: &Actor, b: &Actor, x: f32| (a.x - b.x).abs() < x && (a.z - b.z).abs() < 14.0;
            let mut any = false;
            for i in 0..here.len() {
                for k in 0..i {
                    if same(here[i], here[k], 34.0) {
                        any = true;
                        let mut two = [format!("{:?}", here[i].st), format!("{:?}", here[k].st)];
                        two.sort();
                        *c.lumps.entry(two.join("+")).or_default() += 1;
                    }
                }
            }
            c.lump += any as u32;
            if let Some(p) = w.heroes().next().filter(|p| p.y <= 4.0 && p.st != St::Hold) {
                c.hug += here.iter().any(|f| f.st != St::Held && f.st != St::Down && same(f, p, 38.0)) as u32;
            }
            c.blows[w.foes().filter(|f| f.st == St::Attack && !f.boss).count().min(3)] += 1;
            c.high += w.foes().any(|f| f.y > 66.0 && matches!(f.st, St::Fly | St::Thrown) && !f.lost) as u32;
            let up: Vec<&Actor> = w.foes().filter(|f| f.alive() && w.kits[f.kit].def.brain.flees == 0).collect();
            if up.is_empty() && w.run.last_wave() || up.len() > 2 || up.iter().any(|f| f.boss) {
                (still, last) = (0, None);
                continue;
            }
            c.few += 1;
            let hurts = |a: &Actor| a.stop > 0 || matches!(a.st, St::Hit | St::Stun | St::Fly | St::Held | St::Thrown | St::Reel | St::Hold);
            let busy = w.actors.iter().any(|a| a.id != 0 && !a.gone && (hurts(a) || a.st == St::Attack));
            still = if busy { 0 } else { still + 1 };
            c.dead += (still > 0) as u32;
            c.gap += (still > 0 && !w.run.last_wave()) as u32;
            c.long += if still == 61 { 61 } else { (still > 61) as u32 };
            if still > 0 {
                let p = w.heroes().next().map_or(St::Dead, |p| p.st);
                let f = up.iter().min_by_key(|f| f.st != St::Walk && f.st != St::Idle).map_or("nobody".into(), |f| format!("{:?}", f.st));
                *c.why.entry(format!("{p:?}, {} of them: {f}", up.len())).or_default() += 1;
            }
            // How long the last of them takes to do something about it.
            let Some(p) = w.heroes().next() else { break };
            match (&last, up.as_slice()) {
                (_, [f]) if w.run.last_wave() => {
                    let (id, n) = last.filter(|l| l.0 == f.id).unwrap_or((f.id, 0));
                    let open = f.free() && !matches!(p.st, St::Down | St::GetUp | St::Fly | St::Dead | St::Enter | St::Thrown) && f.x > w.cam + 36.0 && f.x < w.cam + VIEW_W - 36.0;
                    if f.st == St::Attack && n < 100_000 {
                        c.waits.push(n);
                        last = Some((id, 100_000));
                    } else {
                        last = Some((id, n + open as u32));
                    }
                }
                _ => last = None,
            }
        }
    }
    c
}

/// Every encounter with a boss in it, fought by a bot from its beginning.
#[derive(Default, Clone)]
pub struct Reign {
    pub who: String,
    pub runs: u32,
    pub won: u32,
    /// Ticks from the bell, when the first of them stands there and nobody
    /// talks, to the end; to the first blow of theirs that was announced.
    pub ticks: Vec<u32>,
    pub first: Vec<u32>,
    /// The most health one stretch without a blow from them has cost, as a share.
    pub worst: f32,
    /// How many blows of his fell, and what the hero lost.
    pub blows: u32,
    pub lives: u32,
    pub taken: f32,
    /// Ticks in the air, and lying about, stunned or reeling, of all.
    pub air: u32,
    pub out: u32,
}

pub fn reign(st: &str, h: &str, runs: u32, skill: f32) -> Reign {
    let (g, kits) = table();
    let mut r = Reign::default();
    let Some(n) = g.stages[st].encounters.iter().position(|e| e.boss) else { return r };
    for seed in 0..runs {
        let e = Entry { fighter: h.into(), lives: 9, ..Entry::default() };
        let mut w = World::new(g.clone(), kits.clone(), st, &[e], 31 + seed * 17);
        w.skip(n);
        let mut b = Bot::new(skill);
        let (mut bell, mut first, mut was, mut from, mut both) = (0, 0, St::Idle, 0.0f32, 0.0f32);
        r.runs += 1;
        while w.run.enc == n && !w.run.over && w.tick < 60 * 60 * 5 {
            let i = b.play(&w, 0);
            w.step(&[i]);
            w.paused = false;
            w.events.clear();
            let Some(f) = w.foes().filter(|f| f.boss && f.alive()).min_by_key(|f| f.id) else {
                if bell > 0 && !w.foes().any(|f| f.boss && f.hp > 0.0) {
                    break;
                }
                continue;
            };
            // Two on a line are one: what they have left together, and the line is a blow of theirs.
            let tied = |a: &&Actor| w.run.tether.as_ref().is_some_and(|t| t.ends.contains(&a.id));
            let pair: Vec<&Actor> = w.foes().filter(|a| a.boss && a.alive()).filter(tied).collect();
            if pair.len() == 2 {
                both = pair.iter().map(|a| a.max_hp).sum();
            }
            let hp = if both > 0.0 { pair.iter().map(|a| a.hp).sum::<f32>() / both } else { f.hp / f.max_hp };
            let hauls = w.run.tether.as_ref().is_some_and(|t| t.haul != haymaker_core::tether::Haul::Loose);
            if bell == 0 {
                if f.st != St::Enter && w.run.speak.is_empty() {
                    (bell, from) = (w.tick, hp);
                    r.who = w.kits[f.kit].id.clone();
                }
                continue;
            }
            r.air += (f.st == St::Fly) as u32;
            r.out += matches!(f.st, St::Hit | St::Stun | St::Down | St::GetUp | St::Fly) as u32;
            let st = if hauls || pair.iter().any(|a| a.st == St::Attack) { St::Attack } else { f.st };
            if st == St::Attack && was != St::Attack {
                from = hp;
                r.blows += 1;
                if first == 0 {
                    first = w.tick;
                    r.first.push((first - bell) as u32);
                }
            }
            r.worst = r.worst.max(from - hp);
            was = st;
        }
        let p = w.actors.iter().find(|a| a.player == Some(0)).unwrap();
        r.won += (bell > 0 && !w.foes().any(|f| f.boss && f.alive())) as u32;
        r.lives += (9 - p.lives.max(0)) as u32;
        r.taken += p.taken;
        r.ticks.push((w.tick - bell) as u32);
    }
    r
}

/// The value so far up a list, from 0 to 1.
pub fn at(v: &mut [u32], k: f32) -> u32 {
    v.sort();
    v.get(((v.len() as f32 - 1.0).max(0.0) * k) as usize).copied().unwrap_or(0)
}
