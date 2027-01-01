//! The bench: check data, playtest with bots, render sound, put the build
//! together.

mod fights;
mod new;
mod schema;
mod trace;

use haymaker_core::bot::Bot;
use haymaker_core::data::{typed, way};
use haymaker_core::kit::Kit;
use haymaker_core::stage::{Entry, Phase};
use haymaker_core::*;
use haymaker_forge::anim::{Cue, Puppet};
use haymaker_forge::skin::Bind;
use haymaker_forge::Model;
use std::rc::Rc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

#[global_allocator]
static HEAP: trace::Counting = trace::Counting;

/// Runs jobs on every core and returns results in order.
pub fn parallel<T: Sync, R: Send>(jobs: &[T], f: impl Fn(&T) -> R + Sync) -> Vec<R> {
    let next = AtomicUsize::new(0);
    let out: Mutex<Vec<(usize, R)>> = Mutex::new(vec![]);
    std::thread::scope(|s| {
        for _ in 0..std::thread::available_parallelism().map(|n| n.get()).unwrap_or(4) {
            s.spawn(|| loop {
                let i = next.fetch_add(1, Ordering::Relaxed);
                let Some(j) = jobs.get(i) else { break };
                let r = f(j);
                out.lock().unwrap().push((i, r));
            });
        }
    });
    let mut v = out.into_inner().unwrap();
    v.sort_by_key(|x| x.0);
    v.into_iter().map(|x| x.1).collect()
}

/// Which game is on the bench: `--game <id>`, or HAYMAKER_GAME, or the one this was built with.
static GAME: std::sync::OnceLock<String> = std::sync::OnceLock::new();
fn game() -> &'static str {
    GAME.get().map_or(data::GAME, |s| s)
}

/// Every file of a folder and what is in it.
fn folder(root: &std::path::Path) -> Vec<(String, String)> {
    fn walk(d: &std::path::Path, root: &std::path::Path, out: &mut Vec<(String, String)>) {
        for p in std::fs::read_dir(d).into_iter().flatten().flatten().map(|e| e.path()) {
            if p.is_dir() {
                walk(&p, root, out)
            } else if p.extension().is_some_and(|e| e == "jsonc" || e == "json") {
                out.push((p.strip_prefix(root).unwrap().to_string_lossy().replace('\\', "/"), std::fs::read_to_string(&p).unwrap()));
            }
        }
    }
    let mut v = vec![];
    walk(root, root, &mut v);
    v
}

/// The game as it lies on the disk, over the library all of them share.
fn read() -> Files {
    let home = std::path::Path::new("games").join(game());
    if !home.is_dir() {
        let there: Vec<String> = std::fs::read_dir("games").into_iter().flatten().flatten().map(|e| e.file_name().to_string_lossy().into()).collect();
        quit(&format!("there is no folder {}; there are: {}", home.display(), there.join(", ")));
    }
    Files::layered([folder("kit".as_ref()), folder(&home)]).unwrap_or_else(|e| quit(&format!("data error: {e}")))
}
fn quit(why: &str) -> ! {
    eprintln!("{why}");
    std::process::exit(1)
}

fn load() -> GameData {
    GameData::load(&read()).unwrap_or_else(|e| quit(&format!("data error: {e}")))
}

/// One bot, one night: which fight it fell in, the ticks it took, and what did it.
fn a_night(h: &str, seed: u32, skill: f32) -> (u32, u32, String) {
    let g = Rc::new(load());
    let kits: Rc<Vec<Kit>> = Rc::new(g.fighters.iter().map(|(k, f)| Kit::build(k, f, &g.anims).unwrap()).collect());
    let mut e = Entry { fighter: h.into(), lives: g.night.lives, meter: 30.0, ..Entry::default() };
    let mut tricks: Vec<&String> = g.perks.keys().collect();
    let mut r = haymaker_forge::math::Rng::new(seed + 5);
    let mut ticks = 0;
    for n in 0..g.night.fights() {
        let (st, def) = g.night.fight(&g, seed, n, 1);
        let what = format!("{st}{}{}", if def.clock.is_empty() { "" } else { " " }, def.clock.to_lowercase());
        let boss = def.encounters[0].waves[0].iter().map(|s| s.who.as_str()).collect::<Vec<_>>().join("+");
        let x = def.encounters[0].x;
        let mut w = World::with(g.clone(), kits.clone(), def, &[e.clone()], seed * 97 + n);
        w.open(x);
        let mut b = Bot::new(skill);
        while w.run.phase != Phase::Done && !w.run.over && w.tick < 60 * 60 * 4 {
            let i = b.play(&w, 0);
            w.step(&[i]);
            w.paused = false;
            w.events.clear();
        }
        ticks += w.run.time;
        if w.run.phase != Phase::Done {
            if !w.run.over {
                println!("  STUCK in the night of {seed}, {h}, fight {n} ({what}): {:?} wave {} foes {:?}", w.run.phase, w.run.wave, w.foes().map(|f| (w.kits[f.kit].id.clone(), f.st, f.hp as i32, f.x as i32, f.z as i32)).collect::<Vec<_>>());
            }
            return (n, ticks, if g.night.strikes(n) { boss } else { what });
        }
        let me = w.actors.iter().find(|a| a.player == Some(0)).unwrap();
        g.night.carry(&mut e, me, n);
        if (n + 1) % g.night.trick.max(1) == 0 && !tricks.is_empty() {
            e.mods.add(&g.perks[tricks.swap_remove(r.int(tricks.len() as u32) as usize)]);
        }
    }
    (g.night.fights(), ticks, String::new())
}

fn playtest(st: &str, h: &str, runs: u32, skill: f32) -> String {
    use std::fmt::Write;
    let g = Rc::new(load());
    let kits: Rc<Vec<Kit>> = Rc::new(g.fighters.iter().map(|(k, f)| Kit::build(k, f, &g.anims).unwrap()).collect());
    let mut out = String::new();
    let mut falls: std::collections::BTreeMap<String, u32> = Default::default();
    let mut loads: Vec<usize> = vec![];
    let (mut clear, mut time, mut deaths, mut best, mut dealt) = (0, 0, 0, 0, 0.0);
    for seed in 0..runs {
        let e = Entry { fighter: h.into(), lives: 3, ..Entry::default() };
        let mut w = World::new(g.clone(), kits.clone(), st, &[e], 77 + seed * 13);
        let mut b = Bot::new(skill);
        let mut left = 3;
        while w.run.phase != Phase::Done && !w.run.over && w.tick < 60 * 60 * 8 {
            let i = b.play(&w, 0);
            w.step(&[i]);
            w.paused = false;
            loads.extend(w.events.drain(..).filter_map(|e| if let sim::Ev::Dropped { got, .. } = e { Some(got) } else { None }));
            // Note who was swinging when a life was lost.
            if let Some(p) = w.actors.iter().find(|a| a.player == Some(0)).filter(|a| a.lives < left) {
                left = p.lives;
                let by = w.foes().min_by(|a, b| (a.x - p.x).abs().total_cmp(&(b.x - p.x).abs())).map(|f| w.kits[f.kit].id.clone()).unwrap_or("hazard".into());
                *falls.entry(format!("fight {} {by}", w.run.enc)).or_default() += 1;
            }
            for a in &w.actors {
                assert!(a.x.is_finite() && a.y.is_finite() && a.z.is_finite() && a.hp.is_finite(), "NaN in {st}");
            }
        }
        let a = w.actors.iter().find(|a| a.player == Some(0)).unwrap();
        clear += (w.run.phase == Phase::Done) as u32;
        time += w.run.time;
        deaths += 3 - a.lives.max(0);
        best = best.max(a.best);
        dealt += a.taken;
        if w.run.phase != Phase::Done && !w.run.over {
            let foes: Vec<_> = w.foes().map(|f| (w.kits[f.kit].id.clone(), f.st, f.hp as i32, f.x as i32, f.z as i32, (f.vx, f.vz, f.mind.gx, f.mind.gz, f.mind.slot))).collect();
            let _ = writeln!(out, "  STUCK {st} {h} seed {seed}: phase {:?} enc {} wave {} hero {:?} {:.1} {:.1} v {:.2} {:.2} hp {:.0}  held {:b} foes {foes:?} props {:?}", w.run.phase, w.run.enc, w.run.wave, a.st, a.x, a.z, a.vx, a.vz, a.hp, b.play(&w, 0).held, w.props.iter().filter(|p| p.hp > 0.0 && (p.x - a.x).abs() < 90.0).map(|p| (p.item.clone(), p.x as i32, p.z as i32)).collect::<Vec<_>>());
            for n in 0..240 {
                let i = b.play(&w, 0);
                if n % 24 == 0 {
                    let q = w.actors.iter().find(|a| a.player == Some(0)).unwrap();
                    let _ = writeln!(out, "    {n:3} {i:?} hero {:?} x {:.1} z {:.1} y {:.1} stop {} foes {:?}", q.st, q.x, q.z, q.y, q.stop, w.foes().map(|f| (f.st, f.x as i32, f.z as i32, f.y as i32, f.stop)).collect::<Vec<_>>());
                }
                w.step(&[i]);
                w.paused = false;
                w.events.clear();
            }
        }
    }
    let r = runs as f32;
    let _ = writeln!(out, "{st:11} {h:6} cleared {clear}/{runs}  avg {:>4.0}s  lives lost {:.1}  taken {:>4.0}  best combo {best}  lost at {}{}", time as f32 / r / 60.0, deaths as f32 / r, dealt / r, falls.iter().map(|(k, n)| format!("{k} x{n}")).collect::<Vec<_>>().join(", "), if loads.is_empty() { String::new() } else { format!("  loads {:.1}, on {:.1} each", loads.len() as f32 / r, loads.iter().sum::<usize>() as f32 / loads.len() as f32) });
    out
}

/// What a crowd looks like from the front, in stage units: how much of the
/// hero is hidden, how much of everybody else, and what the hero is hit by.
#[derive(Default, Clone, Copy)]
struct Crowd {
    ticks: u32,
    /// Hero more than half behind other bodies, and the average share hidden.
    lost: u32,
    hidden: f32,
    /// Ticks with three or more on their feet; how much of them is hidden.
    thick: u32,
    merged: f32,
    pairs: u32,
    /// The same, and it has been so for a third of a second.
    stuck: u32,
    swings: u32,
    hits: u32,
    blind: u32,
    double: u32,
    away: u32,
    /// Ticks with three or more on their feet and nobody of them swinging, and
    /// how many of those come after a second of the same.
    calm: u32,
    dull: u32,
    /// Ticks with a boss on their feet, and how many of them after a second
    /// and a half without a blow from anybody.
    lord: u32,
    idle: u32,
    /// Ticks the hero stands inside somebody they are not holding.
    hug: u32,
}

/// The outline of somebody on the page: left, right, top, bottom. The street
/// is seen from above, so a step nearer is also a little lower.
fn outline(w: &World, a: &Actor) -> [f32; 4] {
    let k = &w.kits[a.kit];
    let floor = a.z * 0.804;
    match a.st {
        St::Down | St::GetUp | St::Dead => [a.x - k.tall * 0.45, a.x + k.tall * 0.45, floor - 26.0, floor],
        St::Fly | St::Thrown => {
            let (lo, hi) = sim::lofted(a, k);
            [a.x - k.half * 1.6, a.x + k.half * 1.6, floor - hi, floor - lo]
        }
        _ => [a.x - k.half * 1.3, a.x + k.half * 1.3, floor - a.y - k.tall, floor - a.y],
    }
}
/// The share of `a` that is behind any of `over`.
fn covered(a: [f32; 4], over: &[[f32; 4]]) -> f32 {
    let (n, m) = (8, 14);
    let mut c = 0;
    for i in 0..n * m {
        let x = a[0] + (a[1] - a[0]) * ((i % n) as f32 + 0.5) / n as f32;
        let y = a[2] + (a[3] - a[2]) * ((i / n) as f32 + 0.5) / m as f32;
        c += over.iter().any(|o| x > o[0] && x < o[1] && y > o[2] && y < o[3]) as u32;
    }
    c as f32 / (n * m) as f32
}

/// Bots play while somebody watches the picture. `lead` is how many units of
/// depth the hero is drawn in front of where they stand.
fn crowd(st: &str, h: &str, runs: u32, skill: f32, lead: f32) -> Crowd {
    let g = Rc::new(load());
    let kits: Rc<Vec<Kit>> = Rc::new(g.fighters.iter().map(|(k, f)| Kit::build(k, f, &g.anims).unwrap()).collect());
    let mut c = Crowd::default();
    for seed in 0..runs {
        let e = Entry { fighter: h.into(), lives: 9, ..Entry::default() };
        let mut w = World::new(g.clone(), kits.clone(), st, &[e], 77 + seed * 13);
        let mut b = Bot::new(skill);
        let (mut hp, mut quiet, mut lazy) = (0.0, 0u32, 0u32);
        let mut since: std::collections::HashMap<u32, u32> = Default::default();
        while w.run.phase != Phase::Done && !w.run.over && w.tick < 60 * 60 * 8 {
            let was = w.actors.iter().find(|a| a.player == Some(0)).map(|p| p.st).unwrap_or_default();
            let i = b.play(&w, 0);
            w.step(&[i]);
            w.paused = false;
            w.events.clear();
            let Some(p) = w.actors.iter().find(|a| a.player == Some(0)) else { break };
            if p.hp < hp - 0.01 {
                c.hits += 1;
                match w.foes().find(|f| f.id == p.by) {
                    Some(f) => {
                        let lead = w.kits[f.kit].moves.get(f.mv).map_or(0, |m| m.windup + m.hits.first().map_or(0, |h| h.at));
                        // A throw is the end of a grab that was seen coming.
                        let thrown = w.kits[f.kit].moves.get(f.mv).is_some_and(|m| m.throw.is_some());
                        c.blind += (f.st == St::Attack && !thrown && lead < 14) as u32;
                        c.away += (f.x < w.cam + 4.0 || f.x > w.cam + VIEW_W - 4.0) as u32;
                    }
                    None => {}
                }
                c.double += matches!(was, St::Hit | St::Fly | St::Stun | St::Down) as u32;
            }
            hp = p.hp;
            if w.run.phase != Phase::Fight || !p.alive() || w.hush > 0 {
                continue;
            }
            let foes: Vec<&Actor> = w.foes().filter(|f| f.alive()).collect();
            if foes.is_empty() {
                continue;
            }
            c.ticks += 1;
            c.swings += foes.iter().filter(|f| f.st == St::Attack).count() as u32;
            let front: Vec<[f32; 4]> = foes.iter().filter(|f| f.z > p.z + lead).map(|f| outline(&w, f)).collect();
            let hid = covered(outline(&w, p), &front);
            c.hidden += hid;
            c.lost += (hid > 0.5) as u32;
            let up: Vec<&&Actor> = foes.iter().filter(|f| !matches!(f.st, St::Down | St::GetUp | St::Fly | St::Thrown | St::Held | St::Tinned)).collect();
            quiet = if up.len() >= 3 && !foes.iter().any(|f| f.st == St::Attack) { quiet + 1 } else { 0 };
            c.calm += (quiet > 0) as u32;
            c.dull += (quiet > 60) as u32;
            let on = |a: &Actor| a.grounded() && matches!(a.st, St::Idle | St::Walk | St::Run | St::Attack | St::Hit | St::Stun | St::Dodge | St::Parry);
            c.hug += (on(p) && foes.iter().any(|f| on(f) && (f.x - p.x).abs() < 40.0 && (f.z - p.z).abs() < 16.0)) as u32;
            if foes.iter().any(|f| f.boss) {
                lazy = if foes.iter().any(|f| f.st == St::Attack) { 0 } else { lazy + 1 };
                c.lord += 1;
                c.idle += (lazy > 90) as u32;
            }
            if up.len() >= 3 {
                c.thick += 1;
                let mut sum = 0.0;
                let (mut two, mut stuck) = (false, false);
                for f in &up {
                    let mut over: Vec<[f32; 4]> = up.iter().filter(|o| o.id != f.id && (o.z, o.id) > (f.z, f.id)).map(|o| outline(&w, o)).collect();
                    let n = since.entry(f.id).or_default();
                    *n = if covered(outline(&w, f), &over) > 0.6 { *n + 1 } else { 0 };
                    two |= *n > 0;
                    stuck |= *n > 20;
                    if p.z + lead >= f.z {
                        over.push(outline(&w, p));
                    }
                    sum += covered(outline(&w, f), &over);
                }
                c.merged += sum / up.len() as f32;
                c.pairs += two as u32;
                c.stuck += stuck as u32;
            }
        }
    }
    c
}

/// Where the time goes in which nothing lands: how much of a fight lies in a
/// pause longer than 45 ticks and than 90, and what both sides are doing then.
type Lull = std::collections::BTreeMap<String, u32>;
fn lull(st: &str, h: &str, runs: u32, skill: f32) -> Lull {
    let g = Rc::new(load());
    let kits: Rc<Vec<Kit>> = Rc::new(g.fighters.iter().map(|(k, f)| Kit::build(k, f, &g.anims).unwrap()).collect());
    let mut c = Lull::default();
    for seed in 0..runs {
        let e = Entry { fighter: h.into(), lives: 9, ..Entry::default() };
        let mut w = World::new(g.clone(), kits.clone(), st, &[e], 77 + seed * 13);
        let mut b = Bot::new(skill);
        let mut run: Vec<[String; 3]> = vec![];
        // Ticks since the hero was back on their feet with two or more waiting.
        let mut risen: Option<u32> = None;
        let mut was = St::Idle;
        // Where everybody was when they last did anything, and how long ago.
        let mut posts: std::collections::HashMap<u32, (f32, u32)> = Default::default();
        while w.run.phase != Phase::Done && !w.run.over && w.tick < 60 * 60 * 8 {
            let i = b.play(&w, 0);
            w.step(&[i]);
            w.paused = false;
            w.events.clear();
            let Some(p) = w.actors.iter().find(|a| a.player == Some(0)) else { break };
            if w.run.phase != Phase::Fight || w.hush > 0 {
                run.clear();
                risen = None;
                continue;
            }
            *c.entry("ticks".into()).or_default() += 1;
            for f in w.foes().filter(|f| f.alive() && !f.boss && f.x > w.cam && f.x < w.cam + VIEW_W) {
                let e = posts.entry(f.id).or_insert((f.x, 0));
                let idle = matches!(f.st, St::Idle | St::Walk) && f.mind.act == 0 && (f.x - e.0).abs() < 8.0;
                *e = if idle { (e.0, e.1 + 1) } else { (f.x, 0) };
                *c.entry("about".into()).or_default() += 1;
                *c.entry("post".into()).or_default() += (e.1 > 45) as u32;
            }
            // How long before somebody has a go at them again.
            if was == St::GetUp && p.st != St::GetUp && w.foes().filter(|f| f.alive() && !f.boss && f.st != St::Enter).count() > 1 {
                risen = Some(0);
            }
            was = p.st;
            if let Some(n) = risen {
                let swings = w.foes().any(|f| f.st == St::Attack && f.t < 3 && f.mind.act == 0);
                if swings || n >= 120 {
                    *c.entry("risen".into()).or_default() += 1;
                    *c.entry("risen: ticks".into()).or_default() += n;
                    *c.entry("risen: late".into()).or_default() += (n > 40) as u32;
                }
                risen = if swings || n >= 120 { None } else { Some(n + 1) };
            }
            // Who stands over a hero on the floor, and what they think they are doing.
            if matches!(p.st, St::Down | St::GetUp) && p.t > 12 {
                *c.entry("floored".into()).or_default() += 1;
                for f in w.foes().filter(|f| f.alive() && !f.boss && f.grounded() && f.st != St::Enter && (f.x - p.x).abs() < 84.0 && (f.z - p.z).abs() < 40.0) {
                    *c.entry("over".into()).or_default() += 1;
                    let why = if f.mind.act > 0 { format!("acting {}", w.kits[f.kit].clip_ix.iter().find(|c| *c.1 == f.mind.play).map_or("", |c| c.0.as_str())) } else if f.st == St::Idle { format!("idle, bound for {:.0}", ((f.mind.gx - p.x).abs() / 40.0).floor() * 40.0) } else { format!("{:?}", f.st) };
                    *c.entry(format!("over: {why}")).or_default() += 1;
                }
            }
            if w.actors.iter().any(|a| a.id != 0 && a.stop > 0) {
                if run.len() > 45 {
                    *c.entry("long".into()).or_default() += run.len() as u32;
                    *c.entry("very long".into()).or_default() += if run.len() > 90 { run.len() as u32 } else { 0 };
                    for r in run.iter().flatten() {
                        *c.entry(r.clone()).or_default() += 1;
                    }
                }
                run.clear();
                continue;
            }
            let up: Vec<&Actor> = w.foes().filter(|f| f.alive()).collect();
            let near = up.iter().filter(|f| f.st != St::Enter).min_by_key(|f| ((f.x - p.x).abs() + (f.z - p.z).abs()) as i32);
            let how = near.map_or("nobody there".to_string(), |f| {
                let d = (f.x - p.x).abs();
                format!("{:?}{} {}", f.st, if f.mind.slot { " called" } else { "" }, if d < 90.0 { "near" } else if d < 180.0 { "off" } else { "far" })
            });
            run.push([format!("hero {:?}", p.st), format!("foe {how}"), format!("foes {}{}", up.len().min(4), if up.iter().any(|f| f.boss) { " and a boss" } else { "" })]);
        }
    }
    c
}

/// Somebody's silhouette on the page, limbs and all, in cells five units wide:
/// one row of bits after another, from the top.
type Shape = [u128; 96];
fn shape(w: &World, a: &Actor) -> Shape {
    let k = &w.kits[a.kit];
    let j = k.clips[a.clip].at(a.ct);
    let floor = a.z * 0.804 + 340.0 - a.y;
    let (sin, cos) = if matches!(a.st, St::Fly | St::Thrown) { a.spin.to_radians().sin_cos() } else { (0.0, 1.0) };
    let mid = k.tall * 0.5;
    let at = |q: [i16; 2]| {
        let (x, y) = (q[0] as f32, q[1] as f32 - mid);
        [a.x - w.cam + a.face * (x * cos - y * sin), floor - mid - (x * sin + y * cos)]
    };
    let b = k.half / 15.0;
    let neck = [(j.chest[0] + j.head[0]) / 2, (j.chest[1] + j.head[1]) / 2];
    let parts = [
        (j.head, j.head, 11.0), (j.chest, j.hip, 15.0 * b), (neck, j.elbow_r, 8.0), (j.elbow_r, j.hand_r, 7.0), (neck, j.hand_l, 7.0),
        (j.hip, j.knee_r, 9.0 * b), (j.knee_r, j.foot_r, 7.0), (j.hip, j.foot_l, 8.0),
    ];
    let mut o = [0u128; 96];
    for (p, q, r) in parts {
        let (p, q) = (at(p), at(q));
        let (lo, hi) = (((p[1].min(q[1]) - r) / 5.0).max(0.0) as usize, ((p[1].max(q[1]) + r) / 5.0).clamp(0.0, 95.0) as usize);
        for (row, bits) in o.iter_mut().enumerate().take(hi + 1).skip(lo) {
            let y = row as f32 * 5.0 + 2.5;
            for col in (((p[0].min(q[0]) - r) / 5.0).max(0.0) as usize)..=(((p[0].max(q[0]) + r) / 5.0).clamp(0.0, 127.0) as usize) {
                let x = col as f32 * 5.0 + 2.5;
                let (dx, dy) = (q[0] - p[0], q[1] - p[1]);
                let t = (((x - p[0]) * dx + (y - p[1]) * dy) / (dx * dx + dy * dy).max(0.01)).clamp(0.0, 1.0);
                if (x - p[0] - dx * t).hypot(y - p[1] - dy * t) < r {
                    *bits |= 1 << col;
                }
            }
        }
    }
    o
}
fn area(a: &Shape) -> f32 {
    a.iter().map(|r| r.count_ones()).sum::<u32>() as f32
}
fn both(a: &Shape, b: &Shape) -> Shape {
    std::array::from_fn(|i| a[i] & b[i])
}

/// How a big fight reads, everybody counted: on their feet, reeling, in the
/// air, on the floor.
#[derive(Default, Clone, Copy)]
struct Brawl {
    ticks: u32,
    /// Ticks of fighting, and how often 3, 4, 5 and more went flying in one go.
    fight: u32,
    swept: [u32; 3],
    /// Bodies lying on the floor, and how many of them lie across another.
    lying: [u32; 2],
    /// Everybody seen in a fight, and how many of them on the back, middle and
    /// front third of the floor.
    floors: [u32; 3],
    /// By how many are in it: ticks with 3, 4, 5, 6, 7 and more foes about.
    size: [u32; 5],
    /// Ticks with three, and with four or more bodies in one heap.
    heap: [u32; 2],
    /// Ticks when a heap has been one for more than half a second.
    long: u32,
    /// How much of whoever matters is behind somebody: hero, striker, struck.
    who: [f32; 3],
    seen: [u32; 3],
    /// Bodies on the floor under somebody's feet, and bodies on the floor.
    under: u32,
    floor: u32,
    /// What made the heaps: bodies in them standing, struck, flying, floored.
    made: [u32; 4],
    /// Ticks with five foes and more, and heaps of three, of four, in those.
    big: [u32; 3],
}

fn brawl(st: &str, h: &str, runs: u32, skill: f32) -> Brawl {
    let g = Rc::new(load());
    let kits: Rc<Vec<Kit>> = Rc::new(g.fighters.iter().map(|(k, f)| Kit::build(k, f, &g.anims).unwrap()).collect());
    let mut c = Brawl::default();
    for seed in 0..runs {
        let e = Entry { fighter: h.into(), lives: 9, ..Entry::default() };
        let mut w = World::new(g.clone(), kits.clone(), st, &[e], 77 + seed * 13);
        let mut b = Bot::new(skill);
        let mut held = 0;
        while w.run.phase != Phase::Done && !w.run.over && w.tick < 60 * 60 * 8 {
            let i = b.play(&w, 0);
            w.step(&[i]);
            w.paused = false;
            for e in w.events.drain(..) {
                if let sim::Ev::Swept { n, .. } = e {
                    c.swept[(n as usize - 3).min(2)] += 1;
                }
            }
            c.fight += (w.run.phase == Phase::Fight) as u32;
            // Every third tick is plenty.
            if w.run.phase != Phase::Fight || w.hush > 0 || w.tick % 3 > 0 {
                continue;
            }
            let on = |a: &&Actor| a.id != 0 && !a.gone && a.x > w.cam - 10.0 && a.x < w.cam + VIEW_W + 10.0 && a.st != St::Tinned;
            let all: Vec<&Actor> = w.actors.iter().filter(on).collect();
            let foes = all.iter().filter(|a| a.team == 1).count();
            if foes < 3 {
                held = 0;
                continue;
            }
            c.ticks += 1;
            c.size[(foes - 3).min(4)] += 1;
            for a in &all {
                c.floors[((a.z / w.depth() * 3.0) as usize).min(2)] += 1;
            }
            let lines: Vec<Shape> = all.iter().map(|a| shape(&w, a)).collect();
            let low = |a: &Actor| matches!(a.st, St::Down | St::GetUp | St::Dead);
            for (i, _) in all.iter().enumerate().filter(|(_, a)| a.st == St::Down) {
                c.lying[0] += 1;
                c.lying[1] += (0..all.len()).any(|k| k != i && all[k].st == St::Down && area(&both(&lines[i], &lines[k])) > 0.25 * area(&lines[i]).min(area(&lines[k]))) as u32;
            }
            for (k, a) in all.iter().enumerate() {
                let mut over = [0u128; 96];
                for (_, l) in all.iter().zip(&lines).filter(|(o, _)| (o.z, o.id) > (a.z, a.id)) {
                    over = std::array::from_fn(|i| over[i] | l[i]);
                }
                let hid = area(&both(&lines[k], &over)) / area(&lines[k]).max(1.0);
                let part = if a.player.is_some() { 0 } else if a.st == St::Attack { 1 } else if matches!(a.st, St::Hit | St::Stun | St::Reel) { 2 } else { 3 };
                if part < 3 {
                    c.who[part] += hid;
                    c.seen[part] += 1;
                }
                if low(a) {
                    c.floor += 1;
                    c.under += all.iter().any(|o| !low(o) && o.y < 4.0 && (o.x - a.x).abs() < 34.0 && (o.z - a.z).abs() < 16.0) as u32;
                }
            }
            // Heaps: whoever shares a quarter of the smaller shape is in one.
            let mut root: Vec<usize> = (0..all.len()).collect();
            for i in 0..all.len() {
                for k in 0..i {
                    if area(&both(&lines[i], &lines[k])) > 0.25 * area(&lines[i]).min(area(&lines[k])).max(1.0) {
                        let (p, q) = (root[i], root[k]);
                        root.iter_mut().filter(|r| **r == p).for_each(|r| *r = q);
                    }
                }
            }
            let most = (0..all.len()).max_by_key(|r| root.iter().filter(|q| *q == r).count()).unwrap_or(0);
            let n = root.iter().filter(|q| **q == most).count();
            c.heap[0] += (n >= 3) as u32;
            c.heap[1] += (n >= 4) as u32;
            held = if n >= 3 { held + 1 } else { 0 };
            c.long += (held > 10) as u32;
            if foes > 4 {
                c.big[0] += 1;
                c.big[1] += (n >= 3) as u32;
                c.big[2] += (n >= 4) as u32;
            }
            if n >= 3 {
                for (a, _) in all.iter().zip(&root).filter(|(_, r)| **r == most) {
                    c.made[if low(a) { 3 } else if matches!(a.st, St::Fly | St::Thrown | St::Held) { 2 } else if matches!(a.st, St::Hit | St::Stun | St::Reel) { 1 } else { 0 }] += 1;
                }
            }
        }
    }
    c
}

/// The first in the order of the files who comes in a wave: somebody to hit.
fn trouble(g: &GameData) -> Option<String> {
    let mut all: Vec<_> = g.fighters.iter().filter(|(_, f)| !f.hero).collect();
    all.sort_by_key(|(_, f)| f.order);
    all.first().map(|(k, _)| k.to_string())
}

/// Which presses land on somebody who stands still, from how far away: one
/// letter for each press, a dot where it found nothing but air.
fn reach(h: &str, foe: &str) -> Vec<String> {
    const FROM: [f32; 6] = [36.0, 52.0, 68.0, 84.0, 100.0, 120.0];
    let g = Rc::new(load());
    let kits: Rc<Vec<Kit>> = Rc::new(g.fighters.iter().map(|(k, f)| Kit::build(k, f, &g.anims).unwrap()).collect());
    let r = btn::RIGHT;
    let seqs: [(&str, Vec<(u16, u32)>); 9] = [
        ("hit x4", vec![(btn::HIT, 15); 4]),
        ("hit x3, special", vec![(btn::HIT, 15), (btn::HIT, 15), (btn::HIT, 15), (btn::SPECIAL, 90)]),
        ("hit x3, forward + special", vec![(btn::HIT, 15), (btn::HIT, 15), (btn::HIT, 15), (btn::SPECIAL | r, 90)]),
        ("special", vec![(btn::SPECIAL, 90)]),
        ("forward + special", vec![(btn::SPECIAL | r, 90)]),
        ("jump, hit at once", vec![(btn::JUMP, 5), (btn::HIT, 90)]),
        ("jump, hit at the top", vec![(btn::JUMP, 15), (btn::HIT, 90)]),
        ("jump, hit late", vec![(btn::JUMP, 24), (btn::HIT, 90)]),
        ("jump forward, hit", vec![(btn::JUMP | r, 10), (btn::HIT | r, 90)]),
    ];
    let mut out = vec![];
    for (name, seq) in &seqs {
        let mut row = format!("{h:8} {name:28}");
        for from in FROM {
            let e = Entry { fighter: h.into(), lives: 9, ..Entry::default() };
            let mut w = World::new(g.clone(), kits.clone(), g.story.nodes.iter().map(|n| &n.stage).find(|s| !s.is_empty()).unwrap_or_else(|| quit("the story has no stage to stand on")), &[e], 5);
            (w.calm, w.still) = (true, true);
            for _ in 0..180 {
                w.step(&[Input::default()]);
            }
            let (x, z, face) = w.heroes().next().map(|a| (a.x, a.z, a.face)).unwrap();
            let id = w.spawn(&data::Spawn { who: foe.into(), ..Default::default() });
            let i = w.find(id).unwrap();
            let f = &mut w.actors[i];
            (f.x, f.z, f.y, f.face, f.st, f.hp) = (x + face * from, z, 0.0, -face, St::Idle, 900.0);
            let mut hp = 900.0;
            row.push_str("  ");
            for (keys, wait) in seq {
                for t in 0..*wait {
                    w.step(&[Input { held: if t < 3 { *keys } else { 0 }, pressed: if t == 0 { *keys } else { 0 } }]);
                }
                let now = w.find(id).map_or(0.0, |i| w.actors[i].hp);
                row.push(if now < hp - 0.01 { '#' } else { '.' });
                hp = now;
            }
        }
        out.push(row);
    }
    out
}

/// How far planted feet slide while each clip plays, from the idle and back to
/// it, with the ground the move covers under them. Sum and worst tick, in cm.
fn feet(id: &str, g: &GameData) -> Vec<(String, f32, f32, u32)> {
    let f = &g.fighters[id];
    let kit = Kit::build(id, f, &g.anims).unwrap();
    let bind = Bind::new(&f.look.build, vec![]);
    let b = &f.look.build;
    let s = b.height / 1.82;
    let idle = kit.clip_ix["idle"];
    let mut out = vec![];
    for (n, c) in kit.clips.iter().enumerate() {
        let name = c.name.as_str();
        if ["thrown", "tumble", "folded", "wound", "juggled", "fly", "down", "blown", "jump_up", "jump_down", "ko"].contains(&name) {
            continue;
        }
        let mv = kit.def.moves.values().find(|m| m.clip == name);
        let stride = kit.tracks[n].stride * 0.90 * s * b.leg_len;
        let mut p = Puppet::new(&bind);
        let (mut x, mut was): (f32, Option<[Option<f32>; 2]>) = (0.0, None);
        let (mut sum, mut worst, mut when) = (0.0f32, 0.0f32, 0u32);
        let len = if c.looped { c.total * 2 } else { c.total };
        for t in 0..14 + len + 24 {
            let on = t >= 14 && t < 14 + len;
            let ct = t.saturating_sub(14) as f32;
            let mut v = 0.0;
            if on {
                v += mv.into_iter().flat_map(|m| &m.glide).filter(|q| ct >= q.at as f32 && ct < q.to as f32).map(|q| q.vx).sum::<f32>() / 80.0;
                v += if stride > 0.0 { stride / c.total as f32 } else { 0.0 };
            }
            x += v;
            let cue = Cue { clip: if on { n } else { idle }, t: if on { ct } else { t as f32 }, join: if !on { 9.0 } else if mv.is_some() { 3.0 } else { 7.0 }, v: [v, 0.0], face: 1.0, ground: true, ..Cue::default() };
            p.step(&bind, &kit.tracks, &cue);
            let toe = |l: &haymaker_forge::rig::Limb| {
                let q = l.c + l.end.x * (0.13 * s * b.feet) - l.end.y * (0.075 * s * b.feet);
                (q.y < 0.025 && p.skel.root.y.y > 0.8).then_some(x + q.x)
            };
            let now = [toe(&p.skel.leg_r), toe(&p.skel.leg_l)];
            if let Some(w) = was.filter(|_| t >= 14) {
                for (a, z) in w.iter().zip(&now) {
                    if let (Some(a), Some(z)) = (a, z) {
                        let d = (z - a).abs() * 100.0;
                        sum += if d > 0.4 { d } else { 0.0 };
                        if d > worst {
                            (worst, when) = (d, t - 14);
                        }
                    }
                }
            }
            was = Some(now);
        }
        out.push((format!("{id} {name}"), sum, worst, when));
    }
    out
}

/// Writes changes copied out of the Workshop into the game's folder. All of them or none.
fn apply(from: &str) -> Result<String, String> {
    let text = if from == "-" { std::io::read_to_string(std::io::stdin()) } else { std::fs::read_to_string(from) }.map_err(|e| format!("{from}: {e}"))?;
    let edits: std::collections::BTreeMap<String, Option<String>> = serde_json::from_str(&text).map_err(|e| format!("that is not a set of Workshop changes: {e}"))?;
    let mut files = read();
    for (k, t) in &edits {
        let tidy = k.ends_with(".jsonc") && k.split('/').all(|p| p.trim_end_matches(".jsonc").chars().all(|c| c.is_ascii_alphanumeric() || c == '_') && p != ".jsonc" && !p.is_empty());
        if !tidy {
            return Err(format!("{k:?} is not a data file"));
        }
        match t {
            Some(t) => files.0.insert(k.clone(), t.clone()),
            None => files.0.remove(k),
        };
    }
    let g = GameData::load(&files)?;
    for (k, f) in &g.fighters {
        Kit::build(k, f, &g.anims)?;
    }
    let mut out = String::new();
    let kit: std::collections::BTreeMap<String, String> = folder("kit".as_ref()).into_iter().collect();
    for (k, t) in &edits {
        let p = std::path::Path::new("games").join(game()).join(k);
        // The shared library stays as it is. What this game wants different is all that is written.
        let less = match kit.get(k) {
            Some(below) => {
                let (a, b) = (data::parse_jsonc(below)?, t.as_ref().map_or(Ok(Default::default()), |t| data::parse_jsonc(t))?);
                data::difference(&a, &b).map(|d| data::tidy(&d))
            }
            None => t.clone(),
        };
        match &less {
            Some(t) => {
                std::fs::create_dir_all(p.parent().unwrap()).and_then(|_| std::fs::write(&p, t)).map_err(|e| format!("{k}: {e}"))?;
                out += &format!("wrote   {}\n", p.display());
            }
            None if p.exists() => {
                std::fs::remove_file(&p).map_err(|e| format!("{k}: {e}"))?;
                out += &format!("removed {}\n", p.display());
            }
            None => {}
        }
    }
    Ok(out + "Run ./build.sh to bake them in.")
}

/// The page of a game: its id, which keeps what it saves in the browser apart
/// from other games', and its name on the tab and over the loading bar.
fn titled(page: &str, id: &str, title: &str, sub: &str, about: &str) -> String {
    if page.contains(&format!("data-game=\"{id}\"")) {
        return page.into();
    }
    let safe = |s: &str| s.replace('&', "&amp;").replace('<', "&lt;").replace('"', "&quot;");
    let mut page = page.to_string();
    for (from, to, new) in [
        ("data-game=\"", "\"", id.to_string()),
        ("<title>", "</title>", safe(title)),
        ("<meta name=\"claude:search\" content=\"", "\"", safe(&if about.is_empty() { format!("{title}. {sub} A side-scrolling beat-em-up for one or two players, on the Haymaker engine.") } else { about.to_string() })),
        ("<p class=\"mark\">", "</p>", safe(title)),
        ("<p id=\"note\">", "</p>", "Loading".into()),
    ] {
        let a = page.find(from).unwrap_or_else(|| quit(&format!("web/index.html has no {from}"))) + from.len();
        let b = a + page[a..].find(to).unwrap();
        page.replace_range(a..b, &new);
    }
    page
}

fn wav(path: &str, l: &[f32], r: &[f32]) {
    let mut b = Vec::with_capacity(44 + l.len() * 4);
    let n = l.len() as u32 * 4;
    b.extend(b"RIFF");
    b.extend((36 + n).to_le_bytes());
    b.extend(b"WAVEfmt ");
    b.extend(16u32.to_le_bytes());
    b.extend(1u16.to_le_bytes());
    b.extend(2u16.to_le_bytes());
    b.extend(32000u32.to_le_bytes());
    b.extend(128000u32.to_le_bytes());
    b.extend(4u16.to_le_bytes());
    b.extend(16u16.to_le_bytes());
    b.extend(b"data");
    b.extend(n.to_le_bytes());
    for (a, c) in l.iter().zip(r) {
        b.extend(((a.clamp(-1.0, 1.0) * 32767.0) as i16).to_le_bytes());
        b.extend(((c.clamp(-1.0, 1.0) * 32767.0) as i16).to_le_bytes());
    }
    // The folder may be new.
    if let Some(d) = std::path::Path::new(path).parent() {
        std::fs::create_dir_all(d).expect("make the folder");
    }
    std::fs::write(path, b).expect("write wav");
}

/// Every number and every yes or no below `v`, by the way to it.
fn leaves(v: &serde_json::Value, at: &str, out: &mut Vec<String>) {
    use serde_json::Value::*;
    match v {
        Number(_) | Bool(_) => out.push(at.into()),
        Array(l) => l.iter().enumerate().for_each(|(n, v)| leaves(v, &format!("{at}/{n}"), out)),
        Object(m) => m.iter().for_each(|(k, v)| leaves(v, &format!("{at}/{k}"), out)),
        _ => {}
    }
}
/// A setting nobody reads is a lie to whoever turns it: each one is set to
/// something absurd, and if no fight in any stage goes differently, it is named.
/// Not all of those are dead. What is only drawn or heard is not heard here.
fn deaf(g: &GameData) {
    use serde_json::{json, Value};
    let all = json!(g.tuning);
    let mut ways = vec![];
    leaves(&all, "", &mut ways);
    let heroes: Vec<String> = g.fighters.iter().filter(|(_, f)| f.hero).map(|(k, _)| k.clone()).collect();
    // Alone first: most settings are heard at once, and the rest get everybody and pairs.
    let mut fights: Vec<(String, Vec<&str>, u32)> = vec![];
    for turn in 0..heroes.len().max(2) {
        let who = |n: usize| heroes[n % heroes.len()].as_str();
        fights.extend(g.stages.keys().enumerate().map(|(n, s)| (s.clone(), vec![who(n + turn)], turn as u32)));
        fights.extend(g.stages.keys().enumerate().map(|(n, s)| (s.clone(), vec![who(n + turn), who(n + turn + 1)], turn as u32)));
    }
    let fight = |g: &Rc<GameData>, k: &Rc<Vec<Kit>>, (s, who, seed): &(String, Vec<&str>, u32)| trace::trace(g, k, s, who, 99 + seed, 60 * 60 * 3).0;
    std::panic::set_hook(Box::new(|p| eprintln!("{p}")));
    let share: Vec<&[String]> = ways.chunks(ways.len().div_ceil(std::thread::available_parallelism().map_or(4, |n| n.get()))).collect();
    let bad: Vec<Vec<String>> = parallel(&share, |ways| {
        let mut g = load();
        let kits: Rc<Vec<Kit>> = Rc::new(g.fighters.iter().map(|(k, f)| Kit::build(k, f, &g.anims).unwrap()).collect());
        let plain = Rc::new(load());
        let was: Vec<u64> = fights.iter().map(|f| fight(&plain, &kits, f)).collect();
        let mut bad = vec![];
        for w in *ways {
            let old = all.pointer(w).unwrap();
            let tries = if let Value::Bool(b) = old { vec![json!(!b)] } else if old.is_f64() { vec![json!(old.as_f64().unwrap() * 3.0 + 1.0), json!(0.0)] } else { vec![json!(old.as_i64().unwrap() * 3 + 1), json!(0)] };
            let heard = tries.into_iter().any(|x| {
                let mut v = all.clone();
                *v.pointer_mut(w).unwrap() = x;
                let Ok(t) = serde_json::from_value(v) else { return true };
                g.tuning = t;
                let g = Rc::new(g.clone());
                // One that falls over it has certainly heard it.
                fights.iter().zip(&was).any(|(f, was)| std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| fight(&g, &kits, f))).map_or(true, |now| now != *was))
            });
            if !heard {
                bad.push(w[1..].replace('/', "."));
            }
        }
        bad
    });
    let bad = bad.concat();
    println!("{}{} of {} settings change no fight", bad.iter().map(|b| format!("{b}\n")).collect::<String>(), bad.len(), ways.len());
}

fn main() {
    let mut a: Vec<String> = std::env::args().collect();
    let named = a.iter().position(|s| s == "--game").map(|i| (a.remove(i), if i < a.len() { a.remove(i) } else { quit("--game what?") }).1);
    if let Some(g) = named.or(std::env::var("HAYMAKER_GAME").ok()).filter(|g| !g.is_empty()) {
        GAME.set(g).unwrap();
    }
    if a.get(1).is_some_and(|s| s == "apply") {
        match apply(a.get(2).map(|s| s.as_str()).unwrap_or("-")) {
            Ok(s) => println!("{s}"),
            Err(e) => {
                eprintln!("{e}\nNothing was written.");
                std::process::exit(1)
            }
        }
        return;
    }
    if a.get(1).is_some_and(|s| s == "new") {
        match new::new(a.get(2).map_or("", |s| s)) {
            Ok(s) => println!("{s}"),
            Err(e) => quit(&e),
        }
        return;
    }
    if a.get(1).is_some_and(|s| s == "schema") {
        // The shape of the data files, for an editor: schema [folder, or one of them]
        let all = schema::schemas();
        match a.get(2) {
            Some(n) if !n.contains('/') && all.iter().any(|s| s.0 == n) => println!("{:#}", all.iter().find(|s| s.0 == n).unwrap().1),
            Some(to) => {
                std::fs::create_dir_all(to).unwrap_or_else(|e| quit(&format!("{to}: {e}")));
                for (n, s) in &all {
                    std::fs::write(format!("{to}/{n}.json"), format!("{s:#}\n")).unwrap_or_else(|e| quit(&format!("{to}: {e}")));
                }
                println!("{} schemas in {to}", all.len());
            }
            None => println!("{}", all.iter().map(|(n, s)| format!("{n:8} {}", s["title"].as_str().unwrap_or(""))).collect::<Vec<_>>().join("\n")),
        }
        return;
    }
    let g = load();
    match a.get(1).map(|s| s.as_str()).unwrap_or("check") {
        "check" => {
            // The sound is not the simulation's business, so it is looked at here.
            let mut bad = vec![];
            fn hear<T: serde::de::DeserializeOwned + Default>(v: &serde_json::Value, file: &str, bad: &mut Vec<String>) -> T {
                typed(v, |p, e| bad.push(format!("{file}: {}: {e}", way(p))))
            }
            hear::<std::collections::BTreeMap<String, haymaker_synth::sfx::Patch>>(&g.sfx, "sounds.jsonc", &mut bad);
            hear::<haymaker_synth::song::Band>(&g.band, "band.jsonc", &mut bad);
            for (k, v) in &g.songs {
                hear::<haymaker_synth::song::Song>(v, &format!("songs/{k}.jsonc"), &mut bad);
            }
            if !bad.is_empty() {
                quit(&bad.join("\n"));
            }
            // Every fighter compiled and sculpted, as the game does it at load.
            let ids: Vec<String> = g.fighters.keys().cloned().collect();
            let t0 = std::time::Instant::now();
            let looks: Vec<_> = ids
                .iter()
                .map(|k| {
                    let f = &g.fighters[k];
                    let kin: Vec<_> = f.kin.iter().chain(&f.beaten).map(|x| f.look.kin(x)).collect();
                    (f.look.clone(), kin, if f.hero { 1.28 } else { 1.53 })
                })
                .collect();
            let bodies = parallel(&looks, |(l, kin, fine)| {
                let t = std::time::Instant::now();
                let m = Model::family(l, kin, *fine);
                // Every piece of the mesh, coarsest last, in three levels.
                let mut c = m.mesh.cuts.clone();
                if c.len() < 3 {
                    c.push(m.mesh.i.len() as u32);
                }
                let (mut n, mut from) = ([0; 3], 0);
                for p in c.chunks_exact(3) {
                    for k in 0..3 {
                        n[k] += (p[k] - from) / 3;
                        from = p[k];
                    }
                }
                (m.mesh.v.len(), n, t.elapsed())
            });
            for (k, (v, tris, t)) in ids.iter().zip(&bodies) {
                let kit = Kit::build(k, &g.fighters[k], &g.anims).unwrap_or_else(|e| {
                    eprintln!("{e}");
                    std::process::exit(1)
                });
                println!("{k:10} {:3} clips  {v:6} vertices  {:6} {:6} {:6} triangles  sculpted in {t:.0?}", kit.clips.len(), tris[0], tris[1], tris[2]);
            }
            println!("{} fighters in {:.0?}; {} stages, {} items, {} perks. All good.", ids.len(), t0.elapsed(), g.stages.len(), g.items.len(), g.perks.len());
        }
        "dist" => {
            // Puts the web build together: dist <folder> <engine.wasm>
            let d = std::path::Path::new(&a[2]);
            std::fs::create_dir_all(d).unwrap();
            std::fs::copy(&a[3], d.join("haymaker.wasm")).expect("engine");
            // The page and what it loads; not the tools that stand next to it.
            let page = |f: &std::fs::DirEntry| f.path().is_file() && f.path().extension().is_some_and(|e| e == "html" || e == "css" || e == "js");
            for f in std::fs::read_dir("web").unwrap().flatten().filter(page) {
                std::fs::copy(f.path(), d.join(f.file_name())).unwrap();
            }
            // The page was written for the game that came with the engine; any other puts its own name on it.
            let page = std::fs::read_to_string("web/index.html").expect("page");
            let page = titled(&page, game(), &g.story.title, &g.story.subtitle, &g.story.about);
            std::fs::write(d.join("index.html"), page).unwrap();
            println!("{} holds the game: engine {:.2} MB", d.display(), std::fs::metadata(&a[3]).unwrap().len() as f32 / 1e6);
        }
        "songs" => {
            // Renders the music: songs <folder> [name]. "songs read" only looks for wrong notes.
            let band: haymaker_synth::song::Band = serde_json::from_value(g.band.clone()).expect("band");
            for (k, v) in g.songs.iter().filter(|(k, _)| a.get(3).is_none_or(|n| n == *k)) {
                let s: haymaker_synth::song::Song = match serde_json::from_value(v.clone()) {
                    Ok(s) => s,
                    Err(e) => {
                        println!("{k}: {e}");
                        continue;
                    }
                };
                for n in s.sour() {
                    println!("  {k}: sour? {n}");
                }
                if a.get(2).is_some_and(|d| d == "read") {
                    continue;
                }
                let t0 = std::time::Instant::now();
                match haymaker_synth::song::perform(&s, &band) {
                    Err(e) => println!("{k}: {e}"),
                    Ok(t) => {
                        let rms = |b: &[Vec<f32>; 2]| (b[0].iter().chain(&b[1]).map(|v| v * v).sum::<f32>() / (b[0].len().max(1) * 2) as f32).sqrt();
                        let peak = |b: &[Vec<f32>; 2]| b[0].iter().chain(&b[1]).fold(0.0f32, |m, v| m.max(v.abs()));
                        println!("{k:8} {:5.1}s back {:5.1}s  base rms {:.3} peak {:.2}   battle rms {:.3} peak {:.2}   {:?}", t.base[0].len() as f32 / 32000.0, t.back as f32 / 32000.0, rms(&t.base), peak(&t.base), rms(&t.battle), peak(&t.battle), t0.elapsed());
                        println!("         {}", t.levels.iter().map(|(n, v)| format!("{n} {v:.2}")).collect::<Vec<_>>().join("  "));
                        if let Some(d) = a.get(2) {
                            wav(&format!("{d}/{k}_base.wav"), &t.base[0], &t.base[1]);
                            let m: Vec<Vec<f32>> = (0..2).map(|c| t.base[c].iter().zip(&t.battle[c]).map(|(a, b)| (a + b).tanh()).collect()).collect();
                            wav(&format!("{d}/{k}.wav"), &m[0], &m[1]);
                        }
                    }
                }
            }
        }
        "sounds" => {
            // Renders every effect: sounds <folder>
            for (k, v) in g.sfx.as_object().into_iter().flatten() {
                match serde_json::from_value::<haymaker_synth::sfx::Patch>(v.clone()) {
                    Err(e) => println!("{k}: {e}"),
                    Ok(p) if !p.say.is_empty() => {
                        for (f, who) in &g.fighters {
                            for t in 0..p.say.len() {
                                let x = haymaker_synth::sfx::render_cry(&p, haymaker_synth::vox::Throat::of(who.voice, who.mask), t, 5 + t as u32 * 7);
                                let n = 800.min(x.len()).max(1);
                                let loud = x.windows(n).step_by(200).map(|w| (w.iter().map(|v| v * v).sum::<f32>() / n as f32).sqrt()).fold(0.0f32, f32::max) * p.gain;
                                println!("{:12} {:.2}s loud {loud:.3}", format!("{k}@{f}/{t}"), x.len() as f32 / 16000.0);
                                if let Some(d) = a.get(2) {
                                    // Twice as many samples, so that one kind of file holds them all.
                                    let y: Vec<f32> = x.iter().flat_map(|v| [*v, *v]).collect();
                                    wav(&format!("{d}/{k}-{f}-{t}.wav"), &y, &y);
                                }
                            }
                        }
                    }
                    Ok(p) => {
                        let (l, r) = haymaker_synth::sfx::render(&p, 5);
                        let pk = l.iter().fold(0.0f32, |m, v| m.max(v.abs())) * p.gain;
                        let n = 1600.min(l.len()).max(1);
                        let loud = l.windows(n).step_by(400).map(|w| (w.iter().map(|v| v * v).sum::<f32>() / n as f32).sqrt()).fold(0.0f32, f32::max) * p.gain;
                        println!("{k:12} {:.2}s peak {pk:.2} loud {loud:.3}", l.len() as f32 / 32000.0);
                        if let Some(d) = a.get(2) {
                            wav(&format!("{d}/fx_{k}.wav"), &l, &r);
                        }
                    }
                }
            }
        }
        "trace" => {
            // Is it still the same fight? trace [file]: compares with the file, or writes it.
            let heroes: Vec<String> = g.fighters.iter().filter(|(_, f)| f.hero).map(|(k, _)| k.clone()).collect();
            let mut jobs: Vec<(String, Vec<String>)> = vec![];
            for (n, s) in g.stages.keys().enumerate() {
                jobs.extend(heroes.iter().map(|h| (s.clone(), vec![h.clone()])));
                let (a, b) = (n % heroes.len(), (n + 1) % heroes.len());
                jobs.push((s.clone(), vec![heroes[a].clone(), heroes[b].clone()]));
            }
            let now: Vec<String> = parallel(&jobs, |(s, two)| {
                let g = Rc::new(load());
                let kits: Rc<Vec<Kit>> = Rc::new(g.fighters.iter().map(|(k, f)| Kit::build(k, f, &g.anims).unwrap()).collect());
                let two: Vec<&str> = two.iter().map(|s| s.as_str()).collect();
                let (seen, all, t) = trace::trace(&g, &kits, s, &two, 4242, 60 * 60 * 5);
                format!("{s} {} {t} {seen:016x} {all:016x}", two.join("+"))
            });
            match a.get(2) {
                Some(f) if std::path::Path::new(f).exists() => {
                    let was = std::fs::read_to_string(f).unwrap();
                    let odd: Vec<_> = was.lines().zip(&now).filter(|(a, b)| a != b).collect();
                    for (a, b) in &odd {
                        println!("was {a}\nnow {b}");
                    }
                    if !odd.is_empty() || was.lines().count() != now.len() {
                        println!("{} of {} fights are not what they were", odd.len(), now.len());
                        std::process::exit(1);
                    }
                    println!("{} fights, all the same to the bit", now.len());
                }
                Some(f) => std::fs::write(f, now.join("\n") + "\n").unwrap(),
                None => println!("{}", now.join("\n")),
            }
        }
        "deaf" => deaf(&g),
        "record" => {
            // Has bots play a stage and writes the fight down: record <file> <stage> <hero[+hero]> [seed]
            let (Some(f), Some(st), Some(who)) = (a.get(2), a.get(3).filter(|s| g.stages.contains_key(*s)), a.get(4)) else {
                eprintln!("record <file> <stage> <hero[+hero]> [seed]");
                std::process::exit(1)
            };
            let kits: Rc<Vec<Kit>> = Rc::new(g.fighters.iter().map(|(k, f)| Kit::build(k, f, &g.anims).unwrap()).collect());
            let r = trace::record(&Rc::new(g), &kits, st, &who.split('+').collect::<Vec<_>>(), a.get(5).and_then(|s| s.parse().ok()).unwrap_or(1));
            let text = serde_json::to_string(&r).unwrap() + "\n";
            println!("{} ticks in {} bytes", r.ticks, text.len());
            std::fs::write(f, text).unwrap();
        }
        "replay" => {
            // Plays a fight that has been written down, and says whether it is still the same one: replay <file>
            let r = a.get(2).ok_or("which file?".to_string()).and_then(|f| std::fs::read_to_string(f).map_err(|e| format!("{f}: {e}")));
            let r: replay::Replay = r.and_then(|t| serde_json::from_str(&t).map_err(|e| e.to_string())).unwrap_or_else(|e| {
                eprintln!("{e}");
                std::process::exit(1)
            });
            let kits: Rc<Vec<Kit>> = Rc::new(g.fighters.iter().map(|(k, f)| Kit::build(k, f, &g.anims).unwrap()).collect());
            match r.play(&Rc::new(g), &kits, |_| {}) {
                Ok(w) => println!("{} ticks of {}, the same to the bit; ends {:?}, {}", r.ticks, r.stage, w.run.phase, w.heroes().map(|h| format!("{} with {:.0} health, {} lives and {} points", w.kits[h.kit].id, h.hp, h.lives, h.score)).collect::<Vec<_>>().join(", ")),
                Err(t) => {
                    println!("not the same fight any more by tick {t}, and still so {} ticks before", (t - 1) % replay::MARK + 1);
                    std::process::exit(1)
                }
            }
        }
        "bench" => {
            // What does a tick cost? One core, or the numbers are about the others.
            let g = Rc::new(g);
            let kits: Rc<Vec<Kit>> = Rc::new(g.fighters.iter().map(|(k, f)| Kit::build(k, f, &g.anims).unwrap()).collect());
            println!("{:12} {:>7} {:>6} {:>9} {:>9} {:>9} {:>8} {:>9} {:>7}", "", "ticks", "foes", "us a tick", "worst us", "us a bot", "allocs", "bytes", "quiet");
            let mut all = trace::Cost::default();
            let line = |s: &str, c: &trace::Cost| {
                let t = c.ticks.max(1) as f64;
                println!("{s:12} {:7} {:6.1} {:9.2} {:9.0} {:9.2} {:8.1} {:9.0} {:6.1}%", c.ticks, c.crowd as f64 / t, c.step / t * 1e6, c.worst * 1e6, c.bot / t * 1e6, c.asks as f64 / t, c.bytes as f64 / t, c.quiet as f64 / t * 100.0);
            };
            let heroes: Vec<String> = g.fighters.iter().filter(|(_, f)| f.hero).map(|(k, _)| k.clone()).collect();
            for (n, s) in g.stages.keys().enumerate() {
                let c = trace::cost(&g, &kits, s, &[&heroes[n % heroes.len()], &heroes[(n + 1) % heroes.len()]], 7);
                line(s, &c);
                all = trace::Cost { ticks: all.ticks + c.ticks, step: all.step + c.step, bot: all.bot + c.bot, worst: all.worst.max(c.worst), asks: all.asks + c.asks, bytes: all.bytes + c.bytes, quiet: all.quiet + c.quiet, crowd: all.crowd + c.crowd };
            }
            line("everything", &all);
            // And what does it cost to go back? A frame has 16667 us.
            let c = trace::back(&g, &kits, g.stages.keys().next().unwrap(), &[&heroes[0], &heroes[1]], 7);
            println!("a copy of a world takes {:.2} us and {:.1} allocations, a digest {:.0} us; back 8 frames, on again and a copy of each {:.0} us, {:.0} at worst", c.save * 1e6, c.asks, c.digest * 1e6, c.eight * 1e6, c.worst * 1e6);
            println!("an actor is {} bytes, a thing {}, a move {}, a world {}", size_of::<Actor>(), size_of::<sim::Thing>(), size_of::<data::Move>(), size_of::<World>());
        }
        "play" => {
            // Bots playtest every stage with every hero, headless, on every core.
            let runs: u32 = a.get(2).and_then(|s| s.parse().ok()).unwrap_or(5);
            let skill: f32 = a.get(3).and_then(|s| s.parse().ok()).unwrap_or(0.7);
            let only = a.get(4).cloned().unwrap_or_default();
            let heroes: Vec<String> = g.fighters.iter().filter(|(_, f)| f.hero).map(|(k, _)| k.clone()).collect();
            let jobs: Vec<(String, String)> = g.stages.keys().filter(|s| s.contains(&only)).flat_map(|s| heroes.iter().map(move |h| (s.clone(), h.clone()))).collect();
            for l in parallel(&jobs, |(st, h)| playtest(st, h, runs, skill)) {
                print!("{l}");
            }
        }
        "night" => {
            // How long bots last in the long night: night [nights] [skill]
            if g.night.places.is_empty() {
                quit("this game has no long night: there are no places in night.jsonc");
            }
            let runs: u32 = a.get(2).and_then(|s| s.parse().ok()).unwrap_or(8);
            let skill: f32 = a.get(3).and_then(|s| s.parse().ok()).unwrap_or(0.8);
            let heroes: Vec<String> = g.fighters.iter().filter(|(_, f)| f.hero).map(|(k, _)| k.clone()).collect();
            let jobs: Vec<(String, u32)> = heroes.iter().flat_map(|h| (0..runs).map(move |s| (h.clone(), s))).collect();
            let all = parallel(&jobs, |(h, seed)| a_night(h, *seed, skill));
            for h in &heroes {
                let mine: Vec<&(u32, u32, String)> = jobs.iter().zip(&all).filter(|(j, _)| j.0 == *h).map(|(_, r)| r).collect();
                let mut ends: Vec<u32> = mine.iter().map(|r| r.0).collect();
                ends.sort();
                let n = mine.len().max(1) as u32;
                println!("{h:6} lasts until {} in the middle, {} at worst, {} at best; {} of {n} saw the dawn; {} s a fight", g.night.clock(ends[ends.len() / 2]), g.night.clock(ends[0]), g.night.clock(*ends.last().unwrap()), ends.iter().filter(|e| **e >= g.night.fights()).count(), mine.iter().map(|r| r.1).sum::<u32>() / 60 / mine.iter().map(|r| r.0 + 1).sum::<u32>().max(1));
            }
            let mut by: std::collections::BTreeMap<&str, u32> = Default::default();
            all.iter().filter(|r| !r.2.is_empty()).for_each(|r| *by.entry(&r.2).or_default() += 1);
            let mut by: Vec<_> = by.into_iter().collect();
            by.sort_by_key(|b| std::cmp::Reverse(b.1));
            println!("it ends at: {}", by.iter().take(14).map(|(k, n)| format!("{k} x{n}")).collect::<Vec<_>>().join(", "));
        }
        "lull" => {
            // What goes on while nothing does: lull [runs] [skill] [stage]
            let runs: u32 = a.get(2).and_then(|s| s.parse().ok()).unwrap_or(4);
            let skill: f32 = a.get(3).and_then(|s| s.parse().ok()).unwrap_or(0.6);
            let only = a.get(4).cloned().unwrap_or_default();
            let heroes: Vec<String> = g.fighters.iter().filter(|(_, f)| f.hero).map(|(k, _)| k.clone()).collect();
            let jobs: Vec<(String, String)> = g.stages.iter().filter(|(s, d)| s.contains(&only) && !d.encounters.is_empty()).flat_map(|(s, _)| heroes.iter().map(move |h| (s.clone(), h.clone()))).collect();
            let mut all = Lull::default();
            for c in parallel(&jobs, |(st, h)| lull(st, h, runs, skill)) {
                for (k, n) in c {
                    *all.entry(k).or_default() += n;
                }
            }
            let down = all.remove("floored").unwrap_or(0).max(1) as f32;
            let mut take = |k: &str| all.remove(k).unwrap_or(0) as f32;
            let (about, post) = (take("about").max(1.0), take("post"));
            println!("{:.1}% of the time a foe has stood on one spot, doing nothing, for more than 45 ticks", post / about * 100.0);
            let (up, ticks, late) = (take("risen").max(1.0), take("risen: ticks"), take("risen: late"));
            println!("back on their feet, somebody has a go at them after {:.0} ticks; {:.0}% of the time after more than 40", ticks / up, late / up * 100.0);
            println!("round a hero on the floor stand {:.2} of them at arm's length", all.remove("over").unwrap_or(0) as f32 / down);
            let mut over: Vec<_> = all.iter().filter(|e| e.0.starts_with("over: ")).map(|e| (*e.1, e.0[6..].to_string())).collect();
            over.sort();
            println!("  {}", over.iter().rev().take(9).map(|(n, k)| format!("{k} {:.2}", *n as f32 / down)).collect::<Vec<_>>().join(", "));
            all.retain(|k, _| !k.starts_with("over: "));
            let (t, l) = (all.remove("ticks").unwrap_or(1).max(1) as f32, all.remove("long").unwrap_or(0).max(1) as f32);
            println!("of a fight {:.1}% lies in pauses of more than 45 ticks, {:.1}% in pauses of more than 90", l / t * 100.0, all.remove("very long").unwrap_or(0) as f32 / t * 100.0);
            for who in ["hero", "foe ", "foes"] {
                let mut v: Vec<_> = all.iter().filter(|(k, _)| k.starts_with(who)).collect();
                v.sort_by_key(|(_, n)| std::cmp::Reverse(**n));
                println!("{}", v.iter().take(14).map(|(k, n)| format!("{} {:.0}%", k, **n as f32 / l * 100.0)).collect::<Vec<_>>().join(", "));
            }
        }
        "tail" => {
            // Do fights die when one or two are left? tail [runs] [skill] [stage]
            let (runs, skill, only) = (a.get(2).and_then(|s| s.parse().ok()).unwrap_or(4), a.get(3).and_then(|s| s.parse().ok()).unwrap_or(0.6), a.get(4).cloned().unwrap_or_default());
            let heroes: Vec<String> = g.fighters.iter().filter(|(_, f)| f.hero).map(|(k, _)| k.clone()).collect();
            let stages: Vec<String> = g.stages.iter().filter(|(s, d)| s.contains(&only) && !d.encounters.is_empty()).map(|(s, _)| s.clone()).collect();
            let jobs: Vec<(String, String)> = stages.iter().flat_map(|s| heroes.iter().map(move |h| (s.clone(), h.clone()))).collect();
            let all = parallel(&jobs, |(st, h)| fights::tail(st, h, runs, skill));
            println!("{:12} s a fight   with one or two left: s   nothing going on: s (share)   of it more to come   in pauses over 1 s   the last one strikes after: middle, nine in ten", "");
            for st in stages.iter().map(|s| s.as_str()).chain(["everything"]) {
                let mut c = fights::Tail::default();
                for (_, t) in jobs.iter().zip(&all).filter(|(j, _)| j.0 == st || st == "everything") {
                    (c.fights, c.ticks, c.few, c.dead, c.gap, c.long) = (c.fights + t.fights, c.ticks + t.ticks, c.few + t.few, c.dead + t.dead, c.gap + t.gap, c.long + t.long);
                    c.waits.extend(&t.waits);
                    (c.lump, c.hug, c.high) = (c.lump + t.lump, c.hug + t.hug, c.high + t.high);
                    (0..4).for_each(|i| c.blows[i] += t.blows[i]);
                    t.lumps.iter().for_each(|(k, n)| *c.lumps.entry(k.clone()).or_default() += n);
                    t.why.iter().for_each(|(k, n)| *c.why.entry(k.clone()).or_default() += n);
                }
                let s = |n: u32| n as f32 / 60.0 / c.fights.max(1) as f32;
                println!("{st:12} {:9.1} {:26.2} {:23.2} ({:3.0}%) {:20.2} {:20.2} {:33} {:5}", s(c.ticks), s(c.few), s(c.dead), c.dead as f32 / c.few.max(1) as f32 * 100.0, s(c.gap), s(c.long), fights::at(&mut c.waits.clone(), 0.5), fights::at(&mut c.waits, 0.9));
                if st == "everything" {
                    let p = |n: u32| n as f32 / c.ticks.max(1) as f32 * 100.0;
                    println!("two of them on one spot {:.1}% of the time, one of them and the hero {:.1}%, somebody above the bars {:.1}%; blows at once 0 1 2 3+: {:.0} {:.0} {:.0} {:.0}%", p(c.lump), p(c.hug), p(c.high), p(c.blows[0]), p(c.blows[1]), p(c.blows[2]), p(c.blows[3]));
                    let mut v: Vec<_> = c.lumps.iter().map(|(k, n)| (*n, k)).collect();
                    v.sort_by(|a, b| b.cmp(a));
                    println!("on one spot: {}", v.iter().take(12).map(|(n, k)| format!("{k} {:.2}%", p(*n))).collect::<Vec<_>>().join(", "));
                    let mut v: Vec<_> = c.why.iter().map(|(k, n)| (*n, k)).collect();
                    v.sort_by(|a, b| b.cmp(a));
                    println!("the hero, and they: {}", v.iter().take(10).map(|(n, k)| format!("{k} {:.0}%", *n as f32 / c.dead.max(1) as f32 * 100.0)).collect::<Vec<_>>().join(", "));
                }
            }
        }
        "bosses" => {
            // How long does each of them last, and does he get a word in? bosses [runs] [skill] [stage]
            let (runs, skill, only) = (a.get(2).and_then(|s| s.parse().ok()).unwrap_or(6), a.get(3).and_then(|s| s.parse().ok()).unwrap_or(0.6), a.get(4).cloned().unwrap_or_default());
            let heroes: Vec<String> = g.fighters.iter().filter(|(_, f)| f.hero).map(|(k, _)| k.clone()).collect();
            let jobs: Vec<(String, String)> = g.stages.iter().filter(|(s, d)| s.contains(&only) && d.encounters.iter().any(|e| e.boss)).flat_map(|(s, _)| heroes.iter().map(move |h| (s.clone(), h.clone()))).collect();
            println!("{:19} won   lasts: s, shortest, longest   first blow after   most lost in one go   blows a minute   in the air   helpless   hero: lives, damage", "");
            for ((_, h), mut r) in jobs.iter().zip(parallel(&jobs, |(st, h)| fights::reign(st, h, runs, skill))) {
                let (n, t) = (r.runs.max(1) as f32, r.ticks.iter().sum::<u32>().max(1) as f32);
                println!("{:11} {h:7} {:2}/{:<2} {:8.0} {:6} {:6} {:19} {:18.0}% {:16.0} {:14.0}% {:9.0}% {:12.1} {:6.0}", r.who, r.won, r.runs, t / n / 60.0, fights::at(&mut r.ticks.clone(), 0.0) / 60, fights::at(&mut r.ticks, 1.0) / 60, fights::at(&mut r.first, 0.9), r.worst * 100.0, r.blows as f32 / t * 3600.0, r.air as f32 / t * 100.0, r.out as f32 / t * 100.0, r.lives as f32 / n, r.taken / n);
            }
        }
        "crowd" => {
            // Can you see your fighter? crowd [runs] [skill] [stage] [lead]
            let runs: u32 = a.get(2).and_then(|s| s.parse().ok()).unwrap_or(4);
            let skill: f32 = a.get(3).and_then(|s| s.parse().ok()).unwrap_or(0.6);
            let only = a.get(4).cloned().unwrap_or_default();
            let lead: f32 = a.get(5).and_then(|s| s.parse().ok()).unwrap_or(0.0);
            let heroes: Vec<String> = g.fighters.iter().filter(|(_, f)| f.hero).map(|(k, _)| k.clone()).collect();
            let jobs: Vec<(String, String)> = g.stages.iter().filter(|(s, d)| s.contains(&only) && !d.encounters.is_empty()).flat_map(|(s, _)| heroes.iter().map(move |h| (s.clone(), h.clone()))).collect();
            let all = parallel(&jobs, |(st, h)| crowd(st, h, runs, skill, lead));
            println!("{:18} hero half hidden  hidden on average  three or more: hidden, two in one, for long  at once  hits a minute: no warning, in a row, off screen  three or more and no blow, for over a second  boss idle  inside somebody", "");
            for ((st, h), c) in jobs.iter().zip(&all).map(|(j, c)| ((j.0.as_str(), j.1.as_str()), *c)).chain([(("everything", ""), all.iter().fold(Crowd::default(), |a, b| Crowd { ticks: a.ticks + b.ticks, lost: a.lost + b.lost, hidden: a.hidden + b.hidden, thick: a.thick + b.thick, merged: a.merged + b.merged, pairs: a.pairs + b.pairs, stuck: a.stuck + b.stuck, swings: a.swings + b.swings, hits: a.hits + b.hits, blind: a.blind + b.blind, double: a.double + b.double, away: a.away + b.away, calm: a.calm + b.calm, dull: a.dull + b.dull, lord: a.lord + b.lord, idle: a.idle + b.idle, hug: a.hug + b.hug }))]) {
                let (t, k) = (c.ticks.max(1) as f32, c.thick.max(1) as f32);
                let m = t / 3600.0;
                println!("{st:11} {h:6} {:15.1}% {:17.1}% {:20.1}% {:9.1}% {:7.1}% {:8.2} {:14.1}: {:9.1} {:9.1} {:9.1} {:9.1}% {:6.1}% {:6.1}% {:6.1}%", c.lost as f32 / t * 100.0, c.hidden / t * 100.0, c.merged / k * 100.0, c.pairs as f32 / k * 100.0, c.stuck as f32 / k * 100.0, c.swings as f32 / t, c.hits as f32 / m, c.blind as f32 / m, c.double as f32 / m, c.away as f32 / m, c.calm as f32 / k * 100.0, c.dull as f32 / k * 100.0, c.idle as f32 / c.lord.max(1) as f32 * 100.0, c.hug as f32 / t * 100.0);
            }
        }
        "brawl" => {
            // Can a big fight be read? brawl [runs] [skill] [stage]
            let runs: u32 = a.get(2).and_then(|s| s.parse().ok()).unwrap_or(4);
            let skill: f32 = a.get(3).and_then(|s| s.parse().ok()).unwrap_or(0.6);
            let only = a.get(4).cloned().unwrap_or_default();
            let heroes: Vec<String> = g.fighters.iter().filter(|(_, f)| f.hero).map(|(k, _)| k.clone()).collect();
            let jobs: Vec<(String, String)> = g.stages.iter().filter(|(s, d)| s.contains(&only) && !d.encounters.is_empty()).flat_map(|(s, _)| heroes.iter().map(move |h| (s.clone(), h.clone()))).collect();
            let all = parallel(&jobs, |(st, h)| brawl(st, h, runs, skill));
            let add = |a: Brawl, b: &Brawl| Brawl {
                ticks: a.ticks + b.ticks,
                fight: a.fight + b.fight,
                lying: std::array::from_fn(|i| a.lying[i] + b.lying[i]),
                floors: std::array::from_fn(|i| a.floors[i] + b.floors[i]),
                swept: std::array::from_fn(|i| a.swept[i] + b.swept[i]),
                size: std::array::from_fn(|i| a.size[i] + b.size[i]),
                heap: std::array::from_fn(|i| a.heap[i] + b.heap[i]),
                long: a.long + b.long,
                who: std::array::from_fn(|i| a.who[i] + b.who[i]),
                seen: std::array::from_fn(|i| a.seen[i] + b.seen[i]),
                under: a.under + b.under,
                floor: a.floor + b.floor,
                made: std::array::from_fn(|i| a.made[i] + b.made[i]),
                big: std::array::from_fn(|i| a.big[i] + b.big[i]),
            };
            let mut by: std::collections::BTreeMap<String, Brawl> = Default::default();
            for ((st, h), c) in jobs.iter().zip(&all) {
                for k in [st.clone(), format!("~{h}"), "~~ everything".into()] {
                    let e = by.entry(k).or_default();
                    *e = add(*e, c);
                }
            }
            println!("{:15} five foes and more: heap of 3, of 4+   always: of 3   of 4+  for long   hidden: hero striker struck   trodden on   heaps are standing/struck/flying/floored   foes about 3 4 5 6 7+   sent flying at once, an hour: 3, 4, 5+   back, middle, front of the floor   lying across another", "");
            for (k, c) in &by {
                let t = c.ticks.max(1) as f32;
                let p = |n: u32, d: u32| n as f32 / d.max(1) as f32 * 100.0;
                let hour = |n: u32| n as f32 * 216000.0 / c.fight.max(1) as f32;
                let m: u32 = c.made.iter().sum();
                println!("{:15} {:32.1}% {:6.1}% {:13.1}% {:5.1}% {:8.1}% {:13.1}% {:6.1}% {:6.1}% {:11.1}%   {:21.0} {:3.0} {:3.0} {:3.0} {:24.0} {:2.0} {:2.0} {:2.0} {:2.0} {:32.0} {:3.0} {:3.0} {:16.0} {:3.0} {:3.0} {:12.1}%", k.trim_start_matches('~'), p(c.big[1], c.big[0]), p(c.big[2], c.big[0]), c.heap[0] as f32 / t * 100.0, c.heap[1] as f32 / t * 100.0, c.long as f32 / t * 100.0, c.who[0] / c.seen[0].max(1) as f32 * 100.0, c.who[1] / c.seen[1].max(1) as f32 * 100.0, c.who[2] / c.seen[2].max(1) as f32 * 100.0, p(c.under, c.floor), p(c.made[0], m), p(c.made[1], m), p(c.made[2], m), p(c.made[3], m), p(c.size[0], c.ticks), p(c.size[1], c.ticks), p(c.size[2], c.ticks), p(c.size[3], c.ticks), p(c.size[4], c.ticks), hour(c.swept[0]), hour(c.swept[1]), hour(c.swept[2]), p(c.floors[0], c.floors.iter().sum()), p(c.floors[1], c.floors.iter().sum()), p(c.floors[2], c.floors.iter().sum()), p(c.lying[1], c.lying[0]));
            }
        }
        "reach" => {
            // What lands on whom from how far: reach [foe]
            let foe = a.get(2).cloned().or_else(|| trouble(&g)).unwrap_or_else(|| quit("there is nobody to hit"));
            let ids: Vec<String> = g.fighters.iter().filter(|f| f.1.hero).map(|f| f.0.clone()).collect();
            println!("{:37}  36, 52, 68, 84, 100 and 120 units away", "");
            for l in parallel(&ids, |h| reach(h, &foe)).into_iter().flatten() {
                println!("{l}");
            }
        }
        "feet" => {
            // Which clips slide their planted feet: feet [how many to list]
            let n: usize = a.get(2).and_then(|s| s.parse().ok()).unwrap_or(30);
            let ids: Vec<String> = g.fighters.keys().cloned().collect();
            let mut all: Vec<_> = parallel(&ids, |k| feet(k, &load())).into_iter().flatten().collect();
            all.sort_by(|a, b| b.1.total_cmp(&a.1));
            let mean = all.iter().map(|c| c.1).sum::<f32>() / all.len().max(1) as f32;
            println!("{} clips, on average {mean:.1} cm of sliding each", all.len());
            for (name, sum, worst, when) in all.iter().take(n) {
                println!("{name:26} {sum:6.1} cm in all   worst tick {worst:5.1} cm at {when}");
            }
        }
        x => eprintln!("unknown command {x}. Try: new, check, deaf, schema, play, night, crowd, brawl, lull, tail, bosses, feet, reach, apply, dist, songs, sounds, trace, bench"),
    }
}
