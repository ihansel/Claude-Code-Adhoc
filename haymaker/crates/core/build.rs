//! Embeds everything under `data/` so the web build is a single download.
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
    let root = Path::new(&env::var("CARGO_MANIFEST_DIR").unwrap()).join("../../data");
    println!("cargo:rerun-if-changed={}", root.display());
    let mut v = vec![];
    walk(&root, &root, &mut v);
    let mut s = String::from("pub static FILES: &[(&str, &str)] = &[\n");
    for (n, p) in &v {
        println!("cargo:rerun-if-changed={p}");
        s += &format!("    ({n:?}, include_str!({p:?})),\n");
    }
    s += "];\n";
    fs::write(Path::new(&env::var("OUT_DIR").unwrap()).join("files.rs"), s).unwrap();
}
