//! Three small types that let a fight be copied for next to nothing: a [`Name`]
//! is a word out of the data, [`Shared`] a page of it nobody has written on yet,
//! and [`Items`] the table names are looked up in.

use super::*;
use std::borrow::Borrow;
use std::collections::BTreeSet;
use std::fmt;
use std::ops::{Deref, DerefMut, Index};
use std::sync::Mutex;

/// The key of an item, an effect or a sound. It reads, prints, compares and
/// serialises like the string it is, but it is two machine words, and copying
/// one copies nothing else: no blow, spark or crate has to ask the heap for the
/// name of its own sound.
///
/// Every name is kept once and for good. There are as many as there are words
/// in the data, so do not make names out of numbers.
#[derive(Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Name(&'static str);

static WORDS: Mutex<BTreeSet<&'static str>> = Mutex::new(BTreeSet::new());

impl Name {
    /// Looks a word up, or learns it. Literals need neither: `"spark".into()`.
    pub fn of(s: &str) -> Name {
        if s.is_empty() {
            return Name("");
        }
        // Whoever panicked while holding this left it whole: it is a set of words.
        let mut words = WORDS.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(w) = words.get(s) {
            return Name(w);
        }
        let w: &'static str = Box::leak(s.into());
        words.insert(w);
        Name(w)
    }
    /// A word that is written in the code, for constants.
    pub const fn word(s: &'static str) -> Name {
        Name(s)
    }
    pub fn as_str(&self) -> &'static str {
        self.0
    }
}
impl Deref for Name {
    type Target = str;
    fn deref(&self) -> &str {
        self.0
    }
}
impl From<&'static str> for Name {
    fn from(s: &'static str) -> Name {
        Name(s)
    }
}
impl From<&String> for Name {
    fn from(s: &String) -> Name {
        Name::of(s)
    }
}
impl From<String> for Name {
    fn from(s: String) -> Name {
        Name::of(&s)
    }
}
impl From<&Name> for Name {
    fn from(n: &Name) -> Name {
        *n
    }
}
impl From<Name> for String {
    fn from(n: Name) -> String {
        n.0.into()
    }
}
impl PartialEq<str> for Name {
    fn eq(&self, o: &str) -> bool {
        self.0 == o
    }
}
impl PartialEq<&str> for Name {
    fn eq(&self, o: &&str) -> bool {
        self.0 == *o
    }
}
impl PartialEq<String> for Name {
    fn eq(&self, o: &String) -> bool {
        self.0 == o
    }
}
impl Borrow<str> for Name {
    fn borrow(&self) -> &str {
        self.0
    }
}
impl AsRef<str> for Name {
    fn as_ref(&self) -> &str {
        self.0
    }
}
impl fmt::Debug for Name {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        fmt::Debug::fmt(self.0, f)
    }
}
impl fmt::Display for Name {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        fmt::Display::fmt(self.0, f)
    }
}
impl Serialize for Name {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(self.0)
    }
}
impl<'a> Deserialize<'a> for Name {
    fn deserialize<D: serde::Deserializer<'a>>(d: D) -> Result<Name, D::Error> {
        struct Word;
        impl serde::de::Visitor<'_> for Word {
            type Value = Name;
            fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
                f.write_str("a string")
            }
            fn visit_str<E: serde::de::Error>(self, s: &str) -> Result<Name, E> {
                Ok(Name::of(s))
            }
        }
        d.deserialize_str(Word)
    }
}

/// Something large that many copies of a world look at and hardly anybody
/// writes to. Reading goes straight through; the first write to one that is
/// shared makes a copy of its own.
#[derive(Default)]
pub struct Shared<T>(std::rc::Rc<T>);
impl<T> Clone for Shared<T> {
    fn clone(&self) -> Self {
        Shared(self.0.clone())
    }
}
impl<T> From<T> for Shared<T> {
    fn from(t: T) -> Self {
        Shared(std::rc::Rc::new(t))
    }
}
impl<T> Deref for Shared<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}
impl<T: Clone> DerefMut for Shared<T> {
    fn deref_mut(&mut self) -> &mut T {
        std::rc::Rc::make_mut(&mut self.0)
    }
}
impl<T: fmt::Debug> fmt::Debug for Shared<T> {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        self.0.fmt(f)
    }
}

/// Every item by its name, however the name is written down.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Items(BTreeMap<String, ItemDef>);
impl Items {
    pub fn get(&self, n: impl AsRef<str>) -> Option<&ItemDef> {
        self.0.get(n.as_ref())
    }
    pub fn contains_key(&self, n: impl AsRef<str>) -> bool {
        self.0.contains_key(n.as_ref())
    }
}
impl Deref for Items {
    type Target = BTreeMap<String, ItemDef>;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
impl DerefMut for Items {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}
impl<N: AsRef<str>> Index<N> for Items {
    type Output = ItemDef;
    fn index(&self, n: N) -> &ItemDef {
        self.get(&n).unwrap_or_else(|| panic!("no item called \"{}\"", n.as_ref()))
    }
}
