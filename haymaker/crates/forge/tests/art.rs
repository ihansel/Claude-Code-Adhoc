//! What must hold for anything the art department turns out, whoever ordered it.

use haymaker_forge::anim::compile;
use haymaker_forge::body::{chains, sculpt};
use haymaker_forge::clip::{parse_jsonc, Library};
use haymaker_forge::look::Look;
use haymaker_forge::math::*;
use haymaker_forge::mesh::{net, pack_n, Mesh, Vtx};
use haymaker_forge::rig::*;
use haymaker_forge::scenery::{self, Way};
use haymaker_forge::sets::{kits, Piece};
use haymaker_forge::skin::{Bind, MAX};
use haymaker_forge::thin::{thin, Limits};
use haymaker_forge::{props, Model};
use serde_json::json;
use std::collections::HashMap;

fn sound(m: &Mesh, what: &str) {
    assert!(m.i.len() >= 3 && m.i.len() % 3 == 0, "{what}: nothing to see");
    assert!(m.i.iter().all(|i| (*i as usize) < m.v.len()), "{what}: a triangle without a corner");
    assert!(m.cuts.windows(2).all(|c| c[0] <= c[1]) && m.cuts.iter().all(|c| *c as usize <= m.i.len()), "{what}: levels out of order");
    for v in &m.v {
        assert!(v.p.iter().all(|x| x.is_finite() && x.abs() < 60.0), "{what}: a corner at {:?}", v.p);
        let n = v3(v.n[0] as f32, v.n[1] as f32, v.n[2] as f32).len();
        assert!((100.0..135.0).contains(&n), "{what}: a normal {n} long");
    }
}
/// Round a closed surface every edge is walked as often one way as the other.
fn holes(idx: &[u32]) -> usize {
    let mut n: HashMap<(u32, u32), i32> = HashMap::new();
    for t in idx.chunks(3) {
        for (a, b) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
            *n.entry((a.min(b), a.max(b))).or_default() += if a < b { 1 } else { -1 };
        }
    }
    n.values().filter(|n| **n != 0).count()
}
fn look(v: serde_json::Value) -> Look {
    serde_json::from_value(v).unwrap()
}
/// Somebody in most of what there is to wear, and somebody in armour.
fn cast() -> [Look; 3] {
    [
        look(json!({"top":"tee","over":"jacket","hair":"slicked","face":["stubble"],"gear":["belt"]})),
        look(json!({"build":{"height":2.1,"belly":0.8,"arm_len":1.15,"head":0.8},"top":"mail","over":"tabard","hat":"greathelm","gear":["coif","cape","roundshield","greaves","scabbard","pale"]})),
        look(json!({"build":{"height":1.4,"bust":0.5,"leg_len":0.8},"top":"mail","over":"breastplate","hat":"crown","hair":"long","gear":["cape","shield","plume"]})),
    ]
}

#[test]
fn every_thing_and_every_kit_is_there() {
    for m in props::MODELS {
        sound(&scenery::mesh(&props::parts(m), Way { row: 0, px: props::fine(m), wall: false, thing: true }), m);
    }
    // Nothing yet, which is what a wall is while somebody is writing it.
    let bare: Piece = serde_json::from_value(json!({"kit":"made","x":0,"w":300})).unwrap();
    assert!(scenery::piece(&bare, 0).i.is_empty());
    for k in kits().into_iter().filter(|k| *k != "made").chain(["skyline", "rooftops", "harbor", "hills", "keep"]) {
        let p: Piece = serde_json::from_value(json!({"kit":k,"x":0,"w":300,"height":120})).unwrap();
        sound(&scenery::piece(&p, 0), k);
    }
}

#[test]
fn a_net_is_closed_and_thinning_keeps_it_so() {
    let mut seen = 0;
    for l in cast() {
        let bind = Bind { fist: l.fists(), ..Bind::new(&l.build, chains(&l)) };
        for (i, p) in sculpt(&l, &bind.skel, &bind.chains).iter().enumerate() {
            let (pos, nor, idx, ..) = net(p, p.cell * 1.5);
            assert!(pos.iter().chain(&nor).all(|v| v.x.is_finite() && v.y.is_finite() && v.z.is_finite()), "part {i} is broken");
            assert_eq!(holes(&idx), 0, "part {i} (material {}, group {}) has a hole in it", p.mat, p.line_group);
            let v = pos.iter().zip(&nor).map(|(p, n)| {
                let [x, y, z] = pack_n(*n);
                Vtx { p: [p.x, p.y, p.z], n: [x, y, z, 0], f: [x, y, z, 127], ..Default::default() }
            });
            let mut m = Mesh { v: v.collect(), i: idx, cuts: vec![] };
            let was = m.i.len();
            thin(&mut m, Limits { drift: 0.0005, edge: 0.05, turn: 0.9, fuss: 1.0 });
            assert_eq!(holes(&m.i), 0, "part {i} was torn");
            seen += (m.i.len() < was) as i32;
        }
    }
    assert!(seen > 60, "only {seen} parts had anything to spare");
}

#[test]
fn a_body_hangs_on_its_bones() {
    for l in cast() {
        let m = Model::new(&l, 1.5);
        sound(&m.mesh, &l.over);
        assert!(m.bind.count() <= MAX, "{} bones", m.bind.count());
        for v in &m.mesh.v {
            assert_eq!(v.w.iter().map(|w| *w as u32).sum::<u32>(), 255, "weights of a corner at {:?}", v.p);
            assert!(v.b.iter().zip(v.w).all(|(b, w)| w == 0 || (*b as usize) < m.bind.count()));
        }
    }
}

/// Whatever a clip asks for, arms and legs stay as long as they are.
#[test]
fn no_pose_stretches_a_limb() {
    let mut r = Rng::new(7);
    for l in cast() {
        let b = &l.build;
        let rest = solve(b, &bind_pose());
        let long = |l: &Limb| ((l.b - l.a).len(), (l.c - l.b).len());
        for turn in 0..400 {
            let mut p = Pose::default();
            for (name, at, n) in CHANNELS {
                let wide = match *name { "r" | "pel" | "ch" | "hd" | "tr" | "tl" | "wp" | "wr" | "wl" => 200.0, "sq" => 0.0, _ => 1.6 };
                // The rod is let out and turned on every other pose only.
                let wide = if *name == "rod" { if turn % 2 == 0 { 0.0 } else { 0.9 } } else { wide };
                (*at..at + n).for_each(|i| p.0[i] += r.range(-wide, wide));
            }
            let k = solve(b, &p);
            for (now, was) in [(k.arm_r, rest.arm_r), (k.arm_l, rest.arm_l), (k.leg_r, rest.leg_r), (k.leg_l, rest.leg_l)] {
                let ((a, c), (u, f)) = (long(&now), long(&was));
                assert!((a - u).abs() < 0.004 && (c - f).abs() < 0.004, "pose {turn}: {a} {c}, not {u} {f}");
            }
            for m in [k.rp, k.rc, k.rh, k.arm_r.end, k.arm_l.end, k.leg_r.end] {
                assert!((m.x.cross(m.y).dot(m.z) - 1.0).abs() < 1e-3, "pose {turn}: a frame is no frame");
            }
        }
    }
    // Nowhere to go, no way to bend: still an answer.
    let (e, w, n) = ik(V3::ZERO, V3::ZERO, 0.3, 0.3, V3::ZERO);
    assert!([e, w, n].iter().all(|v| v.len().is_finite()));
}

#[test]
fn a_clip_starts_where_it_should_and_a_loop_joins_up() {
    let v = parse_jsonc(r#"{
        "poses": {"guard": {"hr":[0.4,0.1,0.2]}, "out": {"hr":[0.95,0.2,0.1]}}, // two are enough
        "clips": {
            "jab": {"keys":[{"p":"guard","d":4},{"p":"out","d":6},{"p":"guard","d":8}]},
            "sway": {"loop":true,"keys":[{"p":"guard","d":10},{"p":"out","d":10},{"p":"guard","hip":[0,0.9,0],"d":10}]}
        }}"#).unwrap();
    let lib = Library::parse(&v);
    let jab = compile(&lib, "jab").unwrap();
    assert_eq!((jab.p.len(), jab.keys.clone()), (18, vec![0.0, 4.0, 10.0]));
    assert!((jab.p[0].0[18] - 0.4).abs() < 0.02);
    let far = (0..18).max_by(|a, b| jab.p[*a].0[18].total_cmp(&jab.p[*b].0[18])).unwrap();
    assert!((3..=7).contains(&far), "the fist is furthest out at {far}, not when the key says");
    let sway = compile(&lib, "sway").unwrap();
    let step = |a: &Pose, b: &Pose| a.0.iter().zip(&b.0).map(|(a, b)| (a - b).abs()).fold(0.0, f32::max);
    let most = sway.p.windows(2).map(|w| step(&w[0], &w[1])).fold(0.0, f32::max);
    assert!(step(&sway.p[29], &sway.p[0]) <= most * 1.05, "it jumps where it comes round");
    assert!(jab.p.iter().chain(&sway.p).all(|p| p.0.iter().all(|x| x.is_finite())));
    assert!(compile(&lib, "nothing").is_err());
}
