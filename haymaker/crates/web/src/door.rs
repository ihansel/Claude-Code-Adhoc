//! The list of what can be asked for through the Workshop's door, and the check
//! that whoever asks has asked for something there is.
//!
//! `lab.rs` does what is asked; it only ever sees arguments that passed here. A
//! new command is one line in [`COMMANDS`] and one arm in `lab::run`.

use crate::app::App;
use serde_json::{json, Value};

/// What a command is called, what it takes, and what it does.
///
/// An argument is `name:kind`, with `!` behind it if there has to be one. The
/// kinds are `text`, `number`, `bool`, `list`, `map`, `flag` (there at all) and
/// the names of things a game has, for which `names` has the lists. `|`
/// separates the only words that will do.
pub struct Command(pub &'static str, pub &'static str, pub &'static str);

pub const COMMANDS: &[Command] = &[
    // ---- the game's files
    Command("files", "", "every file of the game: {name: text}"),
    Command("write", "files:map!", "puts these files in place of the ones there are, or takes them away where the text is null; all of them take or none do. `stale`: whose bodies have to be sculpted again"),
    Command("names", "", "what there is: fighters, stages, pictures, talks, nodes, songs, sounds, items, clips, kits, perks"),
    Command("get", "what:fighter|stage|picture|tuning|items|perks|night|story|sound|song|hit|move|shell! id:text", "one record, with every default filled in"),
    Command("game", "", "what the game is called"),
    Command("frames", "who:fighter!", "the frame data of a fighter, a row to a move"),
    Command("help", "name:text", "this list, or one command of it"),
    // ---- where to be
    Command("state", "", "everything about this moment: screen, stage, hero, cast, hash"),
    Command("stage", "stage:stage! heroes:fighters at:number fight:number train:flag pal:flag", "starts a stage with these heroes, `at` units along it or at its `fight`th gang"),
    Command("goto", "node:node panel:number sel:number two:flag heroes:fighters seed:number n:number perk:perk", "opens a page of the story, or title, select, cover, demo, tally, continue, over, night; nothing is the title"),
    Command("scene", "name:talk!", "people talk, over the fight"),
    Command("warp", "x:number!", "goes on from that far along the stage"),
    Command("opts", "set:map", "the player's options; `set` puts these in place of all of them"),
    // ---- in the ring
    Command("spawn", "who:fighter! tint:text from:text n:number near:number", "`n` more of them, from left or right, or `near` the hero, that many units off"),
    Command("drop", "item:item! at:number", "a thing on the floor, `at` units in front of the hero"),
    Command("move", "name:text! who:fighter", "the hero, or the first of that name, does that move"),
    Command("rehearse", "name:text! who:fighter", "the hero does it to somebody standing where it lands"),
    Command("inset", "kind:eyes|fell|glare|brink|turn|debut who:fighter by:fighter", "one of the small panels, now"),
    Command("ko", "way:crumple|timber|twirl|sitdown|splat", "one of the gang goes down for good, that way"),
    Command("cue", "cue:text!", "raises a cue, as a fight would"),
    Command("feed", "", "lays the boss, or the first of the gang, under the nearest press"),
    Command("heal", "", "the heroes are as good as new"),
    Command("wound", "share:number all:flag", "every enemy, and with `all` everybody, is down to this share of their health"),
    Command("tire", "share:number", "every boss has just this share of their health"),
    Command("wear", "who:fighter kin:number share:number", "draws somebody as this one of the gang with this much health left; nobody, to stop"),
    Command("clear", "", "the gang is gone"),
    Command("bot", "skill:number", "plays by itself, 0 to 1; without a skill it stops"),
    Command("calm", "on:bool", "the gang does nothing"),
    Command("room", "calm:bool still:bool tough:bool pal:bool", "what kind of room it is: nobody attacks, nobody moves, nobody dies, the second hero is a partner"),
    Command("mood", "set:map!", "another light on this street, until it is left"),
    // ---- the clock and the picture
    Command("rate", "rate:number!", "how fast the world goes: 1 as it does, 0 not at all"),
    Command("step", "", "stops, and goes on by one tick"),
    Command("pace", "run:bool", "the hero goes up and down the street until a button is pressed"),
    Command("boxes", "on:bool", "shows what hits and what is hit"),
    Command("proofs", "who:fighter all:list", "drawings for the last page of a fight, side by side; without `all` they are gone"),
    Command("portraits", "who:list!", "[[fighter, tint], ...]: faces over the whole canvas, eight to a row"),
    Command("strip", "who:fighter! tint:text clip:text! from:number step:number n:number cols:number", "a clip, frame by frame, over the canvas"),
    Command("sheet", "who:fighter! tint:text acts:list", "a model sheet over the canvas, with [[clip, tick], ...]"),
    Command("wall", "stage:stage!", "the whole wall of a stage over the canvas; `wide` is how much of it fits"),
    Command("album", "", "the moments kept of this fight"),
    // ---- sound
    Command("sound", "name:sound! who:fighter", "plays an effect, a cry out of that throat"),
    Command("song", "name:song", "plays a song; without a name there is none"),
    Command("heat", "on:bool", "the battle half of the song is on, or off, or up to the fight again"),
    // ---- what the page itself needs
    Command("keys", "names:list hands:number done:bool", "what is written on the keys, and what they are playing on"),
    Command("unheard", "", "the effects nobody has rendered yet"),
    Command("heard", "name:text! n:number", "makes room for `n` takes of one; `first` is the number of the first"),
    Command("stale", "first:flag", "whose bodies have to be sculpted: `first` those on the first screen, then the `rest`"),
];

/// Whether there is a thing of that kind and name.
fn known(a: &App, kind: &str, id: &str) -> bool {
    let g = &a.data;
    match kind {
        "fighter" => g.fighters.contains_key(id),
        "stage" => g.stages.contains_key(id),
        "item" => g.items.contains_key(id),
        "perk" => g.perks.contains_key(id),
        "talk" => g.story.scenes.contains_key(id),
        "song" => g.songs.contains_key(id),
        "sound" => g.sfx.get(id.split('@').next().unwrap_or(id)).is_some(),
        "node" => ["title", "select", "cover", "demo", "tally", "continue", "over", "night"].contains(&id) || a.node(id).is_some(),
        _ => kind.split('|').any(|w| w == id),
    }
}
/// What is wrong with one argument, if anything is.
fn wrong(a: &App, kind: &str, v: &Value) -> Option<String> {
    let named = |id: &str| (!known(a, kind, id)).then(|| if kind.contains('|') { format!("\"{id}\" is not one of {}", kind.replace('|', ", ")) } else { format!("no {kind} called \"{id}\"") });
    let bad = |what: &str| Some(format!("has to be {what}, not {v}"));
    match kind {
        "flag" => None,
        "text" => if v.is_string() { None } else { bad("text") },
        "number" => if v.is_number() { None } else { bad("a number") },
        "bool" => if v.is_boolean() { None } else { bad("true or false") },
        "list" => if v.is_array() { None } else { bad("a list") },
        "map" => if v.is_object() { None } else { bad("a map") },
        "fighters" => match v.as_array() {
            None => bad("a list of fighters"),
            Some(l) => l.iter().find_map(|x| x.as_str().map_or(bad("a list of fighters"), |id| (!known(a, "fighter", id)).then(|| format!("no fighter called \"{id}\"")))),
        },
        _ => v.as_str().map_or(bad("a name"), named),
    }
}
fn args(c: &Command) -> impl Iterator<Item = (&'static str, &'static str, bool)> {
    c.1.split_whitespace().map(|s| {
        let (n, k) = s.split_once(':').unwrap_or((s, "text"));
        (n, k.trim_end_matches('!'), k.ends_with('!'))
    })
}

/// Says no to anything that would otherwise quietly do nothing, or something else.
pub fn check(a: &App, v: &Value) -> Result<(), String> {
    let Some(o) = v.as_object() else { return Err("a command is {\"do\": name, ...}".into()) };
    let name = v.get("do").and_then(|d| d.as_str()).ok_or("a command needs a \"do\"")?;
    let c = COMMANDS.iter().find(|c| c.0 == name).ok_or_else(|| format!("no command called \"{name}\"; ask for \"help\""))?;
    for (k, x) in o.iter().filter(|(k, _)| *k != "do") {
        let Some((_, kind, _)) = args(c).find(|g| g.0 == k) else {
            let takes: Vec<_> = args(c).map(|g| g.0).collect();
            return Err(format!("{name}: does not know \"{k}\"; it takes {}", if takes.is_empty() { "nothing".into() } else { takes.join(", ") }));
        };
        // Nothing, or no name, is as good as leaving it out.
        if x.is_null() || x.as_str() == Some("") {
            continue;
        }
        if let Some(e) = wrong(a, kind, x) {
            return Err(format!("{name}: {k}: {e}"));
        }
    }
    match args(c).find(|g| g.2 && o.get(g.0).is_none_or(|x| x.is_null() || x.as_str() == Some(""))) {
        Some(g) => Err(format!("{name}: needs \"{}\" ({})", g.0, g.1.replace('|', ", "))),
        None => Ok(()),
    }
}
pub fn help(name: &str) -> Value {
    let one = |c: &Command| json!({"do": c.0, "takes": args(c).map(|(n, k, must)| json!({"name": n, "kind": k, "must": must})).collect::<Vec<_>>(), "what": c.2});
    match COMMANDS.iter().find(|c| c.0 == name) {
        Some(c) => one(c),
        None if name.is_empty() => json!(COMMANDS.iter().map(one).collect::<Vec<_>>()),
        None => json!({"err": format!("no command called \"{name}\"")}),
    }
}
