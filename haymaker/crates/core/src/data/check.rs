//! Every name in the data that stands for something else, looked up once when
//! the game is loaded. After this no name can dangle, and whoever wrote one
//! wrong hears of all of them at once, with where it is and what was meant.

use super::typed::instead;
use super::*;
use haymaker_forge::look::*;
use haymaker_forge::look::mat;
use haymaker_forge::sets::sm;
use haymaker_forge::{props, rig, sets};
use std::collections::BTreeSet;
use std::fmt::Arguments;

/// Ways in, for an arrival and for whoever is called.
pub const WAYS: [&str; 7] = ["left", "right", "drop", "door", "sea", "wait", "tin"];
/// The cues the engine does something at. A stage may have more of its own, as
/// long as a piece of its scenery waits for them.
pub const CUES: [&str; 14] = ["thunder", "lamp", "lens", "dark", "light", "tunnel", "rise", "top", "brake", "sluice", "snap", "hoist", "home", "jolt"];
pub const MOODS: [&str; 8] = ["calm", "angry", "hurt", "laugh", "smug", "shock", "sad", "grim"];
const GRIPS: [&str; 13] = ["collar", "nape", "neck", "chest", "back", "belt", "waist", "thigh", "ear", "ankle_r", "ankle_l", "wrist_r", "wrist_l"];
const FLOORS: [&str; 6] = ["asphalt", "deck", "flags", "tiles", "water", "void"];
const SKIES: [&str; 4] = ["night", "day", "stormsky", "void"];
const FAR: [&str; 6] = ["skyline", "harbor", "sea", "rooftops", "hills", "keep"];
const STATS: [&str; 8] = ["power", "hp", "speed", "meter", "regain", "throw", "weapon", "reach"];
const FLAGS: [&str; 6] = ["shock_finish", "burn_air", "blast_throw", "slow_dodge", "echo_parry", "thorns"];
const KINDS: [&str; 5] = ["weapon", "food", "cash", "prop", "shot"];
const NODES: [&str; 5] = ["panels", "stage", "choice", "perk", "credits"];

pub(crate) struct Check<'a> {
    pub g: &'a GameData,
    /// What was cut out for another mistake. Nobody needs to hear that it is missing as well.
    pub gone: BTreeSet<String>,
    /// Which file a thing stands in: what a fighter has from their `base` is wrong there.
    pub file: &'a dyn Fn(&str, &str) -> String,
    pub bad: Vec<String>,
}

fn keys<T>(m: &BTreeMap<String, T>) -> impl Iterator<Item = &str> + Clone {
    m.keys().map(|k| k.as_str())
}
type Obj = serde_json::Map<String, Value>;
fn entries(m: &Obj) -> impl Iterator<Item = &str> + Clone {
    m.keys().map(|k| k.as_str())
}
/// `#c2452f`, and a shine and a glow after it if need be.
fn colour(c: &str) -> bool {
    let mut w = c.split_whitespace();
    let hex = w.next().and_then(|h| h.strip_prefix('#')).is_some_and(|h| h.len() == 6 && h.bytes().all(|b| b.is_ascii_hexdigit()));
    hex && w.all(|n| n.parse::<f32>().is_ok())
}

impl Check<'_> {
    pub fn say(&mut self, file: &str, at: Arguments, what: String) {
        let at = at.to_string();
        let file = (self.file)(file, &at);
        self.bad.push(if at.is_empty() { format!("{file}: {what}") } else { format!("{file}: {at}: {what}") });
    }
    /// Looks one name up. An empty one means nothing and is always fine.
    /// Whatever is sculpted in the files themselves, part by part: a part that
    /// cannot be read would not be missed until somebody saw the hole.
    pub fn sculpt(&mut self, file: &str, at: &str, v: &Value) {
        let look = |c: &mut Self, l: Option<&str>| {
            if let Some(p) = l {
                c.say(file, format_args!("{at}"), format!("no such part, or not enough numbers: \"{p}\""));
            }
        };
        match v {
            Value::String(s) if s.starts_with(':') => {
                let s = s[1..].trim_start_matches("chest ").trim_start_matches("hips ");
                look(self, props::unread(s.split(';'), &mat::NAMES));
            }
            Value::Array(l) if at.ends_with("parts") => look(self, props::unread(l.iter().filter_map(|p| p.as_str()), &sm::NAMES)),
            Value::Array(l) => l.iter().enumerate().for_each(|(n, v)| self.sculpt(file, &format!("{at}[{n}]"), v)),
            Value::Object(m) => m.iter().for_each(|(k, v)| self.sculpt(file, &if at.is_empty() { k.clone() } else { format!("{at}.{k}") }, v)),
            _ => {}
        }
    }
    fn name<'n>(&mut self, file: &str, at: Arguments, kind: &str, name: &str, all: impl Iterator<Item = &'n str> + Clone) {
        // One that begins with a colon is no name but the thing itself: `sculpt` reads those.
        if !name.is_empty() && !name.starts_with(':') && !all.clone().any(|a| a == name) && !self.gone.contains(name) {
            self.say(file, at, format!("no {kind} called \"{name}\"{}", instead(name, all)));
        }
    }
    fn word(&mut self, file: &str, at: Arguments, name: &str, all: &[&str]) {
        self.name(file, at, "choice", name, all.iter().copied());
    }
    fn who(&mut self, file: &str, at: Arguments, name: &str) {
        self.name(file, at, "fighter", name, keys(&self.g.fighters));
    }
    fn item(&mut self, file: &str, at: Arguments, name: &str) {
        self.name(file, at, "item", name, keys(&self.g.items));
    }
    fn sound(&mut self, file: &str, at: Arguments, name: &str) {
        self.name(file, at, "sound", name, self.g.sfx.as_object().into_iter().flat_map(entries));
    }
    fn song(&mut self, file: &str, at: Arguments, name: &str) {
        self.name(file, at, "song", name, keys(&self.g.songs));
    }
    fn paint(&mut self, file: &str, at: Arguments, c: &str) {
        if !c.is_empty() && !colour(c) {
            self.say(file, at, format!("\"{c}\" is no colour; write it like \"#c2452f\""));
        }
    }
    fn palette(&mut self, file: &str, at: Arguments, p: &BTreeMap<String, String>) {
        for (slot, c) in p {
            self.name(file, format_args!("{at}.{slot}"), "colour slot", slot, mat::NAMES.iter().skip(1).copied());
            self.paint(file, format_args!("{at}.{slot}"), c);
        }
    }
    fn model(&mut self, file: &str, at: Arguments, m: &str) {
        if !m.is_empty() && !m.starts_with(':') && props::named(m).is_none() {
            self.say(file, at, format!("nothing is sculpted under the name \"{m}\""));
        }
    }
    /// A clip somebody has: a shared one, or one of their own.
    fn clip(&mut self, file: &str, at: Arguments, who: &str, name: &str) {
        let own = self.g.fighters.get(who).and_then(|f| f.anims.get("clips")).and_then(|c| c.as_object());
        self.name(file, at, "clip", name, entries(&self.g.anims.clips).chain(own.into_iter().flat_map(entries)));
    }
    /// A cue that is raised: in one stage, or by somebody who may turn up in any.
    fn cue(&mut self, file: &str, at: Arguments, c: &str, stage: Option<&Stage>) {
        let Some((kind, what)) = c.split_once(':') else {
            let own: Vec<&str> = stage.into_iter().flat_map(|s| &s.wall).flat_map(|p| [p.str("when", ""), p.str("until", "")]).collect();
            return self.name(file, at, "cue", c, CUES.into_iter().chain(own));
        };
        match kind {
            "music" if what == "boss" => {}
            "music" => self.song(file, at, what),
            "page" => {
                if let Some(s) = stage {
                    self.name(file, at, "page of this stage", what, keys(&s.mood.pages));
                }
            }
            "belts" => {
                if crate::belts::Works::default().read(what).is_none() {
                    self.say(file, at, format!("the belts do not know what \"{what}\" means; there are stop, jolt, go, turn, x1.8 and 0.5"));
                }
            }
            "ship" => {
                if what.parse::<usize>().is_err() {
                    self.word(file, at, what, &["call", "self"]);
                }
            }
            "breach" => {}
            _ => self.name(file, at, "kind of cue", kind, ["music", "page", "belts", "ship"].into_iter()),
        }
    }
    fn cast(&mut self, file: &str, at: Arguments, cast: &[Cast]) {
        for (n, c) in cast.iter().enumerate() {
            let playing = PLAYING.contains(&c.who.as_str());
            if !playing {
                self.name(file, format_args!("{at}[{n}].who"), "fighter", &c.who, keys(&self.g.fighters).chain(PLAYING));
                self.tint(file, format_args!("{at}[{n}].tint"), &c.who, &c.tint);
            }
            self.clip(file, format_args!("{at}[{n}].clip"), &c.who, &c.clip);
            self.item(file, format_args!("{at}[{n}].item"), &c.item);
        }
    }
    fn tint(&mut self, file: &str, at: Arguments, who: &str, tint: &str) {
        if let Some(f) = self.g.fighters.get(who) {
            self.name(file, at, &format!("tint of {who}"), tint, keys(&f.tints));
        }
    }

    pub fn everything(&mut self) {
        let g = self.g;
        for (k, f) in &g.fighters {
            self.fighter(&format!("fighters/{k}.jsonc"), k, f);
        }
        self.anims("anims.jsonc", "", &g.anims.poses, &g.anims.clips);
        for (k, d) in &g.items {
            self.thing("items.jsonc", k, d);
        }
        for h in &g.hazards {
            for (n, x) in h.heard.iter().enumerate() {
                self.sound("hazards.jsonc", format_args!("{}.heard[{n}]", h.name), x);
            }
            self.sound("hazards.jsonc", format_args!("{}.sfx", h.name), &h.sfx);
        }
        for (k, s) in &g.stages {
            self.stage(&format!("stages/{k}.jsonc"), s);
        }
        for (k, s) in &g.scenes {
            self.stage(&format!("scenes/{k}.jsonc"), s);
        }
        for (k, p) in &g.perks {
            self.perk("perks.jsonc", k, p);
        }
        self.story("story.jsonc", &g.story);
        self.shell("shell.jsonc", &g.shell);
        self.night("night.jsonc", &g.night);
        self.item("tuning.jsonc", format_args!("spite.drop"), &g.tuning.spite.drop);
        if !g.fighters.values().any(|f| f.hero) {
            self.say("fighters", format_args!(""), "nobody has \"hero\": true, so there is nobody to play".into());
        }
    }

    fn fighter(&mut self, file: &str, id: &str, f: &Fighter) {
        self.look(file, format_args!("look"), &f.look);
        for (n, k) in f.kin.iter().enumerate() {
            self.kin(file, format_args!("kin[{n}]"), k);
        }
        if let Some(k) = &f.beaten {
            self.kin(file, format_args!("beaten"), k);
        }
        for (t, p) in &f.tints {
            self.palette(file, format_args!("tints.{t}"), p);
        }
        self.paint(file, format_args!("color"), &f.color);
        self.clip(file, format_args!("cover"), id, &f.cover);
        for (n, l) in f.last.iter().enumerate() {
            self.clip(file, format_args!("last[{n}].clip"), id, &l.clip);
        }
        self.item(file, format_args!("wields"), &f.wields);
        self.model(file, format_args!("tin"), &f.tin);
        self.sound(file, format_args!("tread"), &f.tread);
        let none = Obj::new();
        let own = |k: &str| f.anims.get(k).and_then(|x| x.as_object()).unwrap_or(&none);
        self.anims(file, "anims.", own("poses"), own("clips"));
        if let Some(o) = f.anims.as_object() {
            for k in o.keys() {
                self.name(file, format_args!("anims.{k}"), "part of anims", k, ["poses", "clips", "takes"].into_iter());
            }
        }

        let b = &f.binds;
        if f.hero && b.chain.is_empty() && !self.gone.contains("chain") {
            self.say(file, format_args!("binds.chain"), "a hero needs at least one blow in it".into());
        }
        for (n, m) in b.chain.iter().enumerate() {
            self.name(file, format_args!("binds.chain[{n}]"), "move", m, keys(&f.moves));
        }
        for k in Binds::NAMES {
            self.name(file, format_args!("binds.{k}"), "move", b.named(k).map_or("", |m| m), keys(&f.moves));
        }

        for (k, m) in &f.moves {
            let at = format_args!("moves.{k}").to_string();
            if m.clip.is_empty() && !self.gone.contains("clip") {
                self.say(file, format_args!("{at}"), "needs a \"clip\"".into());
            }
            self.clip(file, format_args!("{at}.clip"), id, &m.clip);
            self.sound(file, format_args!("{at}.sfx"), &m.sfx);
            self.item(file, format_args!("{at}.with"), &m.with);
            self.name(file, format_args!("{at}.then"), "move", m.then.as_deref().unwrap_or(""), keys(&f.moves));
            for (n, h) in m.hits.iter().enumerate() {
                self.sound(file, format_args!("{at}.hits[{n}].sfx"), &h.sfx);
                self.word(file, format_args!("{at}.hits[{n}].fx"), &h.fx, &FX);
            }
            for (n, c) in m.cues.iter().enumerate() {
                self.sound(file, format_args!("{at}.cues[{n}].sfx"), &c.sfx);
                self.word(file, format_args!("{at}.cues[{n}].fx"), &c.fx, &["dust", "quake", "burst"]);
                self.item(file, format_args!("{at}.cues[{n}].wield"), &c.wield);
                self.cue(file, format_args!("{at}.cues[{n}].raise"), &c.raise, None);
            }
            if let Some(s) = &m.shot {
                self.name(file, format_args!("{at}.shot.item"), "item", &s.item, keys(&self.g.items).chain(["held", "floor"]));
                self.name(file, format_args!("{at}.shot.pull"), "move", &s.pull, keys(&f.moves));
                if f.moves.get(&s.pull).is_some_and(|p| p.hits.is_empty()) {
                    self.say(file, format_args!("{at}.shot.pull"), format!("\"{}\" hits nobody, and has to", s.pull));
                }
            }
            if let Some(t) = &m.throw {
                for (n, h) in t.grip.iter().enumerate() {
                    self.word(file, format_args!("{at}.throw.grip[{n}]"), h, &GRIPS);
                }
            }
            if m.beam.as_ref().is_some_and(|b| b.path.len() < 2 || b.path.windows(2).any(|w| w[1][0] <= w[0][0])) {
                self.say(file, format_args!("{at}.beam.path"), "needs two places or more, in the order of their ticks".into());
            }
        }

        let b = &f.brain;
        for (n, t) in b.tactics.iter().enumerate() {
            self.name(file, format_args!("brain.tactics[{n}].move"), "move", &t.mv, keys(&f.moves));
        }
        for (k, m) in [("opener", &b.opener), ("answer", &b.answer)] {
            if !m.is_empty() {
                self.name(file, format_args!("brain.{k}"), "move", m, keys(&f.moves));
            }
        }
        if b.floors.windows(2).any(|w| w[1] >= w[0]) {
            self.say(file, format_args!("brain.floors"), "go from the top down".into());
        }
        for (n, o) in b.once.iter().enumerate() {
            self.name(file, format_args!("brain.once[{n}]"), "move", &o.1, keys(&f.moves));
        }
        for (n, i) in b.sack.iter().enumerate() {
            self.item(file, format_args!("brain.sack[{n}]"), i);
        }
        for (n, c) in b.calls.iter().enumerate() {
            self.who(file, format_args!("brain.calls[{n}]"), &c.1);
        }
        for (n, c) in b.cues.iter().enumerate() {
            self.cue(file, format_args!("brain.cues[{n}]"), &c.1, None);
        }
        self.word(file, format_args!("brain.send"), &b.send, &WAYS);
        self.clip(file, format_args!("brain.release"), "", &b.release);
        if let Some(e) = &b.exit {
            self.clip(file, format_args!("brain.exit.clip"), id, &e.clip);
            self.item(file, format_args!("brain.exit.leaves"), &e.leaves);
            for (n, c) in e.cues.iter().enumerate() {
                self.cue(file, format_args!("brain.exit.cues[{n}]"), &c.1, None);
            }
            for (n, s) in e.sounds.iter().enumerate() {
                self.sound(file, format_args!("brain.exit.sounds[{n}]"), &s.1);
            }
        }
    }

    fn look(&mut self, file: &str, at: Arguments, l: &Look) {
        for (k, w, all) in [("hair", &l.hair, HAIR), ("hat", &l.hat, HATS), ("top", &l.top, TOPS), ("over", &l.over, OVERS), ("legs", &l.legs, LEGS), ("shoes", &l.shoes, SHOES), ("hands", &l.hands, HANDS), ("blacks", &l.blacks, BLACKS), ("mark", &l.mark, PRINTS)] {
            self.name(file, format_args!("{at}.{k}"), k, w, all.iter().copied());
        }
        self.worn(file, format_args!("{at}.face"), &l.face);
        self.worn(file, format_args!("{at}.gear"), &l.gear);
        for (n, m) in l.hurt.iter().enumerate().flat_map(|(n, l)| l.iter().map(move |m| (n, m))) {
            self.name(file, format_args!("{at}.hurt[{n}]"), "mark", m, MARKS.into_iter());
        }
        self.palette(file, format_args!("{at}.palette"), &l.palette);
    }
    /// The engine asks both lists for everything, so either may hold it.
    fn worn(&mut self, file: &str, at: Arguments, all: &[String]) {
        for (n, w) in all.iter().enumerate() {
            self.name(file, format_args!("{at}[{n}]"), "thing to wear", w, FACES.iter().chain(GEAR).copied());
        }
    }
    fn kin(&mut self, file: &str, at: Arguments, k: &Kin) {
        for (n, w, all) in [("hair", &k.hair, HAIR), ("hat", &k.hat, HATS), ("blacks", &k.blacks, BLACKS)] {
            self.name(file, format_args!("{at}.{n}"), n, w.as_deref().unwrap_or(""), all.iter().copied());
        }
        self.worn(file, format_args!("{at}.face"), k.face.as_deref().unwrap_or(&[]));
        self.worn(file, format_args!("{at}.gear"), k.gear.as_deref().unwrap_or(&[]));
        self.palette(file, format_args!("{at}.palette"), &k.palette);
        self.channels(file, format_args!("{at}.bearing"), &k.bearing);
    }

    /// Poses and clips: what they are laid over, and every channel in them.
    fn anims(&mut self, file: &str, at: &str, poses: &Obj, clips: &Obj) {
        let shared = &self.g.anims;
        let pose = |c: &mut Self, at: Arguments, v: Option<&Value>| c.name(file, at, "pose", v.and_then(|p| p.as_str()).unwrap_or(""), entries(&shared.poses).chain(entries(poses)));
        for (k, p) in poses {
            pose(self, format_args!("{at}poses.{k}.p"), p.get("p"));
            self.channels(file, format_args!("{at}poses.{k}"), p);
        }
        for (k, c) in clips {
            let Some(o) = c.as_object() else {
                self.say(file, format_args!("{at}clips.{k}"), "should be an object".into());
                continue;
            };
            for f in o.keys() {
                self.name(file, format_args!("{at}clips.{k}.{f}"), "part of a clip", f, ["keys", "loop", "stride", "wind", "slide", "turn", "like", "as", "set", "add", "sway", "late", "bob", "dip", "spin"].into_iter());
            }
            let like = c.get("like").and_then(|l| l.as_str()).unwrap_or("");
            self.name(file, format_args!("{at}clips.{k}.like"), "clip", like, entries(&shared.clips));
            pose(self, format_args!("{at}clips.{k}.as"), c.get("as"));
            for f in ["set", "add", "sway", "late", "bob", "dip"] {
                self.channels(file, format_args!("{at}clips.{k}.{f}"), &c[f]);
            }
            let frames = c.get("keys").and_then(|k| k.as_array());
            if like.is_empty() && frames.is_none_or(|f| f.is_empty()) {
                self.say(file, format_args!("{at}clips.{k}"), "needs a list of \"keys\", or another clip it is \"like\"".into());
            }
            for (n, key) in frames.into_iter().flatten().enumerate() {
                pose(self, format_args!("{at}clips.{k}.keys[{n}].p"), key.get("p"));
                self.channels(file, format_args!("{at}clips.{k}.keys[{n}]"), key);
            }
        }
    }
    fn channels(&mut self, file: &str, at: Arguments, v: &Value) {
        for (k, x) in v.as_object().into_iter().flatten().filter(|(k, _)| !matches!(k.as_str(), "p" | "d" | "n" | "e")) {
            self.name(file, format_args!("{at}.{k}"), "channel", k.trim_start_matches('+'), rig::CHANNELS.iter().map(|c| c.0));
            if !(x.is_number() || x.as_array().is_some_and(|l| l.iter().all(|n| n.is_number()))) {
                self.say(file, format_args!("{at}.{k}"), "should be a number or a list of them".into());
            }
        }
    }

    fn thing(&mut self, file: &str, id: &str, d: &ItemDef) {
        self.word(file, format_args!("{id}.kind"), &d.kind, &KINDS);
        self.word(file, format_args!("{id}.style"), &d.style, &["swing", "stab"]);
        self.word(file, format_args!("{id}.fx"), &d.fx, &FX);
        self.sound(file, format_args!("{id}.sfx"), &d.sfx);
        self.model(file, format_args!("{id}.model"), &d.model);
        for (k, l) in [("wears", &d.wears), ("coil", &d.coil)] {
            for (n, m) in l.iter().enumerate() {
                self.model(file, format_args!("{id}.{k}[{n}]"), m);
            }
        }
        self.palette(file, format_args!("{id}.palette"), &d.palette);
        if let Some(h) = &d.hangs {
            self.item(file, format_args!("{id}.hangs.item"), &h.item);
            self.item(file, format_args!("{id}.hangs.shut"), &h.shut);
        }
        if let Some(l) = &d.light {
            self.paint(file, format_args!("{id}.light[0]"), &l.0);
        }
    }

    fn stage(&mut self, file: &str, s: &Stage) {
        let before = self.bad.len();
        let g = self.g;
        self.song(file, format_args!("music"), &s.music);
        self.song(file, format_args!("boss_music"), &s.boss_music);
        self.name(file, format_args!("floor.kit"), "floor", &s.floor.kit, FLOORS.into_iter());
        self.name(file, format_args!("sky.kit"), "sky", &s.sky.kit, SKIES.into_iter());
        let mut kits = sets::kits();
        kits.push("cannery"); // what "factory" was called at first
        for (row, l, all) in [("far", &s.far, &FAR[..]), ("mid", &s.mid, &FAR[..]), ("wall", &s.wall, &kits[..]), ("front", &s.front, &kits[..])] {
            for (n, p) in l.iter().enumerate() {
                self.name(file, format_args!("{row}[{n}].kit"), "scenery", &p.kit, all.iter().copied());
            }
        }
        let m = &s.mood;
        self.name(file, format_args!("mood.light"), "light", &m.light, LIGHTS.into_iter());
        self.name(file, format_args!("mood.fall"), "weather", &m.fall, FALLS.into_iter());
        for (k, c) in [("key", &m.key), ("ambient", &m.ambient), ("rim", &m.rim), ("haze", &m.haze)] {
            self.paint(file, format_args!("mood.{k}"), c);
        }
        for (k, p) in m.pages.iter().map(|(k, p)| (format!("pages.{k}"), p)).chain([("page".to_string(), &m.page)]) {
            if p.len() != 5 && !(k == "page" && p.is_empty()) {
                self.say(file, format_args!("mood.{k}"), format!("needs five colours, and has {}", p.len()));
            }
            for (n, c) in p.iter().enumerate() {
                self.paint(file, format_args!("mood.{k}[{n}]"), c);
            }
        }
        for (n, l) in s.lamps.iter().enumerate() {
            self.word(file, format_args!("lamps[{n}].mode"), &l.mode, &["steady", "buzz", "flame", "ember", "pulse"]);
            self.paint(file, format_args!("lamps[{n}].color"), &l.color);
        }
        for (n, p) in s.props.iter().enumerate() {
            self.item(file, format_args!("props[{n}].item"), &p.item);
            self.item(file, format_args!("props[{n}].holds"), &p.holds);
        }
        for (n, l) in s.lessons.iter().enumerate() {
            self.word(file, format_args!("lessons[{n}].deed"), &l.deed, &["hit", "jump", "special", "dodge", "super", "grab", "run"]);
        }
        self.hazards(file, format_args!("hazards"), &s.hazards);
        for (n, e) in s.encounters.iter().enumerate() {
            for (w, p) in e.waves.iter().enumerate().flat_map(|(w, l)| l.iter().enumerate().map(move |(i, p)| ((w, i), p))) {
                let at = format!("encounters[{n}].waves[{}][{}]", w.0, w.1);
                self.who(file, format_args!("{at}.who"), &p.who);
                self.tint(file, format_args!("{at}.tint"), &p.who, &p.tint);
                self.item(file, format_args!("{at}.item"), &p.item);
                self.word(file, format_args!("{at}.from"), &p.from, &WAYS);
                if let Some(f) = g.fighters.get(&p.who).filter(|f| p.kin > f.kin.len() as i32) {
                    self.say(file, format_args!("{at}.kin"), format!("there are only {} of {}, counted from 0", f.kin.len() + 1, p.who));
                }
                // What they raise themselves has to mean something here too.
                let raised = g.fighters.get(&p.who).into_iter().flat_map(|f| f.brain.cues.iter().map(|c| &c.1).chain(f.moves.values().flat_map(|m| m.cues.iter().map(|c| &c.raise))));
                for c in raised.filter(|c| c.starts_with("page:")) {
                    self.cue(file, format_args!("{at}: raised by {}", p.who), c, Some(s));
                }
            }
            for (k, t) in [("before", &e.before), ("after", &e.after)] {
                self.name(file, format_args!("encounters[{n}].{k}"), "conversation in story.jsonc", t, keys(&g.story.scenes));
            }
            for (k, l) in [("start", &e.start), ("end", &e.end)] {
                for (i, c) in l.iter().enumerate() {
                    self.cue(file, format_args!("encounters[{n}].{k}[{i}]"), c, Some(s));
                }
            }
        }
        for (n, h) in s.hoists.iter().enumerate() {
            for (k, i) in [("item", &h.item), ("load", &h.load), ("heap", &h.heap), ("bits", &h.bits)] {
                self.item(file, format_args!("hoists[{n}].{k}"), i);
            }
        }
        if let Some(x) = &s.sluice {
            self.item(file, format_args!("sluice.keg"), &x.keg);
        }
        if let Some(h) = &s.house {
            self.item(file, format_args!("house.item"), &h.item);
        }
        if let Some(b) = &s.bonus {
            for (k, t) in [("win", &b.win), ("lose", &b.lose)] {
                self.name(file, format_args!("bonus.{k}"), "conversation in story.jsonc", t, keys(&g.story.scenes));
            }
            if !s.props.iter().any(|p| g.items.get(&p.item).is_some_and(|d| d.half[0] > 0.0)) {
                self.say(file, format_args!("bonus"), "a bonus round needs something big to break: a prop whose item has \"half\"".into());
            }
        }
        self.cast(file, format_args!("cast"), &s.cast);
        for id in s.devices.keys() {
            self.name(file, format_args!("devices.{id}"), "device", id, g.devices.iter().map(|d| d.name));
        }
        // A device says one thing at a time and not where: only once there is nothing better to say.
        let fine = self.bad.len() == before;
        for d in g.devices.iter().filter(|d| fine && (d.on)(s)) {
            if let Err(e) = (d.check)(s, g) {
                self.say(file, format_args!("{}", d.name), e);
            }
        }
    }
    fn hazards(&mut self, file: &str, at: Arguments, l: &[Hazard]) {
        for (n, h) in l.iter().enumerate() {
            self.name(file, format_args!("{at}[{n}].kind"), "hazard", &h.kind, self.g.hazards.iter().map(|k| k.name.as_str()));
            self.item(file, format_args!("{at}[{n}].makes"), &h.makes);
            if h.makes.is_empty() && self.g.hazards.iter().any(|k| k.name == h.kind && k.does == Does::Eats) {
                self.say(file, format_args!("{at}[{n}]"), "what eats people needs an item it \"makes\" of them".into());
            }
        }
    }

    fn perk(&mut self, file: &str, id: &str, p: &Perk) {
        self.model(file, format_args!("{id}.icon"), &if p.icon.is_empty() { String::new() } else { format!("i_{}", p.icon) });
        self.paint(file, format_args!("{id}.color"), &p.color);
        self.item(file, format_args!("{id}.item"), &p.item);
        for k in p.stat.keys() {
            self.name(file, format_args!("{id}.stat.{k}"), "number to change", k, STATS.into_iter());
        }
        for (n, k) in p.flags.iter().enumerate() {
            self.name(file, format_args!("{id}.flags[{n}]"), "rule", k, FLAGS.into_iter());
        }
        for (n, w) in p.show.gang.iter().enumerate() {
            self.who(file, format_args!("{id}.show.gang[{n}]"), &w.0);
        }
        for (n, (_, who, what)) in p.show.play.iter().enumerate().filter(|(_, c)| !c.2.starts_with('+')) {
            // Of the heroes any may stand there, so all of them have to know it.
            let can = |f: &Fighter| f.binds.named(what).is_some_and(|m| !m.is_empty()) || f.moves.contains_key(what);
            let not = match who.checked_sub(1) {
                None => self.g.fighters.iter().find(|(_, f)| f.hero && !can(f)).map(|(k, _)| k.clone()),
                Some(i) => p.show.gang.get(i).map_or(Some(format!("number {who}")), |w| self.g.fighters.get(&w.0).filter(|f| !can(f)).map(|_| w.0.clone())),
            };
            if let Some(k) = not {
                self.say(file, format_args!("{id}.show.play[{n}]"), format!("{k} has no move \"{what}\""));
            }
        }
    }

    fn shell(&mut self, file: &str, s: &Shell) {
        for (n, r) in s.title.iter().enumerate() {
            self.word(file, format_args!("title[{n}]"), r, &ROWS);
        }
        // These three come and go: a save, a comic, and a night with places in it.
        if s.title.iter().all(|r| [ROWS[0], ROWS[1], ROWS[5]].contains(&r.as_str())) {
            self.say(file, format_args!("title"), "needs a row that is always there".into());
        }
        for (k, w) in &s.words {
            if k.matches("{}").count() != w.matches("{}").count() {
                self.say(file, format_args!("words.{k}"), format!("\"{w}\" has to have as many {{}} as that"));
            }
        }
        for (k, v) in &s.songs {
            self.word(file, format_args!("songs"), k, &SONGS);
            self.song(file, format_args!("songs.{k}"), v);
        }
        for (k, v) in &s.scenes {
            self.word(file, format_args!("scenes"), k, &SCENES);
            self.name(file, format_args!("scenes.{k}"), "scene", v, keys(&self.g.scenes));
        }
        for (k, l) in &s.fx {
            self.word(file, format_args!("fx.{k}.like"), &l.like, &LOOKS);
            self.paint(file, format_args!("fx.{k}.c"), &l.c);
            self.sound(file, format_args!("fx.{k}.sound"), &l.sound);
            for (n, d) in l.draw.iter().enumerate() {
                self.word(file, format_args!("fx.{k}.draw[{n}].what"), &d.what, &STROKES);
                self.paint(file, format_args!("fx.{k}.draw[{n}].c"), &d.c);
                if d.t <= 0.0 {
                    self.say(file, format_args!("fx.{k}.draw[{n}].t"), "needs a tick or more".into());
                }
            }
        }
    }

    fn story(&mut self, file: &str, s: &Story) {
        let g = self.g;
        let ids = || s.nodes.iter().map(|n| n.id.as_str());
        self.name(file, format_args!("start"), "node", &s.start, ids());
        self.who(file, format_args!("villain"), &s.villain);
        for (n, x) in s.nodes.iter().enumerate() {
            let at = format!("nodes[{n}]");
            self.word(file, format_args!("{at}.kind"), &x.kind, &NODES);
            if s.nodes[..n].iter().any(|o| o.id == x.id) {
                self.say(file, format_args!("{at}.id"), format!("there are two called \"{}\"", x.id));
            }
            self.name(file, format_args!("{at}.next"), "node", &x.next, ids());
            for (i, c) in x.choices.iter().enumerate() {
                self.name(file, format_args!("{at}.choices[{i}]"), "node", &c.1, ids());
            }
            self.name(file, format_args!("{at}.stage"), "file in stages/", &x.stage, keys(&g.stages));
            for (k, empty) in [("stage", x.stage.is_empty()), ("choices", x.kind == "choice" && x.choices.is_empty()), ("panels", x.panels.is_empty())] {
                if empty && (x.kind == k || k == "choices") && !self.gone.contains(k) {
                    self.say(file, format_args!("{at}"), format!("needs \"{k}\""));
                }
            }
            for (i, v) in x.views.iter().enumerate() {
                self.cast(file, format_args!("{at}.views[{i}].cast"), &v.cast);
            }
            for (i, p) in x.panels.iter().enumerate() {
                self.name(file, format_args!("{at}.panels[{i}].art"), "file in scenes/", &p.art, keys(&g.scenes));
                self.sound(file, format_args!("{at}.panels[{i}].sfx"), &p.sfx);
                self.word(file, format_args!("{at}.panels[{i}].corner"), &p.corner, &["tl", "tr", "bl", "br"]);
                self.clip(file, format_args!("{at}.panels[{i}].shade"), "", &p.shade);
                self.cast(file, format_args!("{at}.panels[{i}].cast"), &p.cast);
                self.words(file, format_args!("{at}.panels[{i}].say"), &p.say);
            }
        }
        for (k, l) in &s.scenes {
            for (n, x) in l.iter().enumerate() {
                if !PLAYING.contains(&x.who.as_str()) {
                    self.name(file, format_args!("scenes.{k}[{n}].who"), "fighter", &x.who, keys(&g.fighters).chain(PLAYING));
                }
                self.word(file, format_args!("scenes.{k}[{n}].side"), &x.side, &["left", "right"]);
                self.word(file, format_args!("scenes.{k}[{n}].mood"), &x.mood, &MOODS);
                self.word(file, format_args!("scenes.{k}[{n}].then"), &x.then, &MOODS);
                self.words(file, format_args!("scenes.{k}[{n}].text"), x.text.strip_prefix('@').unwrap_or(""));
            }
        }
        for h in s.lead_lines.keys() {
            self.who(file, format_args!("lead_lines.{h}"), h);
        }
        for k in s.asides.keys() {
            self.name(file, format_args!("asides.{k}"), "kind of moment", k, ["big", "combo", "super", "blast", "splat", "over", "boss", "down", "last"].into_iter());
        }
        for (h, p) in &s.picks {
            self.who(file, format_args!("picks.{h}"), h);
            self.clip(file, format_args!("picks.{h}.clip"), h, &p.clip);
            self.sound(file, format_args!("picks.{h}.sfx"), &p.sfx);
        }
        if s.ranks.last().is_some_and(|r| *r != Rank { mark: r.mark.clone(), ..Rank::default() }) {
            self.say(file, format_args!("ranks[{}]", s.ranks.len() - 1), "the last of the ranks is for everybody, and may ask for nothing".into());
        }
    }
    /// Words each hero has their own of: all of them need some.
    fn words(&mut self, file: &str, at: Arguments, key: &str) {
        for (h, _) in self.g.story.lead_lines.iter().filter(|l| !key.is_empty() && !l.1.contains_key(key)) {
            self.say(file, at, format!("lead_lines.{h} has no words for \"{key}\"{}", instead(key, self.g.story.lead_lines[h].keys().map(|k| k.as_str()))));
        }
    }

    fn night(&mut self, file: &str, x: &crate::night::Night) {
        let g = self.g;
        for (n, p) in x.places.iter().enumerate() {
            self.name(file, format_args!("places[{n}].stage"), "file in stages/", &p.stage, keys(&g.stages));
            for (k, l) in [("start", &p.start), ("end", &p.end)] {
                for (i, c) in l.iter().enumerate() {
                    self.cue(file, format_args!("places[{n}].{k}[{i}]"), c, g.stages.get(&p.stage));
                }
            }
        }
        for (n, f) in x.gang.iter().enumerate() {
            self.who(file, format_args!("gang[{n}].who"), &f.who);
            for (i, w) in f.items.iter().enumerate() {
                self.item(file, format_args!("gang[{n}].items[{i}]"), w);
            }
            for (i, t) in f.tints.iter().enumerate() {
                self.tint(file, format_args!("gang[{n}].tints[{i}]"), &f.who, t);
            }
            if f.cost < 0.25 {
                self.say(file, format_args!("gang[{n}].cost"), format!("{} is too cheap, and would never stop coming; 0.25 is the least", f.who));
            }
        }
        for (n, h) in x.hours.iter().enumerate() {
            for (i, w) in h.iter().enumerate().flat_map(|(i, w)| w.split('+').map(move |w| (i, w.trim()))) {
                self.who(file, format_args!("hours[{n}][{i}]"), w);
            }
        }
        for (n, i) in x.finds.iter().enumerate() {
            self.item(file, format_args!("finds[{n}]"), i);
        }
        for (n, t) in x.twists.iter().enumerate() {
            for (i, w) in t.only.iter().enumerate() {
                self.who(file, format_args!("twists[{n}].only[{i}]"), w);
            }
            for (k, l) in [("items", &t.items), ("props", &t.props)] {
                for (i, w) in l.iter().enumerate() {
                    self.item(file, format_args!("twists[{n}].{k}[{i}]"), w);
                }
            }
            self.hazards(file, format_args!("twists[{n}].hazards"), &t.hazards);
        }
        if x.places.is_empty() != x.gang.is_empty() {
            self.say(file, format_args!(""), "a night needs both \"places\" and a \"gang\", or neither".into());
        }
    }
}
