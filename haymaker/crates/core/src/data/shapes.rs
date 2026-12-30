//! Shapes: a list of parts with a name, so that a pillar is drawn once and
//! stands forty times. `shapes.jsonc` holds them; wherever parts may be written,
//! `@pillar 2.4 0 0 1.1` puts one 2.4 m to the right and a tenth larger.
//! Everything is written out here while loading: nobody behind it knows of them.

use super::typed::instead;
use serde_json::{Map, Value};

/// Shapes within shapes, but not without end.
const DEEP: usize = 8;

/// Writes out every shape used in the files. Gives back what is wrong with them.
pub fn unfold<'a>(raw: impl Iterator<Item = (&'a str, &'a mut Value)>, shapes: &Map<String, Value>) -> Vec<String> {
    let mut bad = vec![];
    for (file, v) in raw {
        walk(v, shapes, false, &mut |e| bad.push(format!("{file}: {e}")));
    }
    bad
}

fn walk(v: &mut Value, shapes: &Map<String, Value>, parts: bool, say: &mut dyn FnMut(String)) {
    match v {
        // `":hat ball ..; @plume 0 .1 0"`, the way a hat or a thing is written.
        Value::String(s) if s.starts_with(':') && s.contains('@') => {
            let (at, list) = s[1..].split_once(' ').filter(|(w, _)| matches!(*w, "chest" | "hips")).unwrap_or(("", &s[1..]));
            let mut out = vec![];
            list.split(';').for_each(|p| put(p.trim(), shapes, 0, &mut out, say));
            *s = format!(":{at}{}{}", if at.is_empty() { "" } else { " " }, out.join("; "));
        }
        Value::Array(l) if parts && l.iter().any(|p| p.as_str().is_some_and(|p| p.starts_with('@'))) => {
            let mut out = vec![];
            for p in l.iter() {
                p.as_str().map(|p| put(p, shapes, 0, &mut out, say));
            }
            *l = out.into_iter().map(Value::String).collect();
        }
        Value::Array(l) => l.iter_mut().for_each(|v| walk(v, shapes, false, say)),
        Value::Object(m) => m.iter_mut().for_each(|(k, v)| walk(v, shapes, k == "parts", say)),
        _ => {}
    }
}

/// One line of a list: itself, or everything it stands for.
fn put(p: &str, shapes: &Map<String, Value>, deep: usize, out: &mut Vec<String>, say: &mut dyn FnMut(String)) {
    let Some(r) = p.strip_prefix('@') else { return out.push(p.into()) };
    let w: Vec<&str> = r.split_whitespace().collect();
    let name = w.first().copied().unwrap_or("");
    let n: Vec<Option<f32>> = w.iter().skip(1).map(|n| n.parse().ok()).collect();
    if n.len() > 4 || n.iter().any(|n| n.is_none()) {
        return say(format!("\"{p}\": after the name of a shape come x y z and a size"));
    }
    if deep == DEEP {
        return say(format!("\"{p}\": shapes within shapes without end"));
    }
    let Some(l) = shapes.get(name).and_then(|l| l.as_array()) else {
        return say(format!("no shape called \"{name}\"{}", instead(name, shapes.keys().map(|k| k.as_str()))));
    };
    let get = |i: usize, or: f32| n.get(i).copied().flatten().unwrap_or(or);
    let mut all = vec![];
    l.iter().filter_map(|p| p.as_str()).for_each(|p| put(p, shapes, deep + 1, &mut all, say));
    let (o, s) = ([get(0, 0.0), get(1, 0.0), get(2, 0.0)], get(3, 1.0));
    out.extend(all.into_iter().map(|p| if o == [0.0; 3] && s == 1.0 { p } else { moved(&p, o, s) }));
}

/// The same part `s` times as large about the origin, and then over at `o`.
fn moved(p: &str, o: [f32; 3], s: f32) -> String {
    let w: Vec<&str> = p.split_whitespace().collect();
    // Of a rod the second three are its other end, of the rest half its size.
    // What comes last are thicknesses of a rod and angles of everything else.
    let rod = w.get(1) == Some(&"rod");
    let n = w.iter().skip(2).enumerate().map(|(i, t)| {
        let Ok(x) = t.parse::<f32>() else { return t.to_string() };
        let x = if i < 6 || rod { x * s } else { x } + if i < 3 || rod && i < 6 { o[i % 3] } else { 0.0 };
        // To a tenth of a millimetre, so that a wall reads the same on every machine.
        format!("{}", (x * 1e4).round() / 1e4)
    });
    w.iter().take(2).map(|t| t.to_string()).chain(n).collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn unfolded(mut v: Value, shapes: Value) -> (Value, Vec<String>) {
        let bad = unfold([("f", &mut v)].into_iter(), shapes.as_object().unwrap());
        (v, bad)
    }

    #[test]
    fn a_shape_stands_wherever_it_is_put() {
        let shapes = json!({"post": ["wood rod 0 0 0 0 2 0 0.1 0.1", "iron box 0 1 0 0.2 0.1 0.2 45"], "gate": ["@post", "@post 3 0 0 0.5"]});
        let (v, bad) = unfolded(json!({"wall": [{"parts": ["@gate 1 0 0", "stone ball 0 0 0 1 1 1"]}], "hat": ":chest @post 0 0.5 0"}), shapes);
        assert!(bad.is_empty(), "{bad:?}");
        assert_eq!(v["wall"][0]["parts"], json!(["wood rod 1 0 0 1 2 0 0.1 0.1", "iron box 1 1 0 0.2 0.1 0.2 45", "wood rod 4 0 0 4 1 0 0.05 0.05", "iron box 4 0.5 0 0.1 0.05 0.1 45", "stone ball 0 0 0 1 1 1"]));
        assert_eq!(v["hat"], ":chest wood rod 0 0.5 0 0 2.5 0 0.1 0.1; iron box 0 1.5 0 0.2 0.1 0.2 45");
    }

    #[test]
    fn a_shape_that_cannot_be_is_said() {
        let shapes = json!({"post": [], "loop": ["@loop"]});
        let (_, bad) = unfolded(json!({"parts": ["@pst", "@loop", "@post one"]}), shapes);
        assert_eq!(bad.len(), 3, "{bad:?}");
        assert!(bad[0].contains("did you mean \"post\""), "{bad:?}");
    }
}
