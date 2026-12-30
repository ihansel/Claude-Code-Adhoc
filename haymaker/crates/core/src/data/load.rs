//! Reading the files, laying one over another, and checking them.

use super::*;
use crate::device::{Device, DEVICES};

#[derive(Clone, Debug, Default)]
pub struct GameData {
    pub tuning: Tuning,
    pub anims: Library,
    pub fighters: BTreeMap<String, Fighter>,
    pub items: BTreeMap<String, ItemDef>,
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
    pub sfx: Value,
    pub band: Value,
    pub songs: BTreeMap<String, Value>,
}

pub(crate) fn overlay(a: &mut Value, b: &Value) {
    match (a, b) {
        (Value::Object(x), Value::Object(y)) => {
            for (k, v) in y {
                match x.get_mut(k) {
                    Some(w) => overlay(w, v),
                    None => {
                        x.insert(k.clone(), v.clone());
                    }
                }
            }
        }
        (a, b) => *a = b.clone(),
    }
}

pub(crate) fn typed<T: for<'a> Deserialize<'a>>(file: &str, v: Value) -> Result<T, String> {
    serde_json::from_value(v).map_err(|e| format!("{file}: {e}"))
}

/// The raw files, as shipped or as edited live.
#[derive(Clone, Debug)]
pub struct Files(pub BTreeMap<String, String>);
impl Default for Files {
    fn default() -> Self {
        Files(FILES.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect())
    }
}

impl GameData {
    pub fn load(files: &Files) -> Result<GameData, String> {
        GameData::with(files, &[])
    }
    /// The same, with devices of the game's own after those of the engine.
    pub fn with(files: &Files, more: &[Device]) -> Result<GameData, String> {
        let mut g = GameData { devices: [DEVICES, more].concat(), ..GameData::default() };
        let mut raw: BTreeMap<String, Value> = BTreeMap::new();
        for (name, text) in &files.0 {
            let v = parse_jsonc(text).map_err(|e| format!("{name}: {e}"))?;
            let stem = |p: &str| name.strip_prefix(p).and_then(|s| s.split('.').next()).map(|s| s.to_string());
            if name.starts_with("anims") {
                g.anims = Library::parse(&v);
            } else if name.starts_with("tuning") {
                g.tuning = typed(name, v)?;
            } else if name.starts_with("items") {
                g.items = typed(name, v)?;
            } else if name.starts_with("hazards") {
                g.hazards = kinds(typed(name, v)?);
            } else if name.starts_with("perks") {
                g.perks = typed(name, v)?;
            } else if name.starts_with("night") {
                g.night = typed(name, v)?;
            } else if name.starts_with("story") {
                g.story = typed(name, v)?;
            } else if name.starts_with("sounds") {
                g.sfx = v;
            } else if name.starts_with("band") {
                g.band = v;
            } else if let Some(s) = stem("fighters/") {
                raw.insert(s, v);
            } else if let Some(s) = stem("stages/") {
                g.stages.insert(s, typed(name, v)?);
            } else if let Some(s) = stem("scenes/") {
                g.scenes.insert(s, typed(name, v)?);
            } else if let Some(s) = stem("songs/") {
                g.songs.insert(s, v);
            }
        }
        for (k, v) in &raw {
            let mut chain = vec![v.clone()];
            let mut b = v.get("base").and_then(|x| x.as_str()).map(|s| s.to_string());
            while let Some(n) = b {
                if chain.len() > 6 {
                    return Err(format!("fighters/{k}: base loops"));
                }
                let p = raw.get(&n).ok_or_else(|| format!("fighters/{k}: no base called \"{n}\""))?;
                chain.push(p.clone());
                b = p.get("base").and_then(|x| x.as_str()).map(|s| s.to_string());
            }
            let mut m = chain.pop().unwrap();
            while let Some(n) = chain.pop() {
                overlay(&mut m, &n);
            }
            g.fighters.insert(k.clone(), typed(&format!("fighters/{k}"), m)?);
        }
        for s in g.stages.values_mut() {
            s.settle(&g.hazards);
        }
        g.check()?;
        Ok(g)
    }

    /// Whether there is such an item, for names in a file. No name is fine.
    pub fn item(&self, name: &str) -> Result<(), String> {
        if name.is_empty() || self.items.contains_key(name) { Ok(()) } else { Err(format!("\"{name}\" is no item")) }
    }

    /// Catches dangling names early, with a message that says where.
    pub fn check(&self) -> Result<(), String> {
        for (k, f) in &self.fighters {
            let lib = self.anims.with(&Library::parse(&f.anims));
            for (m, mv) in &f.moves {
                if !lib.clips.contains_key(&mv.clip) {
                    return Err(format!("fighters/{k}: move {m} wants clip \"{}\", which does not exist", mv.clip));
                }
                if let Some(s) = &mv.shot {
                    if s.item != "held" && s.item != "floor" && !self.items.contains_key(&s.item) {
                        return Err(format!("fighters/{k}: move {m} throws unknown item \"{}\"", s.item));
                    }
                    if !s.pull.is_empty() && f.moves.get(&s.pull).is_none_or(|p| p.hits.is_empty()) {
                        return Err(format!("fighters/{k}: move {m} is pulled into \"{}\", which is no blow", s.pull));
                    }
                }
            }
            if let Some((m, mv)) = f.moves.iter().find(|(_, mv)| !mv.with.is_empty() && !self.items.contains_key(&mv.with)) {
                return Err(format!("fighters/{k}: move {m} is made with \"{}\", which is no item", mv.with));
            }
            let held = f.moves.values().flat_map(|m| m.cues.iter().map(|c| &c.wield)).chain(f.brain.exit.iter().map(|e| &e.leaves));
            if let Some(n) = held.filter(|n| !n.is_empty()).find(|n| !self.items.contains_key(*n)) {
                return Err(format!("fighters/{k}: \"{n}\" is no item"));
            }
            if let Some((m, _)) = f.moves.iter().find(|(_, mv)| mv.beam.as_ref().is_some_and(|b| b.path.len() < 2 || b.path.windows(2).any(|w| w[1][0] <= w[0][0]))) {
                return Err(format!("fighters/{k}: move {m}: a beam needs a path of two places or more, in order"));
            }
            for n in f.brain.tactics.iter().map(|t| &t.mv).chain(f.brain.once.iter().map(|o| &o.1)) {
                if !f.moves.contains_key(n) {
                    return Err(format!("fighters/{k}: tactic uses unknown move \"{n}\""));
                }
            }
            let said = f.moves.values().flat_map(|m| m.cues.iter().map(|c| &c.raise)).chain(f.brain.cues.iter().map(|c| &c.1));
            if let Some(c) = said.filter_map(|c| c.strip_prefix("belts:")).find(|c| crate::belts::Works::default().read(c).is_none()) {
                return Err(format!("fighters/{k}: the belts do not know what \"{c}\" means"));
            }
            let b = &f.binds;
            if f.hero && f.binds.chain.is_empty() {
                return Err(format!("fighters/{k}: a hero needs at least one blow in \"chain\""));
            }
            for n in b.chain.iter().chain([&b.finish_lift, &b.finish_push, &b.charge, &b.back, &b.dash, &b.air, &b.air_down, &b.air_neutral, &b.special, &b.special_dir, &b.special_air, &b.superm, &b.pummel, &b.throw_fwd, &b.throw_back, &b.swing, &b.stab, &b.toss, &b.flick]) {
                if !n.is_empty() && !f.moves.contains_key(n) {
                    return Err(format!("fighters/{k}: bind names unknown move \"{n}\""));
                }
            }
        }
        for (k, s) in &self.scenes {
            for c in &s.cast {
                if !PLAYING.contains(&c.who.as_str()) && !self.fighters.contains_key(&c.who) {
                    return Err(format!("scenes/{k}: nobody called \"{}\"", c.who));
                }
            }
        }
        for k in &self.hazards {
            if let Some(n) = k.heard.iter().chain([&k.sfx]).find(|n| !n.is_empty() && self.sfx.get(n.as_str()).is_none()) {
                return Err(format!("hazards: \"{}\" sounds like \"{n}\", which is no sound", k.name));
            }
        }
        for (k, s) in &self.stages {
            if let Some(h) = s.hazards.iter().find(|h| !self.hazards.iter().any(|k| k.name == h.kind)) {
                return Err(format!("stages/{k}: no hazard called \"{}\"", h.kind));
            }
            if let Some(h) = s.hazards.iter().find(|h| h.does == Does::Eats && !self.items.contains_key(&h.makes)) {
                return Err(format!("stages/{k}: what eats people makes \"{}\", which is no item", h.makes));
            }
            if let Some(d) = s.devices.keys().find(|d| !self.devices.iter().any(|v| v.name == *d)) {
                return Err(format!("stages/{k}: no device called \"{d}\""));
            }
            self.devices.iter().filter(|d| (d.on)(s)).try_for_each(|d| (d.check)(s, self)).map_err(|e| format!("stages/{k}: {e}"))?;
        }
        for (k, p) in &self.perks {
            if let Some(g) = p.show.gang.iter().find(|g| !self.fighters.contains_key(&g.0)) {
                return Err(format!("perks: \"{k}\" is shown on \"{}\", whom nobody knows", g.0));
            }
            for (_, who, what) in p.show.play.iter().filter(|c| !c.2.starts_with('+')) {
                // Of the heroes any may stand there, so all of them have to know it.
                let can = |f: &Fighter| f.binds.named(what).is_some_and(|m| !m.is_empty()) || f.moves.contains_key(what);
                let ok = match who.checked_sub(1) {
                    None => self.fighters.values().filter(|f| f.hero).all(can),
                    Some(i) => p.show.gang.get(i).and_then(|g| self.fighters.get(&g.0)).is_some_and(can),
                };
                if !ok {
                    return Err(format!("perks: in what \"{k}\" shows, number {who} has no move \"{what}\""));
                }
            }
        }
        if self.story.ranks.last().is_some_and(|r| *r != Rank { mark: r.mark.clone(), ..Rank::default() }) {
            return Err("story: the last of the ranks is for everybody and may ask for nothing".into());
        }
        self.night.check(self)?;
        let known = |id: &str| id.is_empty() || self.story.nodes.iter().any(|n| n.id == id);
        if !known(&self.story.start) {
            return Err(format!("story: it starts at \"{}\", which does not exist", self.story.start));
        }
        if !self.story.villain.is_empty() && !self.fighters.contains_key(&self.story.villain) {
            return Err(format!("story: \"{}\" is on the cover, whom nobody knows", self.story.villain));
        }
        for n in &self.story.nodes {
            if let Some(to) = n.choices.iter().map(|c| &c.1).chain([&n.next]).find(|to| !known(to)) {
                return Err(format!("story: \"{}\" leads to \"{to}\", which does not exist", n.id));
            }
            if n.kind == "stage" && !self.stages.contains_key(&n.stage) {
                return Err(format!("story: \"{}\" wants stages/{}, which does not exist", n.id, n.stage));
            }
        }
        let shown = |n: &Node| n.views.iter().flat_map(|v| &v.cast).chain(n.panels.iter().flat_map(|p| &p.cast)).cloned().collect::<Vec<_>>();
        for c in self.story.nodes.iter().flat_map(shown) {
            if !PLAYING.contains(&c.who.as_str()) && !self.fighters.contains_key(&c.who) {
                return Err(format!("story: a picture shows \"{}\", whom nobody knows", c.who));
            }
        }
        for n in self.story.nodes.iter().flat_map(|n| &n.panels) {
            if !self.scenes.contains_key(&n.art) {
                return Err(format!("story: panel wants scenes/{}, which does not exist", n.art));
            }
            if let Some((h, _)) = self.story.lead_lines.iter().find(|l| !n.say.is_empty() && !l.1.contains_key(&n.say)) {
                return Err(format!("story: a panel has {h} say \"{}\", for which lead_lines has no words", n.say));
            }
        }
        for (k, s) in &self.stages {
            if let Some((n, _)) = s.mood.pages.iter().find(|p| p.1.len() != 5) {
                return Err(format!("stages/{k}: the page \"{n}\" needs five colours"));
            }
            let who = s.encounters.iter().flat_map(|e| e.waves.iter().flatten()).filter_map(|p| self.fighters.get(&p.who)).flat_map(|f| f.brain.cues.iter().map(|c| &c.1).chain(f.moves.values().flat_map(|m| m.cues.iter().map(|c| &c.raise))));
            for f in s.encounters.iter().flat_map(|e| e.start.iter().chain(&e.end)).chain(who) {
                match f.strip_prefix("page:") {
                    Some(n) if !n.is_empty() && !s.mood.pages.contains_key(n) => return Err(format!("stages/{k}: a cue wants the page \"{n}\", which this stage does not have")),
                    _ => {}
                }
            }
            for e in &s.encounters {
                for sp in e.waves.iter().flatten() {
                    if !self.fighters.contains_key(&sp.who) {
                        return Err(format!("stages/{k}: spawn names unknown fighter \"{}\"", sp.who));
                    }
                }
                for sc in [&e.before, &e.after] {
                    if !sc.is_empty() && !self.story.scenes.contains_key(sc) {
                        return Err(format!("stages/{k}: unknown scene \"{sc}\""));
                    }
                }
            }
            if !s.mood.light.is_empty() && !LIGHTS.contains(&s.mood.light.as_str()) {
                return Err(format!("stages/{k}: no light called \"{}\"; there are {}", s.mood.light, LIGHTS.join(", ")));
            }
            if let Some(b) = &s.bonus {
                for sc in [&b.win, &b.lose] {
                    if !sc.is_empty() && !self.story.scenes.contains_key(sc) {
                        return Err(format!("stages/{k}: unknown scene \"{sc}\""));
                    }
                }
                if !s.props.iter().any(|p| self.items.get(&p.item).is_some_and(|d| d.half[0] > 0.0)) {
                    return Err(format!("stages/{k}: a bonus round needs something big to break (an item with \"half\")"));
                }
            }
            for p in &s.props {
                for n in [&p.item, &p.holds] {
                    if !n.is_empty() && !self.items.contains_key(n) {
                        return Err(format!("stages/{k}: unknown item \"{n}\""));
                    }
                }
            }
        }
        Ok(())
    }
}
