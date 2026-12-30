//! `haymaker schema`: the shape of every data file as JSON Schema, for an
//! editor to complete and check with. The shape is asked of the types
//! themselves: they are read out of a file that is not there, and whatever they
//! ask for is written down. What each field means is the comment over it in the
//! source, and what it is when left out comes from the type's default.

use haymaker_core::{data::*, night::*};
use haymaker_forge::{look::{Kin, Look, Stature}, rig::Build, sets::Piece};
use haymaker_synth::{sfx::{Layer, Patch}, song::{Band, Inst, Song, Track}, vox::Syl};
use serde::de::{self, value::Error, DeserializeOwned, DeserializeSeed, IntoDeserializer, Visitor};
use serde_json::{json, Map, Value};
use std::cell::RefCell;
use std::collections::BTreeMap;

const SOURCES: [&str; 15] = [
    include_str!("../../core/src/data/hazard.rs"),
    include_str!("../../core/src/data/tuning.rs"),
    include_str!("../../core/src/data/moves.rs"),
    include_str!("../../core/src/data/fighter.rs"),
    include_str!("../../core/src/data/item.rs"),
    include_str!("../../core/src/data/stage.rs"),
    include_str!("../../core/src/data/story.rs"),
    include_str!("../../core/src/data/shell.rs"),
    include_str!("../../core/src/night.rs"),
    include_str!("../../forge/src/look.rs"),
    include_str!("../../forge/src/rig.rs"),
    include_str!("../../forge/src/sets.rs"),
    include_str!("../../synth/src/song.rs"),
    include_str!("../../synth/src/sfx.rs"),
    include_str!("../../synth/src/vox.rs"),
];

/// The comments: over a type under its name, over a field under `Type.field`.
fn notes() -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    for l in SOURCES.iter().flat_map(|s| s.lines().chain(["}"])).scan((String::new(), String::new(), String::new()), |(note, of, name), l| {
        let t = l.trim();
        let mut found = None;
        if let Some(n) = t.strip_prefix("///") {
            *note += if note.is_empty() { "" } else { " " };
            *note += n.trim();
        } else if let Some(n) = t.strip_prefix("#[serde(rename = \"") {
            *name = n.split('"').next().unwrap_or("").into();
        } else if !t.starts_with("#[") {
            if let Some(r) = t.strip_prefix("pub struct ") {
                *of = r.split(|c: char| !c.is_alphanumeric()).next().unwrap_or("").into();
                found = Some((of.clone(), std::mem::take(note)));
            } else if let (Some(r), true) = (t.strip_prefix("pub "), l.starts_with("    pub ")) {
                let field = if name.is_empty() { r.split(':').next().unwrap_or("").to_string() } else { std::mem::take(name) };
                found = Some((format!("{of}.{field}"), std::mem::take(note)));
            }
            note.clear();
            name.clear();
        }
        Some(found)
    }).flatten() {
        if !l.1.is_empty() {
            out.insert(l.0, l.1);
        }
    }
    out
}

/// What every type is before anything has been written into it.
fn defaults() -> BTreeMap<&'static str, Value> {
    macro_rules! of {
        ($($t:ident)*) => { [$((stringify!($t), serde_json::to_value($t::default()).unwrap_or_default())),*].into() };
    }
    of![Tuning Mob Block Lunge Flight Meter Spite Duet HazardKind Stats Hit Glide Cue Beam Throw Shot Move Binds Tactic Brain Exit Ring Strike Fighter ItemDef Hung
        Spawn Encounter Tie PropAt Lesson Hazard Lamp Mood Bonus Brake Sluice Sling Hoist House Reef Stage
        Cast Line Node Vista Panel Pick Story Rank Shell Effect Stroke Perk Show Night Place Folk Twist
        Look Kin Stature Build Piece Song Track Band Inst Patch Layer Syl]
}

struct Book {
    notes: BTreeMap<String, String>,
    defaults: BTreeMap<&'static str, Value>,
    defs: RefCell<Map<String, Value>>,
}

/// Stands in for a value of whatever type asks, and writes into `out` what it was asked for.
#[derive(Clone, Copy)]
struct Ask<'a> {
    book: &'a Book,
    out: &'a RefCell<Value>,
}
impl Ask<'_> {
    fn is(&self, v: Value) {
        *self.out.borrow_mut() = v;
    }
}
/// Hands out `n` things, each with a sheet of its own to write on.
struct Many<'a> {
    book: &'a Book,
    keys: Vec<&'static str>,
    n: usize,
    sheets: Vec<Value>,
}
impl Many<'_> {
    fn one<'de, S: DeserializeSeed<'de>>(&mut self, seed: S) -> Result<S::Value, Error> {
        let out = RefCell::new(Value::Null);
        let v = seed.deserialize(Ask { book: self.book, out: &out })?;
        self.sheets.push(out.into_inner());
        Ok(v)
    }
}
impl<'de> de::SeqAccess<'de> for &mut Many<'_> {
    type Error = Error;
    fn next_element_seed<S: DeserializeSeed<'de>>(&mut self, seed: S) -> Result<Option<S::Value>, Error> {
        if self.sheets.len() < self.n { self.one(seed).map(Some) } else { Ok(None) }
    }
}
impl<'de> de::MapAccess<'de> for &mut Many<'_> {
    type Error = Error;
    fn next_key_seed<S: DeserializeSeed<'de>>(&mut self, seed: S) -> Result<Option<S::Value>, Error> {
        let k: Option<&&str> = self.keys.get(self.sheets.len());
        k.map(|k| seed.deserialize((*k).into_deserializer())).transpose()
    }
    fn next_value_seed<S: DeserializeSeed<'de>>(&mut self, seed: S) -> Result<S::Value, Error> {
        self.one(seed)
    }
}

macro_rules! plain {
    ($($f:ident $visit:ident $v:expr, $is:literal;)*) => {
        $(fn $f<V: Visitor<'de>>(self, f: V) -> Result<V::Value, Error> {
            self.is(json!({"type": $is}));
            f.$visit($v)
        })*
    };
}
impl<'de> de::Deserializer<'de> for Ask<'_> {
    type Error = Error;
    plain! {
        deserialize_bool visit_bool false, "boolean";
        deserialize_i8 visit_i64 0, "integer"; deserialize_i16 visit_i64 0, "integer"; deserialize_i32 visit_i64 0, "integer"; deserialize_i64 visit_i64 0, "integer";
        deserialize_u8 visit_u64 0, "integer"; deserialize_u16 visit_u64 0, "integer"; deserialize_u32 visit_u64 0, "integer"; deserialize_u64 visit_u64 0, "integer";
        deserialize_f32 visit_f64 0.0, "number"; deserialize_f64 visit_f64 0.0, "number";
        deserialize_char visit_char '0', "string"; deserialize_str visit_str "0", "string"; deserialize_string visit_str "0", "string"; deserialize_identifier visit_str "0", "string";
    }
    fn deserialize_any<V: Visitor<'de>>(self, f: V) -> Result<V::Value, Error> {
        self.is(json!({}));
        f.visit_str("0")
    }
    fn deserialize_option<V: Visitor<'de>>(self, f: V) -> Result<V::Value, Error> {
        f.visit_some(self)
    }
    fn deserialize_newtype_struct<V: Visitor<'de>>(self, _: &'static str, f: V) -> Result<V::Value, Error> {
        f.visit_newtype_struct(self)
    }
    fn deserialize_seq<V: Visitor<'de>>(self, f: V) -> Result<V::Value, Error> {
        let mut m = Many { book: self.book, keys: vec![], n: 1, sheets: vec![] };
        let r = f.visit_seq(&mut m);
        self.is(json!({"type": "array", "items": m.sheets.pop()}));
        r
    }
    fn deserialize_tuple<V: Visitor<'de>>(self, n: usize, f: V) -> Result<V::Value, Error> {
        let mut m = Many { book: self.book, keys: vec![], n, sheets: vec![] };
        let r = f.visit_seq(&mut m);
        self.is(json!({"type": "array", "prefixItems": m.sheets, "minItems": n, "maxItems": n}));
        r
    }
    fn deserialize_tuple_struct<V: Visitor<'de>>(self, _: &'static str, n: usize, f: V) -> Result<V::Value, Error> {
        self.deserialize_tuple(n, f)
    }
    fn deserialize_map<V: Visitor<'de>>(self, f: V) -> Result<V::Value, Error> {
        let mut m = Many { book: self.book, keys: vec!["0"], n: 0, sheets: vec![] };
        let r = f.visit_map(&mut m);
        self.is(json!({"type": "object", "additionalProperties": m.sheets.pop().map(or_null)}));
        r
    }
    fn deserialize_struct<V: Visitor<'de>>(self, name: &'static str, fields: &'static [&'static str], f: V) -> Result<V::Value, Error> {
        self.is(json!({"$ref": format!("#/$defs/{name}")}));
        // Known already, or being asked just now: an empty one will do.
        let known = self.book.defs.borrow().contains_key(name);
        let mut m = Many { book: self.book, keys: if known { vec![] } else { fields.to_vec() }, n: 0, sheets: vec![] };
        if known {
            return f.visit_map(&mut m);
        }
        self.book.defs.borrow_mut().insert(name.into(), Value::Null);
        let r = f.visit_map(&mut m);
        let mut props = Map::new();
        for (k, v) in fields.iter().zip(m.sheets) {
            let mut v = or_null(v);
            if let Some(n) = self.book.notes.get(&format!("{name}.{k}")) {
                v["description"] = json!(n);
            }
            if let Some(d) = self.book.defaults.get(name).and_then(|d| d.get(k)).filter(|d| !d.is_null()) {
                v["default"] = short(d);
            }
            props.insert((*k).into(), v);
        }
        let mut def = json!({"type": "object", "additionalProperties": false, "properties": props});
        if let Some(n) = self.book.notes.get(name) {
            def["description"] = json!(n);
        }
        self.book.defs.borrow_mut().insert(name.into(), def);
        r
    }
    fn deserialize_enum<V: Visitor<'de>>(self, _: &'static str, names: &'static [&'static str], f: V) -> Result<V::Value, Error> {
        self.is(json!({"enum": names}));
        f.visit_enum(names[0].into_deserializer())
    }
    serde::forward_to_deserialize_any! { i128 u128 bytes byte_buf unit unit_struct ignored_any }
}

/// Anything may be `null` in a file that lies over another: it takes away what is there.
fn or_null(mut v: Value) -> Value {
    if let Some(t) = v.get("type").cloned() {
        v["type"] = json!([t, "null"]);
    } else if let Some(l) = v.get_mut("enum").and_then(|l| l.as_array_mut()) {
        l.push(Value::Null);
    } else if v.get("$ref").is_some() {
        v = json!({"anyOf": [v, {"type": "null"}]});
    }
    v
}
/// The numbers as somebody would write them: 0.45, not 0.44999998807907104.
fn short(v: &Value) -> Value {
    match v {
        Value::Number(n) if n.is_f64() => {
            let f = n.as_f64().unwrap_or(0.0);
            (f as f32).to_string().parse::<f64>().map_or(json!(f), |f| if f.fract() == 0.0 { json!(f as i64) } else { json!(f) })
        }
        Value::Array(l) => l.iter().map(short).collect(),
        Value::Object(o) => o.iter().map(|(k, v)| (k.clone(), short(v))).collect::<Map<_, _>>().into(),
        v => v.clone(),
    }
}

/// Which files there are, and the shape of each.
pub fn schemas() -> Vec<(&'static str, Value)> {
    fn shape<T: DeserializeOwned>(name: &'static str, files: &str) -> (&'static str, Value) {
        let (book, out) = (Book { notes: notes(), defaults: defaults(), defs: RefCell::default() }, RefCell::new(Value::Null));
        if let Err(e) = T::deserialize(Ask { book: &book, out: &out }) {
            panic!("{name}: {e}");
        }
        let mut v = json!({"$schema": "https://json-schema.org/draft/2020-12/schema", "title": files});
        v.as_object_mut().unwrap().extend(out.into_inner().as_object().cloned().unwrap_or_default());
        v["$defs"] = book.defs.into_inner().into();
        (name, v)
    }
    type Named<T> = BTreeMap<String, T>;
    vec![
        shape::<Fighter>("fighter", "fighters/*.jsonc"),
        shape::<Stage>("stage", "stages/*.jsonc and scenes/*.jsonc"),
        shape::<Named<ItemDef>>("items", "items.jsonc"),
        shape::<Named<HazardKind>>("hazards", "hazards.jsonc"),
        shape::<Named<Perk>>("perks", "perks.jsonc"),
        shape::<Story>("story", "story.jsonc"),
        shape::<Shell>("shell", "shell.jsonc"),
        shape::<Night>("night", "night.jsonc"),
        shape::<Tuning>("tuning", "tuning.jsonc"),
        shape::<Song>("song", "songs/*.jsonc"),
        shape::<Named<Patch>>("sounds", "sounds.jsonc"),
        shape::<Band>("band", "band.jsonc"),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every type has a default to show and a field its type, and most have a word said about them.
    #[test]
    fn the_schema_knows_every_type() {
        let (known, mut fields, mut told) = (defaults(), 0, 0);
        for (file, s) in schemas() {
            for (name, d) in s["$defs"].as_object().unwrap() {
                assert!(known.contains_key(name.as_str()), "{file}: {name} is not among the defaults");
                for (_, p) in d["properties"].as_object().unwrap_or_else(|| panic!("{file}: {name} is empty")) {
                    fields += 1;
                    told += p.get("description").is_some() as u32;
                }
            }
        }
        assert!(fields > 500 && told * 2 > fields, "{told} of {fields} fields are explained");
        let all: BTreeMap<_, _> = schemas().into_iter().collect();
        let hit = &all["fighter"]["$defs"]["Hit"]["properties"];
        assert_eq!(hit["joint"]["enum"][0], "hand_r");
        assert_eq!(all["fighter"]["$defs"]["Tactic"]["properties"]["move"]["type"][0], "string");
        assert_eq!(all["tuning"]["$defs"]["Tuning"]["properties"]["pace"]["type"][0], "number");
    }
}
