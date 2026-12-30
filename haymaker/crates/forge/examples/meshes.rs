//! Fingerprints of everything the art department makes for the game in data/:
//! a line for each fighter, thing and piece of scenery with a hash of its
//! vertices, triangles and levels. Save them, change the sculptor, compare.
//!
//!     cargo run --profile quick -p haymaker-forge --example meshes > before
//!     cargo run --profile quick -p haymaker-forge --example meshes ../before
//!
//! Times go to the error stream, so that two runs of the same art are the
//! same file. Told which file to compare with, it prints only what differs.

use haymaker_core::data::{Files, GameData};
use haymaker_forge::look::Look;
use haymaker_forge::mesh::Mesh;
use haymaker_forge::scenery::{self, Way};
use haymaker_forge::{props, sets, Model};
use std::collections::BTreeSet;
use std::path::Path;
use std::sync::Mutex;
use std::time::{Duration, Instant};

fn walk(d: &Path, root: &Path, out: &mut Files) {
    for e in std::fs::read_dir(d).unwrap() {
        let p = e.unwrap().path();
        if p.is_dir() {
            walk(&p, root, out);
        } else {
            out.0.insert(p.strip_prefix(root).unwrap().to_string_lossy().into(), std::fs::read_to_string(&p).unwrap());
        }
    }
}

/// Time this thread has spent on a core, so that a busy machine does not count
/// against us; the wall clock where the system does not say.
fn busy(t0: Instant) -> Duration {
    let of = |s: String| Some(Duration::from_nanos(s.split(' ').next()?.parse().ok()?));
    std::fs::read_to_string("/proc/thread-self/schedstat").ok().and_then(of).unwrap_or(t0.elapsed())
}

/// FNV over the bytes the card gets, and over everything that indexes them.
fn print(m: &Mesh) -> u64 {
    let words = m.i.iter().chain(&m.cuts).flat_map(|i| i.to_le_bytes());
    m.bytes().iter().copied().chain(words).fold(0xcbf2_9ce4_8422_2325, |h, b| (h ^ b as u64).wrapping_mul(0x0100_0000_01b3))
}

type Job<'a> = (String, Box<dyn Fn() -> Mesh + Send + Sync + 'a>);

fn main() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
    let mut files = Files(Default::default());
    walk(&dir, &dir, &mut files);
    let g = GameData::load(&files).unwrap();

    let mut jobs: Vec<Job> = vec![];
    for (k, f) in &g.fighters {
        jobs.push((format!("body  {k}"), Box::new(move || {
            let kin: Vec<Look> = f.kin.iter().chain(&f.beaten).map(|x| f.look.kin(x)).collect();
            Model::family(&f.look, &kin, if f.hero { 1.28 } else { 1.53 }).mesh
        })));
    }
    // Every model the data names, and the ones only the page asks for.
    let mut things: BTreeSet<String> = props::MODELS.iter().map(|s| s.to_string()).collect();
    for d in g.items.values() {
        things.extend([d.model.clone()].into_iter().chain(d.wears.iter().cloned()).chain(d.coil.iter().cloned()));
    }
    for m in things.into_iter().filter(|m| !m.is_empty()) {
        jobs.push((format!("thing {m}"), Box::new(move || scenery::mesh(&props::parts(&m), Way { row: 0, px: props::fine(&m), wall: false, thing: true }))));
    }
    let mut seen = BTreeSet::new();
    for (k, s) in &g.stages {
        for p in s.wall.iter().chain(&s.front).chain(&s.far).chain(&s.mid).filter(|p| p.kit != "sea") {
            let mut q = p.clone();
            q.x = 0.0;
            let id = serde_json::to_string(&q).unwrap();
            if !seen.insert(id.clone()) {
                continue;
            }
            let far = matches!(q.kit.as_str(), "skyline" | "rooftops" | "harbor");
            jobs.push((format!("piece {k}/{} {:08x}", q.kit, sets::stamp(&id)), Box::new(move || {
                if far { scenery::far(&q, 0) } else { scenery::mesh(&sets::sculpt(&q), Way { row: 0, px: 0.006, wall: true, thing: false }) }
            })));
        }
    }

    let (next, done) = (Mutex::new(0), Mutex::new(vec![]));
    let t0 = Instant::now();
    std::thread::scope(|s| {
        for _ in 0..std::thread::available_parallelism().map_or(1, |n| n.get()) {
            s.spawn(|| loop {
                let k = {
                    let mut n = next.lock().unwrap();
                    *n += 1;
                    *n - 1
                };
                let Some((name, make)) = jobs.get(k) else { break };
                let t = busy(t0);
                let m = make();
                done.lock().unwrap().push((k, format!("{name:44} {:016x} {:6} {:7}", print(&m), m.v.len(), m.i.len() / 3), busy(t0) - t));
            });
        }
    });
    let mut done = done.into_inner().unwrap();
    done.sort_by_key(|d| d.0);

    let old = std::env::args().nth(1).map(|p| std::fs::read_to_string(p).unwrap());
    match &old {
        None => done.iter().for_each(|d| println!("{}", d.1)),
        Some(old) => {
            let old: BTreeSet<&str> = old.lines().map(|l| l.trim_end()).collect();
            let now: BTreeSet<&str> = done.iter().map(|d| d.1.trim_end()).collect();
            old.difference(&now).for_each(|l| println!("was {l}"));
            now.difference(&old).for_each(|l| println!("now {l}"));
            println!("{} of {} as before", now.intersection(&old).count(), old.len());
        }
    }
    for kind in ["body", "thing", "piece"] {
        let of: Vec<_> = done.iter().filter(|d| d.1.starts_with(kind)).collect();
        let worst = of.iter().max_by_key(|d| d.2).unwrap();
        eprintln!("{kind:5} {:3} made in {:6.0?} of one core, the slowest {:.0?}: {}", of.len(), of.iter().map(|d| d.2).sum::<Duration>(), worst.2, worst.1.split_whitespace().nth(1).unwrap());
    }
    eprintln!("all of it in {:.2?}", t0.elapsed());
}
