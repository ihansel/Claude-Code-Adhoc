//! Whole-game checks: the shipped data, played headlessly.

use haymaker_core::bot::Bot;
use haymaker_core::kit::Kit;
use haymaker_core::stage::{Entry, Phase};
use haymaker_core::*;
use std::path::Path;
use std::rc::Rc;

fn files() -> Files {
    fn walk(d: &Path, root: &Path, out: &mut Files) {
        for e in std::fs::read_dir(d).unwrap() {
            let p = e.unwrap().path();
            if p.is_dir() {
                walk(&p, root, out)
            } else {
                out.0.insert(p.strip_prefix(root).unwrap().to_string_lossy().replace('\\', "/"), std::fs::read_to_string(&p).unwrap());
            }
        }
    }
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
    let mut f = Files(Default::default());
    walk(&root, &root, &mut f);
    f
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

/// The same seed and the same buttons give the same fight, to the last bit.
#[test]
fn fights_replay_exactly() {
    let c = game();
    let run = |seed: u64| {
        let mut w = world(&c, "fishmarket", &["rook", "juno"], seed);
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
    assert_eq!(run(5), run(5));
    assert_ne!(run(5), run(6));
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
                            assert!(w.tick < 60 * 60 * 8, "{h} is stuck in {st}, seed {seed}, fight {} wave {}", w.run.enc, w.run.wave);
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
    for idle in [false, true] {
        let mut w = world(&c, "parking", &["rook"], 7);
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
        assert_eq!(w.run.won, !idle);
        assert_eq!(shapes.len(), if idle { 1 } else { 4 }, "{shapes:?}");
        assert_eq!(w.actors[0].score >= 10000, !idle);
    }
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

/// Mistakes in a file are refused with its name, not half accepted.
#[test]
fn mistakes_are_named() {
    for (name, from, to) in [
        ("tuning.jsonc", "\"gravity\"", "\"gravitas\""),
        ("fighters/rook.jsonc", "\"hand_r\"", "\"tail\""),
        ("stages/fishmarket.jsonc", "\"who\":\"grit\"", "\"who\":\"nobody\""),
        ("story.jsonc", "\"next\":\"s1\"", "\"nxt\":\"s1\""),
        ("story.jsonc", "\"next\":\"s1\"", "\"next\":\"s99\""),
    ] {
        let mut f = files();
        let t = f.0[name].clone();
        assert!(t.contains(from), "{name} no longer has {from}");
        f.0.insert(name.into(), t.replacen(from, to, 1));
        let e = GameData::load(&f).err().unwrap_or_else(|| panic!("{to} was let into {name}"));
        assert!(e.contains(name.trim_end_matches(".jsonc").rsplit('/').next().unwrap()), "the message should name {name}: {e}");
    }
}
