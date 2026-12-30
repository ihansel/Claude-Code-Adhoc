//! Reading the files, laying one over another, and checking them.

use super::check::Check;
use super::typed::{instead, typed, way};
use super::*;
use crate::device::{Device, DEVICES};
use std::collections::BTreeSet;

#[derive(Clone, Debug, Default)]
pub struct GameData {
    pub tuning: Tuning,
    pub style: Style,
    pub anims: Library,
    pub fighters: BTreeMap<String, Fighter>,
    pub items: Items,
    /// The kinds of hazard, by name.
    pub hazards: Vec<HazardKind>,
    /// The devices a stage can have, in the order of their turns.
    pub devices: Vec<Device>,
    pub stages: BTreeMap<String, Stage>,
    /// Pictures: stages nobody fights in.
    pub scenes: BTreeMap<String, Stage>,
    pub perks: BTreeMap<String, Perk>,
    pub night: crate::night::Night,
    pub story: Story,
    pub shell: Shell,
    pub sfx: Value,
    pub band: Value,
    pub songs: BTreeMap<String, Value>,
}

impl GameData {
    /// Reads and checks everything. The error is every mistake there is, one to
    /// a line: the file, the way to it within the file, what is wrong with it,
    /// and what may have been meant.
    pub fn load(files: &Files) -> Result<GameData, String> {
        GameData::read(files).map_err(|e| e.join("\n"))
    }
    /// The same, with devices of the game's own after those of the engine.
    pub fn with(files: &Files, more: &[Device]) -> Result<GameData, String> {
        GameData::built(files, more).map_err(|e| e.join("\n"))
    }
    /// The same, with the mistakes one by one.
    pub fn read(files: &Files) -> Result<GameData, Vec<String>> {
        GameData::built(files, &[])
    }
    fn built(files: &Files, more: &[Device]) -> Result<GameData, Vec<String>> {
        let mut raw: BTreeMap<&str, Value> = BTreeMap::new();
        let mut bad = vec![];
        for (name, text) in &files.0 {
            match parse_jsonc(text) {
                Ok(v) => {
                    raw.insert(name, v);
                }
                Err(e) => bad.push(format!("{name}: {e}")),
            }
        }
        // What is drawn once and stands in many places is written out first.
        if let Some(Value::Object(list)) = raw.remove("shapes.jsonc") {
            bad.extend(super::shapes::unfold(raw.iter_mut().map(|(n, v)| (*n, v)), &list));
        }
        // Of what cannot be read at all everything else would be missing.
        if !bad.is_empty() {
            return Err(bad);
        }

        let mut g = GameData { devices: [DEVICES, more].concat(), ..GameData::default() };
        let mut gone = BTreeSet::new();
        let mut cut = |bad: &mut Vec<String>, file: String, p: &[Step], e: String| {
            gone.extend(p.iter().rev().find_map(|s| if let Step::Key(k) = s { Some(k.clone()) } else { None }));
            let at = way(p);
            bad.push(if at.is_empty() { format!("{file}: {e}") } else { format!("{file}: {at}: {e}") });
        };
        for (&name, v) in &raw {
            macro_rules! read {
                () => {
                    typed(v, |p, e| cut(&mut bad, name.into(), p, e))
                };
            }
            let base = name.trim_end_matches(".jsonc").trim_end_matches(".json");
            match base.split_once('/') {
                None => match base {
                    "anims" => g.anims = Library::parse(v),
                    "tuning" => g.tuning = read!(),
                    "style" => g.style = read!(),
                    "items" => g.items = read!(),
                    "hazards" => g.hazards = kinds(read!()),
                    "perks" => g.perks = read!(),
                    "night" => g.night = read!(),
                    "story" => g.story = read!(),
                    "shell" => g.shell = read!(),
                    "sounds" => g.sfx = v.clone(),
                    "band" => g.band = v.clone(),
                    _ => bad.push(format!("{name}: no file of this name is read{}", instead(base, ["anims", "tuning", "style", "items", "hazards", "perks", "night", "story", "shell", "sounds", "band", "shapes"]))),
                },
                Some(("fighters", id)) => {
                    // The one it starts from, and the one that starts from, and so on: the last is laid down first.
                    let mut line = vec![(name.to_string(), v)];
                    while let Some(b) = line.last().unwrap().1.get("base").and_then(|b| b.as_str()) {
                        let file = format!("fighters/{b}.jsonc");
                        let known = raw.keys().filter_map(|k| k.strip_prefix("fighters/")?.strip_suffix(".jsonc"));
                        match raw.get(file.as_str()) {
                            _ if line.iter().any(|l| l.0 == file) => bad.push(format!("{name}: base: goes round in a circle, back to \"{b}\"")),
                            None => bad.push(format!("{}: base: no fighter called \"{b}\"{}", line.last().unwrap().0, instead(b, known))),
                            Some(p) => {
                                line.push((file, p));
                                continue;
                            }
                        }
                        break;
                    }
                    let f = if line.len() == 1 {
                        read!()
                    } else {
                        let mut m = Value::Null;
                        line.iter().rev().for_each(|l| overlay(&mut m, l.1));
                        typed(&m, |p, e| {
                            let at = way(p);
                            let file = line.iter().find(|l| holds(l.1, &at)).map_or(name, |l| &l.0);
                            cut(&mut bad, file.into(), p, e)
                        })
                    };
                    g.fighters.insert(id.into(), f);
                }
                Some(("stages", id)) => {
                    g.stages.insert(id.into(), read!());
                }
                Some(("scenes", id)) => {
                    g.scenes.insert(id.into(), read!());
                }
                Some(("songs", id)) => {
                    g.songs.insert(id.into(), v.clone());
                }
                Some((dir, _)) => bad.push(format!("{name}: no folder of this name is read{}", instead(dir, ["fighters", "stages", "scenes", "songs"]))),
            }
        }

        for s in g.stages.values_mut() {
            s.settle(&g.hazards);
        }

        // What somebody has from their base is wrong in that file and not in theirs.
        let place = |file: &str, at: &str| {
            let mut f = file.to_string();
            for _ in 0..raw.len() {
                let Some(v) = raw.get(f.as_str()).filter(|v| !holds(v, at)) else { return f };
                let Some(b) = v.get("base").and_then(|b| b.as_str()) else { break };
                f = format!("fighters/{b}.jsonc");
            }
            file.into()
        };
        let mut c = Check { g: &g, gone, file: &place, bad };
        c.everything();
        for (&name, v) in &raw {
            c.sculpt(name, "", v);
        }
        // Four of them may have it from one, and it is still one mistake.
        let mut seen = BTreeSet::new();
        let bad: Vec<String> = c.bad.into_iter().filter(|b| seen.insert(b.clone())).collect();
        if bad.is_empty() { Ok(g) } else { Err(bad) }
    }

    /// Whether there is such an item, for names in a file. No name is fine.
    pub fn item(&self, name: &str) -> Result<(), String> {
        if name.is_empty() || self.items.contains_key(name) { Ok(()) } else { Err(format!("\"{name}\" is no item")) }
    }

    /// One of the pictures the engine asks for by name; where a game has not
    /// got it, the one behind its title.
    pub fn scene(&self, name: &str) -> Stage {
        self.scenes.get(name).or(self.scenes.get("title")).cloned().unwrap_or_default()
    }
}

/// Whether there is anything at `moves.jab.hits[0]` in a file.
fn holds(v: &Value, at: &str) -> bool {
    let at = at.split(':').next().unwrap_or("");
    at.split(['.', '[']).try_fold(v, |v, k| match k.strip_suffix(']') {
        Some(n) => v.get(n.parse::<usize>().ok()?),
        None => v.get(k),
    }).is_some()
}
