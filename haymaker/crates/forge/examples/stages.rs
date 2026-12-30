//! Where the time goes in sculpting one body: a stage per line, milliseconds
//! of one core, summed over its parts.
//!
//!     cargo run --profile quick -p haymaker-forge --example stages bosun rook

use haymaker_core::data::{Files, GameData};
use haymaker_forge::body::{chains, sculpt};
use haymaker_forge::mesh::{net, part_box};
use haymaker_forge::model::{part_mesh, Model};
use haymaker_forge::skin::Bind;
use std::path::Path;
use std::time::Instant;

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

/// The best of five, so that a busy machine does not count against us.
fn best<T>(mut f: impl FnMut() -> T) -> (f64, T) {
    let mut lo = f64::MAX;
    let mut out = None;
    for _ in 0..5 {
        let t = Instant::now();
        out = Some(f());
        lo = lo.min(t.elapsed().as_secs_f64() * 1000.0);
    }
    (lo, out.unwrap())
}

fn main() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
    let mut files = Files(Default::default());
    walk(&dir, &dir, &mut files);
    let g = GameData::load(&files).unwrap();
    let detail = 1.28;
    for who in std::env::args().skip(1) {
        let l = &g.fighters[&who].look;
        let bind = Bind { fist: l.fists(), ..Bind::new(&l.build, chains(l)) };
        let (a, parts) = best(|| sculpt(l, &bind.skel, &bind.chains));
        let (b, nets) = best(|| parts.iter().map(|p| net(p, p.cell * detail)).collect::<Vec<_>>());
        let grid: f32 = parts.iter().map(|p| (part_box(p), p.cell * detail)).map(|((a, b), c)| (b - a) * (1.0 / c)).map(|d| (d.x * d.y * d.z).max(0.0)).sum();
        let (d, made) = best(|| (0..parts.len()).map(|i| part_mesh(&parts, i, &bind, detail)).collect::<Vec<_>>());
        let (e, cloth) = best(|| haymaker_forge::cloth::sheets(l, &bind));
        let mut all = haymaker_forge::mesh::Mesh::default();
        made.iter().chain([&cloth]).for_each(|m| all.join(m));
        let (f, _) = best(|| { let mut m = all.clone(); Model::coarsen(&mut m, bind.skel.s); m });
        let (v, prims) = (nets.iter().map(|n| n.0.len()).sum::<usize>(), parts.iter().map(|p| p.prims.len()).sum::<usize>());
        println!("{who}: {} parts, {prims} primitives, {:.1} M grid points, {v} vertices, {} after thinning", parts.len(), grid / 1e6, all.v.len());
        println!("  sculpt {a:.1}  net {b:.1}  meshing in all {d:.1} (net, shade, weights, thinning)  cloth {e:.1}  levels {f:.1}");
    }
}
