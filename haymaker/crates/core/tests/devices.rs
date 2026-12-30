//! A second game: a hazard that is nothing but an entry in a file, and a device
//! that is nothing but a row of functions. Neither touches the engine.

use haymaker_core::bot::Bot;
use haymaker_core::data::{Hit, React, Spawn};
use haymaker_core::device::Device;
use haymaker_core::kit::Kit;
use haymaker_core::sim::St;
use haymaker_core::stage::Entry;
use haymaker_core::*;
use serde::Deserialize;
use std::rc::Rc;

/// The shipped files with a stage more, and whatever is laid over them.
fn files(more: &[(&str, &str)]) -> Files {
    let mut f = Files::default();
    for (name, text) in more {
        f.0.insert(name.to_string(), text.to_string());
    }
    f
}
fn world(g: GameData, stage: &str) -> World {
    let kits = Rc::new(g.fighters.iter().map(|(k, f)| Kit::build(k, f, &g.anims).unwrap()).collect());
    World::new(Rc::new(g), kits, stage, &[Entry { fighter: "rook".into(), lives: 3, ..Entry::default() }], 1)
}
/// The kinds that ship, and these.
fn kinds(more: &str) -> String {
    let all = Files::default().0["hazards.jsonc"].clone();
    let end = all.rfind('}').unwrap();
    format!("{},\n{more}\n}}", all[..end].trim_end())
}
/// Puts the hero down somewhere, able to act.
fn stand(w: &mut World, x: f32, z: f32, y: f32) {
    let a = &mut w.actors[0];
    (a.x, a.z, a.y, a.vx, a.vy, a.st, a.inv, a.fried, a.hp) = (x, z, y, 0.0, 0.0, St::Idle, 0, 0, a.max_hp);
}
fn texts(w: &World) -> Vec<String> {
    w.events.iter().filter_map(|e| if let Ev::Text { text, .. } = e { Some(text.clone()) } else { None }).collect()
}
fn heard(w: &World, s: &str) -> bool {
    w.events.iter().any(|e| matches!(e, Ev::Sfx(n, _) if n == s))
}

const LYE: &str = r##"
  "lye": {"warn":30,"top":20,"beat":6,"lift":5,"push":3,"fx":"wet","sfx":"splash","sent":2,"score":700,"word":"PICKLED!","heard":["swell","steam"],"color":"#b6ff3a"},
  "chain": {"way":"sweeps","warn":24,"top":8,"thick":10,"lift":4,"push":2,"fx":"spark","sfx":"hit_metal","heard":["tell","wire"],"call":"DUCK! NO, JUMP!","calls":1,"sight":"line"}"##;

#[test]
fn a_new_hazard_is_only_data() {
    let yard = r#"{"name":"THE YARD","length":1400,"depth":120,"hazards":[{"kind":"lye","x":300,"z":60,"w":100,"d":50,"every":120,"on":40,"dmg":5}]}"#;
    let g = GameData::load(&files(&[("hazards.jsonc", &kinds(LYE)), ("stages/yard.jsonc", yard)])).unwrap();
    let mut w = world(g, "yard");
    w.step(&[]);
    let h = w.run.def.hazards[0].clone();
    assert_eq!(w.kind(&h).name, "lye");
    // It says so for as long as its entry says, and then it bites whoever stands
    // in it; not whoever is above it, and not whoever is beside it.
    for (x, y, hurts) in [(300.0, 0.0, true), (300.0, 30.0, false), (380.0, 0.0, false)] {
        let (mut warned, mut told, mut hit) = (0, false, false);
        while w.peril(&h).on >= 0.0 || w.peril(&h).warn > 0.0 {
            stand(&mut w, 380.0, 60.0, 0.0);
            w.step(&[]);
        }
        for _ in 0..120 {
            stand(&mut w, x, 60.0, y);
            w.events.clear();
            w.step(&[]);
            warned += (w.peril(&h).warn > 0.0) as u32;
            told |= heard(&w, "swell");
            hit |= w.actors[0].hp < w.actors[0].max_hp;
        }
        assert!(told && (29..=30).contains(&warned), "warned for {warned} ticks");
        assert_eq!(hit, hurts, "standing at {x}, {y} up");
    }
    // Knocked into it: twice the price, the word from the file, and the points.
    while w.peril(&h).on != 0.0 {
        stand(&mut w, 500.0, 10.0, 0.0);
        w.step(&[]);
    }
    let id = w.spawn(&Spawn { who: "grit".into(), from: "wait".into(), x: 300.0, z: 60.0, ..Spawn::default() });
    let (k, me, score) = (w.find(id).unwrap(), w.actors[0].id, w.actors[0].score);
    let v = &mut w.actors[k];
    (v.st, v.x, v.y, v.vy, v.vx, v.by) = (St::Fly, 300.0, 30.0, 0.5, 0.5, me);
    w.events.clear();
    w.step(&[]);
    assert!(texts(&w).contains(&"PICKLED!".to_string()), "{:?}", texts(&w));
    assert!(w.actors[0].score >= score + 700);
}

#[test]
fn a_new_hazard_that_moves_is_jumped_by_the_bot() {
    let yard = r#"{"name":"THE YARD","length":1400,"depth":120,"hazards":[{"kind":"chain","x":0,"w":1500,"every":200,"on":110,"dmg":5}]}"#;
    let g = GameData::load(&files(&[("hazards.jsonc", &kinds(LYE)), ("stages/yard.jsonc", yard)])).unwrap();
    let mut w = world(g, "yard");
    let mut b = Bot::new(1.0);
    let (mut calls, mut jumps, mut told) = (0, 0, 0);
    for _ in 0..1200 {
        let i = b.play(&w, 0);
        jumps += (i.pressed & btn::JUMP != 0 && w.creeps(&w.actors[0])) as u32;
        w.step(&[i]);
        told += heard(&w, "tell") as u32;
        calls += texts(&w).iter().filter(|t| t.starts_with("DUCK!")).count();
        w.events.clear();
    }
    assert!(told >= 4 && calls == 1, "it came {told} times and was called out {calls}");
    assert!(jumps >= 3, "the bot jumped {jumps} of {told}");
}

#[test]
fn a_bad_hazard_is_turned_away() {
    let no = |more: &[(&str, &str)], says: &str| {
        let e = GameData::load(&files(more)).err().unwrap_or_else(|| panic!("let in: {says}"));
        assert!(e.contains(says), "{e}");
    };
    no(&[("stages/yard.jsonc", r#"{"hazards":[{"kind":"lava"}]}"#)], "no hazard called \"lava\"");
    no(&[("hazards.jsonc", &kinds(r#""lye":{"lft":3}"#))], "lft");
    no(&[("hazards.jsonc", &kinds(r#""lye":{"heard":["","gurgle"]}"#))], "gurgle");
    no(&[("stages/yard.jsonc", r#"{"devices":{"ball":{}}}"#)], "no device called \"ball\"");
    // One the game does have, but the stage has got it wrong.
    let e = GameData::with(&files(&[("stages/yard.jsonc", r#"{"devices":{"ball":{"evry":3}}}"#)]), &[BALL]).unwrap_err();
    assert!(e.contains("evry"), "{e}");
}

/// A ball on a chain that comes across the street once, when it is told to.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
struct Ball {
    x: f32,
    r: f32,
    dmg: f32,
    tell: u32,
    /// Ticks since it was let go; 0 while it hangs.
    #[serde(skip)]
    t: u32,
    /// Where it is, now and a tick ago: that is for whoever draws it.
    #[serde(skip)]
    z: [f32; 2],
    #[serde(skip)]
    thuds: u32,
}
const BALL: Device = Device {
    name: "ball",
    on: |s| s.devices.contains_key("ball"),
    check: |s, _| s.device::<Ball>("ball").map(|_| ()),
    setup: |w| {
        let b: Ball = w.run.def.device("ball").unwrap_or_default();
        w.run.shelf.put(Ball { z: [-60.0; 2], ..b });
    },
    latch: |w| {
        if let Some(b) = w.run.shelf.get_mut::<Ball>() {
            b.z[0] = b.z[1];
        }
    },
    step: swing,
    cue: |w, f, _| {
        if let Some(b) = w.run.shelf.get_mut::<Ball>().filter(|b| f == "ball" && b.t == 0) {
            b.t = 1;
        }
    },
    thud: |w, _, _| w.run.shelf.get_mut::<Ball>().unwrap().thuds += 1,
    leap: |w, a| w.run.shelf.get::<Ball>().is_some_and(|b| b.t > 0 && b.t < b.tell && b.t + 8 > b.tell && (a.x - b.x).abs() < b.r),
    busy: |w| w.run.shelf.get::<Ball>().is_some_and(|b| b.t > 0),
};
fn swing(w: &mut World) {
    let deep = w.depth();
    let Some(b) = w.run.shelf.get_mut::<Ball>().filter(|b| b.t > 0) else { return };
    b.t += 1;
    if b.t > b.tell {
        b.z[1] += 6.0;
    }
    if b.z[1] > deep + 60.0 {
        (b.t, b.z) = (0, [-60.0; 2]);
    }
    let b = b.clone();
    let hit = Hit { react: React::Launch, lift: 5.0, push: 4.0, stop: 8, fx: "spark".into(), sfx: "hit_heavy".into(), ..Hit::default() };
    for i in 0..w.actors.len() {
        let v = &w.actors[i];
        if v.hittable() && v.st != St::Fly && v.y < 60.0 && (v.x - b.x).abs() < b.r && (v.z - b.z[1]).abs() < 8.0 {
            let mut v = std::mem::take(&mut w.actors[i]);
            let at = (v.x, 60.0, v.z);
            w.wound(&mut v, &hit, b.dmg, 1.0, 0, 9, at);
            w.actors[i] = v;
        }
    }
}

#[test]
fn a_new_device_is_one_table_row() {
    let yard = r#"{"name":"THE YARD","length":1400,"depth":120,"devices":{"ball":{"x":300,"r":30,"dmg":9,"tell":40}}}"#;
    let load = || GameData::with(&files(&[("stages/yard.jsonc", yard)]), &[BALL]).unwrap();
    let play = |cue: bool| {
        let mut w = world(load(), "yard");
        for _ in 0..5 {
            w.step(&[]);
        }
        stand(&mut w, 300.0, 60.0, 0.0);
        if cue {
            w.raise("ball");
        }
        let (mut leaps, mut hash, mut most) = (0, 0u64, 0.0f32);
        for _ in 0..120 {
            leaps += w.leap(&w.actors[0]) as u32;
            w.step(&[]);
            hash = hash.wrapping_mul(31) ^ w.hash();
            most = most.max(w.actors[0].max_hp - w.actors[0].hp);
        }
        (leaps, hash, most, w)
    };
    let (leaps, hash, hurt, w) = play(true);
    assert_eq!(leaps, 7, "it should be possible to see it coming");
    assert!(hurt > 0.0);
    let b = w.run.shelf.get::<Ball>().unwrap();
    assert!(b.t == 0 && b.thuds > 0, "it hangs again, and felt somebody come down: {b:?}");
    assert_eq!(hash, play(true).1, "the same fight twice");
    assert_eq!(play(false).2, 0.0, "nobody let it go");
    // A copy of a run is a copy: what happens to one is nothing to the other.
    let mut copy = w.run.clone();
    copy.shelf.get_mut::<Ball>().unwrap().t = 77;
    assert_eq!(w.run.shelf.get::<Ball>().unwrap().t, 0);
    // And a stage without one never hears of it.
    assert!(world(load(), "fishmarket").run.shelf.get::<Ball>().is_none());
}

/// Between two ticks in which nothing moved there is nothing to see moving: a
/// super stops the water, too.
#[test]
fn the_place_holds_its_breath() {
    let mut w = world(GameData::load(&files(&[])).unwrap(), "undercroft");
    w.raise("sluice");
    while w.front(1.0).is_none() {
        w.step(&[]);
    }
    w.step(&[]);
    assert!(w.front(1.0) != w.front(0.0), "it is on its way");
    let at = w.front(1.0);
    w.hush = 5;
    while w.hush > 0 {
        w.step(&[]);
        assert_eq!((w.front(0.0), w.front(0.5), w.front(1.0)), (at, at, at));
    }
    w.step(&[]);
    assert_eq!(w.front(0.0), at, "and it goes on from where it was");
}
