//! The text of a game: which files there are, and how one lies over another.

use super::*;

/// Lays `b` over `a`, key by key: an object is gone into, anything else
/// replaces what was there, and `null` takes the key away (which is what
/// RFC 7396 calls a merge patch).
pub fn overlay(a: &mut Value, b: &Value) {
    let Value::Object(y) = b else {
        *a = b.clone();
        return;
    };
    if !a.is_object() {
        *a = Value::Object(Default::default());
    }
    let x = a.as_object_mut().unwrap();
    for (k, v) in y {
        if v.is_null() {
            x.shift_remove(k);
        } else {
            overlay(x.entry(k.clone()).or_insert(Value::Null), v);
        }
    }
}

/// What has to lie over `a` to make it `b`; nothing if they are the same.
pub fn difference(a: &Value, b: &Value) -> Option<Value> {
    if a == b {
        return None;
    }
    let (Value::Object(x), Value::Object(y)) = (a, b) else { return Some(b.clone()) };
    let gone = x.keys().filter(|k| !y.contains_key(*k)).map(|k| (k.clone(), Value::Null));
    let new = y.iter().filter_map(|(k, v)| x.get(k).map_or_else(|| Some(v.clone()), |w| difference(w, v)).map(|v| (k.clone(), v)));
    Some(Value::Object(gone.chain(new).collect()))
}

/// JSON the way the files are written by hand: what fits on a line stays on
/// one, and only what doesn't is opened up.
pub fn tidy(v: &Value) -> String {
    fn put(v: &Value, pad: usize, out: &mut String) {
        let flat = v.to_string();
        let open = |out: &mut String| *out += &format!("\n{:1$}", "", pad + 2);
        match v {
            Value::Object(m) if pad == 0 && !m.is_empty() || flat.len() + pad > 150 => {
                *out += "{";
                for (i, (k, v)) in m.iter().enumerate() {
                    *out += if i > 0 { "," } else { "" };
                    open(out);
                    *out += &format!("{}: ", Value::from(k.as_str()));
                    put(v, pad + 2, out);
                }
                *out += &format!("\n{:pad$}}}", "");
            }
            Value::Array(l) if flat.len() + pad > 150 => {
                *out += "[";
                for (i, v) in l.iter().enumerate() {
                    *out += if i > 0 { "," } else { "" };
                    open(out);
                    put(v, pad + 2, out);
                }
                *out += &format!("\n{:pad$}]", "");
            }
            _ => *out += &flat,
        }
    }
    let mut s = String::new();
    put(v, 0, &mut s);
    s + "\n"
}

/// The raw files by name, as shipped or as edited live.
#[derive(Clone, Debug)]
pub struct Files(pub BTreeMap<String, String>);
impl Default for Files {
    fn default() -> Self {
        Files::layered(LAYERS.iter().map(|l| l.iter().map(|(a, b)| (a.to_string(), b.to_string())))).expect("shipped data")
    }
}
impl Files {
    /// Another game than the one built in, over the kit that is.
    pub fn over_kit(own: impl IntoIterator<Item = (String, String)>) -> Result<Files, String> {
        Files::layered([LAYERS[0].iter().map(|(a, b)| (a.to_string(), b.to_string())).collect::<Vec<_>>(), own.into_iter().collect()])
    }
    /// One game out of several folders, the later over the earlier. A file only
    /// one of them has is taken as it stands, comments and all; one that both
    /// have is merged key by key. A file that says only `null` takes away the one below it.
    pub fn layered<L: IntoIterator<Item = (String, String)>>(layers: impl IntoIterator<Item = L>) -> Result<Files, String> {
        let mut all: BTreeMap<String, String> = BTreeMap::new();
        for (name, text) in layers.into_iter().flatten() {
            let Some(below) = all.get(&name) else {
                all.insert(name, text);
                continue;
            };
            let read = |t: &str| parse_jsonc(t).map_err(|e| format!("{name}: {e}"));
            let (mut a, b) = (read(below)?, read(&text)?);
            if b.is_null() {
                all.remove(&name);
                continue;
            }
            overlay(&mut a, &b);
            all.insert(name, tidy(&a));
        }
        Ok(Files(all))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_game_lies_over_the_kit() {
        let folder = |l: &[(&str, &str)]| l.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect::<Vec<_>>();
        let kit = folder(&[("tuning.jsonc", "{\"a\":1,\"b\":{\"c\":2,\"d\":3}} // kit"), ("band.jsonc", "{} // as it was"), ("songs/x.jsonc", "{}")]);
        let game = folder(&[("tuning.jsonc", "{\"b\":{\"c\":null,\"e\":[4]}, \"new\":{\"f\":null,\"g\":5}} // game"), ("songs/x.jsonc", "null"), ("story.jsonc", "{}")]);
        let f = Files::layered([kit.clone(), game]).unwrap().0;
        assert_eq!(f.keys().collect::<Vec<_>>(), ["band.jsonc", "story.jsonc", "tuning.jsonc"]);
        assert_eq!(f["band.jsonc"], "{} // as it was");
        assert_eq!(parse_jsonc(&f["tuning.jsonc"]).unwrap(), json!({"a":1,"b":{"d":3,"e":[4]},"new":{"g":5}}));
        // What the Workshop hands back can be written down as so much less.
        let (a, b) = (parse_jsonc(&kit[0].1).unwrap(), parse_jsonc(&f["tuning.jsonc"]).unwrap());
        let mut again = a.clone();
        overlay(&mut again, &difference(&a, &b).unwrap());
        assert_eq!(again, b);
        assert_eq!(difference(&b, &b), None);
    }
}
