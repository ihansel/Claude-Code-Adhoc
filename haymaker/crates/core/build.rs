//! Embeds one game, so that its web build is a single download: the library
//! every game starts from (`kit/`), and over it the game that the environment
//! variable HAYMAKER_GAME names (`games/<id>/`).
use std::{env, fs, path::Path};

fn walk(dir: &Path, root: &Path, out: &mut Vec<(String, String)>) {
    let mut v: Vec<_> = fs::read_dir(dir).unwrap().map(|e| e.unwrap().path()).collect();
    v.sort();
    for p in v {
        if p.is_dir() {
            walk(&p, root, out);
        } else if p.extension().is_some_and(|e| e == "jsonc" || e == "json") {
            out.push((p.strip_prefix(root).unwrap().to_string_lossy().replace('\\', "/"), p.canonicalize().unwrap().to_string_lossy().into_owned()));
        }
    }
}

fn main() {
    println!("cargo:rerun-if-env-changed=HAYMAKER_GAME");
    let game = env::var("HAYMAKER_GAME").ok().filter(|g| !g.is_empty()).unwrap_or("tidebreakers".into());
    let top = Path::new(&env::var("CARGO_MANIFEST_DIR").unwrap()).join("../..");
    let mut s = format!("/// The game this was built with.\npub const GAME: &str = {game:?};\npub(crate) static LAYERS: [&[(&str, &str)]; 2] = [\n");
    for root in [top.join("kit"), top.join("games").join(&game)] {
        println!("cargo:rerun-if-changed={}", root.display());
        if !root.is_dir() {
            panic!("HAYMAKER_GAME is \"{game}\", but there is no folder games/{game}");
        }
        let mut v = vec![];
        walk(&root, &root, &mut v);
        s += "&[\n";
        for (n, p) in &v {
            println!("cargo:rerun-if-changed={p}");
            s += &format!("    ({n:?}, include_str!({p:?})),\n");
        }
        s += "],\n";
    }
    s += "];\n";
    fs::write(Path::new(&env::var("OUT_DIR").unwrap()).join("files.rs"), s).unwrap();
}
