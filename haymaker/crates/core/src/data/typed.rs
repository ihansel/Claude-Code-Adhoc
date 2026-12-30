//! From JSON to the types, and when that fails, exactly where and why.
//!
//! serde says what was wrong but not in what. So a value is handed to it
//! through [`At`], which writes down the way it went: when it stops, that is
//! where the mistake is. The mistake is then cut out and the rest read again,
//! until every one of them has been found.

use super::*;
use serde::de::{self, DeserializeOwned, DeserializeSeed, IntoDeserializer, Visitor};
use std::cell::RefCell;

#[derive(Clone, Debug)]
pub(crate) enum Step {
    Key(String),
    Nth(usize),
}
/// `moves.jab.hits[0].react`
pub(crate) fn way(p: &[Step]) -> String {
    let mut s = String::new();
    for x in p {
        match x {
            Step::Key(k) if s.is_empty() => s += k,
            Step::Key(k) => s += &format!(".{k}"),
            Step::Nth(n) => s += &format!("[{n}]"),
        }
    }
    s
}

/// A value, and the way to it.
struct At<'a> {
    v: &'a Value,
    way: &'a RefCell<Vec<Step>>,
}
type Fail = serde_json::Error;
impl<'a> At<'a> {
    /// Goes on to something inside. A way that was gone in vain is left standing.
    fn into<T>(way: &'a RefCell<Vec<Step>>, s: Step, f: impl FnOnce() -> Result<T, Fail>) -> Result<T, Fail> {
        way.borrow_mut().push(s);
        let r = f()?;
        way.borrow_mut().pop();
        Ok(r)
    }
}
impl<'a> de::Deserializer<'a> for At<'a> {
    type Error = Fail;
    fn deserialize_any<V: Visitor<'a>>(self, f: V) -> Result<V::Value, Fail> {
        match self.v {
            Value::Null => f.visit_unit(),
            Value::Bool(b) => f.visit_bool(*b),
            Value::Number(n) => de::Deserializer::deserialize_any(n, f),
            Value::String(s) => f.visit_borrowed_str(s),
            Value::Array(l) => {
                let mut list = List { l: l.iter().enumerate(), way: self.way };
                let r = f.visit_seq(&mut list)?;
                match list.l.len() {
                    0 => Ok(r),
                    n => Err(de::Error::custom(format!("is {} long, but may only be {}", l.len(), l.len() - n))),
                }
            }
            Value::Object(m) => f.visit_map(Entries { m: m.iter(), next: None, way: self.way }),
        }
    }
    fn deserialize_option<V: Visitor<'a>>(self, f: V) -> Result<V::Value, Fail> {
        if self.v.is_null() { f.visit_none() } else { f.visit_some(self) }
    }
    fn deserialize_newtype_struct<V: Visitor<'a>>(self, _: &'static str, f: V) -> Result<V::Value, Fail> {
        f.visit_newtype_struct(self)
    }
    fn deserialize_enum<V: Visitor<'a>>(self, name: &'static str, all: &'static [&'static str], f: V) -> Result<V::Value, Fail> {
        de::Deserializer::deserialize_enum(self.v, name, all, f)
    }
    serde::forward_to_deserialize_any! {
        <V: Visitor<'a>>
        bool i8 i16 i32 i64 i128 u8 u16 u32 u64 u128 f32 f64 char str string bytes byte_buf unit unit_struct seq tuple
        tuple_struct map struct identifier ignored_any
    }
}
struct List<'a> {
    l: std::iter::Enumerate<std::slice::Iter<'a, Value>>,
    way: &'a RefCell<Vec<Step>>,
}
impl<'a> de::SeqAccess<'a> for &mut List<'a> {
    type Error = Fail;
    fn next_element_seed<T: DeserializeSeed<'a>>(&mut self, t: T) -> Result<Option<T::Value>, Fail> {
        let Some((n, v)) = self.l.next() else { return Ok(None) };
        At::into(self.way, Step::Nth(n), || t.deserialize(At { v, way: self.way })).map(Some)
    }
}
struct Entries<'a> {
    m: serde_json::map::Iter<'a>,
    next: Option<(&'a String, &'a Value)>,
    way: &'a RefCell<Vec<Step>>,
}
impl<'a> de::MapAccess<'a> for Entries<'a> {
    type Error = Fail;
    fn next_key_seed<K: DeserializeSeed<'a>>(&mut self, k: K) -> Result<Option<K::Value>, Fail> {
        self.next = self.m.next();
        let Some((name, _)) = self.next else { return Ok(None) };
        At::into(self.way, Step::Key(name.clone()), || k.deserialize(name.as_str().into_deserializer())).map(Some)
    }
    fn next_value_seed<T: DeserializeSeed<'a>>(&mut self, t: T) -> Result<T::Value, Fail> {
        let (name, v) = self.next.take().expect("a key comes first");
        At::into(self.way, Step::Key(name.clone()), || t.deserialize(At { v, way: self.way }))
    }
}

/// Reads one thing out of JSON. What does not fit is handed to `bad`, with the
/// way to it, and stays as it would be if nobody had written it.
pub(crate) fn typed<T: DeserializeOwned + Default>(v: &Value, mut bad: impl FnMut(&[Step], String)) -> T {
    let mut cut: Option<Value> = None;
    loop {
        let way = RefCell::new(vec![]);
        let e = match T::deserialize(At { v: cut.as_ref().unwrap_or(v), way: &way }) {
            Ok(t) => return t,
            Err(e) => e,
        };
        let mut way = way.into_inner();
        bad(&way, plain(&e.to_string()));
        // Out of a list nothing can be taken without moving the rest: the whole list goes.
        while matches!(way.last(), Some(Step::Nth(_))) {
            way.pop();
        }
        let Some(Step::Key(last)) = way.pop() else { return T::default() };
        let mut at = cut.get_or_insert_with(|| v.clone());
        for s in &way {
            at = match s {
                Step::Key(k) => &mut at[k.as_str()],
                Step::Nth(n) => &mut at[*n],
            };
        }
        at.as_object_mut().expect("a key is in an object").shift_remove(&last);
    }
}

/// What serde says, for somebody who writes JSON and not Rust.
fn plain(e: &str) -> String {
    let names = |s: &str| s.split('`').skip(1).step_by(2).map(String::from).collect::<Vec<_>>();
    for (from, what) in [("unknown field `", "field"), ("unknown variant `", "choice")] {
        if let Some((name, rest)) = e.strip_prefix(from).and_then(|r| r.split_once('`')) {
            let all = names(rest);
            let meant = instead(name, all.iter().map(|s| s.as_str()));
            return if what == "field" { format!("unknown field{meant}") } else { format!("there is no \"{name}\" here{meant}") };
        }
    }
    if let Some((n, m)) = e.strip_prefix("invalid length ").and_then(|r| r.split_once(", expected ")) {
        let m: String = m.chars().filter(|c| c.is_ascii_digit()).collect();
        return format!("is {n} long, but should be {m}");
    }
    let Some((is, wants)) = e.strip_prefix("invalid type: ").or(e.strip_prefix("invalid value: ")).and_then(|r| r.split_once(", expected ")) else { return e.into() };
    let is = is.replace("floating point `", "`").replace("integer `", "`").replace("boolean `", "`").replace("string ", "").replace('`', "").replace("sequence", "a list").replace("map", "an object").replace("unit value", "null");
    let wants = match wants {
        "f32" | "f64" => "a number",
        "u32" | "u64" | "usize" | "u16" | "u8" => "a whole number, 0 or more",
        "i32" | "i64" => "a whole number",
        "a boolean" => "true or false",
        "a sequence" => "a list",
        "a map" => "an object",
        w if w.starts_with("struct ") => "an object",
        w => w,
    };
    format!("is {is}, but should be {wants}")
}

/// `; did you mean "react"?`, or what there is if nothing is like it.
pub(crate) fn instead<'a>(name: &str, all: impl IntoIterator<Item = &'a str>) -> String {
    let all: Vec<&str> = all.into_iter().filter(|a| !a.is_empty()).collect();
    let near = all.iter().map(|a| (steps(name, a), *a)).min().filter(|(d, a)| *d <= 1 + name.chars().count().min(a.chars().count()) / 4);
    match near {
        Some((_, a)) => format!("; did you mean \"{a}\"?"),
        None if all.is_empty() => String::new(),
        None if all.len() <= 24 => format!("; there {} {}", if all.len() == 1 { "is only" } else { "are" }, all.join(", ")),
        None => String::new(),
    }
}
/// How many letters have to be put in, taken out, changed or swapped with
/// their neighbour to make one word of the other.
fn steps(a: &str, b: &str) -> usize {
    let (a, b): (Vec<char>, Vec<char>) = (a.to_lowercase().chars().collect(), b.to_lowercase().chars().collect());
    let mut d = vec![vec![0; b.len() + 1]; a.len() + 1];
    for i in 0..=a.len() {
        for j in 0..=b.len() {
            d[i][j] = if i == 0 || j == 0 {
                i + j
            } else {
                let mut n = (d[i - 1][j] + 1).min(d[i][j - 1] + 1).min(d[i - 1][j - 1] + (a[i - 1] != b[j - 1]) as usize);
                if i > 1 && j > 1 && a[i - 1] == b[j - 2] && a[i - 2] == b[j - 1] {
                    n = n.min(d[i - 2][j - 2] + 1);
                }
                n
            };
        }
    }
    d[a.len()][b.len()]
}
