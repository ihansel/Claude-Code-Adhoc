//! Whole-game checks: the shipped data, played headlessly.

use haymaker_core::bot::Bot;
use haymaker_core::data::{Hit, Spawn};
use haymaker_core::kit::Kit;
use haymaker_core::sim::St;
use haymaker_core::stage::{Entry, Phase};
use haymaker_core::*;
use std::rc::Rc;

fn files() -> Files {
    Files::default()
}
type Cast = (Rc<GameData>, Rc<Vec<Kit>>);
fn game() -> Cast {
    let g = Rc::new(GameData::load(&files()).unwrap());
    let kits = Rc::new(g.fighters.iter().map(|(k, f)| Kit::build(k, f, &g.anims).unwrap()).collect());
    (g, kits)
}
fn world((g, k): &Cast, stage: &str, who: &[&str], seed: u64) -> World {
    let e: Vec<Entry> = who.iter().map(|h| Entry { fighter: h.to_string(), lives: 3, ..Entry::default() }).collect();
    World::new(g.clone(), k.clone(), stage, &e, seed as _)
}
fn heroes(g: &GameData) -> Vec<String> {
    g.fighters.iter().filter(|(_, f)| f.hero).map(|(k, _)| k.clone()).collect()
}

/// A blow, a special or a leap at somebody a step away does not find nothing
/// but air.
#[test]
fn what_is_meant_lands() {
    let c = game();
    let mut bad = vec![];
    for h in heroes(&c.0) {
        for (name, seq) in [("a hit", vec![(btn::HIT, 40)]), ("a special", vec![(btn::SPECIAL, 90)]), ("a leap", vec![(btn::JUMP, 5), (btn::HIT, 90)]), ("a late leap", vec![(btn::JUMP, 15), (btn::HIT, 90)])] {
            for from in [40.0, 56.0, 72.0, 84.0] {
                let mut w = world(&c, "fishmarket", &[&h], 5);
                (w.calm, w.still) = (true, true);
                for _ in 0..180 {
                    w.step(&[Input::default()]);
                }
                let (x, z, face) = w.heroes().next().map(|a| (a.x, a.z, a.face)).unwrap();
                let id = w.spawn(&Spawn { who: "grit".into(), ..Default::default() });
                let i = w.find(id).unwrap();
                let f = &mut w.actors[i];
                (f.x, f.z, f.y, f.face, f.st, f.hp) = (x + face * from, z, 0.0, -face, St::Idle, 900.0);
                for (keys, wait) in &seq {
                    for t in 0..*wait {
                        w.step(&[Input { held: if t < 3 { *keys } else { 0 }, pressed: if t == 0 { *keys } else { 0 } }]);
                    }
                }
                if w.find(id).is_some_and(|i| w.actors[i].hp > 899.0) {
                    bad.push(format!("{h}: {name} from {from}"));
                }
            }
        }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

/// Two on one hose: it takes the legs from whoever stands there and passes
/// under whoever does not, and what sends one of them flying sends the other.
#[test]
fn two_on_a_line() {
    use haymaker_core::tether::Haul;
    let c = game();
    let begin = |seed| {
        let mut w = world(&c, "undercroft", &["rook"], seed);
        w.jump(1460.0);
        for _ in 0..2400 {
            if w.run.tether.as_ref().is_some_and(|t| t.ends[1] != 0) && w.actors.iter().all(|a| a.st != St::Enter) {
                break;
            }
            w.paused = false;
            w.step(&[Input::default()]);
        }
        w
    };
    for jump in [false, true] {
        let mut w = begin(3);
        let (mut runs, mut caught, mut over, mut was) = (0, 0, 0, Haul::Loose);
        for _ in 0..4000 {
            let i = w.actors.iter().position(|a| a.team == 0).unwrap();
            // Out of everybody's way, and in the best of health.
            let there = w.run.tether.as_ref().map_or(Haul::Loose, |t| t.haul);
            w.actors[i].hp = 100.0;
            // And so are they: the pipes of that street are nobody's friend.
            w.actors.iter_mut().filter(|a| a.boss).for_each(|a| a.hp = a.max_hp);
            if there != Haul::Run {
                w.actors[i].inv = 5;
            }
            runs += (there == Haul::Run && was != Haul::Run) as u32;
            was = there;
            let (x, z) = (w.actors[i].x, w.actors[i].z);
            let near = w.sweep(z).is_some_and(|l| (l - x).abs() < 84.0);
            let k = if jump && near { btn::JUMP } else { 0 };
            w.step(&[Input { held: k, pressed: k }]);
            for e in w.events.drain(..) {
                if let Ev::Text { text, .. } = e {
                    caught += (text == "CLOTHESLINED!") as u32;
                    over += (text == "CLEARED IT!") as u32;
                }
            }
            if runs > 2 {
                break;
            }
        }
        assert!(runs > 2, "they never run");
        assert!(if jump { over > 0 && caught == 0 } else { caught > 0 && over == 0 }, "jump {jump}: {caught} caught, {over} over");
    }
    // No string of blows takes the two of them past a floor: the line comes first.
    let mut w = begin(5);
    let [a, b] = w.run.tether.as_ref().unwrap().ends;
    let i = w.find(a).unwrap();
    let all: f32 = w.actors.iter().filter(|o| o.boss).map(|o| o.max_hp).sum();
    let floor = w.run.tether.as_ref().unwrap().def.floors[0];
    for _ in 0..3 {
        let mut v = std::mem::take(&mut w.actors[i]);
        let at = (v.x, 60.0, v.z);
        w.wound(&mut v, &Hit::default(), all, 1.0, 0, 0, at);
        w.actors[i] = v;
    }
    let left: f32 = w.actors.iter().filter(|o| o.boss).map(|o| o.hp).sum();
    assert!((left - all * floor).abs() < 0.01 && w.run.tether.as_ref().unwrap().owed, "{left} of {all} left, and the floor is at {floor}");
    assert!(w.find(b).is_some_and(|k| w.actors[k].alive()));
    // One goes up, both go up; and it takes two last blows to end it.
    let mut w = begin(4);
    // Once they have had their first run: until then nothing moves them.
    w.run.tether.as_mut().unwrap().owed = false;
    let [a, b] = w.run.tether.as_ref().unwrap().ends;
    let (i, k) = (w.find(a).unwrap(), w.find(b).unwrap());
    (w.actors[k].x, w.actors[k].z) = (w.actors[i].x - 100.0, w.actors[i].z);
    let mut v = std::mem::take(&mut w.actors[i]);
    v.st = St::Stun;
    let by = w.actors.iter().find(|o| o.team == 0).unwrap().id;
    let h = Hit { react: haymaker_core::data::React::Launch, lift: 6.0, push: 8.0, ..Hit::default() };
    let at = (v.x, 60.0, v.z);
    w.wound(&mut v, &h, 5.0, 1.0, by, 0, at);
    w.actors[i] = v;
    let mut went = false;
    for _ in 0..60 {
        w.step(&[Input::default()]);
        went |= w.find(b).is_some_and(|k| w.actors[k].st == St::Fly);
    }
    assert!(went, "the other end stayed where it was");
    // With every floor behind them.
    w.run.tether.as_mut().unwrap().phase = 9;
    let mut ends = 0;
    for id in [a, b] {
        w.events.clear();
        let i = w.find(id).unwrap();
        let mut v = std::mem::take(&mut w.actors[i]);
        w.wound(&mut v, &h, 9999.0, 1.0, by, 0, at);
        w.actors[i] = v;
        ends = ends * 10 + w.events.iter().filter(|e| matches!(e, Ev::Last { boss: true, .. })).count();
        for _ in 0..30 {
            w.step(&[Input::default()]);
        }
    }
    assert_eq!(ends, 1, "the last blow is the second one");
}

/// Every move somebody can do starts, ends, and lands on a dummy if it hits.
#[test]
fn every_move_works() {
    let c = game();
    let mut bad = vec![];
    for (id, f) in &c.0.fighters {
        for (name, m) in &f.moves {
            let mut w = world(&c, "fishmarket", &[id], 1);
            for _ in 0..40 {
                w.step(&[Input::default()]);
            }
            if !w.rehearse(name, "grit") {
                bad.push(format!("{id} cannot start {name}"));
                continue;
            }
            let (mut busy, mut hurt) = (0, false);
            while busy < 420 {
                w.step(&[Input::default()]);
                w.paused = false;
                hurt |= w.actors.iter().any(|a| a.team == 1 && a.hp < a.max_hp);
                busy += 1;
                if w.actors.iter().find(|a| a.player == Some(0)).unwrap().free() && busy > 4 {
                    break;
                }
            }
            if busy >= 420 {
                bad.push(format!("{id} never comes out of {name}"));
            }
            if m.hits.iter().any(|h| h.dmg > 0.0) && !hurt {
                bad.push(format!("{id}'s {name} goes right through the dummy"));
            }
        }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

/// A line with a hook on it comes home whatever is on it and whatever happens
/// to whoever threw it; and what was on it is where it should be, and free.
#[test]
fn a_line_always_comes_home() {
    let c = game();
    let long = |w: &World| w.things.iter().filter(|t| t.team == 0 && !t.gone && w.data.items[&t.item].reels).count();
    let (right, line, sup) = (btn::RIGHT, btn::SPECIAL, btn::SUPER);
    let press = |b: u16| Input { held: b, pressed: b };
    let throwers: Vec<String> = c.0.fighters.iter().filter(|(_, f)| f.hero && f.moves.get(&f.binds.special_dir).and_then(|m| m.shot.as_ref()).is_some_and(|s| c.0.items[&s.item].reels)).map(|(k, _)| k.clone()).collect();
    assert!(!throwers.is_empty(), "nobody throws one");
    for id in &throwers {
        // Who is out there, how far off, and what goes wrong on the way.
        for (who, far) in [("grit", 90.0), ("grit", 200.0), ("siren", 240.0), ("gaff", 150.0), ("hatch", 160.0), ("mudlark", 120.0), ("ballast", 180.0), ("bulkhead", 220.0), ("vane", 200.0), ("", 0.0), ("crate", 180.0), ("pipe", 160.0), ("apple", 140.0)] {
            for trouble in ["", "hit", "super", "jump", "dodge", "dead"] {
                let what = format!("{id}, {who} at {far}, {trouble}");
                let mut w = world(&c, "fishmarket", &[id], 3);
                for _ in 0..70 {
                    w.step(&[Input::default()]);
                }
                (w.calm, w.still) = (true, true);
                w.actors.retain(|a| a.team == 0);
                w.props.clear();
                let (x, z) = (w.actors[0].x, w.actors[0].z);
                w.actors[0].face = 1.0;
                w.actors[0].meter = 100.0;
                if c.0.fighters.contains_key(who) {
                    let f = w.spawn(&Spawn { who: who.into(), from: "wait".into(), z, ..Spawn::default() });
                    let k = w.find(f).unwrap();
                    (w.actors[k].x, w.actors[k].z, w.actors[k].face, w.actors[k].st) = (x + far, z, -1.0, St::Idle);
                } else if who == "crate" {
                    let hp = c.0.items[who].hp;
                    let t = haymaker_core::sim::Thing { id: 9001, item: who.into(), x: x + far, z, hp, team: 9, ..Default::default() };
                    w.props.push(t);
                } else if !who.is_empty() {
                    w.drop_item(who, 0, x + far, z);
                }
                // The thing out there, on the floor or in somebody's hands.
                let count = |w: &World| w.things.iter().chain(&w.props).filter(|t| t.item == who).count() + w.actors.iter().filter(|a| a.item.as_ref().is_some_and(|i| i.item == who)).count();
                let things = count(&w);
                w.step(&[press(line | right)]);
                let mut out = false;
                for t in 0..260 {
                    out |= long(&w) > 0;
                    assert!(long(&w) < 2, "two of them: {what}");
                    let i = match trouble {
                        "super" if t == 16 => press(sup),
                        "jump" if t == 16 => press(btn::JUMP),
                        "dodge" if t == 16 => press(btn::DODGE | btn::LEFT),
                        _ => Input::default(),
                    };
                    if t == 14 && (trouble == "hit" || trouble == "dead") {
                        let mut a = std::mem::take(&mut w.actors[0]);
                        let dmg = if trouble == "dead" { 999.0 } else { 3.0 };
                        w.wound(&mut a, &Hit { stun: 20, ..Hit::default() }, dmg, -1.0, 0, 1, (x, 60.0, z));
                        w.actors[0] = a;
                    }
                    w.step(&[i]);
                    w.paused = false;
                    if t == 120 && trouble.is_empty() && (who == "grit" || who == "crate" || who == "pipe") {
                        let at = w.actors.iter().find(|a| a.team == 1).map(|a| a.x).or(w.props.first().map(|p| p.x)).or(w.things.first().map(|p| p.x)).unwrap();
                        assert!((at - w.actors[0].x).abs() < 80.0, "left out there: {what}, {at} {}", w.actors[0].x);
                    }
                }
                assert!(out, "never thrown: {what}");
                assert_eq!(long(&w), 0, "still out: {what}");
                if trouble != "dead" {
                    assert!(w.actors[0].free() || !w.actors[0].alive(), "stuck, {:?}: {what}", w.actors[0].st);
                }
                assert!(!w.actors.iter().any(|a| a.team == 1 && a.alive() && matches!(a.st, St::Stun | St::Thrown | St::Held)), "still caught: {what}");
                // (Food hauled to her feet may have been eaten; a crate may break.)
                if !c.0.fighters.contains_key(who) && who != "apple" && trouble != "super" {
                    assert_eq!(count(&w), things, "lost or doubled: {what}");
                }
            }
        }
    }
}

/// Hands already full: what lies on the floor goes up and off, one of it,
/// and ends on the floor or in pieces.
#[test]
fn a_flick_is_one_thing_thrown_once() {
    let c = game();
    let mut any = false;
    for (id, _) in c.0.fighters.iter().filter(|(_, f)| f.hero && !f.binds.flick.is_empty()) {
        for (it, _) in c.0.items.iter().filter(|(_, d)| d.kind == "weapon" && !d.reels) {
            for foe in [false, true] {
                let mut w = world(&c, "fishmarket", &[id], 4);
                for _ in 0..70 {
                    w.step(&[Input::default()]);
                }
                (w.calm, w.still) = (true, true);
                w.actors.retain(|a| a.team == 0);
                w.things.clear();
                w.props.clear();
                let (x, z) = (w.actors[0].x, w.actors[0].z);
                w.actors[0].face = 1.0;
                if foe {
                    let f = w.spawn(&Spawn { who: "grit".into(), from: "wait".into(), z, ..Spawn::default() });
                    let k = w.find(f).unwrap();
                    (w.actors[k].x, w.actors[k].z, w.actors[k].face, w.actors[k].st) = (x + 170.0, z, -1.0, St::Idle);
                }
                w.drop_item(it, 0, x + 14.0, z);
                for _ in 0..40 {
                    w.step(&[Input::default()]);
                }
                w.step(&[Input { held: btn::HIT, pressed: btn::HIT }]);
                let mut flew = false;
                for _ in 0..240 {
                    w.step(&[Input::default()]);
                    w.paused = false;
                    let n = w.things.iter().filter(|t| t.item == *it).count();
                    assert!(n < 2, "{id}: two of {it}");
                    flew |= w.things.iter().any(|t| t.item == *it && t.team == 0);
                    assert!(w.actors[0].item.is_none(), "{id} holds {it} in a third hand");
                }
                any = true;
                assert!(flew, "{id} left {it} lying there");
                assert!(w.things.iter().all(|t| t.item != *it || t.team == 9), "{id}: {it} never comes down");
                assert!(w.actors[0].free(), "{id} is stuck with {it}");
                assert!(!foe || w.actors.iter().any(|a| a.team == 1 && a.hp < a.max_hp), "{id} misses with {it}");
            }
        }
    }
    assert!(any, "nobody does it");
}

/// The same seed and the same buttons give the same fight, to the last bit.
#[test]
fn fights_replay_exactly() {
    let c = game();
    let run = |seed: u64, two: [&str; 2]| {
        let mut w = world(&c, "fishmarket", &two, seed);
        let mut b = [Bot::new(0.8), Bot::new(0.6)];
        let mut marks = vec![];
        for t in 0..6000 {
            let i = [b[0].play(&w, 0), b[1].play(&w, 1)];
            w.step(&i);
            w.paused = false;
            w.events.clear();
            if t % 500 == 0 {
                marks.push(w.hash());
            }
        }
        marks
    };
    for two in [["rook", "juno"], ["marlowe", "bosun"]] {
        assert_eq!(run(5, two), run(5, two));
        assert_ne!(run(5, two), run(6, two));
    }
}

/// Bots always get out of a stage one way or the other: nobody hides
/// off screen, no wave fails to arrive.
#[test]
fn no_stage_gets_stuck() {
    let ids: Vec<String> = { heroes(&game().0) };
    std::thread::scope(|s| {
        for h in &ids {
            s.spawn(move || {
                let c = game();
                for st in c.0.stages.keys() {
                    let mut wins = 0;
                    for seed in 0..6 {
                        let mut w = world(&c, st, &[h], 900 + seed * 31);
                        let mut b = Bot::new(0.8);
                        while w.run.phase != Phase::Done && !w.run.over {
                            let i = b.play(&w, 0);
                            w.step(&[i]);
                            w.paused = false;
                            w.events.clear();
                            let left = || w.actors.iter().filter(|a| a.id != 0).map(|a| format!("{} {:?} at {:.0} {:.0} {:.0}, wants {:.0} {:.0}", w.kits[a.kit].id, a.st, a.x - w.cam, a.y, a.z, a.mind.gx - w.cam, a.vx)).collect::<Vec<_>>();
                            assert!(w.tick < 60 * 60 * 8, "{h} is stuck in {st}, seed {seed}, fight {} wave {}, cam {} of {}, with {:#?}", w.run.enc, w.run.wave, w.cam, w.run.left, left());
                            assert!(w.actors.iter().all(|a| (a.x + a.y + a.z + a.hp).is_finite()), "a number broke in {st}");
                        }
                        wins += (w.run.phase == Phase::Done) as u32;
                    }
                    assert!(wins >= 2, "{st} is close to impossible for {h}: {wins} of 6");
                }
            });
        }
    });
}

/// A bonus round ends both ways, pays when it should, and nobody walks
/// through the car.
#[test]
fn the_car_gives_or_the_clock_does() {
    let c = game();
    let all = heroes(&c.0);
    for (idle, who) in all.iter().flat_map(|h| [(false, h), (true, h)]) {
        let mut w = world(&c, "parking", &[who], 7);
        let mut b = Bot::new(0.8);
        let (car, half) = (w.props.iter().find(|p| p.item == "saloon").unwrap().clone(), c.0.items["saloon"].half);
        let mut shapes = vec![];
        while w.run.phase != Phase::Done {
            let i = if idle { Input { held: btn::RIGHT, ..Input::default() } } else { b.play(&w, 0) };
            w.step(&[i]);
            w.paused = false;
            w.events.clear();
            assert!(w.tick < 60 * 90, "the round never ends");
            let a = &w.actors[0];
            assert!((a.x - car.x).abs() > half[0] || (a.z - car.z).abs() >= half[1] - 0.01 || a.y > 74.0, "walked into the car at {} {}", a.x, a.z);
            let s = c.0.items["saloon"].shape(w.props.iter().find(|p| p.id == car.id).expect("the wreck stays").hp).to_string();
            if shapes.last() != Some(&s) {
                shapes.push(s);
            }
        }
        assert_eq!(w.run.won, !idle, "{who}");
        assert_eq!(shapes.len(), if idle { 1 } else { 5 }, "{shapes:?}");
        assert_eq!(w.actors[0].score >= 10000, !idle);
    }
}

/// Where the floor ends, the gang goes over it and stays gone; heroes and
/// bosses hold on. The lamp upstairs sleeps until it is lit, and then it
/// blinds the gang only.
#[test]
fn the_edge_and_the_lamp_are_for_the_gang() {
    let c = game();
    let (mut gone, mut blind) = (0, 0);
    for seed in 0..4 {
        let mut w = world(&c, "tower", &["bosun"], 40 + seed);
        let mut b = Bot::new(0.8);
        let mut over = std::collections::HashMap::new();
        while w.run.phase != Phase::Done && !w.run.over {
            let i = b.play(&w, 0);
            w.step(&[i]);
            w.paused = false;
            let lit = w.run.raised.iter().any(|f| f == "lens");
            for e in std::mem::take(&mut w.events) {
                if matches!(&e, sim::Ev::Text { text, .. } if text == "BLINDED!") {
                    assert!(lit, "the lamp shone before anybody lit it");
                    blind += 1;
                }
            }
            for a in &w.actors {
                assert!(!(a.lost && (a.team == 0 || a.boss)), "{} fell off", a.id);
                assert!(a.team != 0 || !w.run.beyond(a.x) || a.st == St::Enter, "a hero stands on nothing at {}", a.x);
                if a.lost {
                    let since = *over.entry(a.id).or_insert(w.tick);
                    assert!(a.gone || w.tick - since < 60 * 6, "somebody is still falling");
                }
            }
        }
        gone += over.len();
    }
    assert!(gone >= 3, "only {gone} went over in four rides");
    assert!(blind >= 1, "the lamp never caught anybody");
}

/// Any night can be played to its end by somebody good enough, whatever
/// tricks they have learned, and two people given the same one get the same.
#[test]
fn a_night_is_always_fair() {
    let c = game();
    let g = &c.0;
    let mut met = std::collections::HashSet::new();
    for (seed, who) in [(3u32, "rook"), (8, "juno"), (21, "bosun")] {
        let mut e = haymaker_core::stage::Entry { fighter: who.into(), lives: 3, ..Default::default() };
        g.perks.values().for_each(|p| e.mods.add(p));
        let mut last = String::new();
        for n in 0..g.night.fights() {
            let (st, def) = g.night.fight(g, seed, n, 1);
            assert_eq!((st.clone(), &def), { let (a, b) = g.night.fight(g, seed, n, 1); (a, &b.clone()) });
            let x = def.encounters[0].x;
            assert!(!def.encounters[0].waves.iter().flatten().next().is_none(), "nobody comes at {}", def.name);
            assert!(def.encounters[0].waves.iter().all(|w| w.len() <= 6), "a mob at {}", def.name);
            last = def.name.clone();
            let mut w = World::with(c.0.clone(), c.1.clone(), def, &[e.clone()], seed + n);
            w.open(x);
            w.tough = true;
            let mut b = Bot::new(0.8);
            let mut dead = std::collections::HashMap::new();
            while w.run.phase != Phase::Done {
                let i = b.play(&w, 0);
                w.step(&[i]);
                w.paused = false;
                w.events.clear();
                assert!(w.tick < 60 * 200, "the fight at {last} on {st} never ends: {:?}", w.foes().map(|f| (&w.kits[f.kit].id, f.st, f.hp, f.x, f.z)).collect::<Vec<_>>());
                for f in w.foes() {
                    met.insert(w.kits[f.kit].id.clone());
                    let t = dead.entry(f.id).or_insert(0);
                    *t = if f.hp <= 0.0 { *t + 1 } else { 0 };
                    // The longest farewell there is takes 316, and people kick those who are down.
                    assert!(*t < 520, "{} is dead on their feet at {last}: {:?}", w.kits[f.kit].id, f.st);
                }
            }
        }
        assert_eq!(last, "6:00");
    }
    assert!(met.len() >= 11, "the same few people all night: {met:?}");
}

/// Every road through the story arrives at the credits.
#[test]
fn the_story_ends() {
    let (g, _) = game();
    let find = |id: &str| g.story.nodes.iter().find(|n| n.id == id).unwrap_or_else(|| panic!("no story node {id}"));
    let mut roads = vec![vec![g.story.start.clone()]];
    let (mut ends, mut seen) = (0, std::collections::HashSet::new());
    while let Some(r) = roads.pop() {
        assert!(r.len() < 40, "the story goes round in circles: {r:?}");
        let n = find(r.last().unwrap());
        seen.insert(n.id.clone());
        let next: Vec<String> = n.choices.iter().map(|c| c.1.clone()).chain((!n.next.is_empty()).then(|| n.next.clone())).collect();
        if next.is_empty() {
            assert_eq!(n.kind, "credits", "the road stops at {}", n.id);
            ends += 1;
        }
        for x in next {
            let mut r = r.clone();
            r.push(x);
            roads.push(r);
        }
    }
    assert!(ends > 1, "there should be more than one road");
    assert_eq!(seen.len(), g.story.nodes.len(), "some of the story cannot be reached");
}

/// A slip in the data is found as it is loaded, and what is said about it names
/// the file, the place in it, and what was probably meant.
#[test]
fn mistakes_are_named() {
    // Where, what stands there, what somebody writes instead, and what they are told.
    let slips = [
        ("tuning.jsonc", "\"gravity\"", "\"gravitas\"", "tuning.jsonc: gravitas: unknown field; did you mean \"gravity\"?"),
        ("tuning.jsonc", "\"gravity\":", "\"gravity\":\"low\", \"x\":", "tuning.jsonc: gravity: is \"low\", but should be a number"),
        ("items.jsonc", "\"kind\":\"food\"", "\"kind\":\"fod\"", ".kind: no choice called \"fod\"; did you mean \"food\"?"),
        ("fighters/rook.jsonc", "\"react\"", "\"reactt\"", "reactt: unknown field; did you mean \"react\"?"),
        ("fighters/rook.jsonc", "\"hand_r\"", "\"hand_rr\"", "there is no \"hand_rr\" here; did you mean \"hand_r\"?"),
        ("fighters/rook.jsonc", "\"chain\": [\"", "\"chain\": [\"x\",\"", "fighters/rook.jsonc: binds.chain[0]: no move called \"x\""),
        ("fighters/rook.jsonc", "\"clip\":\"hook\"", "\"clip\":\"hok\"", ".clip: no clip called \"hok\"; did you mean \"hook\"?"),
        ("fighters/rook.jsonc", "\"sfx\":\"whoosh\"", "\"sfx\":\"woosh\"", ".sfx: no sound called \"woosh\"; did you mean \"whoosh\"?"),
        ("fighters/grit.jsonc", "\"name\"", "\"hero\":true, \"name\"", "fighters/grit.jsonc: binds.chain: a hero needs at least one blow in it"),
        ("fighters/grit.jsonc", "\"hat\":\"", "\"hat\":\"x", "no hat called \"x"),
        ("stages/fishmarket.jsonc", "\"who\":\"grit\"", "\"who\":\"girt\"", "stages/fishmarket.jsonc: encounters[0].waves[0][0].who: no fighter called \"girt\"; did you mean \"grit\"?"),
        ("stages/fishmarket.jsonc", "\"music\": \"", "\"music\": \"x", "stages/fishmarket.jsonc: music: no song called \"x"),
        ("stages/fishmarket.jsonc", "\"kit\":\"shop\"", "\"kit\":\"shoop\"", ".kit: no scenery called \"shoop\"; did you mean \"shop\"?"),
        ("story.jsonc", "\"next\":\"s1\"", "\"nxt\":\"s1\"", "story.jsonc: nodes[0].nxt: unknown field; did you mean \"next\"?"),
        ("story.jsonc", "\"next\":\"s1\"", "\"next\":\"s99\"", "story.jsonc: nodes[0].next: no node called \"s99\""),
        ("story.jsonc", "\"stage\":\"tram\"", "\"stage\":\"trm\"", ".stage: no file in stages/ called \"trm\"; did you mean \"tram\"?"),
        ("story.jsonc", "\"text\":\"@moe\"", "\"text\":\"@mo\"", "scenes.moe[1].text: lead_lines."),
        ("shell.jsonc", "\"words\"", "\"wrds\"", "shell.jsonc: wrds: unknown field; did you mean \"words\"?"),
        ("shell.jsonc", "\"title\": [", "\"title\": [\"OPTION\", ", "shell.jsonc: title[0]: no choice called \"OPTION\"; did you mean \"OPTIONS\"?"),
        ("shell.jsonc", "\"words\": {", "\"words\": {\"STAGE {}\": \"PART\", ", "shell.jsonc: words.STAGE {}: \"PART\" has to have as many {} as that"),
        ("shell.jsonc", "\"fx\": {}", "\"fx\": {\"goo\": {\"like\": \"wett\"}}", "shell.jsonc: fx.goo.like: no choice called \"wett\"; did you mean \"wet\"?"),
        ("night.jsonc", "\"who\":\"grit\"", "\"who\":\"grot\"", "no fighter called \"grot\"; did you mean \"grit\"?"),
        ("anims.jsonc", "\"hip\"", "\"hipp\"", "no channel called \"hipp\"; did you mean \"hip\"?"),
    ];
    let (mut all, mut both) = (files(), vec![]);
    for (name, from, to, told) in slips {
        let mut f = files();
        let put = |t: &str| {
            assert!(t.contains(from), "{name} no longer has {from}");
            t.replacen(from, to, 1)
        };
        f.0.insert(name.into(), put(&f.0[name]));
        let e = GameData::read(&f).err().unwrap_or_else(|| panic!("{to} was let into {name}"));
        assert!(e.iter().any(|e| e.starts_with(name) && e.contains(told)), "{to} in {name} should be told as\n  {told}\nand was\n  {}", e.join("\n  "));
        // Two of them are about the same words.
        if all.0[name].contains(from) {
            all.0.insert(name.into(), put(&all.0[name]));
            both.push(told);
        }
    }
    // Made all at once, they are told all at once: none hides behind another.
    let e = GameData::read(&all).err().unwrap();
    for told in both {
        assert!(e.iter().any(|e| e.contains(told)), "among many, this is missing: {told}\n  {}", e.join("\n  "));
    }

    let with = |name: &str, text: &str| {
        let mut f = files();
        f.0.insert(name.into(), text.into());
        GameData::read(&f).err().unwrap_or_default().join("\n")
    };
    assert!(with("items.jsonc", "{\"a\": }").starts_with("items.jsonc: line 1, column 7"));
    assert!(with("itms.jsonc", "{}").contains("did you mean \"items\"?"));
    assert!(with("fighters/new.jsonc", "{\"base\":\"gritt\"}").contains("fighters/new.jsonc: base: no fighter called \"gritt\"; did you mean \"grit\"?"));
    assert!(with("fighters/new.jsonc", "{\"base\":\"new\"}").contains("goes round in a circle"));
    // What is wrong in the one somebody is made from is wrong there, and once.
    let e = with("fighters/rook.jsonc", &files().0["fighters/rook.jsonc"].replacen("\"hand_r\"", "\"hand_rr\"", 1));
    assert_eq!(e.lines().count(), 1, "{e}");
    let e = with("fighters/new.jsonc", "{\"base\":\"grit\",\"stats\":{\"hp\":[1,2]}}");
    assert_eq!(e, "fighters/new.jsonc: stats.hp: is a list, but should be a number");
}

/// Nobody gets hit out of nowhere: every blow an enemy can start gives at
/// least a quarter of a second to see it coming.
#[test]
fn every_enemy_warns() {
    let c = game();
    for (id, f) in c.0.fighters.iter().filter(|(_, f)| !f.hero) {
        for (name, m) in f.moves.iter().filter(|(_, m)| m.throw.is_none()) {
            let first = m.hits.iter().map(|h| h.at).chain(m.shot.iter().map(|s| s.at)).min();
            if let Some(at) = first {
                assert!(m.windup + at >= 15, "{id}'s {name} lands after {} ticks", m.windup + at);
            }
        }
    }
}

/// Going down for good is never the same twice running, and always ends.
#[test]
fn nobody_falls_the_same_way_twice() {
    let c = game();
    let mut w = world(&c, "fishmarket", &["rook"], 3);
    w.calm = true;
    let mut last = None;
    for _ in 0..24 {
        w.actors.retain(|a| a.team == 0);
        w.spawn(&Spawn { who: "grit".into(), from: "right".into(), ..Spawn::default() });
        let mut v = w.actors.pop().unwrap();
        (v.st, v.y, v.hp) = (St::Idle, 0.0, 1.0);
        let h = Hit { stop: 4, stun: 20, push: 1.0, ..Hit::default() };
        let (x, z) = (v.x, v.z);
        w.wound(&mut v, &h, 9.0, 1.0, w.actors[0].id, 0, (x, 60.0, z));
        assert_eq!(v.st, St::Reel);
        assert_ne!(Some(v.end), last);
        last = Some(v.end);
        w.actors.push(v);
        for _ in 0..140 {
            w.step(&[Input::default()]);
        }
        assert!(!w.actors.iter().any(|a| a.st == St::Reel), "still reeling");
    }
}

/// "invuln" means it: for as long as a move says so, a blast next to it does
/// nothing, and the moment it is over a blast does.
#[test]
fn what_cannot_be_hit_is_not_hit() {
    let c = game();
    let mut seen = 0;
    for id in heroes(&c.0) {
        for (name, m) in &c.0.fighters[&id].moves {
            let Some(safe) = m.invuln.filter(|_| m.throw.is_none()) else { continue };
            let mut w = world(&c, "fishmarket", &[&id], 1);
            for _ in 0..40 {
                w.step(&[Input::default()]);
            }
            w.actors.retain(|a| a.team == 0);
            w.actors[0].hp = 60.0;
            w.actors[0].meter = 100.0;
            assert!(w.start(&mut w.actors[0].clone(), name), "{id} cannot start {name}");
            let mut a = std::mem::take(&mut w.actors[0]);
            w.start(&mut a, name);
            w.actors[0] = a;
            for _ in 0..260 {
                let a = &w.actors[0];
                if a.st != St::Attack {
                    break;
                }
                let (inside, hp, x, z) = ((a.ct as u32) >= safe[0] && (a.ct as u32) <= safe[1], a.hp, a.x, a.z);
                if inside {
                    w.blast(x + 20.0, z, 80.0, 5.0, 0);
                    assert_eq!(w.actors[0].hp, hp, "{id} was hurt during {name} at {}", w.actors[0].ct);
                    seen += 1;
                }
                w.step(&[Input::default()]);
            }
            let (x, z) = (w.actors[0].x, w.actors[0].z);
            for _ in 0..200 {
                w.step(&[Input::default()]);
            }
            let hp = w.actors[0].hp;
            w.blast(x, z, 200.0, 5.0, 0);
            assert!(w.actors[0].hp < hp, "{id} is still safe long after {name}");
        }
    }
    assert!(seen > 200);
}

/// Walk at a crate from anywhere and you end up past it, not in it.
#[test]
fn crates_are_solid_and_no_trap() {
    let c = game();
    for id in heroes(&c.0) {
        for dz in [-9.0f32, -3.0, 0.0, 2.0, 8.0] {
            for pz in [4.0f32, 50.0, 112.0] {
                let mut w = world(&c, "fishmarket", &[&id], 1);
                for _ in 0..40 {
                    w.step(&[Input::default()]);
                }
                w.actors.retain(|a| a.team == 0);
                // Whoever comes next stands back and lets him walk.
                w.calm = true;
                w.props.truncate(1);
                let x = w.actors[0].x + 90.0;
                (w.props[0].item, w.props[0].x, w.props[0].z, w.props[0].hp) = ("crate".into(), x, pz, 2.0);
                w.actors[0].z = pz + dz;
                let mut deepest = 9.0f32;
                for _ in 0..200 {
                    w.step(&[Input { held: 2, ..Input::default() }]);
                    let a = &w.actors[0];
                    if (a.x - x).abs() < 5.0 {
                        deepest = deepest.min((a.z - pz).abs());
                    }
                }
                assert!(w.actors[0].x > x + 30.0, "{id} is stuck on a crate at {pz} from {dz}");
                assert!(deepest > 5.0, "{id} walks through a crate at {pz} from {dz}: {deepest}");
            }
        }
    }
}

/// A gang takes turns at being its different selves, the same way every time.
#[test]
fn four_of_a_gang_are_four_people() {
    let c = game();
    let four = |seed| {
        let mut w = world(&c, "fishmarket", &["rook"], seed);
        let ids: Vec<u32> = (0..4).map(|_| w.spawn(&Spawn { who: "grit".into(), ..Spawn::default() })).collect();
        ids.iter().map(|i| w.actors[w.find(*i).unwrap()].kin).collect::<Vec<u8>>()
    };
    assert_eq!(four(1), [0, 1, 2, 3]);
    assert_eq!(four(1), four(9));
    let mut w = world(&c, "fishmarket", &["rook"], 1);
    let id = w.spawn(&Spawn { who: "grit".into(), kin: 2, ..Spawn::default() });
    assert_eq!(w.actors[w.find(id).unwrap()].kin, 2);
}
/// What swings on somebody has bones of its own, and a gang shares its bones.
#[test]
fn kin_share_a_skeleton() {
    for (id, f) in &game().0.fighters {
        let n = haymaker_forge::body::chains(&f.look).len();
        for k in f.kin.iter().chain(&f.beaten) {
            assert!(haymaker_forge::body::chains(&f.look.kin(k)).len() <= n, "one of {id}'s kin wears something that swings and the look itself does not");
        }
    }
}
/// Marks only ever come, never go, as health runs out.
#[test]
fn a_beating_adds_up() {
    for (id, f) in &game().0.fighters {
        assert_eq!(f.look.marks(1.0), 0, "{id} starts out hurt");
        for i in 0..100 {
            let (a, b) = (f.look.marks(1.0 - i as f32 / 100.0), f.look.marks(0.99 - i as f32 / 100.0));
            assert_eq!(a & b, a, "{id} got better at {i}");
        }
        for m in f.look.hurt.iter().flatten() {
            assert!(haymaker_forge::look::MARKS.contains(&m.as_str()), "{id} has a mark nobody can draw: {m}");
        }
    }
}

/// What stands on a belt goes with it, and whoever is under the press when it
/// comes down is hurt if they are a hero, and supper if they are not.
#[test]
fn a_belt_carries_and_a_press_cans() {
    let c = game();
    let at = |i: usize| {
        let mut w = world(&c, "cannery", &["rook"], 5);
        for _ in 0..300 {
            w.step(&[Input { held: 2, ..Input::default() }]);
        }
        // Bring that press to where the first fight is.
        let x = w.run.def.hazards.iter().filter(|h| h.kind == "press").nth(i).unwrap().x;
        for h in &mut Rc::make_mut(&mut w.run.def).hazards {
            h.x += w.cam + 400.0 - x;
        }
        let h = w.run.def.hazards.iter().filter(|h| h.kind == "press").nth(i).cloned().unwrap();
        w.props.clear();
        (w, h)
    };
    // A hero who stands still is taken along, bitten, and put out of it.
    let (mut w, h) = at(0);
    let from = h.x - 160.0;
    w.actors.truncate(1);
    // On their feet, whatever the fight had done to them by then.
    let a = &mut w.actors[0];
    (a.x, a.z, a.y, a.vx, a.vz, a.st, a.t, a.stop) = (from, h.z, 0.0, 0.0, 0.0, St::Idle, 0, 0);
    let full = w.actors[0].hp;
    for _ in 0..40 {
        w.step(&[Input::default()]);
        w.actors.truncate(1);
    }
    assert!(w.actors[0].x > from + 25.0, "the belt went nowhere: {from} to {}", w.actors[0].x);
    // The next of the gang are not to have a hand in it.
    for _ in 0..500 {
        w.step(&[Input::default()]);
        w.actors.truncate(1);
    }
    assert!(w.actors[0].hp < full, "the press never bit");
    assert!(w.actors[0].hp > full * 0.4, "the press is a death sentence: {}", w.actors[0].hp);
    // One of the gang, laid out under it by a hero, goes home in a tin.
    for i in 0..3 {
        let (mut w, h) = at(i);
        let Some(k) = w.actors.iter().position(|a| a.team == 1 && !a.boss) else { panic!("nobody to can") };
        let (hero, id) = (w.actors[0].id, w.actors[k].id);
        (w.actors[0].x, w.actors[0].z) = (h.x - 300.0, 4.0);
        w.actors[k].by = hero;
        let score = w.actors[0].score;
        for _ in 0..h.every {
            let Some(k) = w.find(id) else { break };
            let a = &mut w.actors[k];
            (a.x, a.z, a.y, a.st, a.t, a.hp) = (h.x, h.z, 0.0, St::Down, 5, 20.0);
            w.step(&[Input::default()]);
        }
        assert!(w.find(id).is_none(), "press {i} canned nobody");
        assert!(w.things.iter().any(|t| t.item == "tin"), "and no tin came out");
        assert!(w.actors[0].score >= score + 1000 && w.actors[0].kos == 1, "and nobody got the credit");
    }
}

/// It happens in a real fight too, and never to a hero.
#[test]
fn the_cannery_cans() {
    let c = game();
    let mut n = 0;
    for seed in 0..6 {
        let who = heroes(&c.0);
        let mut w = world(&c, "cannery", &[&who[seed as usize % who.len()]], 70 + seed);
        let mut b = Bot::new(0.8);
        while w.run.phase != Phase::Done && !w.run.over {
            let i = b.play(&w, 0);
            w.step(&[i]);
            w.paused = false;
            n += std::mem::take(&mut w.events).iter().filter(|e| matches!(e, sim::Ev::Tinned { .. })).count();
            assert!(w.actors.iter().filter(|a| a.team == 0 && a.id != 0).all(|a| !a.gone), "a hero went into a tin");
            assert!(w.tick < 60 * 60 * 10, "seed {seed}: nobody can get at anybody");
        }
    }
    println!("{n} canned");
    assert!(n >= 3, "only {n} were canned in six shifts");
}

/// A hero in the last room of the cannery, with Ma in it and nobody fighting:
/// she stands where nothing reaches her until a test says otherwise.
fn shift(c: &Cast, seed: u64) -> World {
    let mut w = world(c, "cannery", &["rook"], seed);
    w.skip(2);
    for _ in 0..400 {
        w.step(&[Input::default()]);
        w.paused = false;
        if w.actors.iter().any(|a| a.boss && a.free()) {
            break;
        }
    }
    w.actors.retain(|a| a.team == 0 || a.boss);
    w.run.queue.clear();
    w.things.clear();
    assert_eq!(w.actors.len(), 2, "she never came in");
    w
}

/// An order to the belts is heard before it is carried out, carried out bit by
/// bit, and the presses are at the fed end before they bite again.
#[test]
fn belts_take_orders() {
    let c = game();
    let run = |seed: u64| {
        let mut w = shift(&c, seed);
        let hz = w.run.def.hazards.clone();
        let (b, p) = (hz.iter().rfind(|h| h.kind == "belt").unwrap(), hz.iter().rfind(|h| h.kind == "press").unwrap());
        let ma = w.actors.iter().position(|a| a.boss).unwrap();
        let still = |w: &mut World| {
            // Off the belts, and with nothing on her mind.
            (w.actors[ma].x, w.actors[ma].z, w.actors[ma].st, w.actors[ma].t) = (b.x, 60.0, St::Pose, 0);
            (w.actors[0].x, w.actors[0].z) = (b.x, 60.0);
            w.step(&[Input::default()]);
            w.paused = false;
        };
        for _ in 0..80 {
            still(&mut w);
        }
        let before = w.belt(b.x, b.z);
        assert!((before - b.speed).abs() < 0.001, "it does not run as it was built to: {before}");
        w.raise("belts:turn");
        let mut marks = vec![];
        for t in 1..belts::ORDER {
            still(&mut w);
            assert_eq!(w.belt(b.x, b.z), before, "no warning: it turned {t} ticks after the order");
        }
        let (mut last, mut bit, mut turned) = (before, false, 0);
        for t in 0..160 {
            still(&mut w);
            let v = w.belt(b.x, b.z);
            assert!((v - last).abs() < 0.12, "a jerk from {last} to {v}");
            assert!(v == last || (v - last).signum() == -before.signum(), "it cannot make up its mind");
            last = v;
            if turned == 0 && v == -before {
                turned = t;
            }
            if w.run.works.shifting() {
                bit |= hz.iter().filter(|h| h.kind == "press" && h.rail != 0.0).any(|h| w.peril(h).on >= 0.0);
            }
            marks.push(w.hash());
        }
        assert!(turned > 0 && turned < 60, "it never turned");
        assert!(!bit, "a press bites while it is on the move");
        assert_eq!(w.hang(p, 1.0).0, p.x + p.rail, "the press is not where the food goes");
        // Stopped dead: whoever stands on it does not stay standing.
        w.raise("belts:stop");
        for _ in 0..belts::ORDER - 1 {
            still(&mut w);
        }
        (w.actors[0].x, w.actors[0].z, w.actors[0].st) = (b.x, b.z, St::Idle);
        w.step(&[Input::default()]);
        w.step(&[Input::default()]);
        assert_eq!(w.belt(b.x, b.z), 0.0, "it did not stop");
        assert_eq!(w.actors[0].st, St::Hit, "and nobody noticed");
        assert_eq!(w.actors[0].hp, w.actors[0].max_hp, "a lurch is not a blow");
        marks.push(w.hash());
        marks
    };
    assert_eq!(run(3), run(3), "two shifts were not the same");
}

/// The press on a boss: more than any blow of anybody's, but no more than one
/// bite in a while, and they come out again unless that was the last of them.
#[test]
fn a_press_and_a_boss() {
    let c = game();
    let shut = |w: &World| w.actors.iter().any(|a| a.boss && a.st == St::Tinned);
    let mut w = shift(&c, 4);
    let ma = w.actors.iter().position(|a| a.boss).unwrap();
    let full = w.actors[ma].hp;
    let hero = w.actors[0].id;
    w.actors[ma].by = hero;
    let best = c.0.fighters.values().filter(|f| f.hero).flat_map(|f| f.moves.values().map(move |m| m.hits.iter().map(|h| h.dmg).fold(0.0, f32::max) * f.stats.power)).fold(0.0, f32::max);
    assert!(w.serve(), "nowhere to put her");
    let mut said = false;
    for _ in 0..60 {
        w.step(&[Input::default()]);
        w.paused = false;
        said |= std::mem::take(&mut w.events).iter().any(|e| matches!(e, sim::Ev::Tinned { boss: true, .. }));
        if shut(&w) {
            break;
        }
    }
    assert!(said && shut(&w), "it missed her");
    let cost = full - w.actors[ma].hp;
    assert!(cost > best && cost >= full * 0.18, "{cost} is no more than a good punch ({best})");
    // Little reaches her in there, and beating on it does not keep it shut.
    let mut t = 0;
    while shut(&w) {
        (w.actors[0].x, w.actors[0].z, w.actors[0].face) = (w.actors[ma].x - 34.0, w.actors[ma].z, 1.0);
        let hit = if t % 12 < 2 { Input { held: sim::btn::HIT, pressed: sim::btn::HIT } } else { Input::default() };
        w.step(&[hit]);
        w.paused = false;
        t += 1;
        assert!(t < belts::SHUT + 60, "she is still in there");
    }
    assert!(w.actors[ma].alive(), "it finished her with health to spare");
    assert!(w.actors[ma].hp > full * 0.72 - 1.0, "the tin is no shelter: {}", w.actors[ma].hp);
    // Not twice running.
    w.serve();
    w.actors[ma].fried = 200;
    for _ in 0..60 {
        w.step(&[Input::default()]);
        w.paused = false;
    }
    assert!(!shut(&w), "she went in twice running");
    // With nothing left of her it is for good, and that is the end of the shift.
    w.actors[ma].hp = 0.0;
    (w.actors[ma].st, w.actors[ma].t) = (St::Down, 0);
    let mut shuts = false;
    for _ in 0..900 {
        w.step(&[Input::default()]);
        w.paused = false;
        shuts |= shut(&w);
    }
    assert!(shuts, "nobody came for her");
    assert!(shut(&w) && matches!(w.run.phase, Phase::Clear | Phase::Done), "she came out again: {:?}", w.run.phase);
}

/// The last fight on Gallows Point, everybody in, nobody talking; its boss's
/// place in the cast, and the hero alone with them if so wished.
fn point(c: &Cast, seed: u64, alone: bool) -> (World, usize) {
    let mut w = world(c, "lighthouse", &["rook"], seed);
    for _ in 0..200 {
        w.step(&[Input::default()]);
        w.paused = false;
    }
    w.skip(2);
    for _ in 0..600 {
        w.step(&[Input::default()]);
        w.paused = false;
        w.actors[0].hp = w.actors[0].max_hp;
        if w.actors.iter().any(|a| a.boss && a.st != St::Enter) {
            break;
        }
    }
    w.calm = true;
    let boss = w.actors.iter().position(|a| a.boss).expect("nobody holds the lamp");
    if alone {
        for a in w.actors.iter_mut().filter(|a| a.team == 1 && !a.boss) {
            (a.hp, a.gone, a.st) = (0.0, true, St::Dead);
        }
    }
    (w, boss)
}
fn start(w: &mut World, i: usize, mv: &str) {
    let mut a = std::mem::take(&mut w.actors[i]);
    (a.st, a.y, a.vx, a.vz, a.poise) = (St::Idle, 0.0, 0.0, 0.0, 50.0);
    w.start(&mut a, mv);
    w.actors[i] = a;
}
fn tick(w: &mut World) -> Vec<sim::Ev> {
    w.step(&[Input::default()]);
    w.paused = false;
    std::mem::take(&mut w.events)
}

/// It takes a hand to keep a lamp shut: knock its owner over and there is
/// light, and nobody is left in the dark for long in any case.
#[test]
fn the_dark_does_not_last() {
    let c = game();
    let (mut w, t) = point(&c, 1, true);
    start(&mut w, t, "shut");
    for _ in 0..60 {
        tick(&mut w);
    }
    assert!(w.run.sea.dark, "he shut it, and nothing happened");
    (w.actors[t].st, w.actors[t].vy, w.actors[t].y) = (St::Fly, 2.0, 10.0);
    tick(&mut w);
    tick(&mut w);
    assert!(!w.run.sea.dark, "it stays dark with him on his back");
    w.raise("dark");
    let mut n = 0;
    while w.run.sea.dark && n < 5000 {
        tick(&mut w);
        n += 1;
    }
    assert!((60..900).contains(&n), "{n} ticks of dark");
}

/// The beam finds whoever looks into it: not a turned back, not somebody in the
/// middle of a dodge, not whoever stands behind somebody else. It is worse for
/// his own.
#[test]
fn a_lamp_in_the_face() {
    let c = game();
    // How long the hero, and a man of the gang if there is one, stand there blind.
    let shine = |back: bool, dodge: bool, man: Option<[f32; 2]>| {
        let (mut w, t) = point(&c, 1, true);
        let (x, z) = (w.actors[t].x, 60.0);
        w.actors[t].z = z;
        w.actors[t].face = -1.0;
        w.actors[0].x = x - 200.0;
        w.actors[0].z = z;
        let id = man.map(|[d, dz]| {
            let id = w.spawn(&Spawn { who: "grit".into(), ..Default::default() });
            let i = w.find(id).unwrap();
            (w.actors[i].x, w.actors[i].z, w.actors[i].y, w.actors[i].face, w.actors[i].st) = (x - d, z + dz, 0.0, 1.0, St::Idle);
            id
        });
        start(&mut w, t, "glare");
        let (mut hero, mut other) = (0, 0);
        for _ in 0..240 {
            if w.actors[0].free() {
                w.actors[0].face = if back { -1.0 } else { 1.0 };
            }
            if dodge && w.actors[0].free() {
                w.actors[0].inv = 3;
            }
            tick(&mut w);
            hero += (w.actors[0].st == St::Stun) as u32;
            other += id.and_then(|id| w.find(id)).is_some_and(|i| w.actors[i].st == St::Stun) as u32;
        }
        (hero, other)
    };
    let (h, _) = shine(false, false, None);
    assert!((30..=90).contains(&h), "blind for {h} ticks");
    assert_eq!(shine(true, false, None).0, 0, "with their back to it");
    assert_eq!(shine(false, true, None).0, 0, "in the middle of a dodge");
    assert_eq!(shine(false, false, Some([130.0, 0.0])).0, 0, "behind somebody");
    // One who has us in front of him has the lamp in front of him too.
    let (_, g) = shine(false, false, Some([290.0, -34.0]));
    assert!(g > h, "his own people should mind it more: {g} against {h}");
}

/// A ship is seen coming, comes where it was shown, never to the same place
/// twice running, breaks the wall there, and is worst for whoever sent for it.
#[test]
fn a_ship_comes_where_it_was_shown() {
    let c = game();
    let (mut w, t) = point(&c, 2, true);
    let r = w.run.def.reef.clone().expect("no reef");
    let mut last = usize::MAX;
    for go in 0..6 {
        w.actors[0].hp = w.actors[0].max_hp;
        w.actors[t].hp = w.actors[t].max_hp;
        w.raise("ship:call");
        let l = w.lane().expect("nothing is coming");
        let n = r.berths.iter().position(|b| *b == l.x).unwrap();
        assert_ne!(n, last, "the same place twice running");
        last = n;
        // Him in front of it, us a step to the side of it.
        let mut told = 0;
        let mut broke = false;
        let (mut hero, mut boss) = (0.0f32, 0.0f32);
        for _ in 0..400 {
            if !w.lane().is_some_and(|l| l.runs || l.warn >= 1.0) {
                (w.actors[t].x, w.actors[t].z, w.actors[t].st, w.actors[t].y) = (l.x, 60.0, St::Idle, 0.0);
                let x = if go % 2 == 0 { l.x + (l.w + 30.0) * if l.x > w.cam + 320.0 { -1.0 } else { 1.0 } } else { l.x };
                (w.actors[0].x, w.actors[0].z, w.actors[0].st, w.actors[0].inv, w.actors[0].y) = (x, 60.0, St::Idle, 0, 0.0);
            }
            told += w.lane().is_some_and(|q| q.warn < 1.0 && q.x == l.x) as u32;
            broke |= tick(&mut w).iter().any(|e| matches!(e, sim::Ev::Flag(f) if *f == format!("breach:{n}")));
            hero = hero.max(w.actors[0].max_hp - w.actors[0].hp);
            boss = boss.max(w.actors[t].max_hp - w.actors[t].hp);
            if w.lane().is_none() {
                break;
            }
        }
        assert!(told >= 90, "{told} ticks of warning");
        assert!(broke, "the wall is still there");
        assert!(boss >= w.actors[t].max_hp * r.boss * 0.99, "it cost him {boss}");
        if go % 2 == 0 {
            assert_eq!(hero, 0.0, "it left its lane");
        } else {
            assert!(hero > 0.0 && hero < w.actors[0].max_hp * 0.4 && hero < boss, "it cost us {hero}");
        }
    }
}

/// The hero with their feet on the floor or off it when the wheels lock, and
/// what it cost them and the gang.
fn braked(c: &Cast, jumps: bool) -> (f32, usize, usize) {
    let mut w = world(c, "tram", &["rook"], 5);
    for _ in 0..60 {
        tick(&mut w);
    }
    w.skip(0);
    w.calm = true;
    let mut standing = 0;
    for _ in 0..900 {
        tick(&mut w);
        w.actors[0].hp = w.actors[0].max_hp;
        standing = w.actors.iter().filter(|a| a.id != 0 && a.team == 1 && a.alive() && a.free() && a.y <= 0.0).count();
        if standing >= 2 {
            break;
        }
    }
    assert!(standing >= 2, "nobody came");
    w.raise("brake");
    let mut warned = 0;
    let mut felled = std::collections::HashSet::new();
    while let Some(n) = w.jolt_in() {
        warned += 1;
        for a in w.actors.iter_mut().filter(|a| a.id != 0 && a.team == 0) {
            (a.st, a.inv, a.stop) = (if jumps && n < 5 { St::Air } else { St::Idle }, 0, 0);
            (a.y, a.vy) = (if jumps && n < 5 { 40.0 } else { 0.0 }, 0.0);
        }
        tick(&mut w);
        assert!(warned < 200);
    }
    assert!(warned >= 45, "{warned} ticks are not a warning");
    for _ in 0..3 {
        felled.extend(w.actors.iter().filter(|a| a.team == 1 && a.st == St::Fly).map(|a| a.id));
        tick(&mut w);
    }
    let slow = w.late(1.0);
    assert!(slow > 15.0, "it hardly slowed down: {slow}");
    (w.actors[0].max_hp - w.actors[0].hp, felled.len(), standing)
}

/// The brakes throw whoever stands on the deck and nobody who does not.
#[test]
fn whoever_jumps_does_not_notice_the_brakes() {
    let c = game();
    let (cost, felled, of) = braked(&c, false);
    assert!(cost > 0.0 && cost < 20.0, "it cost {cost}");
    assert!(felled + 1 >= of, "{felled} of {of} went down");
    let (cost, felled, of) = braked(&c, true);
    assert_eq!(cost, 0.0, "in the air, and hurt all the same");
    assert!(felled + 1 >= of, "{felled} of {of} went down");
}

/// The house throws at whoever is in the light, is seen to do it, and is no
/// friend of the star's.
#[test]
fn the_house_takes_no_sides() {
    let c = game();
    let run = |lit: bool, foe: bool| {
        let mut w = world(&c, "mermaid", &["rook"], 9);
        for _ in 0..200 {
            tick(&mut w);
        }
        w.skip(3);
        for _ in 0..600 {
            tick(&mut w);
            if w.actors.iter().any(|a| a.boss && a.st != St::Enter) {
                break;
            }
        }
        w.calm = true;
        // Whatever happened to him on the way here was not the house.
        w.actors[0].hp = w.actors[0].max_hp;
        let b = w.actors.iter().position(|a| a.boss).expect("she is not singing tonight");
        w.raise("dark");
        let (mut cost, mut dizzy, mut seen) = ([0.0f32; 2], false, 0);
        for _ in 0..460 {
            let spot = w.follow_spot(1.0).map(|s| s.0[0]).unwrap_or(w.cam + 320.0);
            let off = if spot < w.cam + 320.0 { 300.0 } else { -300.0 };
            for (i, there) in [(0, lit), (b, foe)] {
                let a = &mut w.actors[i];
                if matches!(a.st, St::Idle | St::Walk | St::Run) {
                    (a.x, a.z, a.inv) = (spot + if there { 0.0 } else { off }, 60.0, 0);
                }
            }
            seen = seen.max(w.run.crowd.lobs.iter().map(|l| l.t).max().unwrap_or(0));
            tick(&mut w);
            for (n, i) in [0, b].into_iter().enumerate() {
                cost[n] = cost[n].max(w.actors[i].max_hp - w.actors[i].hp);
            }
            dizzy |= w.actors[b].st == St::Stun;
        }
        (cost, dizzy, seen)
    };
    let (cost, _, seen) = run(true, false);
    assert!(cost[0] > 0.0 && cost[1] == 0.0, "{cost:?}");
    assert!(seen >= 20, "a bottle is in the air for {seen} ticks");
    let (cost, dizzy, _) = run(false, true);
    assert!(cost[1] > 0.0 && cost[0] == 0.0 && dizzy, "{cost:?} {dizzy}");
}

/// Half way he breaks the lamp himself, and goes on with what it hung from.
#[test]
fn he_breaks_his_own_lamp() {
    let c = game();
    let (mut w, t) = point(&c, 3, true);
    assert_eq!(w.wields(&w.actors[t]), "gallows");
    w.actors[t].hp = w.actors[t].max_hp * 0.49;
    w.calm = false;
    let mut glass = false;
    for _ in 0..200 {
        w.actors[0].hp = w.actors[0].max_hp;
        w.actors[0].x = w.actors[t].x - 280.0;
        glass |= tick(&mut w).iter().any(|e| matches!(e, sim::Ev::Break { item, .. } if item == "wrecklamp"));
        if w.wields(&w.actors[t]) == "gibbet" {
            assert!(glass, "nobody saw it break");
            assert!(!w.fires.is_empty(), "and nothing burns");
            return;
        }
    }
    panic!("he still has it");
}

/// The three tricks: never the same one twice running, and never one that opens
/// a lamp he has only just shut.
#[test]
fn never_the_same_trick_twice() {
    let c = game();
    let mut seen = std::collections::BTreeSet::new();
    for seed in 0..4 {
        let (mut w, t) = point(&c, seed, false);
        w.calm = false;
        let mut b = Bot::new(0.8);
        let (mut last, mut was, mut shut) = (String::new(), usize::MAX, None);
        for n in 0..3600u32 {
            let i = b.play(&w, 0);
            w.step(&[i]);
            w.paused = false;
            w.events.clear();
            let Some(a) = w.actors.get(t).filter(|a| a.boss && a.hp > 0.0) else { break };
            let now = if a.st == St::Attack { a.mv } else { usize::MAX };
            if now != was && now != usize::MAX {
                let k = &w.kits[a.kit];
                let name = k.move_ix.iter().find(|m| *m.1 == now).unwrap().0.clone();
                if k.def.brain.tactics.iter().any(|t| t.trick && t.mv == name) {
                    assert_ne!(name, last, "{name} again");
                    if name == "glare" && w.run.sea.dark {
                        assert!(shut.is_none_or(|s| n - s > 100), "he opened it as soon as he had shut it");
                    }
                    if name == "shut" {
                        shut = Some(n);
                    }
                    seen.insert(name.clone());
                    last = name;
                }
            }
            was = now;
        }
    }
    assert_eq!(seen.len(), 3, "only {seen:?}");
}

/// He goes out, and that is the end of the fight: something is left of him, and
/// the lights are on again.
#[test]
fn he_goes_out() {
    let c = game();
    let (mut w, t) = point(&c, 5, true);
    w.actors[t].hp = 0.0;
    (w.actors[t].st, w.actors[t].t) = (St::Down, 0);
    let mut dark = false;
    for _ in 0..1500 {
        // Whoever else turns up is not what this is about.
        for a in w.actors.iter_mut().filter(|a| a.team == 1 && !a.boss) {
            (a.hp, a.gone, a.st) = (0.0, true, St::Dead);
        }
        tick(&mut w);
        dark |= w.run.sea.dark;
        if matches!(w.run.phase, Phase::Clear | Phase::Done) {
            break;
        }
    }
    assert!(dark, "he went without putting the light out");
    assert!(!w.run.sea.dark, "and left us in the dark");
    assert!(w.props.iter().any(|p| p.item == "puddle"), "there is nothing left of him");
    assert!(matches!(w.run.phase, Phase::Clear | Phase::Done), "and it is not over: {:?}", w.run.phase);
}

/// What a card shows of a trick is the trick: played without it, by any hero,
/// the same few seconds end differently. `SHOW=1` with `--nocapture` tells what
/// happens in them.
#[test]
fn every_card_shows_its_trick() {
    let (g, kits) = game();
    let tell = std::env::var("SHOW").is_ok();
    let mut bad = vec![];
    for (id, p) in &g.perks {
        for hero in heroes(&g) {
            let e = Entry { fighter: hero.clone(), ..Entry::default() };
            let s = p.shown();
            let run = |p: &haymaker_core::data::Perk| {
                let mut w = World::trick(g.clone(), kits.clone(), &e, p);
                let mut said = vec![];
                let (mut slow, mut fire, mut meter) = (0, 0, 0.0);
                for t in 0..s.long {
                    let i = w.cue(&s);
                    w.step(&[i]);
                    slow += w.slow;
                    fire += w.fires.len();
                    meter += w.actors[0].meter;
                    w.slow = 0;
                    for e in std::mem::take(&mut w.events) {
                        match e {
                            Ev::Hit { dmg, team, .. } => said.push(format!("{t}:hit{}{dmg:.0}", if team == 1 { "<" } else { ">" })),
                            Ev::Ring { .. } => said.push(format!("{t}:RING")),
                            Ev::Burst { .. } => said.push(format!("{t}:BURST")),
                            Ev::Text { text, .. } => said.push(format!("{t}:{text}")),
                            Ev::Super(_) => said.push(format!("{t}:SUPER")),
                            _ => {}
                        }
                    }
                }
                let a = &w.actors[0];
                (w.hash(), slow, (a.hp * 10.0) as i32, (a.meter * 10.0) as i32, said, w.foes().count(), (fire, meter as i32))
            };
            let plain = haymaker_core::data::Perk { stat: Default::default(), flags: vec![], ..p.clone() };
            let (with, without) = (run(p), run(&plain));
            if tell {
                println!("{id:12} {hero:8} hp {} meter {} slow {} left {} {}", with.2, with.3, with.1, with.5, with.4.join(" "));
            }
            if (with.0, with.1, with.6) == (without.0, without.1, without.6) {
                bad.push(format!("{id} on {hero}"));
            }
        }
    }
    assert!(bad.is_empty(), "nothing to see: {bad:?}");
}

/// "Everything you throw" is everything: her iron as much as his fist.
#[test]
fn heavy_hands_hold_a_harpoon_too() {
    let (g, kits) = game();
    let p = g.perks["heavy_hands"].clone();
    for (hero, mv) in [("rook", "haymaker"), ("marlowe", "thrust")] {
        let e = Entry { fighter: hero.into(), ..Entry::default() };
        let hurt = |power: bool| {
            let mut p = p.clone();
            p.show.gang.truncate(1);
            p.show.play = vec![(6, 0, mv.into())];
            if !power {
                p.stat.clear();
            }
            let s = p.shown();
            let mut w = World::trick(g.clone(), kits.clone(), &e, &p);
            let full = w.actors[1].hp;
            for _ in 0..60 {
                let i = w.cue(&s);
                w.step(&[i]);
            }
            full - w.actors[1].hp
        };
        let (with, without) = (hurt(true), hurt(false));
        assert!(without > 0.0 && (with / without - 1.18).abs() < 0.02, "{hero}'s {mv}: {with} against {without}");
    }
}

/// Food that has gone over the side is food nobody will ever have.
#[test]
fn nothing_drops_where_nobody_can_stand() {
    let c = game();
    let mut w = world(&c, "tower", &["rook"], 3);
    for _ in 0..400 {
        w.step(&[Input::default()]);
        w.paused = false;
    }
    let (lo, hi) = w.run.rim();
    assert!(hi - lo < 640.0, "the tower has no brink");
    for (i, x) in [lo - 60.0, hi + 60.0].into_iter().enumerate() {
        w.things.push(sim::Thing { id: 9000 + i as u32, item: "dumplings".into(), x, y: 40.0, z: 20.0, vx: if i == 0 { -2.0 } else { 2.0 }, vy: 3.0, uses: 1, team: 9, ..Default::default() });
    }
    w.actors.retain(|a| a.team == 0);
    for _ in 0..90 {
        w.step(&[Input::default()]);
        w.paused = false;
    }
    let left: Vec<f32> = w.things.iter().filter(|t| t.id >= 9000).map(|t| t.x).collect();
    assert_eq!(left.len(), 2, "one of them was lost");
    assert!(left.iter().all(|x| (lo..=hi).contains(x)), "out of reach: {left:?} of {lo}..{hi}");
}

/// Puts so many of a gang in the street, all of them at the same distance.
fn mob(w: &mut World, n: usize, from: f32) -> Vec<u32> {
    let (x, z) = w.heroes().next().map(|h| (h.x, h.z)).unwrap();
    (0..n)
        .map(|k| {
            let id = w.spawn(&Spawn { who: "grit".into(), ..Default::default() });
            let i = w.find(id).unwrap();
            let f = &mut w.actors[i];
            (f.x, f.z, f.y, f.face, f.st) = (x + from, z + k as f32, 0.0, -1.0, St::Idle);
            id
        })
        .collect()
}

/// Seven people round one hero are seven people, not a heap: after a few
/// seconds hardly any two of those who wait share a place.
#[test]
fn a_mob_stands_apart() {
    let c = game();
    let (mut close, mut seen) = (0, 0);
    for seed in 0..4 {
        let mut w = world(&c, "fishmarket", &["rook"], seed);
        w.still = true;
        for _ in 0..180 {
            w.step(&[Input::default()]);
        }
        w.actors[0].x = w.cam + 320.0;
        mob(&mut w, 7, 150.0);
        for t in 0..600 {
            w.step(&[Input::default()]);
            w.actors[0].hp = w.actors[0].max_hp;
            if t < 240 {
                continue;
            }
            let wait: Vec<(f32, f32)> = w.actors.iter().filter(|a| a.team == 1 && !a.mind.slot && a.grounded() && a.free()).map(|a| (a.x, a.z)).collect();
            for i in 0..wait.len() {
                for k in 0..i {
                    seen += 1;
                    close += ((wait[i].0 - wait[k].0).abs() < 26.0 && (wait[i].1 - wait[k].1).abs() < 26.0) as u32;
                }
            }
        }
    }
    assert!(seen > 10000, "nobody waited: {seen}");
    assert!((close as f32) < seen as f32 * 0.02, "{close} of {seen} pairs stand in one place");
}

/// Room to be seen is not room to get away: a super still takes all three of
/// those who stand together, and so does a plain string of blows sooner or
/// later. Three at once go three ways, and it is noticed.
#[test]
fn three_at_once_go_three_ways() {
    let c = game();
    let play = |hero: &str, keys: &[u16]| {
        let mut w = world(&c, "fishmarket", &[hero], 1);
        (w.calm, w.still) = (true, true);
        for _ in 0..180 {
            w.step(&[Input::default()]);
        }
        w.actors[0].x = w.cam + 200.0;
        w.actors[0].meter = 100.0;
        let ids = mob(&mut w, 3, 46.0);
        w.actors.iter_mut().filter(|a| a.team == 1).for_each(|a| (a.hp, a.max_hp) = (900.0, 900.0));
        let (mut flew, mut said, mut apart) = ([false; 3], 0, 0.0f32);
        for t in 0..420 {
            let key = if t % 15 == 0 { keys.get(t / 15).copied().unwrap_or(0) } else { 0 };
            w.step(&[Input { held: key, pressed: key }]);
            w.paused = false;
            said += std::mem::take(&mut w.events).iter().filter(|e| matches!(e, sim::Ev::Swept { .. })).count();
            let them: Vec<(St, u32, f32)> = ids.iter().map(|id| &w.actors[w.find(*id).unwrap()]).map(|a| (a.st, a.t, a.x)).collect();
            for (f, a) in flew.iter_mut().zip(&them) {
                *f |= a.0 == St::Fly;
            }
            if them.iter().all(|a| a.0 == St::Fly && a.1 > 14) {
                let gap = |i: usize, k: usize| (them[i].2 - them[k].2).abs();
                apart = apart.max(gap(0, 1).min(gap(1, 2)).min(gap(0, 2)));
            }
        }
        (flew.iter().filter(|f| **f).count(), said, apart)
    };
    for hero in heroes(&c.0) {
        let (flew, said, _) = play(&hero, &[btn::SUPER]);
        assert_eq!(flew, 3, "{hero}'s super let somebody go");
        // Marlowe picks them off one after another.
        assert!(said > 0 || hero == "marlowe", "{hero} sent three flying and nobody said so");
    }
    let (flew, _, apart) = play("bosun", &[btn::HIT; 5]);
    assert!(flew == 3, "a string of blows found {flew} of three");
    let (_, _, wide) = play("rook", &[btn::HIT; 5]);
    assert!(apart.max(wide) > 14.0, "they flew as one: {apart} and {wide}");
}

/// The front of the water takes the feet from under whoever stands in its way,
/// not whoever is in the air; then what lies down is carried off, and it runs
/// dry again.
#[test]
fn the_sea_comes_in_and_goes_out() {
    let c = game();
    let run = |jumps: bool| {
        let mut w = world(&c, "undercroft", &["rook"], 5);
        for _ in 0..60 {
            tick(&mut w);
        }
        w.skip(0);
        w.calm = true;
        for _ in 0..400 {
            tick(&mut w);
            w.actors[0].hp = w.actors[0].max_hp;
        }
        Rc::make_mut(&mut w.run.def).sluice.as_mut().unwrap().kegs = 0;
        w.raise("sluice");
        let (mut warned, mut tripped, mut deep, mut wet) = (0, false, 0.0f32, 0);
        for _ in 0..700 {
            warned += (w.coming(1.0) > 0.0) as u32;
            let near = w.front_in(w.actors[0].x).is_some_and(|n| n < 6);
            let a = &mut w.actors[0];
            if a.st != St::Hit {
                (a.st, a.inv, a.stop) = (if jumps && near { St::Air } else { St::Idle }, 0, 0);
                (a.y, a.vy) = (if jumps && near { 40.0 } else { 0.0 }, 0.0);
            }
            tick(&mut w);
            let x = w.actors[0].x;
            tripped |= w.actors[0].st == St::Hit;
            deep = deep.max(w.water(x, 1.0));
            wet += (w.water(x, 1.0) > 0.1) as u32;
        }
        assert!(warned >= 60, "{warned} ticks are not a warning");
        assert!(deep > 0.95 && (200..600).contains(&wet), "{deep} deep for {wet} ticks");
        assert_eq!(w.water(w.actors[0].x, 1.0), 0.0, "it never ran off");
        tripped
    };
    assert!(run(false), "it went by and nobody noticed");
    assert!(!run(true), "in the air, and tripped all the same");
}

/// A keg on the water is nobody's friend, until somebody hits it.
#[test]
fn a_keg_goes_through_both_sides() {
    let c = game();
    for hero in [true, false] {
        let mut w = world(&c, "undercroft", &["rook"], 5);
        for _ in 0..60 {
            tick(&mut w);
        }
        w.skip(0);
        w.calm = true;
        for _ in 0..500 {
            tick(&mut w);
            w.actors[0].hp = w.actors[0].max_hp;
        }
        let i = if hero { 0 } else { w.actors.iter().position(|a| a.team == 1 && a.alive() && a.free()).expect("nobody came") };
        for (k, a) in w.actors.iter_mut().enumerate().filter(|(_, a)| a.id != 0) {
            (a.x, a.z, a.inv) = if k == i { (w.cam + 320.0, 60.0, 0) } else { (w.cam + 80.0, 8.0, 0) };
        }
        let (x, z, hp) = (w.actors[i].x, w.actors[i].z, w.actors[i].hp);
        w.things.push(Thing { id: 9001, item: "keg".into(), x: x - 60.0, z, vx: 3.4, uses: 3, team: haymaker_core::sluice::ADRIFT, ..Thing::default() });
        let mut flew = false;
        for _ in 0..30 {
            tick(&mut w);
            flew |= w.actors[i].st == St::Fly;
        }
        assert!(flew && w.actors[i].hp < hp, "hero: {hero}");
        assert!(w.things.iter().any(|t| t.id == 9001 && !t.gone && t.uses == 2), "it stopped at the first");
    }
}

/// Of two entries by one name one would be lost, and nobody would hear of it.
#[test]
fn nothing_is_called_the_same_twice() {
    let e = haymaker_forge::clip::parse_jsonc("{\"a\":1, // one\n\"b\":{\"c\":1,\"c\":2}}").unwrap_err();
    assert!(e.contains("two called \"c\"") && e.contains("line 2"), "{e}");
}

/// What hangs over the street comes down on whoever is under it, when somebody
/// hits the winch; people slip on it afterwards, and against a boss there is
/// another.
#[test]
fn half_a_ton_of_mackerel() {
    use haymaker_core::hoist::Load;
    let c = game();
    let mut w = world(&c, "fishmarket", &["rook"], 5);
    let n = 1;
    Rc::make_mut(&mut w.run.def).hoists[n].again = 300;
    let h = w.run.def.hoists[n].clone();
    w.skip(2);
    w.calm = true;
    for _ in 0..400 {
        tick(&mut w);
        w.actors[0].hp = w.actors[0].max_hp;
    }
    let at = w.slung(n, 1.0).unwrap().0;
    assert!((at - h.x).abs() <= h.swing + 1.0);
    w.actors[0].x = h.winch[0] - 40.0;
    let gang: Vec<usize> = (0..w.actors.len()).filter(|i| w.actors[*i].id != 0 && w.actors[*i].team == 1 && w.actors[*i].alive()).collect();
    assert!(gang.len() >= 2);
    let k = w.props.iter().position(|p| p.item == h.item && (p.x - h.winch[0]).abs() < 1.0).expect("no winch");
    w.hurt_prop(k, 5.0, 20.0);
    assert_eq!(w.run.rigs[n].load, Load::Falls);
    let (mut fell, mut ticks) = (0, 0);
    while w.run.rigs[n].load == Load::Falls {
        for (j, i) in gang.iter().enumerate() {
            let a = &mut w.actors[*i];
            (a.st, a.x, a.z, a.y, a.inv) = (St::Idle, w.run.rigs[n].x + if j == 0 { 0.0 } else { h.r * 4.0 }, h.z, 0.0, 0);
        }
        ticks += 1;
        for e in tick(&mut w).iter() {
            if let Ev::Dropped { got, .. } = e {
                fell += got;
            }
        }
    }
    assert!((12..40).contains(&ticks), "{ticks} ticks in the air");
    assert_eq!(fell, 1, "it came down on one of them");
    assert!(w.props.iter().any(|p| p.item == h.item && !p.gone && p.x == h.winch[0]), "the winch is made of iron");
    // Nothing on the hook: nothing comes of hitting it.
    w.hurt_prop(k.min(w.props.len() - 1), 5.0, 20.0);
    assert_eq!(w.run.rigs[n].load, Load::Lies);
    for _ in 0..h.again + 2 {
        tick(&mut w);
    }
    assert_eq!(w.run.rigs[n].load, Load::Up);
}

/// Where a blow lands says what it looks like, and the third without a pause
/// finds nobody at home.
#[test]
fn a_blow_is_taken_where_it_lands() {
    use haymaker_core::data::{Hit, Joint};
    let c = game();
    let mut w = world(&c, "fishmarket", &["rook"], 5);
    for _ in 0..60 {
        tick(&mut w);
    }
    w.skip(0);
    for _ in 0..200 {
        tick(&mut w);
    }
    let i = w.actors.iter().position(|a| a.id != 0 && a.team == 1 && a.alive() && w.kits[a.kit].id == "grit").expect("no grit");
    let tall = w.kits[w.actors[i].kit].tall;
    let mut take = |up: f32, joint: haymaker_core::data::Joint, fresh: bool| {
        let mut v = std::mem::take(&mut w.actors[i]);
        if fresh {
            v.st = St::Idle;
        }
        (v.hp, v.y, v.stop) = (v.max_hp, 0.0, 0);
        let at = (v.x, up * tall, v.z);
        w.wound(&mut v, &Hit { joint, stun: 14, ..Hit::default() }, 2.0, 1.0, 0, 0, at);
        let name = w.kits[v.kit].clips[v.clip].name.clone();
        w.actors[i] = v;
        name
    };
    assert_eq!(take(0.2, Joint::FootR, true), "hit_leg");
    assert_eq!(take(0.45, Joint::HandR, true), "hit_low");
    assert_eq!(take(0.9, Joint::KneeR, true), "hit_up");
    assert_eq!(take(0.9, Joint::HandR, true), "hit_high");
    take(0.9, Joint::HandR, false);
    assert_eq!(take(0.9, Joint::HandR, false), "hit_out");
}

/// A deck on ropes: it goes down where people stand, and once one of them has
/// gone, whoever is on their back goes over the edge without being touched.
#[test]
fn a_rope_goes() {
    let c = game();
    // A few nights, and in each of them somebody is on their back when it goes.
    let mut over = 0;
    for seed in 5..11 {
    let mut w = world(&c, "tower", &["rook"], seed);
    w.skip(1);
    for _ in 0..240 {
        tick(&mut w);
    }
    assert!(w.lean(1.0).abs() < 7.0 * 0.7, "too far over: {}", w.lean(1.0));
    w.tough = true;
    w.raise("snap");
    let mut most = 0.0f32;
    let mut laid = false;
    for _ in 0..420 {
        let l = w.lean(1.0);
        if !laid && l.abs() > 5.0 {
            let (lo, hi) = w.run.rim();
            if let Some(f) = w.actors.iter_mut().find(|f| f.id != 0 && f.team == 1 && f.alive() && f.y <= 0.0 && !f.lost) {
                (f.st, f.t, f.stop, f.vx) = (St::Down, 0, 0, 0.0);
                f.x = if l > 0.0 { hi - 30.0 } else { lo + 30.0 };
                laid = true;
            }
        }
        over += tick(&mut w).iter().filter(|e| matches!(e, Ev::Overboard(_))).count();
        most = most.max(w.lean(1.0).abs());
    }
    assert!(most > 4.5, "one rope less and it hangs straight: {most}");
    let (lo, hi) = w.run.rim();
    assert!(w.heroes().all(|h| h.x >= lo - 0.1 && h.x <= hi + 0.1), "a hero went with them");
    }
    assert!(over > 2, "hardly anybody went: {over}");
}

/// Two heroes on one jaw are worth more than two heroes.
#[test]
fn two_blows_at_once_are_one_big_one() {
    use haymaker_core::data::Hit;
    let c = game();
    let mut w = world(&c, "fishmarket", &["rook", "juno"], 5);
    w.skip(0);
    for _ in 0..260 {
        tick(&mut w);
    }
    let i = w.actors.iter().position(|a| a.id != 0 && a.team == 1 && a.alive() && w.kits[a.kit].id == "grit").expect("no grit");
    let ids: Vec<u32> = w.actors.iter().filter(|a| a.team == 0).map(|a| a.id).collect();
    let mut both = |gap: u64, second: usize, dir: f32| {
        let mut v = std::mem::take(&mut w.actors[i]);
        w.tick += 1000;
        for (n, d) in [(0, 1.0), (second, dir)] {
            (v.hp, v.y, v.stop, v.st) = (v.max_hp, 0.0, 0, St::Idle);
            let at = (v.x, 100.0, v.z);
            w.wound(&mut v, &Hit::default(), 6.0, d, ids[n], 0, at);
            w.tick += gap;
        }
        let r = (v.max_hp - v.hp, v.st);
        w.actors[i] = v;
        r
    };
    assert_eq!(both(5, 1, 1.0), (6.0 * c.0.tuning.duet.dmg, St::Fly));
    assert_eq!(both(5, 1, -1.0).1, St::Fly);
    assert_eq!(both(60, 1, 1.0), (6.0, St::Hit), "too late");
    assert_eq!(both(5, 0, 1.0), (6.0, St::Hit), "one hero alone");
}

/// Whoever goes along gets there, keeps near, and holds nobody up.
#[test]
fn a_partner_goes_all_the_way() {
    use haymaker_core::{bot::Bot, stage::Phase};
    let c = game();
    for (a, b) in [("rook", "juno"), ("bosun", "marlowe")] {
        let mut w = world(&c, "tram", &[a, b], 3);
        let (mut p, mut q) = (Bot::new(0.6), Bot::pal(0.72));
        let mut t = 0;
        while w.run.phase != Phase::Done && !w.run.over {
            let i = [p.play(&w, 0), q.play(&w, 1)];
            w.step(&i);
            (w.paused, t) = (false, t + 1);
            assert!(t < 60 * 60 * 5, "{a} and {b} are stuck at {:?} {}", w.run.phase, w.cam);
        }
        assert!(!w.run.over);
        assert!(w.actors.iter().any(|h| h.player == Some(1) && h.kos > 2), "{b} only watched");
    }
}

/// Whoever is beaten and has not come down yet pays for every blow more, and
/// goes a long way with the last of them.
#[test]
fn a_beaten_man_in_the_air_is_worth_something() {
    use haymaker_core::data::Hit;
    let c = game();
    let s = c.0.tuning.spite.clone();
    let mut w = world(&c, "fishmarket", &["rook"], 5);
    w.skip(0);
    for _ in 0..260 {
        tick(&mut w);
    }
    let i = w.actors.iter().position(|a| a.id != 0 && a.team == 1 && a.alive() && w.kits[a.kit].id == "grit").expect("no grit");
    let me = w.actors.iter().position(|a| a.team == 0).unwrap();
    let id = w.actors[me].id;
    let mut v = std::mem::take(&mut w.actors[i]);
    (v.hp, v.y, v.st, v.stop) = (0.0, 90.0, St::Fly, 0);
    let mut won = vec![];
    for _ in 0..s.blows + 1 {
        w.tick += 12;
        (v.y, v.st) = (90.0, St::Fly);
        let was = w.actors[me].score;
        let at = (v.x, 90.0, v.z);
        w.wound(&mut v, &Hit::default(), 1.0, 1.0, id, 0, at);
        won.push(w.actors[me].score - was);
        if won.len() as u32 == s.blows {
            assert!(v.vx > 10.0, "he only went {}", v.vx);
        }
    }
    assert!(won[0] >= s.pay && won[1] >= 2 * s.pay && won[3] >= s.last && won[4] < s.pay, "{won:?}");
    assert!(w.things.iter().any(|t| t.item == s.drop));
}


/// Four punches on somebody who stands still are four hits, from wherever the
/// first of them lands.
#[test]
fn a_chain_goes_after_whoever_it_sends_back() {
    let c = game();
    for hero in ["rook", "juno", "bosun", "marlowe"] {
        for from in (34..=124).step_by(6) {
            let mut w = world(&c, "fishmarket", &[hero], 5);
            (w.calm, w.still) = (true, true);
            for _ in 0..180 {
                w.step(&[Input::default()]);
            }
            w.props.clear();
            let (x, z, face) = w.heroes().next().map(|a| (a.x, a.z, a.face)).unwrap();
            let id = w.spawn(&Spawn { who: "grit".into(), ..Default::default() });
            let i = w.find(id).unwrap();
            let f = &mut w.actors[i];
            (f.x, f.z, f.y, f.face, f.st, f.hp) = (x + face * from as f32, z, 0.0, -face, St::Idle, 900.0);
            let (mut hp, mut hits) = (900.0, 0);
            for t in 0..75 {
                let on = t % 15 == 0 && t < 60;
                w.step(&[Input { held: if on { btn::HIT } else { 0 }, pressed: if on { btn::HIT } else { 0 } }]);
                let now = w.find(id).map_or(0.0, |i| w.actors[i].hp);
                hits += (now < hp - 0.01) as u32;
                hp = now;
            }
            assert!(hits >= 4 || from > 110, "{hero} from {from}: {hits} hits");
        }
    }
}

/// Whoever is hauled in on a line arrives, no matter who stands in the way.
#[test]
fn a_hook_is_not_held_up() {
    let c = game();
    let mut w = world(&c, "fishmarket", &["marlowe"], 5);
    (w.calm, w.still) = (true, true);
    for _ in 0..180 {
        w.step(&[Input::default()]);
    }
    let (x, z) = w.heroes().next().map(|a| (a.x, a.z)).unwrap();
    let put = |w: &mut World, who: &str, at: f32| {
        let id = w.spawn(&Spawn { who: who.into(), ..Default::default() });
        let i = w.find(id).unwrap();
        let f = &mut w.actors[i];
        (f.x, f.z, f.y, f.face, f.st, f.hp) = (at, z, 0.0, -1.0, St::Idle, 900.0);
        id
    };
    let gaff = put(&mut w, "gaff", x + 230.0);
    let i = w.find(gaff).unwrap();
    let mut a = std::mem::take(&mut w.actors[i]);
    assert!(w.start(&mut a, "cast"));
    w.actors[i] = a;
    let (mut hooked, mut came) = (0, f32::MAX);
    for _ in 0..150 {
        w.step(&[Input::default()]);
        let h = w.heroes().next().unwrap();
        if h.st == St::Stun {
            hooked += 1;
            if hooked == 1 {
                let at = h.x + 50.0;
                put(&mut w, "grit", at);
            }
        } else if hooked > 0 {
            came = (w.actors[w.find(gaff).unwrap()].x - h.x).abs();
            break;
        }
    }
    assert!(hooked > 0, "it never bit");
    // With nobody in the way it is 74.
    assert!(came < 85.0, "still {came} off after {hooked} ticks on the line");
}

/// Whoever stands near a super is in it: nobody goes down before the last blow,
/// and the last blow finds everybody.
#[test]
fn a_super_has_everybody_in_it() {
    let c = game();
    let mut w = world(&c, "fishmarket", &["rook"], 5);
    (w.calm, w.still) = (true, true);
    for _ in 0..180 {
        w.step(&[Input::default()]);
    }
    let (x, z) = w.heroes().next().map(|a| (a.x, a.z)).unwrap();
    let mut gang = vec![];
    for (off, hp) in [(50.0, 9.0), (90.0, 30.0), (130.0, 9.0), (-80.0, 9.0)] {
        let id = w.spawn(&Spawn { who: "grit".into(), ..Default::default() });
        let i = w.find(id).unwrap();
        let f = &mut w.actors[i];
        (f.x, f.z, f.y, f.st, f.hp) = (x + off, z, 0.0, St::Idle, hp);
        gang.push(id);
    }
    let i = w.actors.iter().position(|a| a.team == 0).unwrap();
    let mut a = std::mem::take(&mut w.actors[i]);
    (a.face, a.meter) = (1.0, 100.0);
    assert!(w.start(&mut a, "lastround"));
    w.actors[i] = a;
    let mut reeled = [0; 4];
    for _ in 0..400 {
        w.step(&[Input::default()]);
        let h = w.heroes().next().unwrap();
        if h.st != St::Attack {
            break;
        }
        for (n, id) in gang.iter().enumerate() {
            let f = w.find(*id).map(|i| &w.actors[i]);
            if h.ct < 90.0 {
                let f = f.expect("gone before the count was over");
                assert!(f.hp > 0.0 && f.y <= 0.0, "number {n} went down at {}", h.ct);
                reeled[n] += (f.st == St::Hit) as u32;
            } else if h.ct > 100.0 {
                assert!(f.is_none_or(|f| f.hp <= 0.0 || f.st == St::Fly), "number {n} was left out of it");
            }
        }
    }
    assert!(reeled.iter().all(|n| *n > 30), "somebody only looked on: {reeled:?}");
}

/// A fight does not die with its last man: he comes at once, from wherever he
/// was, whether the hero does anything or not, and he keeps coming.
#[test]
fn the_last_man_does_not_wait() {
    let c = game();
    let mut late = vec![];
    for who in ["grit", "slick", "siren", "hatch", "ballast"] {
        for (seed, from) in [(1, 90.0), (2, 150.0), (3, -120.0), (4, 200.0), (5, -190.0)] {
            // Three of them, as a fight would have it, and two go down.
            let mut w = world(&c, "fishmarket", &["rook"], seed);
            for _ in 0..180 {
                w.step(&[Input::default()]);
            }
            w.skip(0);
            Rc::make_mut(&mut w.run.def).encounters[0].waves = vec![vec![Spawn::default(); 3]];
            (w.run.phase, w.run.wave, w.run.t) = (Phase::Fight, 1, 0);
            w.actors[0].x = w.cam + 320.0;
            let (x, z) = (w.actors[0].x, w.actors[0].z);
            let ids: Vec<u32> = [from, 150.0, -150.0]
                .iter()
                .map(|off| {
                    let id = w.spawn(&Spawn { who: who.into(), ..Default::default() });
                    let i = w.find(id).unwrap();
                    let f = &mut w.actors[i];
                    (f.x, f.z, f.y, f.st) = (x + off, z + 20.0, 0.0, St::Idle);
                    id
                })
                .collect();
            for _ in 0..40 {
                w.step(&[Input::default()]);
                w.actors[0].hp = w.actors[0].max_hp;
            }
            for id in &ids[1..] {
                let i = w.find(*id).unwrap();
                (w.actors[i].hp, w.actors[i].gone) = (0.0, true);
            }
            let (mut quiet, mut worst) = (0, 0);
            for _ in 0..400 {
                w.step(&[Input::default()]);
                w.events.clear();
                let (h, Some(i)) = (&w.actors[0], w.find(ids[0])) else { break };
                // While the hero lies there nobody hits him, and rightly so.
                let open = !matches!(h.st, St::Down | St::GetUp | St::Fly | St::Hit | St::Dead);
                quiet = if w.actors[i].st == St::Attack { 0 } else { quiet + open as u32 };
                worst = worst.max(quiet);
                w.actors[0].hp = w.actors[0].max_hp;
            }
            if worst > 34 {
                late.push(format!("{who} from {from}: {worst} ticks"));
            }
        }
    }
    assert!(late.is_empty(), "{late:#?}");
}

/// Whoever takes a blow on a shield goes back with it: about fifteen units, with
/// both of them frozen for a moment; the shield stays up; and the next blow of
/// the chain still finds him.
#[test]
fn a_blocked_blow_moves_the_man() {
    let c = game();
    for hero in heroes(&c.0) {
        let mut w = world(&c, "fishmarket", &[&hero], 5);
        (w.calm, w.still) = (true, true);
        for _ in 0..180 {
            w.step(&[Input::default()]);
        }
        let (x, z) = (w.actors[0].x, w.actors[0].z);
        let id = w.spawn(&Spawn { who: "hatch".into(), ..Default::default() });
        let i = w.find(id).unwrap();
        let f = &mut w.actors[i];
        (f.x, f.z, f.y, f.face, f.st) = (x + 74.0, z, 0.0, -1.0, St::Idle);
        w.actors[0].face = 1.0;
        let (mut full, mut from, mut met, mut held, mut moved, mut seen) = (w.actors[i].guard, 0.0, 0, 0, 0.0f32, 0);
        for t in 0..160 {
            let key = if t % 9 == 0 { btn::HIT } else { 0 };
            w.step(&[Input { held: key, pressed: key }]);
            let i = w.find(id).unwrap();
            let f = &w.actors[i];
            if f.guard < full {
                (full, met) = (f.guard, met + 1);
                if met == 1 {
                    from = f.x;
                    held = f.stop.min(w.actors[0].stop);
                }
            }
            if met == 1 {
                moved = moved.max(f.x - from);
                seen += (w.kits[f.kit].clips[f.clip].name == "blocked") as u32;
            }
            if f.st == St::Stun {
                break;
            }
        }
        assert!(met >= 2, "{hero}: one blow on the shield and the next found nothing");
        assert!((3..=5).contains(&held), "{hero}: they stood still for {held}");
        assert!((10.0..34.0).contains(&moved), "{hero}: sent him back {moved}");
        assert!(seen >= 8, "{hero}: the shield is seen to give for {seen} ticks");
    }
}

/// People are not a heap: hardly ever do two of them stand, reel or get up on the
/// same spot, and never do more than two go for one hero.
#[test]
fn nobody_shares_a_spot() {
    let c = game();
    let (mut ticks, mut lumps, mut three) = (0, 0, 0);
    for (n, stage) in ["fishmarket", "cannery", "mermaid", "tram", "undercroft"].into_iter().enumerate() {
        for hero in heroes(&c.0) {
            let mut w = world(&c, stage, &[&hero], 40 + n as u64);
            w.actors[0].lives = 9;
            let mut b = Bot::new(0.6);
            while w.run.phase != Phase::Done && !w.run.over && w.tick < 60 * 60 * 3 {
                let i = b.play(&w, 0);
                w.step(&[i]);
                w.paused = false;
                w.events.clear();
                if w.run.phase != Phase::Fight || w.hush > 0 {
                    continue;
                }
                ticks += 1;
                let here: Vec<_> = w.foes().filter(|f| f.y <= 4.0 && f.fade < 0.3 && !matches!(f.st, St::Enter | St::Tinned | St::Thrown)).collect();
                lumps += (0..here.len()).any(|i| (0..i).any(|k| (here[i].x - here[k].x).abs() < 34.0 && (here[i].z - here[k].z).abs() < 14.0)) as u32;
                three += (w.foes().filter(|f| f.st == St::Attack && !f.boss).count() > 2) as u32;
            }
        }
    }
    // It was 4.3 in a hundred.
    let share = lumps as f32 / ticks as f32 * 100.0;
    assert!(share < 2.8, "two of them stand on one spot {share:.1}% of the time");
    assert!((three as f32) < ticks as f32 * 0.002, "three at once for {three} of {ticks} ticks");
}

/// Big Moe says who he is: a blow that is announced, within a second of the bell.
/// He is not beaten in one go, and whoever breaks his guard is answered.
#[test]
fn a_boss_has_a_say() {
    let c = game();
    let bell = |hero: &str, seed: u64| {
        let mut w = world(&c, "fishmarket", &[hero], seed);
        let n = w.run.def.encounters.iter().position(|e| e.boss).unwrap();
        w.skip(n);
        for _ in 0..1200 {
            w.step(&[Input::default()]);
            w.paused = false;
            if w.run.speak.is_empty() && w.foes().any(|f| f.boss && f.st != St::Enter) {
                break;
            }
        }
        w.events.clear();
        w
    };
    for (hero, seed) in heroes(&c.0).iter().zip(3..) {
        let mut w = bell(hero, seed);
        let boss = w.foes().find(|f| f.boss).unwrap().id;
        let told = (0..60).any(|_| {
            w.step(&[Input::default()]);
            std::mem::take(&mut w.events).iter().any(|e| matches!(e, sim::Ev::Tell(id) if *id == boss))
        });
        assert!(told, "{hero}: a second gone, and not a word from him");
    }
    // Everything anybody has, without a pause: how far down in one go?
    let mut w = bell("rook", 9);
    let boss = w.foes().find(|f| f.boss).unwrap().id;
    let blow = Hit { dmg: 20.0, react: haymaker_core::data::React::Launch, lift: 5.0, push: 1.0, stop: 0, ..Hit::default() };
    let (mut last, mut worst, mut answers) = (1.0, 0.0f32, 0);
    let mut was = St::Idle;
    for t in 0..3000 {
        w.step(&[Input::default()]);
        w.actors[0].hp = w.actors[0].max_hp;
        let Some(i) = w.find(boss).filter(|i| w.actors[*i].alive()) else { break };
        if t % 8 == 0 && w.actors[i].hittable() && w.actors[i].st != St::Down {
            let mut v = std::mem::take(&mut w.actors[i]);
            let (id, at) = (w.actors[0].id, (v.x, v.y + 60.0, v.z));
            w.wound(&mut v, &blow, 20.0, 1.0, id, 0, at);
            w.actors[i] = v;
        }
        let f = &w.actors[i];
        let hp = f.hp / f.max_hp;
        if f.st == St::Attack && was != St::Attack {
            (last, answers) = (hp, answers + 1);
        }
        was = f.st;
        worst = worst.max(last - hp);
    }
    assert!(worst < 0.36, "{:.0}% of him gone without an answer", worst * 100.0);
    assert!(answers >= 3, "he answered {answers} times");
}
