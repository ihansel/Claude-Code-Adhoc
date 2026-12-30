//! Fingerprints of every sound the game in data/ makes: a line for each song,
//! effect and cry with a hash of its samples. Save them, change the synth,
//! compare.
//!
//!     cargo run --profile quick -p haymaker-synth --example sounds > before
//!     cargo run --profile quick -p haymaker-synth --example sounds ../before
//!
//! Times go to the error stream. Told which file to compare with, it prints
//! only what differs. With `dump <folder>` it writes the raw samples there
//! too, and with `against <folder>` says how far, at most, a sample is from
//! the one written before, and how loud the difference is.

use haymaker_core::data::{Files, GameData};
use haymaker_synth::{sfx, song, vox::Throat};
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

fn print(x: &[f32]) -> u64 {
    x.iter().flat_map(|v| v.to_bits().to_le_bytes()).fold(0xcbf2_9ce4_8422_2325, |h, b| (h ^ b as u64).wrapping_mul(0x0100_0000_01b3))
}

type Job<'a> = (String, Box<dyn Fn() -> Vec<f32> + Send + Sync + 'a>);

fn main() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
    let mut files = Files(Default::default());
    walk(&dir, &dir, &mut files);
    let g = GameData::load(&files).unwrap();
    let band: song::Band = serde_json::from_value(g.band.clone()).unwrap();

    let mut jobs: Vec<Job> = vec![];
    for (k, v) in &g.songs {
        let s: song::Song = serde_json::from_value(v.clone()).unwrap();
        let band = &band;
        jobs.push((format!("song   {k}"), Box::new(move || {
            let t = song::perform(&s, band).unwrap();
            t.base.into_iter().chain(t.battle).flatten().collect()
        })));
    }
    for (k, v) in g.sfx.as_object().unwrap() {
        let p: sfx::Patch = serde_json::from_value(v.clone()).unwrap();
        if p.say.is_empty() {
            jobs.push((format!("effect {k}"), Box::new(move || {
                let (l, r) = sfx::render(&p, 3);
                [l, r].concat()
            })));
        } else {
            for (who, f) in &g.fighters {
                let (p, t) = (p.clone(), Throat::of(f.voice, f.mask));
                jobs.push((format!("cry    {k}@{who}"), Box::new(move || (0..p.say.len()).flat_map(|n| sfx::render_cry(&p, t, n, 3 + n as u32)).collect())));
            }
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
                let x = make();
                let t = busy(t0) - t;
                done.lock().unwrap().push((k, name, format!("{name:30} {:016x} {:8}", print(&x), x.len()), t, x));
            });
        }
    });
    let all = t0.elapsed();
    let mut done = done.into_inner().unwrap();
    done.sort_by_key(|d| d.0);

    let a: Vec<String> = std::env::args().skip(1).collect();
    let file = |n: &str| Path::new(&a[1]).join(n.replace([' ', '/'], "_"));
    match a.first().map(|s| s.as_str()) {
        None => done.iter().for_each(|d| println!("{}", d.2)),
        Some("dump") => {
            std::fs::create_dir_all(&a[1]).unwrap();
            for d in &done {
                std::fs::write(file(d.1), d.4.iter().flat_map(|v| v.to_le_bytes()).collect::<Vec<u8>>()).unwrap();
            }
        }
        Some("against") => {
            let mut worst: Vec<(f32, f32, &str)> = done
                .iter()
                .map(|d| {
                    let was: Vec<f32> = std::fs::read(file(d.1)).unwrap().chunks(4).map(|b| f32::from_le_bytes(b.try_into().unwrap())).collect();
                    assert_eq!(was.len(), d.4.len(), "{} is not as long as it was", d.1);
                    let gap = || was.iter().zip(&d.4).map(|(a, b)| (a - b).abs());
                    let power = |x: &mut dyn Iterator<Item = f32>| x.map(|v| v as f64 * v as f64).sum::<f64>();
                    let db = 10.0 * (power(&mut gap()) / power(&mut was.iter().copied()).max(1e-30)).max(1e-30).log10();
                    (db as f32, gap().fold(0.0, f32::max), d.1.as_str())
                })
                .collect();
            worst.sort_by(|a, b| b.0.total_cmp(&a.0));
            println!("{} the same to the bit; the furthest off:", worst.iter().filter(|w| w.1 == 0.0).count());
            worst.iter().take(6).for_each(|w| println!("{:30} difference {:6.1} dB under it, at most {:.6}", w.2, w.0, w.1));
        }
        Some(p) => {
            let old = std::fs::read_to_string(p).unwrap();
            let old: BTreeSet<&str> = old.lines().map(|l| l.trim_end()).collect();
            let now: BTreeSet<&str> = done.iter().map(|d| d.2.trim_end()).collect();
            old.difference(&now).for_each(|l| println!("was {l}"));
            now.difference(&old).for_each(|l| println!("now {l}"));
            println!("{} of {} as before", now.intersection(&old).count(), old.len());
        }
    }
    for kind in ["song", "effect", "cry"] {
        let of: Vec<_> = done.iter().filter(|d| d.2.starts_with(kind)).collect();
        let worst = of.iter().max_by_key(|d| d.3).unwrap();
        eprintln!("{kind:6} {:3} made in {:6.0?} of one core, the slowest {:.0?}: {}", of.len(), of.iter().map(|d| d.3).sum::<Duration>(), worst.3, worst.1);
    }
    eprintln!("all of it in {all:.2?}");
}
