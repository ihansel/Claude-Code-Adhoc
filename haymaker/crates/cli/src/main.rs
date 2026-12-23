//! The bench: check data, playtest with bots, print contact sheets.

use haymaker_core::bot::Bot;
use haymaker_core::kit::Kit;
use haymaker_core::stage::{Entry, Phase};
use haymaker_core::*;
use haymaker_forge::{bake::*, clip::*, color::*, preview::*, props};
use std::rc::Rc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

pub fn save_png(path: &str, im: &Image) {
    let f = std::io::BufWriter::new(std::fs::File::create(path).unwrap());
    let mut e = png::Encoder::new(f, im.w as u32, im.h as u32);
    e.set_color(png::ColorType::Rgba);
    e.set_depth(png::BitDepth::Eight);
    let data: Vec<u8> = im.px.iter().flatten().copied().collect();
    e.write_header().unwrap().write_image_data(&data).unwrap();
}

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

fn read() -> Files {
    let dir = std::path::Path::new("data");
    let mut files = Files(Default::default());
    fn walk(d: &std::path::Path, root: &std::path::Path, out: &mut Files) {
        for e in std::fs::read_dir(d).unwrap() {
            let p = e.unwrap().path();
            if p.is_dir() {
                walk(&p, root, out)
            } else {
                out.0.insert(p.strip_prefix(root).unwrap().to_string_lossy().into(), std::fs::read_to_string(&p).unwrap());
            }
        }
    }
    walk(dir, dir, &mut files);
    files
}

fn load() -> GameData {
    match GameData::load(&read()) {
        Ok(g) => g,
        Err(e) => {
            eprintln!("data error: {e}");
            std::process::exit(1)
        }
    }
}

fn sheet(g: &GameData, out: &str, who: &str, tint: &str, clips: &[String]) {
    let def = &g.fighters[who];
    let lib = g.anims.with(&Library::parse(&def.anims));
    let mut pal = def.look.palette.clone();
    if let Some(t) = def.tints.get(tint) {
        pal.extend(t.clone());
    }
    let pal = Palette::build(|n| pal.get(n).cloned());
    let rows: Vec<Clip> = clips.iter().map(|c| expand(&lib, c).unwrap()).collect();
    let (cw, ch) = (170usize, 190usize);
    let cols = rows.iter().map(|c| c.frames.len()).max().unwrap();
    let mut im = Image::new(cols * cw, rows.len() * ch, [70, 74, 92, 255]);
    let jobs: Vec<_> = rows
        .iter()
        .enumerate()
        .flat_map(|(r, c)| simulate(&def.look, c).into_iter().zip(c.frames.clone()).enumerate().map(move |(i, (ch, f))| (r, i, f.pose, ch)).collect::<Vec<_>>())
        .collect();
    let done = parallel(&jobs, |j| bake_frame(&def.look, &j.2, &j.3, PPM, 2).0);
    for (j, s) in jobs.iter().zip(done) {
        im.sprite(&s, &pal, &Light::default(), (j.1 * cw + 70) as i32, (j.0 * ch + 174) as i32, 1, false);
    }
    save_png(out, &im);
}

fn playtest(st: &str, h: &str, runs: u32, skill: f32) -> String {
    use std::fmt::Write;
    let g = Rc::new(load());
    let kits: Rc<Vec<Kit>> = Rc::new(g.fighters.iter().map(|(k, f)| Kit::build(k, f, &g.anims).unwrap()).collect());
    let mut out = String::new();
    let mut falls: std::collections::BTreeMap<String, u32> = Default::default();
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
            w.events.clear();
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
            let foes: Vec<_> = w.foes().map(|f| (w.kits[f.kit].id.clone(), f.st, f.hp as i32, f.x as i32, f.z as i32)).collect();
            let _ = writeln!(out, "  STUCK {st} {h} seed {seed}: phase {:?} enc {} wave {} hero {:?} {} foes {foes:?}", w.run.phase, w.run.enc, w.run.wave, a.st, a.x);
        }
    }
    let r = runs as f32;
    let _ = writeln!(out, "{st:11} {h:6} cleared {clear}/{runs}  avg {:>4.0}s  lives lost {:.1}  taken {:>4.0}  best combo {best}  lost at {}", time as f32 / r / 60.0, deaths as f32 / r, dealt / r, falls.iter().map(|(k, n)| format!("{k} x{n}")).collect::<Vec<_>>().join(", "));
    out
}

/// Writes changes copied out of the Workshop into data/. All of them or none.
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
    for (k, t) in &edits {
        let p = std::path::Path::new("data").join(k);
        match t {
            Some(t) => {
                std::fs::create_dir_all(p.parent().unwrap()).and_then(|_| std::fs::write(&p, t)).map_err(|e| format!("{k}: {e}"))?;
                out += &format!("wrote   data/{k}\n");
            }
            None if p.exists() => {
                std::fs::remove_file(&p).map_err(|e| format!("{k}: {e}"))?;
                out += &format!("removed data/{k}\n");
            }
            None => {}
        }
    }
    Ok(out + "Run ./build.sh to bake them in.")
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
    std::fs::write(path, b).expect("write wav");
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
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
    let g = load();
    match a.get(1).map(|s| s.as_str()).unwrap_or("check") {
        "check" => {
            let mut n = 0;
            for (k, f) in &g.fighters {
                let kit = Kit::build(k, f, &g.anims).unwrap();
                n += kit.frames;
                println!("{k:10} {:3} clips {:4} frames", kit.clips.len(), kit.frames);
            }
            println!("{n} frames in total; {} stages, {} items, {} perks. All good.", g.stages.len(), g.items.len(), g.perks.len());
        }
        "sheet" => sheet(&g, &a[2], a[3].split(':').next().unwrap(), a[3].split(':').nth(1).unwrap_or(""), &a[4..]),
        "lineup" => {
            let all: Vec<(String, String)> = g.fighters.iter().flat_map(|(k, f)| std::iter::once((k.clone(), String::new())).chain(f.tints.keys().map(move |t| (k.clone(), t.clone())))).collect();
            let cols = 7;
            let (cw, ch, sc) = (150, 200, 2);
            let mut im = Image::new(cols * cw * sc, all.len().div_ceil(cols) * ch * sc, [70, 74, 92, 255]);
            for (i, (k, t)) in all.iter().enumerate() {
                let def = &g.fighters[k];
                let lib = g.anims.with(&Library::parse(&def.anims));
                let c = expand(&lib, "idle").unwrap();
                let ch0 = simulate(&def.look, &c);
                let (s, j) = bake_frame(&def.look, &c.frames[0].pose, &ch0[0], PPM, 2);
                let mut pal = def.look.palette.clone();
                pal.extend(def.tints.get(t).cloned().unwrap_or_default());
                let (x, y) = (((i % cols) * cw * sc + 66 * sc) as i32, ((i / cols) * ch * sc + 184 * sc) as i32);
                im.sprite(&s, &Palette::build(|n| pal.get(n).cloned()), &Light::default(), x, y, sc as i32, false);
                if let Some(it) = g.items.get(&def.wields) {
                    let w = bake(&props::thing(&it.model, j.item as f32, 0.25), PPM, 2);
                    im.sprite(&w, &Palette::build(|n| it.palette.get(n).cloned()), &Light::default(), x + j.hand_r[0] as i32 * sc as i32, y - j.hand_r[1] as i32 * sc as i32, sc as i32, false);
                }
            }
            save_png(&a[2], &im);
        }
        "items" => {
            let cols = 8;
            let sc = 3;
            let mut im = Image::new(cols * 140 * sc, g.items.len().div_ceil(cols) * 90 * sc, [70, 74, 92, 255]);
            for (i, it) in g.items.values().enumerate() {
                let w = bake(&props::thing(&it.model, 0.0, 0.3), PPM, 2);
                im.sprite(&w, &Palette::build(|n| it.palette.get(n).cloned()), &Light::default(), ((i % cols) * 140 * sc + 50 * sc) as i32, ((i / cols) * 90 * sc + 70 * sc) as i32, sc as i32, false);
            }
            save_png(&a[2], &im);
        }
        "charms" => {
            let cols = 8;
            let icons: std::collections::BTreeSet<&String> = g.perks.values().map(|p| &p.icon).collect();
            let mut im = Image::new(cols * 80 * 2, icons.len() * 80 * 2, [40, 44, 66, 255]);
            for (r, i) in icons.iter().enumerate() {
                let c = g.perks.values().find(|p| &p.icon == *i).unwrap().color.clone();
                let pal = Palette::build(|n| match n { "accent" => Some(format!("{c} .6")), "metal" => Some("#aab4c4 .9".into()), "ink" => Some("#2a2c3c .8".into()), "glow" => Some("#ffd84a .9 .6".into()), _ => None });
                for (k, s) in parallel(&art::charm(i).jobs, |j| j.run(2)).iter().enumerate().take(cols) {
                    im.sprite(s, &pal, &Light::default(), (k * 160 + 80) as i32, (r * 160 + 80) as i32, 2, false);
                }
            }
            save_png(&a[2], &im);
        }
        "pak" => {
            let t0 = std::time::Instant::now();
            let v = art::everything(&g).unwrap();
            // Whatever is already baked and unchanged is kept.
            let old = std::fs::read(&a[2]).ok().and_then(|z| {
                let mut d = vec![];
                std::io::Read::read_to_end(&mut flate2::read::GzDecoder::new(&z[..]), &mut d).ok()?;
                haymaker_forge::pak::Pak::open(d).ok()
            }).unwrap_or_default();
            let keep = |b: &art::Batch| old.stamp(&b.key) == Some(b.stamp) && old.count(&b.key) == b.jobs.len();
            let jobs: Vec<_> = v.iter().filter(|b| !keep(b)).flat_map(|b| b.jobs.iter()).collect();
            println!("baking {} of {} sprites", jobs.len(), v.iter().map(|b| b.jobs.len()).sum::<usize>());
            let mut done = parallel(&jobs, |j| j.run(2)).into_iter();
            let sets: Vec<_> = v
                .iter()
                .map(|b| haymaker_forge::pak::Set {
                    key: b.key.clone(),
                    stamp: b.stamp,
                    frames: if keep(b) { (0..b.jobs.len()).map(|i| old.sprite(&b.key, i).unwrap()).collect() } else { done.by_ref().take(b.jobs.len()).collect() },
                })
                .collect();
            let px: usize = sets.iter().flat_map(|s| &s.frames).map(|f| f.px.len()).sum();
            let raw = haymaker_forge::pak::write(&sets);
            let mut z = flate2::write::GzEncoder::new(vec![], flate2::Compression::best());
            std::io::Write::write_all(&mut z, &raw).unwrap();
            let z = z.finish().unwrap();
            println!("{} sprites, {:.1} Mpx, {:.2} MB packed, {:?}", jobs.len(), px as f32 / 1e6, z.len() as f32 / 1e6, t0.elapsed());
            let mut by: std::collections::BTreeMap<String, usize> = Default::default();
            for s in &sets {
                *by.entry(s.key.split('/').next().unwrap().into()).or_default() += s.frames.iter().map(|f| f.px.len()).sum::<usize>();
            }
            println!("{by:?}");
            if let Some(d) = std::path::Path::new(&a[2]).parent() {
                std::fs::create_dir_all(d).unwrap();
            }
            std::fs::write(&a[2], z).unwrap();
        }
        "dist" => {
            // Puts the web build together: dist <folder> <art.pak> <engine.wasm>
            let d = std::path::Path::new(&a[2]);
            std::fs::create_dir_all(d).unwrap();
            let mut raw = vec![0u8; 4];
            std::io::Read::read_to_end(&mut flate2::read::GzDecoder::new(&std::fs::read(&a[3]).expect("art")[..]), &mut raw).unwrap();
            let n = raw.len() as u32 - 4;
            raw[..4].copy_from_slice(&n.to_le_bytes());
            // The art ships as a picture, three bytes to a pixel.
            const W: usize = 4096;
            raw.resize(raw.len().div_ceil(W * 3) * W * 3, 0);
            let mut out = vec![];
            {
                let mut e = png::Encoder::new(&mut out, W as u32, (raw.len() / W / 3) as u32);
                e.set_color(png::ColorType::Rgb);
                e.set_depth(png::BitDepth::Eight);
                e.set_compression(png::Compression::Best);
                e.set_filter(png::FilterType::NoFilter);
                e.write_header().unwrap().write_image_data(&raw).unwrap();
            }
            let size = out.len();
            std::fs::write(d.join("art.png"), out).unwrap();
            std::fs::copy(&a[4], d.join("haymaker.wasm")).expect("engine");
            for f in std::fs::read_dir("web").unwrap().flatten().filter(|f| f.path().is_file()) {
                std::fs::copy(f.path(), d.join(f.file_name())).unwrap();
            }
            println!("{} holds the game: art {:.2} MB, engine {:.2} MB", d.display(), size as f32 / 1e6, std::fs::metadata(&a[4]).unwrap().len() as f32 / 1e6);
        }
        "faces" => {
            let ids: Vec<_> = g.fighters.keys().cloned().collect();
            let mut im = Image::new(8 * 104 * 2, ids.len().div_ceil(2) * 104 * 2, [40, 44, 66, 255]);
            let jobs: Vec<_> = ids.iter().flat_map(|k| art::faces(&g, k).jobs).collect();
            for (i, s) in parallel(&jobs, |j| j.run(2)).iter().enumerate() {
                let pal = Palette::of(&g.fighters[&ids[i / 4]].look);
                im.sprite(&Sprite { ox: 0, oy: 0, ..s.clone() }, &pal, &Light::default(), (i % 8 * 208) as i32 + 4, (i / 8 * 208) as i32 + 4, 2, false);
            }
            save_png(&a[2], &im);
        }
        "set" => {
            // One stage's scenery under flat light.
            let st = &g.stages[&a[3]];
            let t0 = std::time::Instant::now();
            let art = parallel(&st.wall, |p| haymaker_forge::sets::bake_piece(p, 2));
            println!("{} pieces in {:?}", art.len(), t0.elapsed());
            let fl = haymaker_forge::scene::ground(&st.floor, st.length, st.mood.wet);
            let mut fi = Image::new(1700, 152 * 2 + 220 * (st.far.len() + st.mid.len()), [20, 24, 50, 255]);
            for y in 0..304 {
                for x in 0..1700 {
                    if let Some(c) = fl.albedo.get((y % 152) * fl.w + x + if y >= 152 { 1500 } else { 0 }) {
                        fi.px[y * 1700 + x] = [c[0], c[1], c[2], 255];
                    }
                }
            }
            for (i, p) in st.far.iter().chain(&st.mid).enumerate() {
                let f = haymaker_forge::scene::flat(p);
                for y in 0..220 {
                    for x in 0..1700 {
                        let c = f.px[y * 1024 + x % 1024];
                        if c[3] > 0 {
                            fi.px[(304 + 220 * i + y) * 1700 + x] = [c[0], c[1], c[2], 255];
                        }
                    }
                }
            }
            save_png(&a[2].replace(".png", "_f.png"), &fi);
            let mut im = Image::new(1700, 270 * (st.length as usize).div_ceil(1700), [70, 74, 92, 255]);
            for (p, s) in st.wall.iter().zip(&art) {
                for r in 0..3 {
                    im.sprite(s, &Palette::set(p), &Light::default(), p.x as i32 - 1700 * r, 225 + 270 * r, 1, false);
                }
            }
            save_png(&a[2], &im);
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
        x => eprintln!("unknown command {x}. Try: check, play, apply, pak, dist, sheet, lineup, items, charms, faces, set, songs, sounds"),
    }
}
