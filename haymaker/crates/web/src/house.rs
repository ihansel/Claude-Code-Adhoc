//! What this game says on its screens, for whoever draws a letter: `shell.jsonc`
//! (see `haymaker_core::data::Shell`), looked up by the engine's own word.

use haymaker_core::data::Shell;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::fmt::Display;
use std::rc::Rc;

type Words = BTreeMap<String, &'static str>;
#[derive(Default)]
struct Now {
    house: Rc<Shell>,
    words: Words,
    songs: Words,
    scenes: Words,
}
thread_local! {
    /// One thread, one game. It is asked from everywhere that draws a letter.
    static NOW: RefCell<Now> = RefCell::default();
}

/// From now on this is how it is.
pub fn settle(h: &Shell) {
    NOW.with(|n| {
        let mut n = n.borrow_mut();
        // Words are kept for good, so that whoever draws them need not copy
        // them. Only new ones are, so editing the file does not fill the memory.
        let fix = |was: &Words, all: &BTreeMap<String, String>| -> Words {
            all.iter().map(|(k, w)| (k.clone(), was.get(k).copied().filter(|x| x == w).unwrap_or_else(|| String::leak(w.clone())))).collect()
        };
        *n = Now { words: fix(&n.words, &h.words), songs: fix(&n.songs, &h.songs), scenes: fix(&n.scenes, &h.scenes), house: Rc::new(h.clone()) };
    });
}
pub fn now() -> Rc<Shell> {
    NOW.with(|n| n.borrow().house.clone())
}
/// What this game says for that.
pub fn say(k: &'static str) -> &'static str {
    NOW.with(|n| n.borrow().words.get(k).copied().unwrap_or(k))
}
/// The same for words the fight came up with.
pub fn told(k: String) -> String {
    NOW.with(|n| n.borrow().words.get(&k).map_or(k, |w| w.to_string()))
}
/// And for a sentence with gaps.
pub fn fill(k: &'static str, with: &[&dyn Display]) -> String {
    let mut parts = say(k).split("{}");
    let mut out = parts.next().unwrap_or("").to_string();
    for (p, w) in parts.zip(with) {
        out += &w.to_string();
        out += p;
    }
    out
}
pub fn song(k: &'static str) -> &'static str {
    NOW.with(|n| n.borrow().songs.get(k).copied().unwrap_or(k))
}
pub fn scene(k: &'static str) -> &'static str {
    NOW.with(|n| n.borrow().scenes.get(k).copied().unwrap_or(k))
}
