//! What the engine promises, whatever is played on it: a world is all of the
//! fight, a copy of it is a save, and the same buttons are the same fight.

use haymaker_core::bot::Bot;
use haymaker_core::data::{Hit, Name};
use haymaker_core::kit::Kit;
use haymaker_core::replay::{Act, Replay, MARK};
use haymaker_core::stage::{Entry, Phase};
use haymaker_core::*;
use std::collections::BTreeSet;
use std::rc::Rc;

type Cast = (Rc<GameData>, Rc<Vec<Kit>>);
fn game() -> Cast {
    let g = Rc::new(GameData::load(&Files::default()).unwrap());
    let kits = Rc::new(g.fighters.iter().map(|(k, f)| Kit::build(k, f, &g.anims).unwrap()).collect());
    (g, kits)
}
fn who(names: &[&str]) -> Vec<Entry> {
    names.iter().map(|h| Entry { fighter: h.to_string(), lives: 3, meter: 60.0, ..Entry::default() }).collect()
}
/// Every stage, alone and with somebody.
fn everywhere(c: &Cast) -> Vec<(String, Vec<String>)> {
    let heroes: Vec<_> = c.0.fighters.iter().filter(|(_, f)| f.hero).map(|(k, _)| k.clone()).collect();
    let h = |n: usize| heroes[n % heroes.len()].clone();
    c.0.stages.keys().enumerate().flat_map(|(n, s)| [(s.clone(), vec![h(n)]), (s.clone(), vec![h(n + 1), h(n + 2)])]).collect()
}
/// Plays a stage with bots, and shows every tick to somebody first.
fn play(c: &Cast, stage: &str, names: &[String], most: u64, mut see: impl FnMut(&World, &[Input])) {
    let names: Vec<&str> = names.iter().map(|s| s.as_str()).collect();
    let mut w = World::new(c.0.clone(), c.1.clone(), stage, &who(&names), 11);
    let mut bots: Vec<Bot> = names.iter().map(|_| Bot::new(0.8)).collect();
    while w.run.phase != Phase::Done && !w.run.over && w.tick < most {
        let i: Vec<Input> = bots.iter_mut().enumerate().map(|(n, b)| b.play(&w, n)).collect();
        see(&w, &i);
        w.step(&i);
        w.paused = false;
        w.events.clear();
    }
}

/// Save, play on, load, play the same again: at every place in every stage it
/// is the same fight, down to the last field, and it sounds and looks the same.
#[test]
fn a_copy_is_a_save() {
    /// How far apart the saves are, and how far each is played on.
    const EVERY: u64 = 53;
    const ON: usize = 90;
    let c = game();
    let mut saves = 0;
    for (stage, names) in everywhere(&c) {
        // Worlds saved, and what has happened to the live one since.
        let mut open: Vec<(World, Vec<Vec<Input>>)> = vec![];
        play(&c, &stage, &names, 60 * 60 * 4, |w, i| {
            if open.first().is_some_and(|o| o.1.len() == ON) {
                let (mut back, keys) = open.remove(0);
                let from = back.tick;
                for k in &keys {
                    back.step(k);
                    back.paused = false;
                    back.events.clear();
                }
                assert_eq!((back.hash(), back.digest()), (w.hash(), w.digest()), "{stage} {names:?}: from tick {from} on it is another fight");
                saves += 1;
            }
            if w.tick % EVERY == 0 {
                open.push((w.clone(), vec![]));
            }
            open.iter_mut().for_each(|o| o.1.push(i.to_vec()));
        });
    }
    assert!(saves > 600, "only {saves} saves");
}

/// Two copies do not know of each other, not even of the stage they share.
#[test]
fn a_copy_keeps_to_itself() {
    let c = game();
    let mut w = World::new(c.0.clone(), c.1.clone(), "fishmarket", &who(&["rook"]), 3);
    let (save, digest) = (w.clone(), w.digest());
    let lamps = w.run.def.lamps.len();
    Rc::make_mut(&mut w.run.def).lamps.clear();
    for _ in 0..200 {
        w.step(&[Input { held: btn::RIGHT, pressed: 0 }]);
    }
    assert!(lamps > 0 && save.run.def.lamps.len() == lamps && c.0.stages["fishmarket"].lamps.len() == lamps);
    assert_eq!(save.digest(), digest);
}

/// The number that stands for all of it does: change what no player could see,
/// and it is another one.
#[test]
fn the_digest_sees_everything() {
    let c = game();
    let mut w = World::new(c.0.clone(), c.1.clone(), "cannery", &who(&["juno"]), 3);
    for _ in 0..900 {
        w.step(&[Input { held: btn::RIGHT, pressed: 0 }]);
        w.paused = false;
    }
    assert!(w.actors.len() > 1);
    let change: [(&str, fn(&mut World)); 9] = [
        ("whose turn it is", |w| w.actors[1].mind.cool += 1),
        ("a button remembered", |w| w.actors[0].buf[3] += 1),
        ("who hit whom", |w| w.actors[1].by += 1),
        ("the dice", |w| w.rng.0 ^= 1),
        ("a wave", |w| w.run.wave += 1),
        ("the belts", |w| w.run.works.rest += 1),
        ("the ring", |w| w.awe += 1),
        ("the last end", |w| w.lately.end += 1),
        ("the least of a float", |w| w.actors[0].poise = f32::from_bits(w.actors[0].poise.to_bits() + 1)),
    ];
    for (what, f) in change {
        let mut o = w.clone();
        f(&mut o);
        assert_ne!(o.digest(), w.digest(), "{what} does not count");
    }
    // What is only for whoever looks on does not.
    let mut o = w.clone();
    (o.slow, o.paused) = (o.slow + 9, true);
    o.events.push(Ev::Go);
    assert_eq!(o.digest(), w.digest());
}

/// A fight written down, read back and played is the same fight, with another
/// coin and a second player in the middle of it.
#[test]
fn a_fight_on_paper_is_the_fight() {
    let c = game();
    for (n, (stage, names)) in everywhere(&c).into_iter().enumerate() {
        let names: Vec<&str> = names.iter().map(|s| s.as_str()).collect();
        let (mut r, mut w) = Replay::begin(&c.0, &c.1, &stage, &who(&names), n as u32);
        let mut bots = [Bot::new(0.8), Bot::new(0.5)];
        let mut heard = vec![];
        while r.ticks < 2000 && w.run.phase != Phase::Done {
            if r.ticks == 700 && names.len() == 1 {
                r.act(&mut w, Act::Join(1, who(&["bosun"]).remove(0)));
            }
            if r.ticks == 1100 {
                r.act(&mut w, Act::Revive(4));
            }
            let two = w.actors.iter().filter(|a| a.player.is_some()).count();
            let i: Vec<Input> = bots[..two].iter_mut().enumerate().map(|(n, b)| b.play(&w, n)).collect();
            r.step(&mut w, &i);
            heard.push(w.hash());
            w.paused = false;
            w.events.clear();
        }
        r.end(&w);
        assert_eq!(r.marks.len() as u64, r.ticks.div_ceil(MARK));
        let text = serde_json::to_string(&r).unwrap();
        assert!(text.len() < 8000, "{stage}: {} bytes", text.len());
        let back: Replay = serde_json::from_str(&text).unwrap();
        let mut again = vec![];
        let end = back.play(&c.0, &c.1, |w| again.push(w.hash())).unwrap_or_else(|t| panic!("{stage}: not the same by tick {t}"));
        assert_eq!((heard, w.digest()), (again, end.digest()), "{stage}");
        // And one that is not says so, at the first mark.
        assert_eq!(Replay { seed: back.seed + 1, ..back }.play(&c.0, &c.1, |_| {}).err(), Some(MARK));
    }
}

/// Between two ticks everybody is in their place, once, and nobody is nowhere.
#[test]
fn nobody_is_lost_between_ticks() {
    let c = game();
    for (stage, names) in everywhere(&c) {
        play(&c, &stage, &names, 60 * 60 * 4, |w, _| {
            let ids: BTreeSet<u32> = w.actors.iter().map(|a| a.id).chain(w.things.iter().map(|t| t.id)).chain(w.props.iter().map(|t| t.id)).collect();
            assert!(!ids.contains(&0), "{stage} {}: an empty place is left", w.tick);
            assert_eq!(ids.len(), w.actors.len() + w.things.len() + w.props.len(), "{stage} {}: one number twice", w.tick);
            for a in &w.actors {
                assert!([a.x, a.y, a.z, a.vx, a.vy, a.vz, a.hp, a.ct, a.poise, a.meter].iter().all(|v| v.is_finite()), "{stage} {}: {a:?}", w.tick);
                assert!(a.hp <= a.max_hp && a.green >= 0.0 && (0.0..=100.0).contains(&a.meter), "{stage} {}: {a:?}", w.tick);
                assert!(a.clip < w.kits[a.kit].clips.len() && a.mv < w.kits[a.kit].moves.len().max(1));
            }
        });
    }
}

/// A name is a string to everybody but the heap.
#[test]
fn a_name_is_a_word() {
    let a: Name = serde_json::from_str("\"net_float\"").unwrap();
    let b = Name::of(&["net", "float"].join("_"));
    assert_eq!(a, b);
    assert_eq!(a.as_str().as_ptr(), b.as_str().as_ptr(), "learnt twice");
    assert_eq!((format!("{a:?} {a}"), serde_json::to_string(&a).unwrap()), ("\"net_float\" net_float".into(), "\"net_float\"".into()));
    assert!(a == "net_float" && a == "net_float".to_string() && Name::default().is_empty());
    // Written in the code or read from a file, a hit is the same hit.
    let h: Hit = serde_json::from_str("{}").unwrap();
    assert_eq!((h, format!("{h:?}")), (Hit::PLAIN, format!("{:?}", Hit::default())));
}
